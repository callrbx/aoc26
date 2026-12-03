#!/usr/bin/env python3
"""Run a model behind an API as a challenger for one day.

The model sees only AGENTS.md (as the system prompt) and the day's puzzle
text (as the first user message). Follow-ups carry only what the harness must
report: raw build/test output, which part was wrong, or that the code is
correct and locked. See "Running a challenger" in AGENTS.md.

Usage:
    # any OpenAI-compatible server (vLLM, llama.cpp, Ollama, ...)
    scripts/run_challenger.py --endpoint http://host:8000/v1 --model NAME \\
        --id model-id --day N [--expect "P1, P2"] [--attempts 5]

    # Claude, through the Anthropic SDK (pip install anthropic; uses
    # ANTHROPIC_API_KEY or an `ant auth login` profile)
    scripts/run_challenger.py --provider anthropic --model claude-sonnet-5-5 \\
        --effort high --id claude-sonnet-5-5-high --day N

Needs puzzles/dayN.md (full puzzle text, both parts) and inputs/dayN.txt.
Without --expect, the expected answers come from the owner's crate.
"""

import argparse
import datetime
import hashlib
import ipaddress
import json
import os
import re
import subprocess
import time
import sys
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
AGENTS = ROOT / "AGENTS.md"
SCORED = re.compile(r"^Day (\d+): \((.*)\)  median ([\d.]+)µs  min ([\d.]+)µs$", re.M)
RUST_BLOCK = re.compile(r"```rust\n(.*?)```", re.S)
TIMEOUT_S = 1800
# Output budget, thinking included, for every provider. Without it an
# OpenAI-compatible server applies its own default, which can be much lower.
MAX_TOKENS = 64000

CORRECT = "Correct. Your code is now locked."

# Lines the site adds once a puzzle is solved (or around the answer box).
# They'd hand the model the answers, so they never reach it.
ANSWER_LINE = re.compile(r"^(Your puzzle answer was .*|Answer: .*)$", re.M)
COMPLETED = "Both parts of this puzzle are complete!"


def puzzle_text(path: Path) -> str:
    """The puzzle as pasted, minus answers and the post-solve page footer."""
    text = path.read_text()
    if COMPLETED in text:
        text = text[: text.index(COMPLETED)]
    text = ANSWER_LINE.sub("", text)
    return re.sub(r"\n{3,}", "\n\n", text).strip() + "\n"


class OpenAICompatible:
    """Chat-completions API: the system prompt is the first message."""

    def __init__(self, opts, system: str):
        self.opts = opts
        self.messages = [{"role": "system", "content": system}]
        self.calls = []

    def send(self, text: str) -> str:
        self.messages.append({"role": "user", "content": text})
        headers = {"Content-Type": "application/json"}
        if key := os.environ.get(self.opts.api_key_env or ""):
            headers["Authorization"] = f"Bearer {key}"

        body = {"model": self.opts.model, "messages": self.messages, "max_tokens": MAX_TOKENS}
        req = urllib.request.Request(
            self.opts.endpoint.rstrip("/") + "/chat/completions",
            data=json.dumps(body).encode(),
            headers=headers,
        )
        start = time.monotonic()
        resp = json.load(urllib.request.urlopen(req, timeout=TIMEOUT_S))
        seconds = time.monotonic() - start
        choice = resp["choices"][0]
        message = choice["message"]
        # A reply can be only reasoning or a tool call, with no text. There are
        # no tools to run, so only the text goes back into the conversation.
        reply = message.get("content") or ""
        self.messages.append({"role": "assistant", "content": reply})
        usage = resp.get("usage") or {}
        self.calls.append(timing(seconds, None, usage.get("completion_tokens")) | {
            "finish_reason": choice.get("finish_reason"),
            "reasoning": message.get("reasoning_content") or message.get("reasoning") or "",
            "tool_calls": message.get("tool_calls"),
            "usage": usage,
        })
        return reply

    def transcript(self) -> list[dict]:
        return self.messages

    def turns(self):
        """(user text, thinking, reply) per exchange, for the readable log."""
        msgs = self.messages[1:]
        for (user, reply), call in zip(zip(msgs[::2], msgs[1::2]), self.calls):
            yield user["content"], call["reasoning"], reply["content"], call


class Anthropic:
    """Claude via the Anthropic SDK, with summarized thinking kept for the log.

    No refusal fallbacks: a fallback would silently swap in another model and
    the result would no longer be this challenger's.
    """

    def __init__(self, opts, system: str):
        import anthropic  # only needed for this provider

        self.client = anthropic.Anthropic(timeout=TIMEOUT_S)
        self.opts = opts
        self.system = system
        self.messages = []
        self.calls = []

    def send(self, text: str) -> str:
        self.messages.append({"role": "user", "content": text})
        # The request goes out when the stream opens, so time from before it.
        start = time.monotonic()
        with self.client.messages.stream(
            model=self.opts.model,
            max_tokens=MAX_TOKENS,
            system=self.system,
            thinking={"type": "adaptive", "display": "summarized"},
            output_config={"effort": self.opts.effort},
            messages=self.messages,
        ) as stream:
            first = None
            for event in stream:
                if first is None and event.type == "content_block_delta":
                    first = time.monotonic() - start
            response = stream.get_final_message()
            seconds = time.monotonic() - start

        # Thinking blocks go back unchanged so later turns keep the reasoning.
        self.messages.append({"role": "assistant", "content": response.content})
        self.calls.append(timing(seconds, first, response.usage.output_tokens) | {
            "stop_reason": response.stop_reason,
            "stop_details": response.stop_details.model_dump() if response.stop_details else None,
            "usage": response.usage.model_dump(mode="json"),
        })
        if response.stop_reason == "refusal":
            raise Refused(str(self.calls[-1]["stop_details"]))
        return "".join(b.text for b in response.content if b.type == "text")

    def transcript(self) -> list[dict]:
        out = [{"role": "system", "content": self.system}]
        for m in self.messages:
            content = m["content"]
            if not isinstance(content, str):
                content = [b.model_dump(mode="json") for b in content]
            out.append({"role": m["role"], "content": content})
        return out

    def turns(self):
        pairs = zip(self.messages[::2], self.messages[1::2])
        for (user, reply), call in zip(pairs, self.calls):
            thinking = "\n\n".join(b.thinking for b in reply["content"] if b.type == "thinking")
            text = "".join(b.text for b in reply["content"] if b.type == "text")
            yield user["content"], thinking, text, call


def timing(seconds: float, first_token: float | None, output_tokens: int | None) -> dict:
    """Generation speed for one model call. Output tokens include thinking."""
    out = {"seconds": round(seconds, 2), "first_token_seconds": first_token and round(first_token, 2)}
    if output_tokens:
        out["output_tokens"] = output_tokens
        out["tokens_per_second"] = round(output_tokens / seconds, 1)
    return out


class Refused(Exception):
    pass


BACKENDS = {"openai": OpenAICompatible, "anthropic": Anthropic}


def extract_solution(reply: str) -> str | None:
    """The rust block that defines `solve`, if the reply has one."""
    blocks = [b for b in RUST_BLOCK.findall(reply) if "fn solve" in b]
    return blocks[-1] if blocks else None


def agents_block(lang: str, after: str) -> str:
    """A fenced block from AGENTS.md: the first `lang` block after `after`."""
    text = AGENTS.read_text()
    start = text.index(after)
    match = re.compile(rf"```{lang}\n(.*?)```", re.S).search(text, start)
    return match.group(1)


def scaffold(crate: Path) -> None:
    """Create the crate from the templates in AGENTS.md if it doesn't exist."""
    (crate / "src").mkdir(parents=True, exist_ok=True)
    if not (crate / "Cargo.toml").exists():
        (crate / "Cargo.toml").write_text(agents_block("toml", "## Project layout"))
    if not (crate / "src/bench.rs").exists():
        (crate / "src/bench.rs").write_text(agents_block("rust", "Reference harness"))


def write_main(crate: Path) -> None:
    """main.rs in the AGENTS.md shape, with one arm per dayN.rs present."""
    days = sorted(
        int(m[1]) for f in (crate / "src").glob("day*.rs")
        if (m := re.fullmatch(r"day(\d+)\.rs", f.name))
    )
    mods = "".join(f"mod day{d};\n" for d in days)
    arms = "".join(f'        {d} => {{ bench("Day {d}", input, day{d}::solve); }}\n' for d in days)
    (crate / "src/main.rs").write_text(f"""mod bench;
{mods}
use bench::bench;

fn main() {{
    let mut args = std::env::args().skip(1);
    let day: u32 = args.next().expect("usage: challenger <day> [input]").parse().unwrap();
    let path = args.next().unwrap_or_else(|| format!("../../inputs/day{{day}}.txt"));
    let input = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{{path}}: {{e}}"));
    match day {{
{arms}        _ => panic!("day {{day}} not solved"),
    }};
}}
""")


def cargo(cwd: Path, *args: str) -> subprocess.CompletedProcess:
    return subprocess.run(["cargo", *args], cwd=cwd, capture_output=True, text=True)


def answers(stdout: str, day: int) -> list[str] | None:
    for m in SCORED.finditer(stdout):
        if int(m[1]) == day:
            return [a.strip().strip('"') for a in m[2].split(",")]
    return None


def expected(opts) -> list[str]:
    if opts.expect:
        return [a.strip() for a in opts.expect.split(",")]

    run = cargo(ROOT, "run", "--release", "-q", "--", str(opts.day))
    found = answers(run.stdout, opts.day)
    if found is None:
        sys.exit("owner has not solved this day; pass --expect")
    return found


def check(crate: Path, day: int, want: list[str]) -> str | None:
    """None if correct, otherwise the follow-up message for the model."""
    test = cargo(crate, "test", "--release", "-q")
    if test.returncode != 0:
        return test.stdout + test.stderr

    run = cargo(crate, "run", "--release", "-q", "--", str(day))
    got = answers(run.stdout, day)
    if run.returncode != 0 or got is None:
        return run.stdout + run.stderr

    wrong = [f"Part {i + 1}" for i, (g, w) in enumerate(zip(got, want)) if g != w]
    if not wrong:
        return None
    return " and ".join(wrong) + ": incorrect answer."


PRIVATE_ENDPOINT = "[private network]"


def public_endpoint(endpoint: str | None) -> str | None:
    """The endpoint, unless it's on a private network: then just say so."""
    if not endpoint:
        return endpoint
    host = endpoint.split("//")[-1].split("/")[0].rsplit(":", 1)[0]
    try:
        private = host == "localhost" or ipaddress.ip_address(host).is_private
    except ValueError:
        private = host.endswith((".local", ".lan", ".home", ".internal"))
    return PRIVATE_ENDPOINT if private else endpoint


def scrub(text: str, answers: list[str]) -> str:
    """Replace the real answers (models sometimes quote them) with a marker."""
    for answer in answers:
        if len(answer) >= 5:
            text = text.replace(answer, "[answer]")
    return text


def save_transcript(crate, opts, chat, agents, puzzle, attempts, locked, refusal, times, answers) -> None:
    """transcript/dayN.json (full) and dayN.md (readable). Left out: the puzzle
    text (not ours to redistribute), the real answers, and private endpoints.
    AGENTS.md is pinned by hash."""
    agents_ref = f"[AGENTS.md sha256:{hashlib.sha256(agents.encode()).hexdigest()}]"
    puzzle_ref = f"[puzzles/day{opts.day}.md]"

    messages = chat.transcript()
    messages[0]["content"] = agents_ref
    first_user = next(m for m in messages if m["role"] == "user")
    first_user["content"] = puzzle_ref

    run = {
        "provider": opts.provider,
        "model": opts.model,
        "endpoint": public_endpoint(opts.endpoint),
        "effort": opts.effort,
        "day": opts.day,
        "attempts": attempts,
        "locked": locked,
        "refusal": refusal,
        **times,
        "finished": datetime.datetime.now(datetime.timezone.utc).isoformat(),
    }
    out = crate / "transcript"
    out.mkdir(exist_ok=True)
    (out / f"day{opts.day}.json").write_text(scrub(
        json.dumps({**run, "calls": chat.calls, "messages": messages}, indent=2) + "\n", answers))

    lines = [f"# {opts.id}: day {opts.day}", ""]
    lines += [f"- **{k}:** {v}" for k, v in run.items() if v is not None]
    lines += [f"- **system:** {agents_ref}", ""]
    for i, (user, thinking, reply, call) in enumerate(chat.turns(), 1):
        if user == puzzle:
            user = puzzle_ref
        speed = f"{call['seconds']}s"
        if call.get("first_token_seconds") is not None:
            speed += f", first token after {call['first_token_seconds']}s"
        if call.get("tokens_per_second"):
            speed += f", {call['output_tokens']} tokens at {call['tokens_per_second']} tok/s"
        lines += [f"## Turn {i} ({speed})", "", "### Harness", "", user, ""]
        if thinking:
            label = "Thinking (summary)" if opts.provider == "anthropic" else "Reasoning"
            lines += [f"### {label}", "", thinking, ""]
        if call.get("tool_calls"):
            lines += ["### Tool calls (not run: no tools are offered)", "",
                      "```json", json.dumps(call["tool_calls"], indent=2), "```", ""]
        lines += ["### Reply", "", reply or "*(no text)*", ""]
    (out / f"day{opts.day}.md").write_text(scrub("\n".join(lines), answers))


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--provider", choices=BACKENDS, default="openai")
    ap.add_argument("--endpoint", help="OpenAI-compatible base URL, e.g. http://host:8000/v1")
    ap.add_argument("--effort", choices=["low", "medium", "high", "xhigh", "max"],
                    help="anthropic only, required: defaults differ per model, so always set it")
    ap.add_argument("--model", required=True, help="model name sent to the API")
    ap.add_argument("--id", required=True, help="challenger directory name under challengers/")
    ap.add_argument("--day", type=int, required=True)
    ap.add_argument("--expect", help='correct answers, "P1, P2"')
    ap.add_argument("--attempts", type=int, default=5, help="max solutions before giving up")
    ap.add_argument("--api-key-env", help="env var holding an API key, if the endpoint needs one")
    opts = ap.parse_args()
    if opts.provider == "openai" and not opts.endpoint:
        sys.exit("--endpoint is required for --provider openai")
    if opts.provider == "anthropic" and not opts.effort:
        sys.exit("--effort is required for --provider anthropic")

    puzzle_path = ROOT / f"puzzles/day{opts.day}.md"
    if not puzzle_path.exists():
        sys.exit(f"missing {puzzle_path.relative_to(ROOT)}: paste both parts of the puzzle text there")

    crate = ROOT / "challengers" / opts.id
    solution = crate / f"src/day{opts.day}.rs"
    if solution.exists():
        sys.exit(f"{solution.relative_to(ROOT)} exists; day {opts.day} is already locked")

    want = expected(opts)
    puzzle = puzzle_text(puzzle_path)
    agents = AGENTS.read_text()
    for answer in want:
        if len(answer) < 5:  # short answers match by chance
            continue
        for label, text in (("puzzle text", puzzle), ("AGENTS.md", agents)):
            if answer in text:
                sys.exit(f"{label} contains the answer {answer}; remove it first")
    chat = BACKENDS[opts.provider](opts, agents)
    scaffold(crate)

    locked = False
    refusal = None
    message = puzzle
    started = time.monotonic()
    harness_seconds = 0.0
    try:
        for attempt in range(1, opts.attempts + 1):
            print(f"attempt {attempt}: asking {opts.model}...", file=sys.stderr)
            reply = chat.send(message)

            code = extract_solution(reply)
            if code is None:
                message = "No Rust code block defining `solve` found."
            else:
                solution.write_text(code)
                write_main(crate)
                check_start = time.monotonic()
                message = check(crate, opts.day, want)
                harness_seconds += time.monotonic() - check_start

            if message is None:
                locked = True
                break
            print(f"attempt {attempt}: failed", file=sys.stderr)

        if locked:
            writeup = chat.send(CORRECT).strip()
            writeup = re.sub(r"^```\w*\n(.*)\n```$", r"\1", writeup, flags=re.S)
            (crate / "writeup").mkdir(exist_ok=True)
            (crate / f"writeup/day{opts.day}.md").write_text(scrub(writeup, want) + "\n")
    except Refused as e:
        refusal = str(e)
        print(f"refused: {refusal}", file=sys.stderr)
    except Exception as e:  # server/API failure: keep the transcript, then stop
        refusal = f"API error: {e}"
        print(refusal, file=sys.stderr)

    if not locked and solution.exists():
        solution.unlink()  # never leave an incorrect solution behind
        write_main(crate)

    model_seconds = sum(c["seconds"] for c in chat.calls)
    times = {
        "model_seconds": round(model_seconds, 1),
        "harness_seconds": round(harness_seconds, 1),
        "wall_seconds": round(time.monotonic() - started, 1),
    }
    save_transcript(crate, opts, chat, agents, puzzle, attempt, locked, refusal, times, want)
    print(f"model {times['model_seconds']}s, build/test {times['harness_seconds']}s, "
          f"total {times['wall_seconds']}s", file=sys.stderr)

    if not locked:
        sys.exit(f"{opts.id} did not solve day {opts.day}" + (f" ({refusal})" if refusal else ""))
    print(f"{opts.id} day {opts.day}: correct after {attempt} attempt(s), locked", file=sys.stderr)


if __name__ == "__main__":
    main()

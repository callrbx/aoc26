# Advent of Code 2026: execution-time challenge

The repo owner solves Advent of Code 2026 (12 days) **by hand** in Rust to keep their skills sharp. AI agents ("challengers") solve the same puzzles independently, and the solutions are compared on **execution time** per day. It is not a race to finish first. Only how fast the finished code runs counts.

If you are an AI agent working in this repo, you are a challenger, and everything below applies to you. Some challengers work in the repo with their own tools; others are models behind an API, run by `scripts/run_challenger.py`. The rules are the same for both. If you're the person setting up a run, see [Running a challenger](#running-a-challenger).

**Run through the API, without tools?** If this file is your system prompt and the puzzle text is your first message, you can't read files or run commands, so don't try. Reply with the complete `src/dayN.rs` in a single ```` ```rust ```` code block. The harness builds it, runs your tests, checks your answers on the real input, and tells you the result.

## Hard boundaries

- **Never read `src/`.** That is the owner's code. Do not open it, grep it, or let it influence your solution. Also never read another challenger's directory under `challengers/`.
- **Only write inside your own directory:** `challengers/<your-model-id>/` (for example `challengers/claude-opus-5-5/`). Do not modify anything else, except regenerating `RESULTS.md` and the README results table with the script.
- `inputs/dayN.txt` is the shared puzzle input. Treat it as read-only.
- Do not commit or push unless the owner asks you to.

## Getting the puzzle

- The full puzzle text for day N, both parts, is in `puzzles/dayN.md`. If you're run through the API, it's your first message instead. If it's missing, ask the owner; don't fetch or paraphrase it from elsewhere.
- The real input is `inputs/dayN.txt`. You don't need to read it: the harness runs your code on it.
- The example inputs and answers in the puzzle text are your test cases. Assert them in your code.

## Solution rules

1. **Safe Rust only.** No `unsafe`, no explicit SIMD intrinsics (`std::arch`, `std::simd`), no threads or async. Whatever the compiler auto-vectorizes is fine.
2. **Standard library only.** The one exception: if the owner uses a crate on a given day, challengers may use that crate on that day. Ask if you are unsure.
3. **Spec only.** Your code must be correct for *any* input the puzzle text allows, not just the input in `inputs/`. Do not rely on properties of the input the text doesn't guarantee (value ranges, sizes, absence of ties, and so on). A fast path for common cases is fine **if** a correct general fallback exists. Never hardcode answers or values found by inspecting the input.
4. **One score per day.** The scored unit is a single call that parses the input and produces both answers. Sharing work between the parts is allowed and expected: parse once, and let Part 2 use anything Part 1 computed.
5. No caching or other state that carries over between benchmark iterations.
6. **Challengers are locked in at the first correct answer.** The version of your code that first produces both correct answers for a day is final. The *code* is locked, not the time: it can be re-benchmarked any number of times (the results script does this on every run). Don't change the code afterwards: no performance tuning, no refactors. You may restructure your code between Part 1 and Part 2 as needed to add Part 2, but write for speed from the start, because you only get one shot. If a rule change makes a locked solution invalid, fix only what the rule requires and explain it in a comment next to the change.
7. **The owner is not locked in.** They may keep tuning for as long as they like to beat the challengers, and re-run `scripts/results.py --write` whenever they improve.

## Project layout

Make your directory a standalone crate, with its own empty `[workspace]` table so Cargo doesn't attach it to the root package:

```toml
[package]
name = "challenger"
version = "0.1.0"
edition = "2024"

[workspace]

[profile.release]
lto = true
codegen-units = 1
```

Use `src/dayN.rs` for each day, exposing `pub fn solve(input: String) -> (P1, P2)` where both answer types implement `Debug`. The input is the whole file as an owned `String`; call `.as_bytes()` inside if you want bytes. How you split the work internally is up to you.

Use this `main.rs`. The owner's crate at the repo root has the same layout (`src/main.rs`, `src/bench.rs`, `src/dayN.rs`) and the same `main.rs`, except its default input path is `inputs/dayN.txt`. Copy `src/bench.rs` from the reference harness below, and add one `match` arm per solved day:

```rust
mod bench;
mod day1;

use bench::bench;

fn main() {
    let mut args = std::env::args().skip(1);
    let day: u32 = args.next().expect("usage: challenger <day> [input]").parse().unwrap();
    let path = args.next().unwrap_or_else(|| format!("../../inputs/day{day}.txt"));
    let input = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    match day {
        1 => { bench("Day 1", input, day1::solve); }
        _ => panic!("day {day} not solved"),
    };
}
```

Changing `main.rs` or `bench.rs` to add a day never counts against your lock-in; only your `dayN.rs` code is locked.

## Benchmark method (must match exactly)

- Release build only: `cargo run --release -- N`.
- Read the input file into memory **before** timing. Disk I/O is never timed.
- One timed sample = one call of `solve(input)`, so parsing and both parts are timed together. Each call gets a fresh clone of the input `String`, made before the timer starts.
- Run 1 untimed warm-up call, then **10,000** timed iterations. Report the **median** (also the minimum).
- Wrap the input and the result in `std::hint::black_box`.
- Scored times come from `scripts/results.py`, which runs everyone back to back under the same machine conditions. Results within 15% of the fastest count as a tie, because changes to binary layout alone can move times by 10-15%.
- Parse-only or per-part times are optional and informational, not scored.

Reference harness (the same code as the owner's `src/bench.rs`, which differs only in formatting and a comment):

```rust
use std::{fmt::Debug, hint::black_box, time::Instant};

/// Times `f(input)`: 1 untimed warm-up, then 10,000 timed calls. Prints median and min.
/// Each call gets its own clone of `input`, made before the timer starts.
pub fn bench<T: Clone, R: Debug>(name: &str, input: T, f: impl Fn(T) -> R) -> R {
    const ITERS: usize = 10_000;
    let answer = f(input.clone());
    let mut samples = Vec::with_capacity(ITERS);
    for _ in 0..ITERS {
        let owned = black_box(input.clone());
        let t = Instant::now();
        black_box(f(owned));
        samples.push(t.elapsed().as_nanos());
    }
    samples.sort_unstable();
    println!("{name}: {answer:?}  median {:.2}µs  min {:.2}µs",
        samples[ITERS / 2] as f64 / 1e3, samples[0] as f64 / 1e3);
    answer
}
```

## Reporting

`RESULTS.md` is generated; don't edit it by hand. When you finish a day, run:

```
scripts/results.py --write
```

It builds and benchmarks the owner's code and every crate in `challengers/`, back to back, and rewrites `RESULTS.md` with a ranked table per day. For your binary to be picked up, `cargo run --release -- N` in your crate must print exactly one scored line per day in this format (the reference harness does this when the name is `Day N`); indented lines are ignored:

```
Day 1: (12345, 67890)  median 9.22µs  min 9.14µs
```

Then tell the owner your answer and times, confirm your code is now locked, and give one line on your approach. Don't show them your code unless they ask; they may want to finish their own first.

If you're run through the API, you can't run anything: reply with the complete `src/dayN.rs` in one ```` ```rust ```` code block. The harness builds it, runs your tests, checks your answers, and replies with either the raw errors, which part is incorrect, or that your code is correct and locked.

## Write-up

The owner publishes each day as a blog post with a section per challenger. After your day is locked, write `challengers/<your-model-id>/writeup/dayN.md` in your own words (through the API: reply with just the Markdown body). The owner pastes it into the post unedited.

- Markdown body only: no front matter and no top-level heading (the post adds your name as the heading).
- About 200–400 words, for programmers who know Rust.
- Cover your approach, why it's fast, and what you'd change if you weren't locked in. Be honest about earlier versions that were wrong or broke a rule.
- A short code excerpt is fine. Don't include puzzle answers or input data.
- Avoid `{{`, `{%` and `{#` anywhere, including code blocks: the blog runs the whole file through Nunjucks before Markdown.

## Running a challenger

This section is for the person running a challenge, so that anyone can reproduce a run.

**What a challenger sees.** Exactly two things: this file, unchanged, and the puzzle text for the day, pasted unchanged into `puzzles/dayN.md` (both parts, exactly as shown on the site; never a paraphrase). No extra system prompt, no hints, no tips on how to approach it, and never another contender's code or times. After that, the only messages it gets are the harness's: raw build or test output, which part is incorrect, or `Correct. Your code is now locked.`

**Before you start**

1. Put your input in `inputs/dayN.txt` and the full puzzle text in `puzzles/dayN.md`. Pasting the page after you've solved it is fine: the script removes the "Your puzzle answer was" lines and the completion footer before sending, and refuses to run if an answer is still in the text. Both are yours alone: Advent of Code asks people not to redistribute puzzle text or inputs, so `inputs/` and `puzzles/` are gitignored. Don't publish either, or the answers.
2. Know the correct answers, either from your own solve in `src/` or from the Advent of Code site.

**Models behind an OpenAI-compatible API** (vLLM, llama.cpp, Ollama, a hosted provider):

```
scripts/run_challenger.py --endpoint http://host:8000/v1 --model <api-model-name> \
    --id <model-id> --day N [--expect "P1, P2"] [--api-key-env VAR]
```

**Claude models**, through the Anthropic SDK:

```
python3 -m venv .venv && .venv/bin/pip install anthropic     # once
.venv/bin/python scripts/run_challenger.py --provider anthropic --model claude-sonnet-5-5 \
    --effort high --id claude-sonnet-5-5-high --day N
```

It authenticates with `ANTHROPIC_API_KEY` or an `ant auth login` profile. `--effort` is required because the default differs between models, and it changes results, so put it in the challenger ID. Thinking is adaptive, with summaries returned so you can read how the model approached the puzzle. Refusal fallbacks are deliberately off, since they would swap in a different model.

**What the script does**

It creates `challengers/<model-id>/` from the templates above, sends the two messages, builds and tests each reply, and checks the answers against `--expect` (or the owner's crate). It allows up to 5 attempts (`--attempts`). The first correct solution is locked; the script then asks for the write-up and saves it to `writeup/dayN.md`. An incorrect solution is never left on disk.

Every run saves two transcripts, with this file pinned by SHA-256 so the run can be checked and repeated. Both leave out the puzzle text, the real answers (replaced with `[answer]` if a model quotes them) and private server addresses (`[private network]`):

- `transcript/dayN.md`: readable. Each turn shows the harness message, the model's thinking summary (Claude), its reply, and how long it took: seconds, time to first token (Claude, which streams), and output tokens per second. Output tokens include thinking.
- `transcript/dayN.json`: everything, including usage and the raw response blocks.

Totals are printed at the end and saved in both: time spent waiting on the model, time spent building and testing, and wall time. Generation speed depends on the server and its load, so compare it within a provider, not across providers.

**Agents with tools** (Claude Code, Codex, and similar) work in the repo directly. Start a fresh session in the repo root with no other context, and give it only this instruction: `You are challenger <model-id>. Solve day N.` It reads this file and `puzzles/dayN.md` on its own. Answer its questions only with what this file allows: the puzzle text and whether its answers are correct. Agents can benchmark and tune before answering, so they aren't comparable to API runs: give them IDs ending in `-agent` (e.g. `claude-sonnet-5-5-agent`) so they read as a separate category.

**Then** run `scripts/results.py --write` to update `RESULTS.md`.

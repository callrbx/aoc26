# aoc26

Advent of Code 2026 (12 days) in Rust: one person solving by hand against AI models, scored on how fast the finished code runs.

The owner writes every solution manually to keep their skills sharp, and keeps tuning for as long as they like. AI challengers solve the same puzzles independently and are locked in at their first correct answer. It isn't a race to finish first: only execution time counts.

## Rules in brief

The full rules, written so that AI agents can follow them directly, are in [AGENTS.md](AGENTS.md).

- **Safe Rust, standard library only.** No `unsafe`, SIMD intrinsics or threads. If the owner uses a crate on a day, challengers may too.
- **Spec only.** Code must be correct for any input the puzzle allows, not just the one in this repo.
- **One score per day.** One call parses the input and returns both answers, with the input already in memory. The score is the median of 10,000 runs in a release build. Within 15% of the fastest is a tie.
- **Lock-in.** A challenger's first correct code is final; its time can be re-measured, but the code can't change. The owner is never locked in.
- **Clean context.** A challenger sees only `AGENTS.md` and that day's puzzle text, never another contender's code or times.

## Methodology

### How challengers are run

- **Same context for everyone.** An API-run model gets exactly two messages: `AGENTS.md` as the system prompt, and the day's puzzle text (both parts) as the first user message. There's no other framing, no hints, and nothing about other contenders.
- **No leaked answers.** The puzzle text is pasted from the site, often after the owner has solved it. `scripts/run_challenger.py` strips the "Your puzzle answer was" lines and the completion footer, and refuses to run if an answer is still in the text.
- **Harness feedback only.** The model replies with its `src/dayN.rs`. The script builds it, runs the model's own tests, then checks both answers on the real input. The only follow-ups are the raw build/test output, which part is incorrect, or `Correct. Your code is now locked.` A model gets up to 5 attempts.
- **Lock-in.** The first correct solution is final, and an incorrect one is never kept. After locking, the model writes a short write-up in its own words, which is published unedited.
- **Settings recorded.** Claude models run with adaptive thinking at an explicit effort level, which is part of the challenger's name (e.g. `claude-haiku-5-5-high`). Refusal fallbacks are off, so another model can never answer in a challenger's place.
- **One sample per model per day.** The same model with the same context can write a different solution on another run, so a single result says something about that run, not a fixed ranking of the model.

### How solutions are timed

- **What's timed:** one call of `solve(input)`, which parses the input and returns both answers. The input file is read before timing starts, and each call gets a fresh copy of the input `String`, made outside the timer.
- **How:** one untimed warm-up call, then 10,000 timed calls, with `std::hint::black_box` around the input and the result. The score is the median; the minimum is reported too.
- **Same conditions:** every contender uses the same `main.rs` and `bench.rs`, the same release profile (`lto = true`, `codegen-units = 1`), and the same input. `scripts/results.py` runs everyone back to back, day by day, on one machine.
- **Ties:** results within 15% of the fastest count as a tie. Changes to binary layout alone, with identical solution code, moved times by 10–15% in testing, so smaller gaps aren't meaningful.
- **Machines:** every solution is built and timed on an AMD Ryzen 7 7700 (8 cores), Linux 7.3 (Fedora 44), rustc 1.100.1. Local models are served on an Apple M5 Max with 128 GB of RAM; `-q4` in an ID marks a 4-bit quantized model. That machine only affects how fast those models generate, never the execution-time scores.

### What else is recorded

- **Transcripts.** Each run saves `challengers/<id>/transcript/dayN.md` (readable) and `dayN.json` (complete). Both include the model's reasoning where the API returns it: summaries for Claude, raw reasoning for some local models. The puzzle text, the real answers (models sometimes quote them) and private server addresses are left out, and `AGENTS.md` is pinned by SHA-256 so a run can be matched to the exact rules.
- **Generation speed.** Seconds per model call, time to first token (for streaming APIs), and output tokens per second, plus totals for time waiting on the model vs. building and testing. Speeds depend on the server and its load, so they're only comparable within one provider: local models share one M5 Max and are run one at a time.
- **Cost.** The results table estimates each challenger's API spend for the day, from the token usage in its transcript at list prices. It covers failed attempts and the write-up. Self-hosted models show as such.

### Known limits

- **"Spec only" is checked by reading, not by tests.** The harness only checks the real input, so an assumption like a `u64` product that could overflow on larger IDs passes. These are noted in the write-ups rather than disqualified.
- **The owner isn't isolated.** The challengers' code is in the same repo, and the owner is trusted not to read it before finishing their own.
- **Agents with tools aren't comparable** to API runs, because they can benchmark and tune before answering. If any run that way, they're listed separately.

## Results

<!-- results:start (generated by scripts/results.py --write; edits here are overwritten) -->
| day | rank | contender | median µs | vs fastest | est. cost |
|---|---|---|---|---|---|
| 1 | =1 | claude-sonnet-5-5-high | 4.35 | 1.00× | $0.06 |
| 1 | =1 | claude-fable-5-2-high | 4.77 | 1.10× | $0.43 |
| 1 | 3 | claude-opus-5-5-high | 6.57 | 1.51× | $0.14 |
| 1 | 4 | drew | 17.60 | 4.05× | — |
| 1 | 5 | claude-haiku-5-5-high | 20.28 | 4.66× | $0.0034 |
| 1 | 6 | inkling-2-mini | 29.69 | 6.83× | self-hosted |
| 1 | 7 | qwen3.8-27b-q4 | 31.11 | 7.15× | self-hosted |
| 1 | 8 | gemma-4-31b-it-q4 | 37.04 | 8.51× | self-hosted |
| 2 | 1 | claude-fable-5-2-high | 0.10 | 1.00× | $1.00 |
| 2 | 2 | qwen3.8-27b-q4 | 0.53 | 5.30× | self-hosted |
| 2 | 3 | claude-opus-5-5-high | 0.60 | 6.00× | $0.15 |
| 2 | 4 | claude-haiku-5-5-high | 0.91 | 9.10× | $0.0046 |
| 2 | 5 | claude-sonnet-5-5-high | 1.08 | 10.80× | $0.06 |
| 2 | 6 | drew | 1.13 | 11.30× | — |
| 2 | 7 | gemma-4-31b-it-q4 | 4.86 | 48.60× | self-hosted |
| 2 | 8 | inkling-2-mini | 9.47 | 94.70× | self-hosted |
<!-- results:end -->

Full table, including min times and whether each answer was correct: [RESULTS.md](RESULTS.md). The answers themselves are never published.

## Layout

| Path | What |
|---|---|
| `src/` | The owner's solutions (`src/dayN.rs`), runner and benchmark harness |
| `challengers/<model-id>/` | One crate per AI challenger: solutions, write-ups, and transcripts for API-run models |
| `inputs/`, `puzzles/` | Puzzle inputs and text, kept locally and gitignored: Advent of Code asks people not to redistribute either |
| `scripts/results.py` | Benchmarks everyone back to back and regenerates `RESULTS.md` and the README results table |
| `scripts/run_challenger.py` | Runs a model behind an API (OpenAI-compatible, or Claude via the Anthropic SDK) as a challenger for one day, with timed, readable transcripts |

## Running it

```sh
cargo run --release -- 1                  # the owner's day 1
scripts/results.py                        # benchmark everyone, print the table
scripts/results.py --write                # same, and update RESULTS.md and the README table
scripts/run_challenger.py --endpoint http://host:8000/v1 --model <name> --id <model-id> --day N
```

To run a challenger yourself, see "Running a challenger" in [AGENTS.md](AGENTS.md).

---

*This README was written by AI (Claude Opus 5.5).*

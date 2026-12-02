/*

i asked claude to write me a benchmarking function

*/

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
    println!(
        "{name}: {answer:?}  median {:.2}µs  min {:.2}µs",
        samples[ITERS / 2] as f64 / 1e3,
        samples[0] as f64 / 1e3
    );
    answer
}

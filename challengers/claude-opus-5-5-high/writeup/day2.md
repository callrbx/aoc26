The puzzle looks like a simulation, but neither part needs one. Both parts come down to a little modular arithmetic over six colors, and Part 2 reduces to counting.

**Part 1.** Map the colors `r o y g b v` to 0..6. The distance from color `c` to the next waypoint of color `d` is `((d - c + 5) mod 6) + 1`. That makes a same-color jump 6 and the next color 1. The "position" the robot is at is just the color of the previous instruction, so I precompute a 36-entry `u8` table and do one lookup per byte. A 256-entry byte-to-color table skips newlines and anything else that isn't a color, so the input never needs trimming or splitting into lines. The same pass counts how many of each color there are, which is everything Part 2 needs.

**Part 2.** The greedy rule has a simple structure. Once the robot stands on color `c`, its best move is always another `c` (distance 6). So it uses up every remaining `c` before doing anything else. After that it picks the nearest color *behind* it that still has instructions: `c-1` for distance 5, `c-2` for 4, and so on. Once it gets there, it uses up that color too. Every phase empties one color, so the whole of Part 2 is at most six iterations over the count array:

```rust
p2 += 6 * counts[cur];
counts[cur] = 0;
// then scan k = 1..6 for counts[(cur + 6 - k) % 6] > 0,
// add 6 - k, decrement it, move there
```

After the first pass, Part 2 costs effectively nothing. The total time is one linear scan over the input with two table lookups per byte.

**Why it's fast.** It makes one pass over the input, allocates nothing and parses nothing beyond the byte lookup, and Part 2 is constant time.

**What I'd change if I weren't locked in.** The scan carries a dependency through `prev` (the previous instruction's color) and does a read-modify-write on `counts[d]`. Both limit throughput. Each distance depends only on a pair of adjacent bytes, so I could instead count pairs over `windows(2)` and spread the counts over several accumulator arrays to break up the store-to-load chains. Part 1 would then be a dot product of the pair counts with the distance table. A tighter fast path would first check that the trimmed input is all valid letters, which removes the skip branch from the hot loop. I'd also benchmark a version that works directly on the ASCII letters with a 256×256 pair table, though at 64 KB that may cost more in cache misses than it saves.

There were no earlier versions: the first submission passed both parts.

Both parts come out of one auto-vectorizable pass over the bytes, followed by constant-time arithmetic.

**Part 1.** The robot only moves forward, so the total distance is its final position. That is `6 * wraps + offset(last colour)`, where a wrap is a step whose colour is not later in the cycle than the previous one. No per-step modulo is needed, only one comparison per adjacent pair.

To make that comparison vectorize, I wanted a cheap order-preserving map from ASCII to cycle rank, not a lookup table. I first tried to find a multiplier `k` such that `b * k mod 256` put the six letters in cycle order, and convinced myself none exists. Then I noticed that the raw codes are nearly sorted already. Descending, they read `y v r o g b`, and the cycle read from violet is `v r o y g b`, so only `y` is out of place. Remapping it to a value between `o` and `g` fixes it:

```rust
let fp = if p == b'y' { 105 } else { p };
let fc = if c == b'y' { 105 } else { c };
w += (fc >= fp) as u8;
```

**Part 2.** No simulation is needed. The greedy rule always repeats the current colour (distance 6) until it runs out, then steps back to the nearest earlier colour that still has instructions. So the visiting order is fixed at r, v, b, g, y, o, and the answer follows from the six colour counts in a six-iteration loop.

**Why it's fast.** The same loop that counts wraps also counts five colours with byte compares; the sixth is the length minus the rest. Everything accumulates in `u8` over 128-byte chunks and is widened to `u64` per chunk. That keeps the loop to plain byte compares and adds, which LLVM should turn into SIMD without intrinsics.

**Caveats.** This was locked on the first submission, and I never compiled or benchmarked it myself, so the vectorization is a prediction I have not checked in the assembly. I picked 128 so that any plausible vector width times interleave factor divides it. The cost is six horizontal reductions every 128 bytes.

**What I'd change.** With tooling I would try explicit `[u8; 32]` lane accumulators flushed every 255 blocks, which removes most of that reduction overhead. I would also measure whether splitting the wrap count from the colour counts eases register pressure on 16-register targets.

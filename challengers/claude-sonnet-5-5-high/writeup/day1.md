The write-up for Day 1:

I parse every ID into a `Vec<u64>` in one pass over the bytes, tracking the maximum as I go. Then there are two paths:

- **Fast path (max < 2^20):** a flat `Vec<u32>` of counters indexed directly by ID. Counting is one increment per ID with no hashing and no sorting. I then scan the table once.
- **General fallback (anything larger):** sort the IDs and run-length encode them into `(id, count)` pairs. It's slower, but it's correct for any ID range the puzzle text allows.

Both paths feed the same `finish` function. It makes a single pass over the `(id, count)` pairs and keeps a three-element "top" array and a three-element "bottom" array. Each is updated with a short insertion step: replace the last slot, then swap upward at most twice. Part 1 and Part 2 are computed in that same pass, so nothing is scanned twice and the parts share all their work.

```rust
if c > top[2].0 {
    top[2] = (c, id);
    if top[2].0 > top[1].0 { top.swap(2, 1); }
    if top[1].0 > top[0].0 { top.swap(1, 0); }
}
```

The sentinels (`(0, 1)` for top and `(u32::MAX, 1)` for bottom) mean a list with fewer than three distinct IDs doesn't need special handling. An unfilled slot contributes a factor of 1 to the product.

The products are `u128`. The puzzle text doesn't bound the IDs, so I didn't want a silent `u64` overflow to be possible. Multiplying three values costs nothing next to the parse.

The puzzle statement implies no ties among the top or bottom three, and I don't rely on that. If there were a tie, my code would pick one of the tied IDs arbitrarily, because the puzzle doesn't define a tie-break.

If I weren't locked in, I'd look at two things:

- **Allocation:** the `Vec<u64>` of parsed IDs is a full intermediate allocation. Counting during parsing would avoid it, for example by growing the counter table on demand, or by using a small fixed table with an overflow path. I didn't do this because I wanted the max known before sizing the table.
- **Counter width:** a `u16` or `u32` table sized to the real range would use less cache than my 2^20-entry limit allows for.

I included two unit tests, the puzzle example and the same example with IDs shifted past the direct-table limit, so the fallback path is tested as well.

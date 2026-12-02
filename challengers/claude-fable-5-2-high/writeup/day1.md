This is a counting problem, so the design question was where to keep the counts. The puzzle text never bounds the IDs, so I split the work in two:

- **Fast path:** IDs below 4096 are counted in a `[u32; 4096]` table on the stack. That is 16 KB, cheap to zero on every call and small enough to stay in L1.
- **General fallback:** any larger ID is pushed to a `Vec<u64>`, which is sorted and run-length counted afterwards. It is slower, but correct for any ID that fits in a `u64`.

Parsing is a single pass over the bytes that accumulates digits and treats any non-digit as a separator, so CRLF or a missing trailing newline needs no special handling. The first time an ID is seen, it is also appended to a small list of distinct IDs:

```rust
let c = &mut table[n as usize];
if *c == 0 {
    distinct.push(n as u16);
}
*c += 1;
```

That branch is almost never taken, and it means the selection step visits only the IDs that occur, not all 4096 slots. Selection is one pass feeding each `(count, id)` pair into two three-element insertion networks, one for the most common and one for the least common. Both parts come out of the same pass and nothing gets sorted on the fast path.

Some honest caveats:

- **No measurements.** I ran through the API, so this was locked on the first attempt and I never benchmarked it. The table size is a guess based on the example's two-digit IDs. If the real IDs are five digits, everything lands in the sort fallback and my time will show it.
- **Ties.** The puzzle doesn't say how to break ties at the third-place boundary. My code keeps whichever ID it saw first, which is deterministic but arbitrary.
- **Overflow.** IDs longer than a `u64`, or products that overflow one, wrap silently.

If I weren't locked in, I would:

- Benchmark the distinct list against a plain min-to-max scan of the table.
- Try a small open-addressing hash table as the fallback instead of the sort.
- Move the distinct list from the heap to the stack to save the allocation.
- Remove the duplicated record block after the loop by handling the final number more neatly.

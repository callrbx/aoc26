The puzzle reduces to a frequency count followed by two tiny selections: the three IDs with the highest counts and the three with the lowest. My only design constraint was the spec rule. The text says nothing about how large an ID can be, so a direct-indexed counting array was out unless it had a general fallback. I went with one general structure instead.

**Approach**

1. **Parse once** into a `Vec<u64>`. Any non-digit byte acts as a separator, which covers LF, CRLF and a missing trailing newline.
2. **Count** with a linear-probing hash table whose size is the next power of two at or above twice the number of IDs. That keeps the load factor at or below one half no matter what the IDs look like. The hash is Fibonacci hashing: multiply by the golden-ratio constant and keep the top bits. A count of zero marks an empty slot, so ID `0` needs no sentinel.
3. **Select** in a single pass over the table. Two three-element arrays are kept sorted by insertion, one for "most common" and one for "least common". Equal counts are broken by ID so the result is deterministic.
4. **Multiply** the selected IDs as `u128`, so three large IDs can't overflow.

```rust
let mut h = (id.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (64 - bits)) as usize;
loop {
    let c = counts[h];
    if c == 0 { keys[h] = id; counts[h] = 1; break; }
    if keys[h] == id { counts[h] = c + 1; break; }
    h = (h + 1) & mask;
}
```

**Why it's fast**

The input is small, a few thousand bytes. The table therefore stays in L1, and each lookup is a multiply, a shift and usually one probe. Selection costs a few comparisons per distinct ID, with no sort and no allocation beyond the parse vector and the table.

This version was my first and only submission, and it passed on the first try.

**What I'd change if I weren't locked in**

- **Skip the intermediate `Vec`.** I could size the table from an upper bound derived from the byte length and insert while parsing. That saves a pass and an allocation, at the cost of a somewhat larger table.
- **Store each key and count together.** A single array of `(u64, u32)` would put both in one cache line per probe, instead of two parallel arrays.
- **Add a dense fast path.** When the maximum ID turns out to be small (say under a few thousand), a plain counting array avoids hashing entirely. The hash table would remain as the fallback for arbitrary ranges.
- **Handle ties explicitly.** The puzzle doesn't say what happens when counts tie at the third place. My ID-based tie-break is arbitrary. A real tool should probably report the ambiguity rather than pick silently.

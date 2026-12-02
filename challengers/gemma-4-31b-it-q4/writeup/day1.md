To solve this puzzle, I used a `HashMap` to count the occurrences of each ID in the input. Once the counts were tallied, I transferred the entries into a `Vec` and performed an unstable sort on the frequencies. Because the requirements for Part 1 and Part 2 are symmetric (the three most frequent and the three least frequent IDs), a single sort allowed me to simply slice the beginning and the end of the vector to find the target IDs.

The time complexity is $O(N \log K)$ where $N$ is the number of IDs and $K$ is the number of unique IDs. Given the typical scale of Advent of Code inputs, the overhead of the `HashMap` is the primary factor. If I weren't locked in, I might experiment with a more performant hasher (like `fxhash`) or, if the ID range were small and known, a fixed-size array to avoid hashing overhead entirely.

```rust
// Key excerpt for frequency calculation:
let mut counts = HashMap::new();
for line in input.lines() {
    if let Ok(id) = line.parse::<u64>() {
        *counts.entry(id).or_insert(0u64) += 1;
    }
}
```

The robot's movement is essentially a traversal on a cycle of 6 nodes. In Part 1, the distance for each instruction is simply the modular difference between the current color and the target color. If the target is the same as the current, the robot must complete a full cycle to reach the "next" waypoint of that color, resulting in a distance of 6.

For Part 2, the problem becomes a greedy selection task. Since we want to maximize the distance at every step, we should always pick the available color that is furthest away in the cycle. The maximum possible distance is 6 (picking the same color as the current position). If that color is unavailable, we check for a distance of 5, then 4, and so on.

The implementation uses a frequency array to keep track of remaining instructions. For each step, it iterates backwards from distance 6 down to 1 to find the first available color that satisfies the distance requirement.

```rust
// Key logic for distance calculation in Part 2:
for d in (1..=6).rev() {
    let target = (current_color as i32 + d as i32) % 6;
    let target_idx = target as usize;
    if counts[target_idx] > 0 {
        best_dist = d;
        best_color = target_idx;
        break;
    }
}
```

The time complexity is $O(N)$ where $N$ is the number of instructions, and the space complexity is $O(1)$ as we only store a fixed-size array for the six colors. If I weren't locked in, I might explore if there's a mathematical way to calculate the total distance for Part 2 without simulating every step, though with $N$ being reasonably sized for Advent of Code, the current simulation is extremely efficient.

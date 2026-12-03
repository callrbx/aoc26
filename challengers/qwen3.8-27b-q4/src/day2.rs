//! Day 2 — Fulminating Farmland.
//!
//! The robot walks the infinite periodic sequence `roygbv` (color index 0..5,
//! starting at red = 0). An instruction `x` moves it to the very next `x`
//! waypoint: distance `(x - cur) mod 6`, with 0 counting as 6.
//!
//! Part 1: distance for the given program.  Total = last_idx + 6 * (number
//! of steps whose new index is <= the previous one): every non-increasing
//! step is exactly 6 more than its signed difference, and the signed
//! differences telescope to `last_idx - 0`.
//!
//! Part 2: the Elves' greedy rearrangement.  Distances 1..6 from any color
//! map to distinct colors, so the "furthest remaining instruction" is unique.
//! While any instruction of the current color remains, the robot stays there
//! (distance 6), so the whole run batches into at most 6 "consume-all"
//! steps separated by short backward jumps of cost `6 - d`.  O(n) counting,
//! then O(1).

const fn build_idx() -> [u8; 256] {
    let mut t = [255u8; 256];
    t[b'r' as usize] = 0;
    t[b'o' as usize] = 1;
    t[b'y' as usize] = 2;
    t[b'g' as usize] = 3;
    t[b'b' as usize] = 4;
    t[b'v' as usize] = 5;
    t
}

const IDX: [u8; 256] = build_idx();

pub fn solve(input: String) -> (u64, u64) {
    // Single pass: Part 1 state plus the instruction histogram Part 2 needs.
    let mut prev = 0u8; // color index of the current waypoint (start: red)
    let mut drops = 0u64;
    let mut counts = [0u64; 6];

    for &b in input.as_bytes() {
        let idx = IDX[b as usize];
        if idx == 255 {
            continue; // not a color (e.g. newlines)
        }
        drops += u64::from(idx <= prev);
        prev = idx;
        counts[idx as usize] += 1;
    }

    let p1 = u64::from(prev) + 6 * drops;

    // Greedy, batched: stay on the current color until it is exhausted
    // (distance 6 each), then jump to the closest still-available color
    // going backwards in the cycle (a d-step jump costs 6 - d).
    let mut cur = 0usize;
    let mut remaining: u64 = counts.iter().sum();
    let mut p2 = 0u64;
    while remaining > 0 {
        let k = counts[cur];
        if k > 0 {
            p2 += 6 * k;
            counts[cur] = 0;
            remaining -= k;
            if remaining == 0 {
                break;
            }
        }
        for d in 1..=5usize {
            let t = (cur + 6 - d) % 6; // (cur - d) mod 6
            if counts[t] > 0 {
                counts[t] -= 1;
                remaining -= 1;
                p2 += 6 - d as u64;
                cur = t;
                break;
            }
        }
    }

    (p1, p2)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn idx(b: u8) -> Option<usize> {
        match b {
            b'r' => Some(0),
            b'o' => Some(1),
            b'y' => Some(2),
            b'g' => Some(3),
            b'b' => Some(4),
            b'v' => Some(5),
            _ => None,
        }
    }

    fn dist(from: usize, to: usize) -> u64 {
        let d = (to as i32 - from as i32).rem_euclid(6);
        if d == 0 { 6 } else { d as u64 }
    }

    /// Part 1, step by step.
    fn sim_p1(s: &str) -> u64 {
        let mut cur = 0usize;
        let mut total = 0u64;
        for &b in s.as_bytes() {
            if let Some(i) = idx(b) {
                total += dist(cur, i);
                cur = i;
            }
        }
        total
    }

    /// Part 2, step by step: always take the furthest remaining instruction.
    fn sim_p2(counts: [u64; 6]) -> u64 {
        let mut counts = counts;
        let mut cur = 0usize;
        let mut total = 0u64;
        while counts.iter().sum::<u64>() > 0 {
            let mut best_d = 0u64;
            let mut best_i = 0usize;
            let mut found = false;
            for (i, &c) in counts.iter().enumerate() {
                if c > 0 {
                    let d = dist(cur, i);
                    if !found || d > best_d {
                        best_d = d;
                        best_i = i;
                        found = true;
                    }
                }
            }
            total += best_d;
            counts[best_i] -= 1;
            cur = best_i;
        }
        total
    }

    fn counts_of(s: &str) -> [u64; 6] {
        let mut c = [0u64; 6];
        for &b in s.as_bytes() {
            if let Some(i) = idx(b) {
                c[i] += 1;
            }
        }
        c
    }

    #[test]
    fn part1_examples() {
        assert_eq!(solve("obbvb".to_string()).0, 16);
        assert_eq!(solve("roygbv".to_string()).0, 11);
        assert_eq!(solve("vbgyor".to_string()).0, 30);
        assert_eq!(solve("vvvvvv".to_string()).0, 35);
    }

    #[test]
    fn part2_examples() {
        assert_eq!(solve("rybryb".to_string()).1, 32);
        assert_eq!(solve("vrvbvg".to_string()).1, 33);
        assert_eq!(solve("groovyyoyo".to_string()).1, 55);
        assert_eq!(solve("roygbvroygbvroygbv".to_string()).1, 103);
    }

    #[test]
    fn ignores_non_color_bytes() {
        // The trailing newline must not change either answer.
        assert_eq!(solve("obbvb\n".to_string()), solve("obbvb".to_string()));
        assert_eq!(solve("rybryb\n".to_string()), solve("rybryb".to_string()));
        assert_eq!(solve("roygbvroygbvroygbv\r\n".to_string()).1, 103);
    }

    #[test]
    fn empty_program() {
        assert_eq!(solve(String::new()), (0, 0));
    }

    #[test]
    fn matches_bruteforce_on_random_programs() {
        let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
        let mut next = || {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 32) as usize
        };
        let letters = *b"roygbv";
        for _ in 0..3000 {
            let len = next() % 40;
            let s: String = (0..len).map(|_| letters[next() % 6] as char).collect();
            let (p1, p2) = solve(s.clone());
            assert_eq!(p1, sim_p1(&s));
            assert_eq!(p2, sim_p2(counts_of(&s)));
        }
    }
}

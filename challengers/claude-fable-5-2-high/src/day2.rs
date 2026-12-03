//! Day 2: Fulminating Farmland
//!
//! Part 1: the robot's position only ever increases, so the total distance is
//! the final position. Using a colour cycle that starts at violet
//! (v=0, r=1, o=2, y=3, g=4, b=5), the position is `6 * wraps + rank(last) - 1`,
//! where a "wrap" happens whenever rank(cur) <= rank(prev).
//! The raw ASCII codes are already in exactly the reverse of that order
//! (v > r > o > g > b), except for `y`, which only needs remapping to a value
//! between `o` and `g`. So a wrap is `f(cur) >= f(prev)` with a one-compare
//! remap `f`, which auto-vectorizes.
//!
//! Part 2: the greedy choice is always "stay on the current colour while any
//! remain (6 each), then step back to the nearest previous colour that still
//! has instructions". So only the six colour counts are needed, and the answer
//! is computed in O(6) from them.

const N: usize = 128;

#[inline(always)]
fn remap(b: u8) -> u8 {
    if b == b'y' { 105 } else { b }
}

/// Returns [wraps, r, o, y, g, b] counts for the pairs (prev[i], cur[i]).
/// Slices must be at most 255 long (callers use at most 128).
#[inline(always)]
fn kernel(prev: &[u8], cur: &[u8]) -> [u8; 6] {
    let mut w = 0u8;
    let mut r = 0u8;
    let mut o = 0u8;
    let mut y = 0u8;
    let mut g = 0u8;
    let mut b = 0u8;
    for (&p, &c) in prev.iter().zip(cur.iter()) {
        let fp = if p == b'y' { 105 } else { p };
        let cy = c == b'y';
        let fc = if cy { 105 } else { c };
        w = w.wrapping_add((fc >= fp) as u8);
        r = r.wrapping_add((c == b'r') as u8);
        o = o.wrapping_add((c == b'o') as u8);
        y = y.wrapping_add(cy as u8);
        g = g.wrapping_add((c == b'g') as u8);
        b = b.wrapping_add((c == b'b') as u8);
    }
    [w, r, o, y, g, b]
}

pub fn solve(input: String) -> (u64, u64) {
    let mut bytes = input.as_bytes();
    while let [rest @ .., last] = bytes {
        if last.is_ascii_whitespace() {
            bytes = rest;
        } else {
            break;
        }
    }
    let n = bytes.len();
    if n == 0 {
        return (0, 0);
    }

    // tot = [wraps, r, o, y, g, b]
    let mut tot = [0u64; 6];
    let first = bytes[0];
    tot[0] = (remap(first) >= b'r') as u64;
    match first {
        b'r' => tot[1] += 1,
        b'o' => tot[2] += 1,
        b'y' => tot[3] += 1,
        b'g' => tot[4] += 1,
        b'b' => tot[5] += 1,
        _ => {}
    }

    let prev = &bytes[..n - 1];
    let cur = &bytes[1..];
    let pc = prev.chunks_exact(N);
    let cc = cur.chunks_exact(N);
    let pr = pc.remainder();
    let cr = cc.remainder();
    for (p, c) in pc.zip(cc) {
        let k = kernel(p, c);
        tot[0] += k[0] as u64;
        tot[1] += k[1] as u64;
        tot[2] += k[2] as u64;
        tot[3] += k[3] as u64;
        tot[4] += k[4] as u64;
        tot[5] += k[5] as u64;
    }
    {
        let k = kernel(pr, cr);
        tot[0] += k[0] as u64;
        tot[1] += k[1] as u64;
        tot[2] += k[2] as u64;
        tot[3] += k[3] as u64;
        tot[4] += k[4] as u64;
        tot[5] += k[5] as u64;
    }

    // Part 1
    let sigma: u64 = match bytes[n - 1] {
        b'v' => 0,
        b'r' => 1,
        b'o' => 2,
        b'y' => 3,
        b'g' => 4,
        _ => 5,
    };
    let p1 = (6 * tot[0] + sigma).wrapping_sub(1);

    // Part 2
    let known = tot[1] + tot[2] + tot[3] + tot[4] + tot[5];
    let v = (n as u64).wrapping_sub(known);
    // indexed r, o, y, g, b, v
    let cnt = [tot[1], tot[2], tot[3], tot[4], tot[5], v];
    let mut p2 = 0u64;
    let mut pos = 0u64;
    for c in [0u64, 5, 4, 3, 2, 1] {
        let k = cnt[c as usize];
        if k > 0 {
            let mut d = (c + 6 - pos) % 6;
            if d == 0 {
                d = 6;
            }
            p2 += d + 6 * (k - 1);
            pos = c;
        }
    }

    (p1, p2)
}

#[cfg(test)]
mod tests {
    use super::solve;

    fn idx(b: u8) -> usize {
        match b {
            b'r' => 0,
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            _ => panic!("bad colour"),
        }
    }

    fn naive(s: &str) -> (u64, u64) {
        let bytes = s.trim_end().as_bytes();
        let mut pos = 0usize;
        let mut p1 = 0u64;
        let mut cnt = [0u64; 6];
        for &b in bytes {
            let c = idx(b);
            let mut d = (c + 6 - pos) % 6;
            if d == 0 {
                d = 6;
            }
            p1 += d as u64;
            pos = c;
            cnt[c] += 1;
        }
        let mut pos = 0usize;
        let mut p2 = 0u64;
        for _ in 0..bytes.len() {
            let mut best_d = 0usize;
            let mut best_c = 0usize;
            for c in 0..6 {
                if cnt[c] > 0 {
                    let mut d = (c + 6 - pos) % 6;
                    if d == 0 {
                        d = 6;
                    }
                    if d > best_d {
                        best_d = d;
                        best_c = c;
                    }
                }
            }
            cnt[best_c] -= 1;
            p2 += best_d as u64;
            pos = best_c;
        }
        (p1, p2)
    }

    #[test]
    fn part1_examples() {
        assert_eq!(solve("obbvb".to_string()).0, 16);
        assert_eq!(solve("roygbv".to_string()).0, 11);
        assert_eq!(solve("vbgyor".to_string()).0, 30);
        assert_eq!(solve("vvvvvv".to_string()).0, 35);
        assert_eq!(solve("obbvb\n".to_string()).0, 16);
    }

    #[test]
    fn part2_examples() {
        assert_eq!(solve("rybryb".to_string()).1, 32);
        assert_eq!(solve("vrvbvg".to_string()).1, 33);
        assert_eq!(solve("groovyyoyo".to_string()).1, 55);
        assert_eq!(solve("roygbvroygbvroygbv".to_string()).1, 103);
        assert_eq!(solve("rybryb\n".to_string()).1, 32);
    }

    #[test]
    fn empty() {
        assert_eq!(solve(String::new()), (0, 0));
        assert_eq!(solve("\n".to_string()), (0, 0));
    }

    #[test]
    fn matches_naive() {
        let colours = b"roygbv";
        let mut state = 0x2545F4914F6CDD1Du64;
        for len in [
            1usize, 2, 3, 5, 6, 7, 31, 32, 33, 64, 127, 128, 129, 130, 255, 256, 257, 258, 1000,
            4097,
        ] {
            for variant in 0..4 {
                let mut s = String::with_capacity(len + 1);
                for _ in 0..len {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    let pick = match variant {
                        0 => (state % 6) as usize,
                        1 => (state % 3) as usize * 2,
                        2 => 5 - (state % 2) as usize,
                        _ => ((state >> 8) % 5) as usize + 1,
                    };
                    s.push(colours[pick] as char);
                }
                let expected = naive(&s);
                assert_eq!(solve(s.clone()), expected, "len {len} variant {variant}");
                s.push('\n');
                assert_eq!(solve(s), expected, "len {len} variant {variant} (newline)");
            }
        }
        for &c in colours {
            for len in [1usize, 127, 128, 129, 300] {
                let s: String = std::iter::repeat(c as char).take(len).collect();
                let expected = naive(&s);
                assert_eq!(solve(s), expected);
            }
        }
    }
}

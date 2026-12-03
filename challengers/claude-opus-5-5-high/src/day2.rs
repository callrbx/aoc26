// Day 2: Fulminating Farmland
//
// Colors map to positions 0..6 in the cycle r o y g b v.
// Part 1: moving from color c to the next waypoint of color d costs
//         ((d - c + 5) mod 6) + 1, which is 6 when d == c. That gives one table
//         lookup per instruction, and the same pass counts each color.
// Part 2: being greedy means the robot exhausts its current color first
//         (6 each). It then jumps to the nearest color "behind" it that still
//         has instructions left (distance 5, 4, ...). On arrival it exhausts
//         that color as well, so there are at most 6 phases.

const INVALID: u8 = 255;

const fn build_map() -> [u8; 256] {
    let mut m = [INVALID; 256];
    m[b'r' as usize] = 0;
    m[b'o' as usize] = 1;
    m[b'y' as usize] = 2;
    m[b'g' as usize] = 3;
    m[b'b' as usize] = 4;
    m[b'v' as usize] = 5;
    m
}

const fn build_dist() -> [u8; 36] {
    let mut t = [0u8; 36];
    let mut c = 0;
    while c < 6 {
        let mut d = 0;
        while d < 6 {
            t[c * 6 + d] = ((d + 5 - c) % 6 + 1) as u8;
            d += 1;
        }
        c += 1;
    }
    t
}

static MAP: [u8; 256] = build_map();
static DIST: [u8; 36] = build_dist();

pub fn solve(input: String) -> (u64, u64) {
    let bytes = input.as_bytes();

    let mut p1: u64 = 0;
    let mut counts = [0u64; 6];
    let mut prev: usize = 0;

    for &b in bytes {
        let d = MAP[b as usize];
        if d == INVALID {
            continue; // whitespace / newlines
        }
        let d = d as usize;
        p1 += DIST[prev * 6 + d] as u64;
        counts[d] += 1;
        prev = d;
    }

    // Part 2: greedy in bulk.
    let mut p2: u64 = 0;
    let mut cur: usize = 0;
    loop {
        p2 += 6 * counts[cur];
        counts[cur] = 0;
        let mut next = None;
        for k in 1..6usize {
            let d = (cur + 6 - k) % 6;
            if counts[d] > 0 {
                next = Some((d, k));
                break;
            }
        }
        match next {
            Some((d, k)) => {
                p2 += (6 - k) as u64;
                counts[d] -= 1;
                cur = d;
            }
            None => break,
        }
    }

    (p1, p2)
}

#[cfg(test)]
mod tests {
    use super::solve;

    fn p1(s: &str) -> u64 {
        solve(s.to_string()).0
    }
    fn p2(s: &str) -> u64 {
        solve(s.to_string()).1
    }

    #[test]
    fn part1_examples() {
        assert_eq!(p1("obbvb"), 16);
        assert_eq!(p1("roygbv"), 11);
        assert_eq!(p1("vbgyor"), 30);
        assert_eq!(p1("vvvvvv\n"), 35);
    }

    #[test]
    fn part2_examples() {
        assert_eq!(p2("rybryb"), 32);
        assert_eq!(p2("vrvbvg"), 33);
        assert_eq!(p2("groovyyoyo"), 55);
        assert_eq!(p2("roygbvroygbvroygbv\n"), 103);
    }
}

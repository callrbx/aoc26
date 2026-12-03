// Colors in cycle order: r=0, o=1, y=2, g=3, b=4, v=5.
// Distance from color c to the next waypoint of color d is ((d - c) mod 6) + 6 mod 6,
// with 0 mapped to 6. Computed as (d + 11 - c) % 6 + 1, which equals 6 when d == c.
#[inline(always)]
fn dist(c: usize, d: usize) -> u64 {
    ((d + 11 - c) % 6 + 1) as u64
}

pub fn solve(input: String) -> (u64, u64) {
    let mut idx = [usize::MAX; 256];
    idx[b'r' as usize] = 0;
    idx[b'o' as usize] = 1;
    idx[b'y' as usize] = 2;
    idx[b'g' as usize] = 3;
    idx[b'b' as usize] = 4;
    idx[b'v' as usize] = 5;

    // Part 1: walk the program in order, starting at red (index 0).
    // Part 2 needs only the per-color counts, so collect them in the same pass.
    let mut counts = [0u64; 6];
    let mut p1 = 0u64;
    let mut cur = 0usize;
    for &byte in input.as_bytes() {
        let d = idx[byte as usize];
        if d == usize::MAX {
            continue;
        }
        p1 += dist(cur, d);
        cur = d;
        counts[d] += 1;
    }

    // Part 2: greedy. From the current color, the best remaining choice is the
    // first color in the order cur, cur-1, cur-2, ... (mod 6) that still has copies.
    // Once we move to color d, its remaining copies are all at distance 6 each,
    // so we consume all of them in one batch and move on.
    let mut p2 = 0u64;
    let mut cur = 0usize; // start at red
    for _ in 0..6 {
        let mut picked = None;
        for k in 0..6 {
            let d = (cur + 6 - k) % 6;
            if counts[d] > 0 {
                picked = Some(d);
                break;
            }
        }
        let Some(d) = picked else { break };
        p2 += dist(cur, d) + 6 * (counts[d] - 1);
        counts[d] = 0;
        cur = d;
    }

    (p1, p2)
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn examples_part1() {
        assert_eq!(solve("obbvb".to_string()).0, 16);
        assert_eq!(solve("roygbv".to_string()).0, 11);
        assert_eq!(solve("vbgyor".to_string()).0, 30);
        assert_eq!(solve("vvvvvv".to_string()).0, 35);
    }

    #[test]
    fn examples_part2() {
        assert_eq!(solve("rybryb".to_string()).1, 32);
        assert_eq!(solve("vrvbvg".to_string()).1, 33);
        assert_eq!(solve("groovyyoyo".to_string()).1, 55);
        assert_eq!(solve("roygbvroygbvroygbv".to_string()).1, 103);
    }
}

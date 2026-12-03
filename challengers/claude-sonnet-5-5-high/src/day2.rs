fn lut() -> [u8; 256] {
    let mut t = [255u8; 256];
    t[b'r' as usize] = 0;
    t[b'o' as usize] = 1;
    t[b'y' as usize] = 2;
    t[b'g' as usize] = 3;
    t[b'b' as usize] = 4;
    t[b'v' as usize] = 5;
    t
}

fn compute(bytes: &[u8]) -> (u64, u64) {
    let t = lut();
    let mut cnt = [0u64; 6];
    let mut p1: u64 = 0;
    let mut p = 0u8;
    for &b in bytes {
        let c = t[b as usize];
        if c == 255 {
            continue;
        }
        let mut d = (c + 6 - p) % 6;
        if d == 0 {
            d = 6;
        }
        p1 += d as u64;
        p = c;
        cnt[c as usize] += 1;
    }

    // Part 2: greedy, taking whole runs of a color at once.
    let mut p2: u64 = 0;
    let mut pos = 0usize;
    loop {
        let mut found = false;
        for k in 0..6usize {
            let c = (pos + 6 - k) % 6;
            let n = cnt[c];
            if n > 0 {
                p2 += (6 - k) as u64 + 6 * (n - 1);
                cnt[c] = 0;
                pos = c;
                found = true;
                break;
            }
        }
        if !found {
            break;
        }
    }
    (p1, p2)
}

pub fn solve(input: String) -> (u64, u64) {
    compute(input.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        assert_eq!(compute(b"obbvb").0, 16);
        assert_eq!(compute(b"roygbv").0, 11);
        assert_eq!(compute(b"vbgyor").0, 30);
        assert_eq!(compute(b"vvvvvv").0, 35);
    }

    #[test]
    fn part2_examples() {
        assert_eq!(compute(b"rybryb").1, 32);
        assert_eq!(compute(b"vrvbvg").1, 33);
        assert_eq!(compute(b"groovyyoyo").1, 55);
        assert_eq!(compute(b"roygbvroygbvroygbv").1, 103);
    }
}

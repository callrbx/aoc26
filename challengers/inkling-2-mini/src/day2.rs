// Day 2: Fulminating Farmland

#[inline]
fn color_idx(c: u8) -> usize {
    match c {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    }
}

#[inline]
fn distance(pos: usize, target: usize) -> u64 {
    let d = (target + 6 - pos) % 6;
    (if d == 0 { 6 } else { d }) as u64
}

pub fn solve(input: String) -> (u64, u64) {
    let prog: Vec<u8> = input
        .into_bytes()
        .into_iter()
        .filter(|&b| matches!(b, b'r' | b'o' | b'y' | b'g' | b'b' | b'v'))
        .collect();

    // Part 1: replay the program in order.
    let mut pos = 0usize; // start at a red waypoint
    let mut total1 = 0u64;
    for &c in &prog {
        let j = color_idx(c);
        let d = distance(pos, j);
        total1 += d;
        pos = j; // the robot lands exactly on a waypoint of color j
    }

    // Part 2: greedily pick, at each step, the remaining instruction that
    // moves the furthest from the current position.
    let mut counts = [0usize; 6];
    for &c in &prog {
        counts[color_idx(c)] += 1;
    }
    let mut pos = 0usize;
    let mut total2 = 0u64;
    for _ in 0..prog.len() {
        let mut best_d = 0usize;
        let mut best_c = 0usize;
        for (c, &n) in counts.iter().enumerate() {
            if n == 0 {
                continue;
            }
            let d = (c + 6 - pos) % 6;
            let d = if d == 0 { 6 } else { d };
            if d > best_d {
                best_d = d;
                best_c = c;
            }
        }
        counts[best_c] -= 1;
        total2 += best_d as u64;
        pos = best_c;
    }

    (total1, total2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(solve("obbvb".into()).0, 16);
        assert_eq!(solve("roygbv".into()).0, 11);
        assert_eq!(solve("vbgyor".into()).0, 30);
        assert_eq!(solve("vvvvvv".into()).0, 35);

        assert_eq!(solve("rybryb".into()).1, 32);
        assert_eq!(solve("vrvbvg".into()).1, 33);
        assert_eq!(solve("groovyyoyo".into()).1, 55);
        assert_eq!(solve("roygbvroygbvroygbv".into()).1, 103);
    }
}

fn idx(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("invalid color"),
    }
}

// distance around the roygbv ring
// replaces goofy match statement
fn dist(from: usize, to: usize) -> u32 {
    ((to + 5 - from) % 6 + 1) as u32
}

pub fn solve(input: String) -> (u32, u32) {
    let mut counts = [0u32; 6];

    // part 1 - normal program
    // get the distance between the current position and the next position; next becomes current
    let mut cur = 0;
    let mut p1 = 0;
    for color in input.trim().chars() {
        let next = idx(color);
        p1 += dist(cur, next);
        cur = next;

        // instruction count for part 2
        counts[next] += 1;
    }

    // part 2
    // always use up the current colors instructions first, then step backwards
    // ordering doesnt mater as long as we max each of them!
    // self -> self is max, (self -> self - 1) is next best
    let mut cur = 0;
    let mut p2 = 0;
    for c in [0, 5, 4, 3, 2, 1] {
        if counts[c] > 0 {
            p2 += dist(cur, c) + 6 * (counts[c] - 1);
            cur = c;
        }
    }

    (p1, p2)
}

#[cfg(test)]
mod tests {
    const INPUT1: &str = "obbvb";
    const INPUT2: &str = "roygbv";
    const INPUT3: &str = "vbgyor";
    const INPUT4: &str = "vvvvvv";
    const INPUT5: &str = "vrvbvg";
    const INPUT6: &str = "groovyyoyo";
    const INPUT7: &str = "roygbvroygbvroygbv";

    #[test]
    fn solve() {
        assert_eq!(super::solve(INPUT1.to_string()).0, 16);
        assert_eq!(super::solve(INPUT2.to_string()).0, 11);
        assert_eq!(super::solve(INPUT3.to_string()).0, 30);
        assert_eq!(super::solve(INPUT4.to_string()).0, 35);
        assert_eq!(super::solve(INPUT5.to_string()).1, 33);
        assert_eq!(super::solve(INPUT6.to_string()).1, 55);
        assert_eq!(super::solve(INPUT7.to_string()).1, 103);
    }
}

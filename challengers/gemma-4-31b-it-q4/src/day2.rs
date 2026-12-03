pub fn solve(input: String) -> (u64, u64) {
    let program = input.trim();
    
    // Map color characters to their position in "roygbv" (0..5)
    // r: 0, o: 1, y: 2, g: 3, b: 4, v: 5
    let color_val = |c: u8| match c {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    };

    // Part 1: Linear simulation
    let mut p1_dist: u64 = 0;
    let mut current_pos: u64 = 0;
    for &byte in program.as_bytes() {
        let target_color = color_val(byte);
        let current_color = (current_pos % 6) as usize;
        
        // Distance to next waypoint of target_color:
        // If current is 0 (r) and target is 1 (o), dist is 1.
        // If current is 0 (r) and target is 0 (r), dist is 6.
        let diff = (target_color as i32) - (current_color as i32);
        let dist = if diff > 0 {
            diff as u64
        } else {
            (diff + 6) as u64
        };
        
        p1_dist += dist;
        current_pos += dist;
    }

    // Part 2: Greedy rearrangement
    // Count occurrences of each color
    let mut counts = [0u64; 6];
    for &byte in program.as_bytes() {
        counts[color_val(byte) as usize] += 1;
    }

    let mut p2_dist: u64 = 0;
    let mut current_pos_p2: u64 = 0;
    let total_instructions = program.len() as u64;

    for _ in 0..total_instructions {
        let current_color = (current_pos_p2 % 6) as usize;
        
        // We want to pick a color available in `counts` that maximizes distance.
        // Distance is (target - current) mod 6. 
        // Max distance is 6 (when target == current), then 5, 4, 3, 2, 1.
        // This corresponds to targets: current, (current-1)%6, (current-2)%6 ...
        let mut best_dist = 0;
        let mut best_color = 0;

        for d in (1..=6).rev() {
            // target = (current + d) % 6 is wrong logic for "distance".
            // Distance d means: target = (current + d) % 6.
            // Wait, if current is 'r' (0), target 'r' (0) is dist 6.
            // Target 'v' (5) is dist 5.
            // Target 'b' (4) is dist 4.
            // Target 'g' (3) is dist 3.
            // Target 'y' (2) is dist 2.
            // Target 'o' (1) is dist 1.
            
            // Let's find target for distance d:
            // (current + d) % 6 == target
            let target = (current_color as i32 + d as i32) % 6;
            let target_idx = target as usize;
            if counts[target_idx] > 0 {
                best_dist = d;
                best_color = target_idx;
                break;
            }
        }

        p2_dist += best_dist as u64;
        current_pos_p2 += best_dist as u64;
        counts[best_color] -= 1;
    }

    (p1_dist, p2_dist)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(solve("obbvb".to_string()).0, 16);
        assert_eq!(solve("roygbv".to_string()).0, 11);
        assert_eq!(solve("vbgyor".to_string()).0, 30);
        assert_eq!(solve("vvvvvv".to_string()).0, 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(solve("rybryb".to_string()).1, 32);
        assert_eq!(solve("vrvbvg".to_string()).1, 33);
        assert_eq!(solve("groovyyoyo".to_string()).1, 55);
        assert_eq!(solve("roygbvroygbvroygbv".to_string()).1, 103);
    }
}

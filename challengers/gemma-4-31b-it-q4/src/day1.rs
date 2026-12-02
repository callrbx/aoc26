use std::collections::HashMap;

/// Solves Day 1: Dusty Shed
/// Part 1: Product of the three most common IDs
/// Part 2: Product of the three least common IDs
pub fn solve(input: String) -> (u64, u64) {
    // Use a HashMap to count occurrences of each ID.
    // Input consists of numbers separated by newlines.
    let mut counts = HashMap::new();
    for line in input.lines() {
        if let Ok(id) = line.parse::<u64>() {
            *counts.entry(id).or_insert(0u64) += 1;
        }
    }

    // Collect (id, count) pairs into a vector for sorting.
    let mut freq: Vec<(u64, u64)> = counts.into_iter().collect();

    // Sort by frequency (count).
    freq.sort_unstable_by_key(|&(_, count)| count);

    // Part 1: Three most common. These are at the end of the sorted vector.
    let p1_ids = &freq[freq.len() - 3..];
    let p1 = p1_ids.iter().map(|(id, _)| id).product();

    // Part 2: Three least common. These are at the beginning of the sorted vector.
    let p2_ids = &freq[0..3];
    let p2 = p2_ids.iter().map(|(id, _)| id).product();

    (p1, p2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() {
        let input = "\n\
            57\n\
            57\n\
            55\n\
            57\n\
            76\n\
            78\n\
            57\n\
            45\n\
            43\n\
            78\n\
            43\n\
            76\n\
            43\n\
            78\n\
            57\n\
            45\n\
            57\n\
            76\n\
            43\n\
            43\n\
            76\n\
        ";
        let (p1, p2) = solve(input.to_string());
        assert_eq!(p1, 186276);
        assert_eq!(p2, 193050);
    }
}

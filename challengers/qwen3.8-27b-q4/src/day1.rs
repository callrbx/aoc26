//! Day 1: Dusty Shed.
//!
//! Part 1: the product of the three most frequent IDs.
//! Part 2: the product of the three least frequent IDs.
//!
//! If several IDs share a count at the third position (the puzzle text does
//! not define this case), ties are broken by taking the smaller IDs first,
//! so the answer is deterministic for every input, not just inputs whose
//! counts happen to be distinct.

pub fn solve(input: String) -> (i128, i128) {
    let mut ids = parse_ids(input.as_bytes());
    ids.sort_unstable();

    // Collapse the sorted IDs into (id, count) runs in one pass.
    let mut runs: Vec<(i128, u64)> = Vec::with_capacity(ids.len());
    for &id in &ids {
        match runs.last_mut() {
            Some(last) if last.0 == id => last.1 += 1,
            _ => runs.push((id, 1)),
        }
    }

    let k = 3.min(runs.len());

    // Least frequent: ascending count, ties by ascending ID, first three.
    runs.sort_unstable_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
    let mut least_common: i128 = 1;
    for &(id, _) in &runs[..k] {
        least_common *= id;
    }

    // Most frequent: descending count, ties by ascending ID, first three.
    runs.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut most_common: i128 = 1;
    for &(id, _) in &runs[..k] {
        most_common *= id;
    }

    (most_common, least_common)
}

/// Parse integer IDs separated by whitespace (one per line in practice).
fn parse_ids(src: &[u8]) -> Vec<i128> {
    let n = src.len();
    let mut ids = Vec::new();
    let mut i = 0;
    while i < n {
        while i < n && src[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= n {
            break;
        }
        let neg = if src[i] == b'-' {
            i += 1;
            true
        } else {
            false
        };
        let start = i;
        let mut value: i128 = 0;
        while i < n && src[i].is_ascii_digit() {
            value = value * 10 + (src[i] - b'0') as i128;
            i += 1;
        }
        if i == start {
            // Not a number: skip the byte and keep going.
            i += 1;
            continue;
        }
        ids.push(if neg { -value } else { value });
    }
    ids
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";

    #[test]
    fn example_input() {
        assert_eq!(solve(EXAMPLE.to_string()), (186_276, 193_050));
    }

    #[test]
    fn ties_are_broken_by_id() {
        // Counts: 1:2, 2:2, 3:1, 4:1, 5:1.
        // Most frequent: 1, 2 and 3 (smallest of the count-1 tie).
        // Least frequent: 3, 4 and 5.
        assert_eq!(
            solve("1\n2\n1\n2\n3\n4\n5\n".to_string()),
            (1 * 2 * 3, 3 * 4 * 5)
        );
    }

    #[test]
    fn whitespace_is_flexible() {
        assert_eq!(solve("7 7\n 7  3\n3\r\n3 9\n".to_string()), (189, 189));
    }
}

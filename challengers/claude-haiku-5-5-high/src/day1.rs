pub fn solve(input: String) -> (u128, u128) {
    let bytes = input.as_bytes();

    // Parse every run of ASCII digits as one ID.
    let mut ids: Vec<u64> = Vec::with_capacity(bytes.len() / 4 + 1);
    let mut cur: u64 = 0;
    let mut in_num = false;
    for &b in bytes {
        if b.is_ascii_digit() {
            cur = cur * 10 + (b - b'0') as u64;
            in_num = true;
        } else if in_num {
            ids.push(cur);
            cur = 0;
            in_num = false;
        }
    }
    if in_num {
        ids.push(cur);
    }

    // Count occurrences via sort + run-length encoding.
    ids.sort_unstable();
    let mut counts: Vec<(u64, u64)> = Vec::new(); // (id, count)
    let mut i = 0;
    while i < ids.len() {
        let id = ids[i];
        let mut j = i + 1;
        while j < ids.len() && ids[j] == id {
            j += 1;
        }
        counts.push((id, (j - i) as u64));
        i = j;
    }

    // Part 1: three most common IDs (count descending, ID ascending as tie-break).
    let mut most = counts.clone();
    most.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let p1: u128 = most
        .iter()
        .take(3)
        .map(|&(id, _)| id as u128)
        .product();

    // Part 2: three least common IDs (count ascending, ID ascending as tie-break).
    let mut least = counts;
    least.sort_unstable_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
    let p2: u128 = least
        .iter()
        .take(3)
        .map(|&(id, _)| id as u128)
        .product();

    (p1, p2)
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn example() {
        let input = "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n"
            .to_string();
        assert_eq!(solve(input), (186276, 193050));
    }
}

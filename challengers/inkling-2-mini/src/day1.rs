// Day 1: Dusty Shed

pub fn solve(input: String) -> (u64, u64) {
    let mut ids: Vec<u64> = Vec::new();
    for token in input.split_whitespace() {
        ids.push(token.parse().unwrap());
    }
    ids.sort_unstable();

    let mut counts: Vec<(u64, u64)> = Vec::new();
    for &id in &ids {
        match counts.last_mut() {
            Some((last_id, last_count)) if *last_id == id => *last_count += 1,
            _ => counts.push((id, 1)),
        }
    }

    let mut by_most = counts.clone();
    by_most.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut by_least = counts;
    by_least.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));

    let p1 = by_most.iter().take(3).fold(1u64, |acc, &(id, _)| acc * id);
    let p2 = by_least.iter().take(3).fold(1u64, |acc, &(id, _)| acc * id);
    (p1, p2)
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn example() {
        let input = "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";
        assert_eq!(solve(input.to_string()), (186276, 193050));
    }
}

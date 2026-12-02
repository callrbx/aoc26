use std::{cmp::Reverse, collections::HashMap};

pub fn solve(input: String) -> (u32, u32) {
    let mut counts: HashMap<u32, usize> = HashMap::with_capacity(1024);

    for item in input.split_ascii_whitespace() {
        *counts
            .entry(item.parse().expect("failed to parse; id not a number"))
            .or_insert(0) += 1;
    }

    let mut by_count: Vec<(u32, usize)> = counts.into_iter().collect();
    by_count.sort_unstable_by_key(|&(_id, count)| Reverse(count));

    let product = |ids: &[(u32, usize)]| ids.iter().map(|&(id, _)| id).product::<u32>();
    let part1 = product(&by_count[..3]);
    let part2 = product(&by_count[by_count.len() - 3..]);

    (part1, part2)
}

#[cfg(test)]
mod tests {
    const INPUT: &str =
        "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";

    #[test]
    fn solve() {
        assert_eq!(super::solve(INPUT.to_string()), (186276, 193050));
    }
}

use std::cmp::Ordering;

const DIRECT_LIMIT: u64 = 1 << 20;

#[inline(always)]
fn finish(pairs: impl Iterator<Item = (u64, u32)>) -> (u128, u128) {
    // top: highest counts first; bot: lowest counts first
    let mut top: [(u32, u64); 3] = [(0, 1); 3];
    let mut bot: [(u32, u64); 3] = [(u32::MAX, 1); 3];
    for (id, c) in pairs {
        if c > top[2].0 {
            top[2] = (c, id);
            if top[2].0 > top[1].0 {
                top.swap(2, 1);
            }
            if top[1].0 > top[0].0 {
                top.swap(1, 0);
            }
        }
        if c < bot[2].0 {
            bot[2] = (c, id);
            if bot[2].0 < bot[1].0 {
                bot.swap(2, 1);
            }
            if bot[1].0 < bot[0].0 {
                bot.swap(1, 0);
            }
        }
    }
    let p1 = top.iter().map(|&(_, id)| id as u128).product::<u128>();
    let p2 = bot.iter().map(|&(_, id)| id as u128).product::<u128>();
    (p1, p2)
}

pub fn solve(input: String) -> (u128, u128) {
    let bytes = input.as_bytes();
    let mut ids: Vec<u64> = Vec::with_capacity(bytes.len() / 2 + 1);
    let mut cur: u64 = 0;
    let mut inside = false;
    let mut max: u64 = 0;
    for &b in bytes {
        let d = b.wrapping_sub(b'0');
        if d < 10 {
            cur = cur.wrapping_mul(10).wrapping_add(d as u64);
            inside = true;
        } else if inside {
            if cur > max {
                max = cur;
            }
            ids.push(cur);
            cur = 0;
            inside = false;
        }
    }
    if inside {
        if cur > max {
            max = cur;
        }
        ids.push(cur);
    }

    if max < DIRECT_LIMIT {
        let mut counts = vec![0u32; max as usize + 1];
        for &id in &ids {
            counts[id as usize] += 1;
        }
        finish(
            counts
                .iter()
                .enumerate()
                .filter(|&(_, &c)| c > 0)
                .map(|(i, &c)| (i as u64, c)),
        )
    } else {
        ids.sort_unstable();
        let mut runs: Vec<(u64, u32)> = Vec::new();
        for &id in &ids {
            match runs.last_mut() {
                Some(last) if last.0.cmp(&id) == Ordering::Equal => last.1 += 1,
                _ => runs.push((id, 1)),
            }
        }
        finish(runs.into_iter())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX: &str = "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";

    #[test]
    fn example() {
        assert_eq!(solve(EX.to_string()), (186276, 193050));
    }

    #[test]
    fn example_large_ids() {
        // Same structure, IDs shifted beyond the direct-table limit.
        let off = 10_000_000u64;
        let s: String = EX
            .lines()
            .map(|l| format!("{}\n", l.parse::<u64>().unwrap() + off))
            .collect();
        let e = |x: u64| (x + off) as u128;
        assert_eq!(
            solve(s),
            (e(76) * e(57) * e(43), e(45) * e(78) * e(55))
        );
    }
}

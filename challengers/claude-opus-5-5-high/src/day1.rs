// Day 1: count occurrences of each ID, then pick the three most and three least common.
// Approach: parse once into a Vec<u64>, count with a small open-addressing hash table
// sized from the number of IDs (works for any ID range), then a single pass over the
// table keeps the top-3 and bottom-3 entries. Products are u128 so they cannot overflow.

type Entry = (u32, u64); // (count, id)

#[inline]
fn push3(arr: &mut [Entry; 3], len: &mut usize, x: Entry, better: impl Fn(&Entry, &Entry) -> bool) {
    let mut i;
    if *len < 3 {
        i = *len;
        arr[i] = x;
        *len += 1;
    } else if better(&x, &arr[2]) {
        i = 2;
        arr[2] = x;
    } else {
        return;
    }
    while i > 0 && better(&arr[i], &arr[i - 1]) {
        arr.swap(i, i - 1);
        i -= 1;
    }
}

pub fn solve(input: String) -> (u128, u128) {
    let b = input.as_bytes();

    // Parse all IDs (any non-digit byte is a separator; handles CRLF and trailing newlines).
    let mut ids: Vec<u64> = Vec::with_capacity(b.len() / 2 + 1);
    let mut cur: u64 = 0;
    let mut in_num = false;
    for &c in b {
        let d = c.wrapping_sub(b'0');
        if d < 10 {
            cur = cur * 10 + d as u64;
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

    // Open-addressing hash table, load factor <= 1/2.
    let cap = (ids.len() * 2).max(4).next_power_of_two();
    let bits = cap.trailing_zeros();
    let mask = cap - 1;
    let mut keys = vec![0u64; cap];
    let mut counts = vec![0u32; cap];
    for &id in &ids {
        let mut h = (id.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (64 - bits)) as usize;
        loop {
            let c = counts[h];
            if c == 0 {
                keys[h] = id;
                counts[h] = 1;
                break;
            }
            if keys[h] == id {
                counts[h] = c + 1;
                break;
            }
            h = (h + 1) & mask;
        }
    }

    // Single pass: keep the 3 most common and 3 least common (ties broken by id).
    let mut top: [Entry; 3] = [(0, 0); 3];
    let mut top_len = 0usize;
    let mut bot: [Entry; 3] = [(0, 0); 3];
    let mut bot_len = 0usize;
    for (i, &c) in counts.iter().enumerate() {
        if c == 0 {
            continue;
        }
        let e = (c, keys[i]);
        push3(&mut top, &mut top_len, e, |a, b| a.0 > b.0 || (a.0 == b.0 && a.1 < b.1));
        push3(&mut bot, &mut bot_len, e, |a, b| a.0 < b.0 || (a.0 == b.0 && a.1 < b.1));
    }

    let p1: u128 = top[..top_len].iter().map(|e| e.1 as u128).product();
    let p2: u128 = bot[..bot_len].iter().map(|e| e.1 as u128).product();
    (p1, p2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";

    #[test]
    fn example() {
        assert_eq!(solve(EXAMPLE.to_string()), (186276, 193050));
    }

    #[test]
    fn example_crlf_no_trailing_newline() {
        let s = EXAMPLE.trim_end().replace('\n', "\r\n");
        assert_eq!(solve(s), (186276, 193050));
    }
}

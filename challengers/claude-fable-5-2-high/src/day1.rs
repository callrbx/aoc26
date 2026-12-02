//! Day 1: Dusty Shed
//!
//! Count occurrences of each ID, then multiply the three most common (part 1)
//! and the three least common (part 2).
//!
//! Fast path: IDs below `TABLE` are counted in a small stack table, with a
//! list of distinct IDs so only seen IDs are scanned afterwards.
//! General fallback: any larger ID is collected, sorted and run-length counted.

const TABLE: usize = 4096;

struct Extremes {
    /// (count, id), most common first. count == 0 means empty slot.
    top: [(u64, u64); 3],
    /// (count, id), least common first. count == u64::MAX means empty slot.
    bot: [(u64, u64); 3],
}

impl Extremes {
    #[inline(always)]
    fn new() -> Self {
        Extremes {
            top: [(0, 0); 3],
            bot: [(u64::MAX, 0); 3],
        }
    }

    #[inline(always)]
    fn add(&mut self, count: u64, id: u64) {
        if count > self.top[2].0 {
            if count > self.top[1].0 {
                self.top[2] = self.top[1];
                if count > self.top[0].0 {
                    self.top[1] = self.top[0];
                    self.top[0] = (count, id);
                } else {
                    self.top[1] = (count, id);
                }
            } else {
                self.top[2] = (count, id);
            }
        }
        if count < self.bot[2].0 {
            if count < self.bot[1].0 {
                self.bot[2] = self.bot[1];
                if count < self.bot[0].0 {
                    self.bot[1] = self.bot[0];
                    self.bot[0] = (count, id);
                } else {
                    self.bot[1] = (count, id);
                }
            } else {
                self.bot[2] = (count, id);
            }
        }
    }

    #[inline(always)]
    fn products(&self) -> (u64, u64) {
        let mut p1: u64 = 1;
        for &(c, id) in &self.top {
            if c != 0 {
                p1 = p1.wrapping_mul(id);
            }
        }
        let mut p2: u64 = 1;
        for &(c, id) in &self.bot {
            if c != u64::MAX {
                p2 = p2.wrapping_mul(id);
            }
        }
        (p1, p2)
    }
}

pub fn solve(input: String) -> (u64, u64) {
    let bytes = input.as_bytes();

    let mut table = [0u32; TABLE];
    let mut distinct: Vec<u16> = Vec::with_capacity(256);
    let mut big: Vec<u64> = Vec::new();

    let mut n: u64 = 0;
    let mut have = false;
    for &b in bytes {
        let d = b.wrapping_sub(b'0');
        if d < 10 {
            n = n.wrapping_mul(10).wrapping_add(d as u64);
            have = true;
        } else if have {
            if n < TABLE as u64 {
                let c = &mut table[n as usize];
                if *c == 0 {
                    distinct.push(n as u16);
                }
                *c += 1;
            } else {
                big.push(n);
            }
            n = 0;
            have = false;
        }
    }
    if have {
        if n < TABLE as u64 {
            let c = &mut table[n as usize];
            if *c == 0 {
                distinct.push(n as u16);
            }
            *c += 1;
        } else {
            big.push(n);
        }
    }

    let mut ex = Extremes::new();
    for &id in &distinct {
        ex.add(table[id as usize] as u64, id as u64);
    }

    if !big.is_empty() {
        big.sort_unstable();
        let mut cur = big[0];
        let mut cnt: u64 = 0;
        for &v in &big {
            if v == cur {
                cnt += 1;
            } else {
                ex.add(cnt, cur);
                cur = v;
                cnt = 1;
            }
        }
        ex.add(cnt, cur);
    }

    ex.products()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: [u64; 21] = [
        57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
    ];

    fn join(ids: &[u64], sep: &str, trailing: bool) -> String {
        let mut s = ids
            .iter()
            .map(|v| v.to_string())
            .collect::<Vec<_>>()
            .join(sep);
        if trailing {
            s.push_str(sep);
        }
        s
    }

    #[test]
    fn example() {
        assert_eq!(solve(join(&EXAMPLE, "\n", true)), (186276, 193050));
    }

    #[test]
    fn example_no_trailing_newline() {
        assert_eq!(solve(join(&EXAMPLE, "\n", false)), (186276, 193050));
    }

    #[test]
    fn example_crlf() {
        assert_eq!(solve(join(&EXAMPLE, "\r\n", true)), (186276, 193050));
    }

    #[test]
    fn large_ids_fallback() {
        // 8000 x4, 5000 x3, 6000 x2, 7000 x1
        let ids = [
            8000u64, 5000, 6000, 8000, 7000, 5000, 8000, 6000, 5000, 8000,
        ];
        assert_eq!(
            solve(join(&ids, "\n", true)),
            (8000 * 5000 * 6000, 7000 * 6000 * 5000)
        );
    }

    #[test]
    fn mixed_small_and_large() {
        // 10 x5, 100000 x4, 20 x3, 200000 x2, 30 x1
        let ids = [
            10u64, 100000, 10, 20, 100000, 200000, 10, 20, 100000, 30, 10, 20, 100000, 200000, 10,
        ];
        assert_eq!(
            solve(join(&ids, "\n", true)),
            (10 * 100000 * 20, 30 * 200000 * 20)
        );
    }
}

mod bench;
mod day1;
mod day2;

use std::{env, fs};

use bench::bench;

fn main() {
    let mut args = env::args().skip(1);

    let day: u32 = args
        .next()
        .expect("usage: aoc26 <day> [input]")
        .parse()
        .expect("day should be a number");

    let path = args
        .next()
        .unwrap_or_else(|| format!("inputs/day{day}.txt"));

    let input = fs::read_to_string(&path).expect("failed to read input");

    match day {
        1 => bench("Day 1", input, day1::solve),
        2 => bench("Day 2", input, day2::solve),
        _ => panic!("day {day} not solved"),
    };
}

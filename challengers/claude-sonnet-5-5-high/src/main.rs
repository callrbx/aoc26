mod bench;
mod day1;

use bench::bench;

fn main() {
    let mut args = std::env::args().skip(1);
    let day: u32 = args.next().expect("usage: challenger <day> [input]").parse().unwrap();
    let path = args.next().unwrap_or_else(|| format!("../../inputs/day{day}.txt"));
    let input = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    match day {
        1 => bench("Day 1", input, day1::solve),
        _ => panic!("day {day} not solved"),
    };
}

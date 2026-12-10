mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;
mod day09;
mod day10;
mod day11;
mod day12;
mod utils;
use day_macro::run_days;

fn main() {
    let day: usize = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "10".to_string())
        .parse()
        .expect("Invalid day");

    run_days!(12);
}

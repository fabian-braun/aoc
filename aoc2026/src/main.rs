mod day01;
mod day02;
mod day03;
mod day04;
mod utils;
use day_macro::run_days;

fn main() {
    let day: usize = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "4".to_string())
        .parse()
        .expect("Invalid day");

    run_days!(4);
}

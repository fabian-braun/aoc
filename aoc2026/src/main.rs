mod day01;
mod day02;
mod day03;
mod utils;
use day_macro::run_days;

fn main() {
    let day: usize = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "3".to_string())
        .parse()
        .expect("Invalid day");

    run_days!(3);
}

use crate::utils::{get_example, get_input};
use itertools::Itertools;
use std::collections::HashMap;
use std::time::Instant;

fn solve(input: String) -> anyhow::Result<String> {
    let mut ids: Vec<i64> = input.lines().map(|s| s.parse().unwrap()).collect();
    ids.sort();
    let mut top_3 = [(0, 0), (0, 0), (0, 0), (0, 0)];
    for chunk in ids.chunk_by(|a, b| a == b) {
        top_3[3] = (chunk.len(), *chunk.first().unwrap());
        top_3.sort_unstable();
        top_3.reverse();
    }

    let result: i64 = top_3[0].1 * top_3[1].1 * top_3[2].1;
    Ok(result.to_string())
}

pub(crate) fn run() {
    let day = day();
    let content = get_example(day);
    println!("Example Solution for day {}: \n{:?}\n", day, solve(content));
    let content = get_input(day);
    let start = Instant::now();
    let solution = solve(content);
    let time_taken = start.elapsed();
    println!(
        "Actual Solution for day {}: \n{:?}\nin time {:?}",
        day, solution, time_taken
    );
}

fn day() -> usize {
    let digits: String = file!()
        .split("day")
        .last()
        .unwrap()
        .chars()
        .take(2)
        .collect();
    digits.parse().unwrap()
}

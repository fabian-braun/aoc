use crate::utils::{get_example, get_input};
use std::collections::HashMap;
use std::time::Instant;
use itertools::Itertools;

fn solve(input: String) -> anyhow::Result<String> {
    let ids: HashMap<String, usize> = input.lines().fold(HashMap::default(), |mut acc, x| {
        let cnt = acc.entry(x.to_string()).or_default();
        *cnt += 1;
        acc
    });
    let result: i64 = ids
        .into_iter()
        .map(|(k, v)| (v, k))
        .sorted()
        // .rev()
        .take(3)
        .map(|(_v, k)| k.parse::<i64>().unwrap())
        .fold(1, |acc, x| acc * x);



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

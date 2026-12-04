use crate::utils::{get_example, get_input};
use std::time::Instant;

fn solve(input: String) -> anyhow::Result<String> {
    let delta: Vec<i64> = input
        .lines()
        .map(|line| {
            if let Some(n) = line.strip_prefix('L') {
                let n: i64 = n.parse().unwrap();
                -n
            } else if let Some(n) = line.strip_prefix('R') {
                let n: i64 = n.parse().unwrap();
                n
            } else {
                0_i64
            }
        })
        .collect();
    let mut cnt_0 = 0;
    let mut cur = 50;
    for mut d in delta {
        cnt_0 += d.abs() / 100;
        d = d % 100;

        let tgt = cur + d;
        if tgt <= 0 && cur != 0 {
            cnt_0 += 1;
        } else if tgt >= 100 && cur != 0 {
            cnt_0 += 1;
        }
        cur += d;
        cur += 1000;
        cur %= 100;
    }
    Ok(cnt_0.to_string())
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

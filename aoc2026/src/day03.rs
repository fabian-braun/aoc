use crate::utils::{get_example, get_input};
use itertools::Itertools;
use ndarray::{ArrayView, ShapeBuilder};
use std::collections::HashMap;
use std::time::Instant;

fn solve(input: String) -> anyhow::Result<String> {
    // we can map each char-pair in the input to a distance
    let y_len = input.lines().count();
    let x_len = input.lines().next().unwrap().len();
    let m = input.as_bytes();
    let a = ArrayView::from_shape((y_len, x_len).strides((x_len + 1, 1)), &m)?;
    let mut cnt = 0_usize;
    for y in 0..y_len {
        let mut candidates = vec![];
        for x in 0..x_len {
            if a[(y, x)] == b'#' {
                candidates.push(x);
            }
        }
        cnt += candidates
            .iter()
            .array_combinations()
            .map(|comb: [&usize; 2]| {
                let x1 = *comb[0];
                let x2 = *comb[1];
                let d = x2 - x1;
                if a.get((y + d, x1)) == Some(&b'#') && a[(y + d, x2)] == b'#' {
                    1
                } else {
                    0
                }
            })
            .sum::<usize>();
    }

    Ok(cnt.to_string())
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

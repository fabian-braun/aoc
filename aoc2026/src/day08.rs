use itertools::Itertools;

use crate::utils::{get_example, get_input};
use std::time::Instant;

fn solve(input: String) -> anyhow::Result<String> {
    let (l1, l2, l3) = input.lines().collect_tuple().unwrap();
    let seed = l1.split_once(": ").unwrap().1.as_bytes();
    let start_incl: usize = l2.split_once(": ").unwrap().1.parse()?;
    let start_incl = start_incl + 100000000000000;
    let char_cnt: usize = l3.split_once(": ").unwrap().1.parse()?;

    let mut pw = vec![];
    for mut idx in start_incl..start_incl + char_cnt {
        while idx > seed.len() {
            let step = idx_to_step(idx - seed.len());
            let idx_next = step_to_idx(step);
            idx = step + idx_next - (idx - seed.len());
        }
        pw.push(seed[idx - 1]);
    }
    Ok(format!("{:?}", str::from_utf8(&pw)))
}

fn idx_to_step(i: usize) -> usize {
    let i = i as f64;
    ((2.0 * i + 0.25).sqrt() - 0.5).ceil() as usize
}
fn step_to_idx(step: usize) -> usize {
    step * (step + 1) / 2
}
// let curr_len = index - seed len
// gives us the part that grows like
// (1,1+2=3,3+3=6,6+4=10,10+5=15,15+6=21,21+7=28) (inc incs by 1 every turn)
// (1,    2,    3,     4,      5,      )
// gaussian series

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_idx_to_step() {
        for i in 1..62 {
            println!(
                "{} -> {} -> {}",
                i,
                idx_to_step(i),
                step_to_idx(idx_to_step(i))
            );
        }
    }

    #[test]
    fn test_samples() {
        struct TestCase {
            input: &'static str,
            expected: &'static str,
        }
        let tests = [TestCase {
            input: "rgbrgbrgbr",
            expected: "Some('r')",
        }];
        for test in tests {
            println!("running {}", test.input);
            let actual = solve(test.input.to_string()).unwrap();
            assert_eq!(test.expected, actual, "sample {} failed", test.input);
        }
    }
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

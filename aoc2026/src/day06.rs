use crate::utils::{get_example, get_input};
use std::{time::Instant};

fn solve(input: String) -> anyhow::Result<String> {
    Ok("result".to_string())
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_samples() {
        struct TestCase {
            input: &'static str,
            expected: usize,
        }
        let tests = [
            TestCase {
                input: "rgbrgbrgbr",
                expected: 3,
            },
        ];
        for test in tests {
            println!("running {}", test.input);
            let actual = solve_single(test.input);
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

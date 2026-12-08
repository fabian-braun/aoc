use itertools::Itertools;

use crate::utils::{get_example, get_input};
use std::time::Instant;

fn solve(input: String) -> anyhow::Result<String> {
    let (l1, l2, l3) = input.lines().collect_tuple().unwrap();
    let seed = l1.split_once(": ").unwrap().1;
    let start_incl: usize = l2.split_once(": ").unwrap().1.parse()?;
    let char_cnt: usize = l3.split_once(": ").unwrap().1.parse()?;
    let mut arena = seed.as_bytes().to_vec();
    let mut n = 0;
    while arena.len() < start_incl + char_cnt {
        let mut to_append: Vec<u8> = arena[n..n + n + 1].to_vec();
        to_append.reverse();
        arena.append(&mut to_append);
        println!("{}", str::from_utf8(&arena).unwrap());
        n += 1;
    }
    Ok(format!(
        "{:?}",
        str::from_utf8(&arena[start_incl-1..start_incl-1 + char_cnt].to_vec())
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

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

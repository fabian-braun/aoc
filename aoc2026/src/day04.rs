use crate::utils::{get_example, get_input};
use std::{time::Instant};

fn solve_single(input: &str) -> usize {
    let input = input.as_bytes();
    let mut end = 1;
    while end <= input.len() {
        let mut mask = input[0..end].to_vec();
        for i in 0..mask.len() {
            if mask[i] == b'?' {
                let mut j = end + i;
                while j < input.len() {
                    if input[j] != b'?' {
                        mask[i] = input[j];
                        break;
                    }
                    j += mask.len();
                }
                // now it doesn't matter, just use any char
                if mask[i] == b'?' {
                    mask[i] = b'r';
                }
            }
        }
        let mut all_match = true;
        let mut i = end;
        while i <= input.len() {
            if !matches(&mask, &input[i..(i + end).min(input.len())]) {
                all_match = false;
                break;
            }
            i += end;
        }
        if all_match {
            break;
        }
        end += 1;
    }
    end
}

fn solve(input: String) -> anyhow::Result<String> {
    let input = input.replace('\n', "");
    let result: usize = solve_single(&input);
    Ok(result.to_string())
}

fn matches(mask: &[u8], slice: &[u8]) -> bool {
    // println!(
    //     "matches? {:?}, {:?}",
    //     String::from_utf8(mask.to_vec()).unwrap(),
    //     String::from_utf8(slice.to_vec()).unwrap()
    // );
    for i in 0..(mask.len().min(slice.len())) {
        if slice[i] != b'?' && slice[i] != mask[i] {
            return false;
        }
    }
    true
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
            TestCase {
                input: "?rv",
                expected: 2,
            },
            TestCase {
                input: "o??v???y",
                expected: 5,
            },
            TestCase {
                input: "??bg?v??",
                expected: 4,
            },
            TestCase {
                input: "??b?????",
                expected: 1,
            },
            TestCase {
                input: "???",
                expected: 1,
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

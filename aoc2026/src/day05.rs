use crate::utils::{get_example, get_input, get_riddle};
use std::{collections::HashSet, ops::AddAssign, time::Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Curr(u64),
    App(u64),
    Mul(u64),
    Div(u64),
    Rep(u64, u64),
    Oct,
}

impl AddAssign for Op {
    fn add_assign(&mut self, rhs: Self) {
        let base = if let Op::Curr(curr) = self {
            *curr
        } else {
            0_u64
        };
        let next = match rhs {
            Op::Curr(_) => unimplemented!(),
            Op::App(x) => base * 10 + x,
            Op::Mul(x) => base * x,
            Op::Div(x) => base / x,
            Op::Rep(orig, new) => {
                if base == 0 && orig == 0 {
                    new
                } else {
                    let mut factor = 1;
                    let mut base = base;
                    let mut next = 0;
                    while base > 0 {
                        let digit_to_append = base % 10;
                        let digit_to_append = if digit_to_append == orig {
                            new
                        } else {
                            digit_to_append
                        };
                        next += digit_to_append * factor;
                        factor *= 10;
                        base /= 10;
                    }
                    next
                }
            }
            Op::Oct => {
                let mut factor = 1;
                let mut base = base;
                let mut next = 0;
                while base > 0 {
                    let digit_to_append = base % 8;
                    next += digit_to_append * factor;
                    factor *= 10;
                    base /= 8;
                }
                next
            }
        };
        *self = Op::Curr(next);
    }
}

fn solve(input: String) -> anyhow::Result<String> {
    let ops: Vec<_> = input
        .split(' ')
        .filter_map(|op| {
            let op = op.trim().strip_prefix('[')?.strip_suffix(']')?;
            let op = if let Some(op) = op.strip_prefix('*') {
                Op::Mul(op.parse().ok()?)
            } else if let Some(op) = op.strip_prefix('/') {
                Op::Div(op.parse().ok()?)
            } else if let Some(_) = op.strip_prefix('o') {
                Op::Oct
            } else if let Some(_) = op.strip_prefix('b') {
                Op::Div(10)
            } else if let Some((a, b)) = op.split_once("->") {
                Op::Rep(a.parse().ok()?, b.parse().ok()?)
            } else {
                Op::App(op.parse().ok()?)
            };
            Some(op)
        })
        .collect();
    let mut results: HashSet<u64> = HashSet::new();
    for op1 in ops.iter() {
        for op2 in ops.iter() {
            for op3 in ops.iter() {
                let mut base = Op::Curr(0);
                base += *op1;
                if let Op::Curr(x) = base {
                    results.insert(x);
                }
                base += *op2;
                if let Op::Curr(x) = base {
                    results.insert(x);
                }
                base += *op3;
                if let Op::Curr(x) = base {
                    results.insert(x);
                }
            }
        }
    }
    Ok(format!("{:?}", results.drain().sum::<u64>()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rep() {
        struct TestCase {
            input: u64,
            op: Op,
            expected: u64,
        }
        let tests = [
            TestCase {
                input: 101,
                op: Op::Rep(1, 8),
                expected: 808,
            },
            TestCase {
                input: 0,
                op: Op::Rep(0, 8),
                expected: 8,
            },
            TestCase {
                input: 1,
                op: Op::Rep(1, 8),
                expected: 8,
            },
            TestCase {
                input: 111,
                op: Op::Rep(1, 0),
                expected: 0,
            },
            TestCase {
                input: 123,
                op: Op::Oct,
                expected: 173,
            },
            TestCase {
                input: 173,
                op: Op::Oct,
                expected: 255,
            },
        ];
        for test in tests {
            println!("running {}", test.input);
            let mut actual = Op::Curr(test.input);
            actual += test.op;
            assert_eq!(
                Op::Curr(test.expected),
                actual,
                "sample {} failed",
                test.input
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
            input: "[9] [*9] [/2] [1->9] [oct] [bksp]",
            expected: "4268",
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
    _ = get_riddle(day);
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

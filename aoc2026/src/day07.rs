use anyhow::{Error, anyhow, bail};

use crate::utils::{get_example, get_input};
use std::{collections::HashMap, time::Instant};

#[derive(Debug, Clone, PartialEq, PartialOrd)]
enum Hint {
    Rel((String, (i64, i64))),
    Bet((String, String)),
}

fn solve(input: String) -> anyhow::Result<String> {
    let mut knowledge: HashMap<String, (i64, i64)> = HashMap::new();
    let mut hints: HashMap<String, Vec<Hint>> = HashMap::new();
    for line in input.lines() {
        let (loc, hint) = line.split_once(' ').unwrap();
        if let Some(pos) = hint.strip_prefix("is at ") {
            let (y, x) = pos.split_once(',').unwrap();
            let y: i64 = y.parse()?;
            let x: i64 = x.parse()?;
            knowledge.insert(loc.to_string(), (y, x));
        } else if let Some(neighs) = hint.strip_prefix("is between ") {
            let (a, b) = neighs.split_once(" and ").unwrap();
            let hint = Hint::Bet((a.to_string(), b.to_string()));
            hints.entry(loc.to_string()).or_default().push(hint);
        } else {
            let (delta, neigh) = hint
                .strip_prefix("is ")
                .unwrap()
                .split_once(" from ")
                .unwrap();
            let (dy, dx) = delta.split_once(',').unwrap();
            let dy: i64 = dy.parse()?;
            let dx: i64 = dx.parse()?;
            let hint = Hint::Rel((neigh.to_string(), (dy, dx)));
            hints.entry(loc.to_string()).or_default().push(hint);
        };
    }

    Ok(format!("{:?}", find_pos("SHOVEL".to_string(), &mut knowledge, &mut hints)))
}

fn find_pos(
    elem: String,
    knowledge: &mut HashMap<String, (i64, i64)>,
    hints: &mut HashMap<String, Vec<Hint>>,
) -> (i64, i64) {
    if let Some(&x) = knowledge.get(&elem) {
        return x;
    }
    if let Some(hint) = hints.entry(elem.clone()).or_default().pop() {
        match hint {
            Hint::Rel((s, delta)) => {
                let pos_s = find_pos(s.clone(), knowledge, hints);
                let pos_elem = (pos_s.0 + delta.0, pos_s.1 + delta.1);
                knowledge.insert(elem, pos_elem);
                return pos_elem;
            }
            Hint::Bet((a, b)) => {
                let pos_a = find_pos(a.clone(), knowledge, hints);
                let pos_b = find_pos(b.clone(), knowledge, hints);
                let pos = (pos_a.0.midpoint(pos_b.0), pos_a.1.midpoint(pos_b.1));
                knowledge.insert(elem.clone(), pos);
                return pos;
            }
        }
    }
    panic!("should not happen");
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

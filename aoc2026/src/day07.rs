use itertools::{Either, Itertools};

use crate::utils::{get_example, get_input};
use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};

fn solve(input: String) -> anyhow::Result<String> {
    let mut known: HashMap<String, (i64, i64)> = HashMap::new();
    let mut rel: HashMap<String, Vec<(i64, i64, String)>> = HashMap::new();
    let mut between: HashSet<Vec<String>> = HashSet::new();
    for line in input.lines() {
        let (loc, hint) = line.split_once(' ').unwrap();
        if let Some(pos) = hint.strip_prefix("is at ") {
            let (y, x) = pos.split_once(',').unwrap();
            let y: i64 = y.parse()?;
            let x: i64 = x.parse()?;
            known.insert(loc.to_string(), (y, x));
        } else if let Some(neighs) = hint.strip_prefix("is between ") {
            let (a, b) = neighs.split_once(" and ").unwrap();
            between.insert(vec![a.to_string(), loc.to_string(), b.to_string()]);
        } else {
            let (delta, neigh) = hint
                .strip_prefix("is ")
                .unwrap()
                .split_once(" from ")
                .unwrap();
            let (dy, dx) = delta.split_once(',').unwrap();
            let dy: i64 = dy.parse()?;
            let dx: i64 = dx.parse()?;
            rel.entry(loc.to_string())
                .or_default()
                .push((-dy, -dx, neigh.to_string()));
            rel.entry(neigh.to_string())
                .or_default()
                .push((dy, dx, loc.to_string()));
        };
    }
    for [b1, b2] in between.iter().array_combinations() {
        if b1.iter().filter(|x| b2.contains(x)).count() > 1 {
            let mut all = vec![
                Either::Left(b1[0].clone()),
                Either::Right(b1[1].clone()), // midpoint
                Either::Left(b1[2].clone()),
                Either::Left(b2[0].clone()),
                Either::Right(b2[1].clone()), // midpoint
                Either::Left(b2[2].clone()),
            ];
            let counts = all.clone().into_iter().counts();
            all.retain(|elem| counts[elem] < 2);
            assert_eq!(all.len(), 2);
            let a: String = all.pop().unwrap().into_inner();
            let b: String = all.pop().unwrap().into_inner();
            rel.entry(a.clone()).or_default().push((0, 0, b.clone()));
            rel.entry(b).or_default().push((0, 0, a));
        }
    }
    let mut last_discovered = known.clone();
    while !last_discovered.is_empty() {
        let mut curr_discovered = HashMap::new();
        for (k, (k_y, k_x)) in &last_discovered {
            let empty = vec![];
            let neighs = rel.get(k).unwrap_or(&empty);
            for (dy, dx, tgt) in neighs {
                if !known.contains_key(tgt) {
                    known.insert(tgt.clone(), (k_y + dy, k_x + dx));
                    curr_discovered.insert(tgt.clone(), (k_y + dy, k_x + dx));
                }
            }
            for triple in &between {
                if triple.iter().filter(|&x| known.contains_key(x)).count() == 2 {
                    let (lo, mi, hi) = triple
                        .iter()
                        .map(|x| known.get(x).cloned())
                        .collect_tuple()
                        .unwrap();
                    if lo.is_none() {
                        let mi = mi.unwrap();
                        let hi = hi.unwrap();
                        let lo = (mi.0 - (hi.0 - mi.0), mi.1 - (hi.1 - mi.1));
                        known.insert(triple[0].clone(), lo);
                        curr_discovered.insert(triple[0].clone(), lo);
                    } else if mi.is_none() {
                        let lo = lo.unwrap();
                        let hi = hi.unwrap();
                        let mi = (hi.0.midpoint(lo.0), hi.1.midpoint(lo.1));
                        known.insert(triple[1].clone(), mi);
                        curr_discovered.insert(triple[1].clone(), mi);
                    } else if hi.is_none() {
                        let lo = lo.unwrap();
                        let mi = mi.unwrap();
                        let hi = (mi.0 + (mi.0 - lo.0), mi.1 + (mi.1 - lo.1));
                        known.insert(triple[2].clone(), hi);
                        curr_discovered.insert(triple[2].clone(), hi);
                    }
                }
            }
        }
        last_discovered = curr_discovered;
    }

    Ok(format!("{:?}", known.get("X")))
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

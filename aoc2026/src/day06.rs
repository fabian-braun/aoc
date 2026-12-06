use crate::utils::{get_example, get_input};
use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};

fn solve(input: String) -> anyhow::Result<String> {
    let mut g: HashMap<String, HashSet<String>> = HashMap::new();
    input.lines().for_each(|line| {
        let (node, neighs) = line.split_once('-').unwrap();
        let neighs: HashSet<String> = neighs.split(',').map(|s| s.to_string()).collect();
        let entry = g.entry(node.to_string()).or_default();
        entry.extend(neighs.clone());
        for neigh in neighs {
            let entry = g.entry(neigh.to_string()).or_default();
            entry.insert(node.to_string());
        }
    });
    eprintln!("{:?}", g);
    let mut middle = String::new();
    while g.len() > 0 {
        let min_conns = g.keys().map(|key| g[key.as_str()].len()).min().unwrap();
        eprintln!("{}", min_conns);
        let removals: Vec<_> = g
            .iter()
            .filter(|(_node, neighs)| neighs.len() <= min_conns)
            .map(|(node, _neighs)| node.clone())
            .collect();
        for removal in removals {
            let neighs = g.remove(&removal).unwrap_or_default();
            for neigh in neighs {
                let x = g.get_mut(&neigh).unwrap();
                x.remove(&removal);
                if g[&neigh].is_empty() {
                    g.remove(&neigh);
                    middle = neigh;
                }
            }
        }
    }
    Ok(middle)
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
            input: r##"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
"##,
            expected: "6",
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

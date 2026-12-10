use itertools::Itertools;
use ndarray::Array2;

use crate::utils::{get_example, get_input};
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet},
    time::Instant,
    vec,
};

fn solve(input: String) -> anyhow::Result<String> {
    let mut result = 1;
    for input in input.split("\n\n") {
        let row_count = input.lines().count();
        let col_count = input.lines().map(|line| line.len()).max().unwrap();
        let mut grid: Array2<char> = Array2::from_elem((row_count, col_count), '#');
        let mut y = 0;
        for line in input.lines() {
            let mut x = 0;
            for b in line.chars() {
                grid[(y, x)] = b;
                x += 1;
            }
            y += 1;
        }
        let mut srcs: Vec<(usize, usize)> = vec![];
        let mut tgts: Vec<(usize, usize)> = vec![];
        let mut edges: HashMap<(usize, usize), HashSet<(usize, usize)>> = HashMap::new();
        for (i, c) in grid.indexed_iter() {
            match *c {
                '@' => {
                    srcs.push(i);
                }
                'S' => {
                    tgts.push(i);
                }
                '.' => {
                    for n in [
                        (i.0 - 1, i.1),
                        (i.0 + 1, i.1),
                        (i.0, i.1 - 1),
                        (i.0, i.1 + 1),
                    ] {
                        if ['.', 'S', '@'].contains(&grid[n]) {
                            edges.entry(i).or_default().insert(n);
                            edges.entry(n).or_default().insert(i);
                        }
                    }
                }
                _ => {}
            }
        }
        let mut sum = 0;
        for (src, tgt) in srcs.iter().cartesian_product(tgts.iter()) {
            let sp = shortest_path(*src, *tgt, &edges);
            if sp.len() > 0 {
                sum += sp.len() - 1;
                println!("sp from {:?}: {:?}", src, sp);
            }
        }
        println!("sum: {}", sum);
        result *= sum;
    }

    Ok(format!("{:?}", result))
}

fn shortest_path(
    from: (usize, usize),
    mut tgt: (usize, usize),
    edges: &HashMap<(usize, usize), HashSet<(usize, usize)>>,
) -> Vec<(usize, usize)> {
    let mut visited: HashMap<(usize, usize), (usize, usize)> = HashMap::new();
    let mut next: BinaryHeap<Reverse<(usize, (usize, usize))>> = BinaryHeap::new();
    next.push(Reverse((0_usize, from)));
    visited.insert(from, from);
    while let Some(Reverse((cost, node))) = next.pop() {
        if tgt == node {
            break;
        }
        if let Some(neighs) = &edges.get(&node) {
            for neigh in neighs.iter() {
                if !visited.contains_key(&neigh) {
                    next.push(Reverse((cost + 1, *neigh)));
                    visited.insert(*neigh, node);
                }
            }
        }
    }
    if !visited.contains_key(&tgt) {
        return vec![];
    }
    let mut path = vec![tgt];
    while tgt != from {
        tgt = visited[&tgt];
        path.push(tgt);
    }
    path.reverse();
    path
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

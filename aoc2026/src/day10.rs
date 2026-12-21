use itertools::Itertools;
use ndarray::Array2;

use crate::utils::{get_example, get_input};
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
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
        let mut srcs = [(usize::MAX, usize::MAX); 12];
        let mut tgts = [(usize::MAX, usize::MAX); 12];
        let mut s_i = 0;
        let mut t_i = 0;
        for (i, c) in grid.indexed_iter() {
            match *c {
                '@' => {
                    srcs[s_i] = i;
                    s_i += 1;
                }
                'S' => {
                    tgts[t_i] = i;
                    t_i += 1;
                }
                _ => {}
            }
        }
        for src in &srcs {
            if src == &SENTINEL {
                break;
            }
            grid[*src] = '.';
        }
        let mut new_srcs = [(usize::MAX, usize::MAX); 12];
        let mut new_tgts = [(usize::MAX, usize::MAX); 12];
        let mut i = 0;
        for (src, tgt) in srcs
            .into_iter()
            .cartesian_product(tgts.into_iter())
            .filter(|(from, tgt)| from != &SENTINEL && tgt != &SENTINEL)
        {
            let mut srcs = EMPTY_STATE;
            let mut tgts = EMPTY_STATE;
            srcs[0] = src;
            tgts[0] = tgt;
            let sp = shortest_path(srcs, tgts, &grid);
            if sp.len() > 0 {
                new_srcs[i] = src;
                new_tgts[i] = tgt;
                i += 1;
            }
        }

        let mut sum = 0;
        let sp = shortest_path(new_srcs, new_tgts, &grid);
        if sp.len() > 0 {
            sum = sp.len() - 1;
        }
        println!("sum: {}", sum);
        result *= sum;
    }

    Ok(format!("{:?}", result))
}

type State = [(usize, usize); 12];
const SENTINEL: (usize, usize) = (usize::MAX, usize::MAX);
const EMPTY_STATE: State = [SENTINEL; 12];

fn estimate(from: &[(usize, usize)], targets: &[(usize, usize)]) -> usize {
    let total_abs_diff: usize = from
        .iter()
        .zip(targets.iter())
        .filter(|(from, tgt)| *from != &SENTINEL && *tgt != &SENTINEL)
        .map(|(from, tgt)| from.0.abs_diff(tgt.0) + from.1.abs_diff(tgt.1))
        .max()
        .unwrap();
    total_abs_diff
}

fn shortest_path(srcs: State, mut tgts: State, grid: &Array2<char>) -> Vec<State> {
    let mut visited: HashMap<State, (State, usize)> = HashMap::new();
    let mut next: BinaryHeap<(Reverse<usize>, (State, usize))> = BinaryHeap::new();
    next.push((Reverse(estimate(&srcs, &tgts)), (srcs.clone(), 0)));
    visited.insert(srcs, (srcs, 0));
    let mut cnt = 0;
    while let Some((_, (node, c))) = next.pop() {
        let node: State = node.clone();
        cnt += 1;
        if tgts == node {
            break;
        }
        let mut neighs: Vec<State> = vec![];

        for dir in [
            (-1_i64, 0_i64),
            (1_i64, 0_i64),
            (0_i64, -1_i64),
            (0_i64, 1_i64),
        ] {
            let mut n = node.clone();
            for i in 0..node.len() {
                let pos = n[i];
                if pos == SENTINEL {
                    break;
                }
                let y = pos.0 as i64;
                let x = pos.1 as i64;
                let y_new = y + dir.0;
                let x_new = x + dir.1;
                let pos_new = (y_new as usize, x_new as usize);
                n[i] = if ['.', 'S'].contains(&grid[pos_new]) {
                    pos_new
                } else {
                    pos
                };
            }
            neighs.push(n);
        }

        for n in neighs {
            // check here if I found a cheaper path to the target...
            let v = visited
                .entry(n.clone())
                .or_insert_with(|| (node.clone(), usize::MAX));
            if v.1 > c + 1 {
                next.push((Reverse(c + estimate(&n, &tgts)), (n.clone(), c + 1)));
                *v = (node.clone(), c + 1);
            }
        }
    }
    if !visited.contains_key(&tgts) {
        return vec![];
    }
    let mut path = vec![tgts.clone()];
    while tgts != srcs {
        tgts = visited.remove(&tgts).unwrap().0;
        path.push(tgts.clone());
    }
    path.reverse();
    println!(
        "found SP of ln {} after exploring {} nodes",
        path.len(),
        cnt
    );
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
        let tests = [
            TestCase {
                input: "
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
",
                expected: "21",
            },
            TestCase {
                input: "
#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################
",
                expected: "16",
            },
            TestCase {
                input: "
#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
",
                expected: "34",
            },
        ];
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

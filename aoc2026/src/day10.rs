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
        let mut srcs: Vec<(usize, usize)> = vec![];
        let mut tgts: Vec<(usize, usize)> = vec![];
        for (i, c) in grid.indexed_iter() {
            match *c {
                '@' => {
                    srcs.push(i);
                }
                'S' => {
                    tgts.push(i);
                }
                _ => {}
            }
        }
        for src in &srcs {
            grid[*src] = '.';
        }
        let mut new_srcs = vec![];
        let mut new_tgts = vec![];
        for (src, tgt) in srcs.into_iter().cartesian_product(tgts.into_iter()) {
            let sp = shortest_path(src, tgt, &grid);
            if sp.len() > 0 {
                new_srcs.push(src);
                new_tgts.push(tgt);
            }
        }

        let mut sum = 0;
        let sp = shortest_path_n(new_srcs, new_tgts, &grid);
        if sp.len() > 0 {
            sum = sp.len() - 1;
        }
        println!("sum: {}", sum);
        result *= sum;
    }

    Ok(format!("{:?}", result))
}

fn neigh(i: (usize, usize)) -> [(usize, usize); 4] {
    [
        (i.0 - 1, i.1),
        (i.0 + 1, i.1),
        (i.0, i.1 - 1),
        (i.0, i.1 + 1),
    ]
}

fn shortest_path(
    from: (usize, usize),
    mut tgt: (usize, usize),
    grid: &Array2<char>,
) -> Vec<(usize, usize)> {
    let mut visited: HashMap<(usize, usize), (usize, usize)> = HashMap::new();
    let mut next: BinaryHeap<Reverse<(usize, (usize, usize))>> = BinaryHeap::new();
    next.push(Reverse((
        from.0.abs_diff(tgt.0) + from.1.abs_diff(tgt.1),
        from,
    )));
    visited.insert(from, from);
    let mut cnt = 0;
    while let Some(Reverse((_, node))) = next.pop() {
        cnt += 1;
        if tgt == node {
            break;
        }
        for n in neigh(node) {
            if ['.', 'S', '@'].contains(&grid[n]) {
                if !visited.contains_key(&n) {
                    next.push(Reverse((n.0.abs_diff(tgt.0) + n.1.abs_diff(tgt.1), n)));
                    visited.insert(n, node);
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
    println!(
        "found SP of ln {} after exploring {} nodes",
        path.len(),
        cnt
    );
    path
}

type State = Vec<(usize, usize)>;

fn estimate(from: &[(usize, usize)], targets: &[(usize, usize)]) -> usize {
    let total_abs_diff: usize = from
        .iter()
        .zip(targets.iter())
        .map(|(from, tgt)| from.0.abs_diff(tgt.0) + from.1.abs_diff(tgt.1))
        .max()
        .unwrap();
    total_abs_diff
}

fn shortest_path_n(srcs: State, mut tgts: State, grid: &Array2<char>) -> Vec<State> {
    let mut visited: HashMap<State, (State, usize)> = HashMap::new();
    let mut next: BinaryHeap<(Reverse<usize>, (State, usize))> = BinaryHeap::new();
    next.push((Reverse(estimate(&srcs, &tgts)), (srcs.clone(), 0)));
    visited.insert(srcs.clone(), (srcs.clone(), 0));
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

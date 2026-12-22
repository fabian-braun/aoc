use itertools::{Either, Itertools};
use ndarray::Array2;

use crate::utils::{get_example, get_input};
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    time::Instant,
};

fn solve(input: String) -> anyhow::Result<String> {
    let mut result = 1;
    for input in input.split("\n\n") {
        let row_count = input.lines().count();
        let col_count = input.lines().map(|line| line.len()).max().unwrap();
        let mut grid: Array2<char> = Array2::from_elem((row_count, col_count), '#');
        for (y, line) in input.lines().enumerate() {
            for (x, b) in line.chars().enumerate() {
                grid[(y, x)] = b;
            }
        }
        let (srcs, tgts): (Vec<_>, Vec<_>) = grid
            .indexed_iter()
            .filter_map(|(i, c)| match *c {
                '@' => Some(Either::Left(i)),
                'S' => Some(Either::Right(i)),
                _ => None,
            })
            .collect();
        for src in &srcs {
            grid[*src] = '.';
        }
        let (src, tgt): (Vec<_>, Vec<_>) = srcs
            .into_iter()
            .cartesian_product(tgts)
            .filter(|(src, tgt)| {
                let srcs = state_from(&[*src]);
                let tgts = state_from(&[*tgt]);
                shortest_path(srcs, tgts, &grid).is_some()
            })
            .unzip();
        let src = state_from(&src);
        let tgt = state_from(&tgt);

        if let Some(sp) = shortest_path(src, tgt, &grid) {
            result *= sp;
        }
    }

    Ok(result.to_string())
}

type State = [(usize, usize); 12];
const SENTINEL: (usize, usize) = (usize::MAX, usize::MAX);
const EMPTY_STATE: State = [SENTINEL; 12];

fn state_from(x: &[(usize, usize)]) -> State {
    let mut s = EMPTY_STATE;
    s[0..x.len()].copy_from_slice(x);
    s
}

fn h(from: &[(usize, usize)], targets: &[(usize, usize)]) -> usize {
    from.iter()
        .zip(targets.iter())
        .filter(|(from, tgt)| *from != &SENTINEL && *tgt != &SENTINEL)
        .map(|(from, tgt)| from.0.abs_diff(tgt.0) + from.1.abs_diff(tgt.1))
        .max()
        .unwrap()
}

fn shortest_path(src: State, tgt: State, grid: &Array2<char>) -> Option<usize> {
    let mut best: HashMap<State, usize> = HashMap::new();
    let mut frontier: BinaryHeap<(Reverse<usize>, (usize, State))> = BinaryHeap::new();
    frontier.push((Reverse(h(&src, &tgt)), (0, src)));
    best.insert(src, 0);
    let mut expanded = 0;
    while let Some((_, (g, node))) = frontier.pop() {
        if tgt == node {
            println!("found SP of ln {} after exploring {} nodes", g, expanded);
            return Some(g);
        }
        if best[&node] < g {
            continue;
        }
        expanded += 1;

        for (dy, dx) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let mut n = node;
            for pos in n.iter_mut() {
                if pos == &SENTINEL {
                    break;
                }
                let y_new = pos.0.strict_add_signed(dy);
                let x_new = pos.1.strict_add_signed(dx);
                let pos_new = (y_new, x_new);
                if ['.', 'S'].contains(&grid[pos_new]) {
                    *pos = pos_new
                }
            }

            let g_n_best_so_far = best.entry(n).or_insert(usize::MAX);
            let g_n = g + 1;
            if *g_n_best_so_far > g_n {
                frontier.push((Reverse(g_n + h(&n, &tgt)), (g_n, n)));
                *g_n_best_so_far = g_n;
            }
        }
    }
    None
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

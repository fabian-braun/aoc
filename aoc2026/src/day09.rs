use itertools::Itertools;
use ndarray::Array2;

use crate::utils::{get_example, get_input};
use std::hash::{Hash, Hasher};
use std::{collections::HashMap, hash::DefaultHasher, time::Instant};

fn solve(input: String) -> anyhow::Result<String> {
    let row_count = input.lines().count() + 4;
    let col_count = input.lines().next().unwrap().len() + 4;
    let mut grid: Array2<char> = Array2::from_elem((row_count, col_count), '#');
    let mut y = 2;
    let mut unknown: HashMap<(usize, usize), Vec<char>> = HashMap::new();
    for line in input.lines() {
        let mut x = 2;
        for b in line.chars() {
            grid[(y, x)] = b;
            if b == '.' {
                unknown.insert((y, x), vec!['|', '-', 'F', '7', 'L', 'J']);
            }
            x += 1;
        }
        y += 1;
    }
    let connects_left = ['-', '7', 'J'];
    let connects_right = ['-', 'F', 'L'];
    let connects_top = ['|', 'L', 'J'];
    let connects_bottom = ['|', 'F', '7'];
    let mut i = 0;
    println!("input\n{}", grid);
    while !unknown.is_empty() && i < 20000 {
        for y in 1..col_count {
            for x in 1..row_count {
                match grid[(y, x)] {
                    '|' => {
                        if let Some(top_unknown) = unknown.get_mut(&(y - 1, x)) {
                            top_unknown.retain(|x| connects_bottom.contains(x));
                        }
                        if let Some(left_unknown) = unknown.get_mut(&(y, x - 1)) {
                            left_unknown.retain(|x| !connects_right.contains(x));
                        }
                        if let Some(right_unknown) = unknown.get_mut(&(y, x + 1)) {
                            right_unknown.retain(|x| !connects_left.contains(x));
                        }
                        if let Some(bottom_unknown) = unknown.get_mut(&(y + 1, x)) {
                            bottom_unknown.retain(|x| connects_bottom.contains(x));
                        }
                    }
                    '-' => {
                        if let Some(top_unknown) = unknown.get_mut(&(y - 1, x)) {
                            top_unknown.retain(|x| !connects_bottom.contains(x));
                        }
                        if let Some(left_unknown) = unknown.get_mut(&(y, x - 1)) {
                            left_unknown.retain(|x| connects_right.contains(x));
                        }
                        if let Some(right_unknown) = unknown.get_mut(&(y, x + 1)) {
                            right_unknown.retain(|x| connects_left.contains(x));
                        }
                        if let Some(bottom_unknown) = unknown.get_mut(&(y + 1, x)) {
                            bottom_unknown.retain(|x| !connects_top.contains(x));
                        }
                    }
                    'F' => {
                        if let Some(top_unknown) = unknown.get_mut(&(y - 1, x)) {
                            top_unknown.retain(|x| !connects_bottom.contains(x));
                        }
                        if let Some(left_unknown) = unknown.get_mut(&(y, x - 1)) {
                            left_unknown.retain(|x| !connects_right.contains(x));
                        }
                        if let Some(right_unknown) = unknown.get_mut(&(y, x + 1)) {
                            right_unknown.retain(|x| connects_left.contains(x));
                        }
                        if let Some(bottom_unknown) = unknown.get_mut(&(y + 1, x)) {
                            bottom_unknown.retain(|x| connects_top.contains(x));
                        }
                    }
                    '7' => {
                        if let Some(top_unknown) = unknown.get_mut(&(y - 1, x)) {
                            top_unknown.retain(|x| !connects_bottom.contains(x));
                        }
                        if let Some(left_unknown) = unknown.get_mut(&(y, x - 1)) {
                            left_unknown.retain(|x| connects_right.contains(x));
                        }
                        if let Some(right_unknown) = unknown.get_mut(&(y, x + 1)) {
                            right_unknown.retain(|x| !connects_left.contains(x));
                        }
                        if let Some(bottom_unknown) = unknown.get_mut(&(y + 1, x)) {
                            bottom_unknown.retain(|x| connects_top.contains(x));
                        }
                    }
                    'L' => {
                        if let Some(top_unknown) = unknown.get_mut(&(y - 1, x)) {
                            top_unknown.retain(|x| connects_bottom.contains(x));
                        }
                        if let Some(left_unknown) = unknown.get_mut(&(y, x - 1)) {
                            left_unknown.retain(|x| !connects_right.contains(x));
                        }
                        if let Some(right_unknown) = unknown.get_mut(&(y, x + 1)) {
                            right_unknown.retain(|x| connects_left.contains(x));
                        }
                        if let Some(bottom_unknown) = unknown.get_mut(&(y + 1, x)) {
                            bottom_unknown.retain(|x| !connects_top.contains(x));
                        }
                    }
                    'J' => {
                        if let Some(top_unknown) = unknown.get_mut(&(y - 1, x)) {
                            top_unknown.retain(|x| connects_bottom.contains(x));
                        }
                        if let Some(left_unknown) = unknown.get_mut(&(y, x - 1)) {
                            left_unknown.retain(|x| connects_right.contains(x));
                        }
                        if let Some(right_unknown) = unknown.get_mut(&(y, x + 1)) {
                            right_unknown.retain(|x| !connects_left.contains(x));
                        }
                        if let Some(bottom_unknown) = unknown.get_mut(&(y + 1, x)) {
                            bottom_unknown.retain(|x| !connects_top.contains(x));
                        }
                    }
                    '#' => {
                        if let Some(top_unknown) = unknown.get_mut(&(y - 1, x)) {
                            top_unknown.retain(|x| !connects_bottom.contains(x));
                        }
                        if let Some(left_unknown) = unknown.get_mut(&(y, x - 1)) {
                            left_unknown.retain(|x| !connects_right.contains(x));
                        }
                        if let Some(right_unknown) = unknown.get_mut(&(y, x + 1)) {
                            right_unknown.retain(|x| !connects_left.contains(x));
                        }
                        if let Some(bottom_unknown) = unknown.get_mut(&(y + 1, x)) {
                            bottom_unknown.retain(|x| !connects_top.contains(x));
                        }
                    }
                    _ => {}
                }
                if let Some(only_option) = unknown
                    .get(&(y, x))
                    .and_then(|options| options.iter().exactly_one().ok().cloned())
                {
                    grid[(y, x)] = only_option;
                    unknown.remove(&(y, x));
                }
            }
        }
        i += 1;
    }
    println!("solved\n{}", grid);
    let mut total = 0;
    for ((mut y, mut x), c) in grid.indexed_iter() {
        y = y.saturating_sub(2);
        x = x.saturating_sub(2);
        let base = match c {
            '|' => 2,
            '-' => 3,
            'F' => 5,
            '7' => 7,
            'L' => 11,
            'J' => 13,
            _ => 0,
        };
        if base == 0 {
            continue;
        }
        total += base * (1 + y + x * 1000);
    }
    Ok(format!("{:?}", total))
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
                input: "...#..
......
F...F.
L..7..
......
...#..
",
                expected: "290521",
            },
            TestCase {
                input: "F-7
|#|
L-J
",
                expected: "50104",
            },
            TestCase {
                input: "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
",
                expected: "1853455",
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

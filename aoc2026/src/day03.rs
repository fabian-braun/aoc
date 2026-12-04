use crate::utils::{get_example, get_input};
use ndarray::{ArrayView, ShapeBuilder};
use std::time::Instant;

fn solve(input: String) -> anyhow::Result<String> {
    let y_len = input.lines().count();
    let x_len = input.lines().next().unwrap().len();
    let m = input.as_bytes();
    let a = ArrayView::from_shape((y_len, x_len).strides((x_len + 1, 1)), &m)?;
    let mut candidates = Vec::new();
    for y in 0..y_len {
        for x in 0..x_len {
            if a[(y, x)] == b'#' {
                candidates.push((y as i64, x as i64));
            }
        }
    }
    // println!("cs {:?}", candidates);
    let mut cnt = 0;
    for n0 in candidates.iter().copied() {
        let (n0_y, n0_x) = n0;
        // println!("eval node {:?}", n0);
        for (n1_y, n1_x) in candidates.iter().copied() {
            // let x = vec![(n0_y, n0_x), (n1_y, n1_x)];
            // println!("eval pair {:?}", x);
            if n1_y <= n0_y || n1_x < n0_x || (n1_y, n1_x) == n0 || (n1_y, n1_x) == n0 {
                continue;
            }
            let dx = n1_x - n0_x;
            let dy = n1_y - n0_y;
            let n2_x = n1_x - dy;
            let n2_y = n1_y + dx;
            let n3_x = n0_x - dy;
            let n3_y = n0_y + dx;
            // let x = vec![(n0_y, n0_x), (n1_y, n1_x), (n2_y, n2_x), (n3_y, n3_x)];
            // println!("test square {:?}", x);
            if candidates.contains(&(n2_y, n2_x)) && candidates.contains(&(n3_y, n3_x)) {
                cnt += 1;
            }
        }
    }

    Ok(cnt.to_string())
}

#[cfg(test)]
mod tests {
    use crate::day03::solve;

    #[test]
    fn test_samples() {
        struct TestCase {
            input: &'static str,
            expected: &'static str,
        }
        let tests = [
            TestCase {
                input: r##"#...#
.....
.....
.....
#...#
"##,
                expected: "1",
            },
            TestCase {
                input: r##".#...
....#
.....
#....
...#.
"##,
                expected: "1",
            },
            TestCase {
                input: r##"..#..
.....
#...#
.....
..#..
"##,
                expected: "1",
            },
            TestCase {
                input: r##"....#..
.......
#......
.......
......#
.......
..#....
"##,
                expected: "1",
            },
            TestCase {
                input: r##"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
"##,
                expected: "6",
            },
            TestCase {
                input: r##"..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
"##,
                expected: "6",
            },
            TestCase {
                input: r##"#.###
.##.#
##.##
.#.#.
.##.#
"##,
                expected: "5",
            },
            TestCase {
                input: r##"#######
#######
#######
#######
#######
#######
#######
"##,
                expected: "196",
            },
        ];
        let mut x = 0;
        for test in tests {
            let actual = solve(test.input.to_string());
            assert_eq!(test.expected, &actual.unwrap(), "sample {x} failed");
            x += 1;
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

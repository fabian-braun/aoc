use crate::utils::{get_example, get_input};
use itertools::Itertools;
use std::collections::HashMap;
use std::time::Instant;

const fn distances() -> [u64; 14642] {
    let mut dist = [0_u64; 14642];
    let r = b'r' as usize;
    let o = b'o' as usize;
    let y = b'y' as usize;
    let g = b'g' as usize;
    let b = b'b' as usize;
    let v = b'v' as usize;
    let nodes = [r, o, y, g, b, v];
    let mut i = 0_usize;
    while i < 6 {
        let mut j = 0_usize;
        while j < 6 {
            let d = if j == i {
                6
            } else if j > i {
                (j - i) as u64
            } else {
                ((6 - i) + j) as u64
            };
            dist[nodes[i] * 7 + nodes[j]] = d;
            j += 1;
        }
        i += 1;
    }
    dist
}

static D: [u64; 14642] = distances();

fn solve(input: String) -> anyhow::Result<String> {
    // we can map each char-pair in the input to a distance
    let mut input: HashMap<usize, usize> = input.chars().map(|c| c as usize).counts();
    let mut curr = b'r' as usize;
    let mut total_d = 0;
    while !input.is_empty() {
        let (max_d, &next) = input
            .keys()
            .map(|next| (D[curr * 7 + next], next))
            .max()
            .unwrap();
        total_d += max_d;
        if input[&next] < 2 {
            input.remove(&next);
        } else {
            *(input.get_mut(&next).unwrap()) -= 1;
        }
        curr = next;
    }

    Ok(total_d.to_string())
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

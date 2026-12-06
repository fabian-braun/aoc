use itertools::Itertools;
use ndarray::Array2;

use crate::utils::get_input;
use std::{
    collections::{HashMap, HashSet},
    time::Instant,
};

fn solve(input: String) -> anyhow::Result<String> {
    let mut g: HashMap<u64, HashSet<u64>> = HashMap::new();
    input.lines().for_each(|line| {
        let (node, neighs) = line.split_once('-').unwrap();
        let neighs: HashSet<u64> = neighs.split(',').map(|s| s.parse().unwrap()).collect();
        let entry = g.entry(node.parse().unwrap()).or_default();
        entry.extend(neighs.clone());
        for neigh in neighs {
            let entry = g.entry(neigh).or_default();
            entry.insert(node.parse().unwrap());
        }
    });
    eprintln!("node cnt: {:?}", g.len());
    let dim: usize = g.len().isqrt();
    let mut grid: Array2<u64> = Array2::zeros((dim, dim));
    let (&corner, neighs) = g.iter().find(|(_node, neighs)| neighs.len() == 2).unwrap();

    let mut inserted: HashSet<u64> = HashSet::new();
    inserted.insert(corner);

    grid[(0, 0)] = corner;
    neighs
        .iter()
        .zip([(1_usize, 0_usize), (0_usize, 1_usize)].into_iter())
        .for_each(|(neigh, pos)| {
            grid[pos] = *neigh;
            inserted.insert(*neigh);
        });

    for y in 0..dim - 1 {
        for x in 1..dim {
            // X X
            // X ?
            let l_n: HashSet<u64> = &g[&grid[(y + 1, x - 1)]] - &inserted;
            let t_n: HashSet<u64> = &g[&grid[(y, x)]] - &inserted;
            let q: HashSet<u64> = &l_n & &t_n;
            if let Some(val) = q.into_iter().next() {
                grid[(y + 1, x)] = val;
                inserted.insert(val);
            }
            if x == dim - 1 {
                continue;
            }
            // X X ?
            // X X
            let l_n: HashSet<u64> = &g[&grid[(y, x)]] - &inserted;
            let bl_n2: HashSet<u64> = g[&grid[(y + 1, x)]]
                .iter()
                .copied()
                .flat_map(|x| g[&x].iter().copied())
                .filter(|x| !inserted.contains(&x))
                .collect();
            let q: HashSet<u64> = &l_n & &bl_n2;
            if let Some(val) = q.into_iter().next() {
                grid[(y, x + 1)] = val;
                inserted.insert(val);
            }
        }
        // X X X ...
        // X X X ...
        // ?
        let t_n: HashSet<u64> = &g[&grid[(y + 1, 0)]] - &inserted;
        let tr_n2: HashSet<u64> = g[&grid[(y + 1, 1)]]
            .iter()
            .copied()
            .flat_map(|x| g[&x].iter().copied())
            .filter(|x| !inserted.contains(&x))
            .collect();
        let q: HashSet<u64> = &t_n & &tr_n2;
        if let Some(val) = q.into_iter().next() {
            grid[(y + 2, 0)] = val;
            inserted.insert(val);
        }
    }
    let mut x1 = (0i64, 0i64);
    let mut x2 = (0i64, 0i64);
    let mut x3 = (0i64, 0i64);
    let mut z = (0i64, 0i64);

    grid.indexed_iter().for_each(|(idx, num)| match *num {
        1 => x1 = (idx.0 as i64, idx.1 as i64),
        2 => x2 = (idx.0 as i64, idx.1 as i64),
        3 => x3 = (idx.0 as i64, idx.1 as i64),
        2026 => z = (idx.0 as i64, idx.1 as i64),
        _ => (),
    });
    let ms = [
        ((1, 0), (0, 1)),
        ((-1, 0), (0, 1)),
        ((1, 0), (0, -1)),
        ((-1, 0), (0, -1)),
        ((0, 1), (1, 0)),
        ((0, -1), (1, 0)),
        ((0, 1), (-1, 0)),
        ((0, -1), (-1, 0)),
    ];

    let x1_p = (47i64, 30i64);
    let x2_p = (29i64, 59i64);
    let x3_p = (56i64, 35i64);
    let m = ms
        .into_iter()
        .filter(move |m| {
            mul(m, sub(x2, x1)) == sub(x2_p, x1_p) && mul(m, sub(x3, x1)) == sub(x3_p, x1_p)
        })
        .exactly_one()?;
    let z_p = add(mul(&m, sub(z, x1)), x1_p);

    Ok(format!("{:?}", z_p))
}

fn sub(a: (i64, i64), b: (i64, i64)) -> (i64, i64) {
    (a.0 - b.0, a.1 - b.1)
}
fn add(a: (i64, i64), b: (i64, i64)) -> (i64, i64) {
    (a.0 + b.0, a.1 + b.1)
}
fn mul(m: &((i64, i64), (i64, i64)), x: (i64, i64)) -> (i64, i64) {
    (m.0.0 * x.0 + m.0.1 * x.1, m.1.0 * x.0 + m.1.1 * x.1)
}

pub(crate) fn run() {
    let day = day();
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

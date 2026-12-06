use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs::File,
    io::{BufWriter, Write},
};

use indicatif::{ProgressBar, ProgressStyle};
use itertools::Itertools;
use rayon::range;

#[cfg(debug_assertions)]
const fn get_file() -> &'static str {
    include_str!("../input2.txt")
}

#[cfg(not(debug_assertions))]
const fn get_file() -> &'static str {
    include_str!("../input.txt")
}

fn main() {
    const FILE: &str = get_file();
    println!("Part 1: {}", part_1(FILE));
    println!("Part 2: {}", part_2(FILE));
}

fn part_1(file: &str) -> usize {
    let coords: Vec<(isize, isize)> = file
        .lines()
        .map(|l| {
            let mut split = l.split(',');
            (
                split.next().unwrap().parse().unwrap(),
                split.next().unwrap().parse().unwrap(),
            )
        })
        .collect();

    let mut max = 0;

    for i in 0..coords.len() {
        for j in i..coords.len() {
            let area = ((coords[i].0 - coords[j].0).unsigned_abs() + 1)
                * ((coords[i].1 - coords[j].1).unsigned_abs() + 1);
            max = max.max(area);
        }
    }

    max
}

fn part_2(file: &str) -> usize {
    let mut walls: HashSet<(usize, usize)> = HashSet::new();
    let mut verticals: HashSet<(usize, usize)> = HashSet::new();
    let coords: Vec<(usize, usize)> = file
        .lines()
        .map(|l| {
            let mut split = l.split(',');
            (
                split.next().unwrap().parse().unwrap(),
                split.next().unwrap().parse().unwrap(),
            )
        })
        .collect();

    let (min_x, min_y, max_x, max_y) = coords.iter().copied().fold(
        (100000, 100000, 0, 0),
        |(min_x, min_y, max_x, max_y), (x, y)| {
            (min_x.min(x), min_y.min(y), max_x.max(x), max_y.max(y))
        },
    );

    coords
        .iter()
        .copied()
        .circular_tuple_windows::<((usize, usize), (usize, usize))>()
        .for_each(|(a, b)| {
            if a.0 == b.0 {
                let max = a.1.max(b.1) + 1;
                let min = a.1.min(b.1);
                for s in min..max {
                    verticals.insert((a.0, s));
                    walls.insert((a.0, s));
                }
            } else {
                let max = a.0.max(b.0) + 1;
                let min = a.0.min(b.0);
                for s in min..max {
                    walls.insert((s, a.1));
                }
            }
        });

    let mut verts_by_y: Vec<Vec<usize>> = vec![Vec::new(); max_y + 1];
    for &(x, y) in &verticals {
        verts_by_y[y].push(x);
    }
    for row in &mut verts_by_y {
        row.sort_unstable();
    }

    let mut mid_ranges: Vec<Vec<(usize, usize)>> = vec![Vec::new(); max_y];

    for y in min_y..max_y {
        let row = &verts_by_y[y];
        let next_row = &verts_by_y[y + 1];

        if row.is_empty() || next_row.is_empty() {
            continue;
        }

        let mut xs: Vec<usize> = Vec::new();
        let (mut i, mut j) = (0usize, 0usize);

        while i < row.len() && j < next_row.len() {
            if row[i] < next_row[j] {
                i += 1;
            } else if row[i] > next_row[j] {
                j += 1;
            } else {
                xs.push(row[i]);
                i += 1;
                j += 1;
            }
        }

        if xs.len() < 2 {
            continue;
        }

        let mut ranges_for_midline: Vec<(usize, usize)> = Vec::new();
        let mut k = 0;
        while k + 1 < xs.len() {
            let left = xs[k];
            let right = xs[k + 1];

            if right >= left {
                ranges_for_midline.push((left, right));
            }

            k += 2;
        }

        if !ranges_for_midline.is_empty() {
            ranges_for_midline.sort_unstable_by_key(|r| r.0);
            mid_ranges[y] = ranges_for_midline;
        }
    }

    let mut ranges: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();

    for y in min_y..=max_y {
        let mut all: Vec<(usize, usize)> = Vec::new();

        if y > 0 && (y - 1) < mid_ranges.len() {
            all.extend_from_slice(&mid_ranges[y - 1]);
        }
        if y < mid_ranges.len() {
            all.extend_from_slice(&mid_ranges[y]);
        }

        if all.is_empty() {
            continue;
        }

        all.sort_unstable_by_key(|r| r.0);

        let mut merged: Vec<(usize, usize)> = Vec::new();
        let mut cur = all[0];

        for &(s, e) in &all[1..] {
            if s <= cur.1 + 1 {
                // overlap or touch -> merge
                cur.1 = cur.1.max(e);
            } else {
                merged.push(cur);
                cur = (s, e);
            }
        }
        merged.push(cur);

        if !merged.is_empty() {
            ranges.insert(y, merged);
        }
    }

    for y in 0..8 {
        let ranges = ranges.get(&y);
        if ranges.is_none() {
            println!("{}", vec!["."; 14].join(""));
            continue;
        }
        let ranges = ranges.unwrap();
        for x in 0..14 {
            if ranges.iter().any(|r| r.0 <= x && r.1 >= x) {
                print!("#");
            } else {
                print!(".");
            }
        }
        println!()
    }

    let mut pairs: Vec<(usize, usize, usize)> = Vec::new();

    for i in 0..coords.len() {
        for j in i + 1..coords.len() {
            let a = coords[i];
            let b = coords[j];

            let max_x = a.0.max(b.0);
            let min_x = a.0.min(b.0);
            let max_y = a.1.max(b.1);
            let min_y = a.1.min(b.1);

            let area = ((max_x - min_x) + 1) * ((max_y - min_y) + 1);

            pairs.push((i, j, area));
        }
    }

    pairs.sort_unstable_by(|a, b| b.2.cmp(&a.2));

    let mut max = 0;

    'outer: for &(i, j, area) in pairs.iter() {
        if area <= max {
            break;
        }

        let a = coords[i];
        let b = coords[j];

        let start_x = a.0.min(b.0);
        let end_x = a.0.max(b.0);
        let start_y = a.1.min(b.1);
        let end_y = a.1.max(b.1);

        for y in start_y..=end_y {
            let y_ranges = match ranges.get(&y) {
                Some(r) => r,
                None => continue 'outer,
            };

            let mut ok_row = false;

            for &(row_start, row_end) in y_ranges {
                if row_start > start_x {
                    break;
                }
                if row_end >= end_x {
                    ok_row = true;
                    break;
                }
            }

            if !ok_row {
                continue 'outer;
            }
        }

        max = area;
        break 'outer;
    }

    max
}

fn get_char(
    c: &(usize, usize),
    known_inside: &HashSet<(usize, usize)>,
    walls: &HashSet<(usize, usize)>,
    roofs: &HashSet<(usize, usize)>,
) -> char {
    if walls.contains(c) && roofs.contains(c) {
        '+'
    } else if walls.contains(c) {
        '|'
    } else if roofs.contains(c) {
        '-'
    } else if known_inside.contains(c) {
        '#'
    } else {
        '.'
    }
}

mod test {
    use super::*;
}

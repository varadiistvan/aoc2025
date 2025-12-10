use std::collections::{HashMap, HashSet, VecDeque};

use itertools::Itertools;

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

fn fill(known_inside: &mut HashMap<(usize, usize), bool>) -> bool {
    let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
    while !queue.is_empty() {
        let coords = queue.pop_front().unwrap();
        let cur_val = discovered.get(&coords);

        if cur_val.is_none() {
            discovered.insert(coords, true);
            for i in [-1isize, 1isize] {
                for j in [-1isize, 1isize] {
                    let x = coords.0.checked_add_signed(i);
                    let y = coords.1.checked_add_signed(j);
                    if (x.is_none() || y.is_none())
                        || (x.unwrap() > 100000 || y.unwrap() > 100000)
                        || discovered.get(&(x.unwrap(), y.unwrap())).is_some()
                    {
                        return false;
                    }
                    queue.push_back((x.unwrap(), y.unwrap()));
                }
            }
        }
    }

    false

    // todo!()
}

fn part_2(file: &str) -> usize {
    let mut known_inside: HashMap<(usize, usize), bool> = HashMap::new();
    let coords: Vec<(isize, isize)> = file
        .lines()
        .map(|l| {
            let mut split = l.split(',');
            (
                split.next().unwrap().parse().unwrap(),
                split.next().unwrap().parse().unwrap(),
            )
        })
        .tuple_windows::<((usize, usize), (usize, usize))>()
        .map(|(a, b)| {
            if a.0 == b.0 {
                let max = a.1.max(b.1) + 1;
                let min = a.1.min(b.1);
                for s in min..max {
                    known_inside.entry((a.0, s)).or_insert(false);
                }
            } else {
                let max = a.0.max(b.0) + 1;
                let min = a.0.min(b.0);
                for s in min..max {
                    known_inside.entry((s, a.1)).or_insert(false);
                }
            }

            (a, b)
        })
        .flat_map(|(a, b)| [(a.0 as isize, a.1 as isize), (b.0 as isize, b.1 as isize)])
        .dedup()
        .collect();

    let mut to_be_filled = VecDeque::new();
    to_be_filled.push_back((0, 0));
    fill(&mut known_inside, &mut to_be_filled);

    dbg!(known_inside.get(&(0, 0)));
    let bruh = coords[0];
    dbg!(known_inside.get(&(bruh.0 as usize, bruh.1 as usize)));

    // let mut max = 0;
    //
    // for i in 0..coords.len() {
    //     for j in i + 1..coords.len() {
    //         let area = ((coords[i].0 - coords[j].0).unsigned_abs() + 1)
    //             * ((coords[i].1 - coords[j].1).unsigned_abs() + 1);
    //         max = max.max(area);
    //     }
    // }
    //
    // max
    todo!()
}

mod test {
    use super::*;
}

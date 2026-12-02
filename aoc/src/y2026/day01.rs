use std::{
    collections::HashMap,
    io::{BufRead, BufReader, Read},
};

use crate::Aoc;

fn parse(buf: &mut dyn Read) -> Vec<u32> {
    let buf_read = BufReader::new(buf);
    buf_read
        .lines()
        .map_while(|line| {
            let line = line.ok()?;
            line.parse().ok()
        })
        .collect()
}

fn part1(buf: &mut dyn Read) {
    let ids = parse(buf);
    let mut id_counts: HashMap<u32, u32> = HashMap::new();
    for id in ids {
        id_counts.entry(id).and_modify(|val| *val += 1).or_insert(1);
    }
    let mut id_counts: Vec<(_, _)> = id_counts.into_iter().collect();
    id_counts.sort_by_key(|(_, count)| *count);
    id_counts.reverse();
    let result: u32 = id_counts.iter().take(3).map(|(id, _)| id).product();
    println!("Part 1: {}", result);
}

fn part2(buf: &mut dyn Read) {
        let ids = parse(buf);
    let mut id_counts: HashMap<u32, u32> = HashMap::new();
    for id in ids {
        id_counts.entry(id).and_modify(|val| *val += 1).or_insert(1);
    }
    let mut id_counts: Vec<(_, _)> = id_counts.into_iter().collect();
    id_counts.sort_by_key(|(_, count)| *count);
    let result: u32 = id_counts.iter().take(3).map(|(id, _)| id).product();
    println!("Part 2: {}", result);
}

inventory::submit!(Aoc::new(2026, 1, part1, part2,));

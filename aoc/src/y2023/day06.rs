use std::io::{BufRead, BufReader, Read};

use crate::Aoc;

fn parse(buf: &mut dyn Read) -> Option<(Vec<u32>, Vec<u32>)> {
    let reader = BufReader::new(buf);
    let mut lines = reader.lines();
    let times: Vec<u32> = lines
        .next()?
        .ok()?
        .strip_prefix("Time:")?
        .trim()
        .split_whitespace()
        .map(|v| v.parse::<u32>().ok())
        .collect::<Option<_>>()?;
    let distances: Vec<u32> = lines
        .next()?
        .ok()?
        .strip_prefix("Distance:")?
        .trim()
        .split_whitespace()
        .map(|v| v.parse::<u32>().ok())
        .collect::<Option<_>>()?;

    Some((times, distances))
}

fn will_win(race_time: u32, race_distance: u32, hold_time: u32) -> bool {
    (race_time - hold_time) * hold_time > race_distance
}

fn part1(buf: &mut dyn Read) {
    let (times, distances) = parse(buf).unwrap();
    let result: usize = times
        .into_iter()
        .zip(distances.into_iter())
        .map(|(race_time, race_distance)| {
            (0..race_time)
                .filter(|hold_time| will_win(race_time, race_distance, *hold_time))
                .count()
        })
        .product();
    println!("Part 1: {}", result);
}

fn part2(buf: &mut dyn Read) {
    let (times, distances) = parse(buf).unwrap();
    // Combine the times and distances
    let race_time: u64 = times
        .iter()
        .map(|v| v.to_string())
        .collect::<String>()
        .parse()
        .unwrap();
    let race_distance: u64 = distances
        .iter()
        .map(|v| v.to_string())
        .collect::<String>()
        .parse()
        .unwrap();

    // Distance travelled is equal to
    // (race_time - hold_time) * hold_time
    // Can be rearranged to polynomial
    // -ht^2 + rt * ht - race_distance >= 0

    // Therefore, with polynomial equation, says the two 0 points are
    // (-rt +/- sqrt(rt^2 - 4 * -1 * -rd)) / (2 * -1)
    // Using floats loses precision. I don't 100% trust this works in all cases, but it works for this case
    let rt = race_time as i128;
    let rd = race_distance as i128;
    let ht_a = (-rt + (rt.pow(2) - 4 * rd).isqrt()) / -2;
    let ht_b = (-rt - (rt.pow(2) - 4 * rd).isqrt()) / -2;
    let result = (ht_b - ht_a).abs() as usize;

    println!("Part 2: {}", result);
}

inventory::submit!(Aoc::new(2023, 6, part1, part2,));

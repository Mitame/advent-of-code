use std::{
    collections::HashMap,
    io::{BufRead, BufReader, Read},
    range::Range,
};

use crate::Aoc;

struct MappingRange {
    source_range: Range<u32>,
    target_start: u32,
}
impl MappingRange {
    fn map(&self, i: u32) -> Option<u32> {
        if self.source_range.contains(&i) {
            Some(self.target_start + i - self.source_range.start)
        } else {
            None
        }
    }
}

struct StupidMap(Vec<MappingRange>);

impl StupidMap {
    fn map(&self, i: u32) -> u32 {
        self.0
            .iter()
            .filter_map(|range| range.map(i))
            .next()
            .unwrap_or(i)
    }
}

struct Input {
    seeds: Vec<u32>,
    maps_sequence: Vec<StupidMap>,
}

fn parse(buf: &mut dyn Read) -> Option<Input> {
    let mut buf_string = String::new();
    buf.read_to_string(&mut buf_string).unwrap();

    let mut sections = buf_string.split("\n\n");
    let seeds = parse_seeds(sections.next()?)?;

    let mut maps: HashMap<String, StupidMap> = sections
        .map(|map_str| parse_map(&mut map_str.lines()))
        .collect::<Option<_>>()?;

    let maps_sequence: Vec<_> = [
        "seed-to-soil",
        "soil-to-fertilizer",
        "fertilizer-to-water",
        "water-to-light",
        "light-to-temperature",
        "temperature-to-humidity",
        "humidity-to-location",
    ]
    .iter()
    .map(|name| maps.remove(*name))
    .collect::<Option<_>>()?;

    Some(Input {
        seeds,
        maps_sequence,
    })
}

fn parse_seeds(seeds_str: &str) -> Option<Vec<u32>> {
    seeds_str
        .strip_prefix("seeds: ")?
        .split(' ')
        .map(|v| v.parse().ok())
        .collect()
}

fn parse_map(lines: &mut dyn Iterator<Item = &str>) -> Option<(String, StupidMap)> {
    // Parse map name
    let name = lines.next()?.strip_suffix(" map:")?;
    let ranges = lines.map_while(|line| {
        let mut numbers = line.splitn(3, ' ').map_while(|v| v.parse::<u32>().ok());
        let numbers = [numbers.next()?, numbers.next()?, numbers.next()?];

        Some(MappingRange {
            source_range: (numbers[1]..(numbers[1] + numbers[2])).into(),
            target_start: numbers[0],
        })
    });
    Some((name.to_string(), StupidMap(ranges.collect())))
}

fn part1(buf: &mut dyn Read) {
    let input = parse(buf).unwrap();
    let locations = input.seeds.iter().map(|seed| {
        input
            .maps_sequence
            .iter()
            .fold(*seed, |value, mapping| mapping.map(value))
    });
    let result = locations.min().unwrap();
    println!("Part 1: {}", result)
}

fn part2(buf: &mut dyn Read) {
    let input = parse(buf).unwrap();
    let seed_ranges = input
        .seeds
        .chunks_exact(2)
        .map(|seed_range| seed_range[0]..(seed_range[0] + seed_range[1]));
    dbg!(seed_ranges.clone().map(|range| range.len()).sum::<usize>());
    // This takes about 2 minutes, which is kinda slow, but I can also wait that long :P
    // (also vaguely suggests the mapping process is around 200 instructions)
    let locations = seed_ranges.flatten().map(|seed| {
        input
            .maps_sequence
            .iter()
            .fold(seed, |value, mapping| mapping.map(value))
    });
    let result = locations.min().unwrap();
    println!("Part 2: {}", result)
}

inventory::submit!(Aoc::new(2023, 5, part1, part2,));

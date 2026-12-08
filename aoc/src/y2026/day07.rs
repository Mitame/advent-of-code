use std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt::Display,
    io::{BufRead, BufReader, Read},
};

use grid::{Location, Offset};

use crate::Aoc;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Description {
    Absolute(Location),
    Offset { source: String, offset: Offset },
    Between(String, String),

    // Additional derivable descriptions
    Midpoint(String, String, bool),
}

impl Description {
    fn parse_location_description(line: &str) -> Option<(String, Description)> {
        // Extract location name
        let (location, description) = line.split_once(" is ")?;
        if let Some(coordinates_str) = description.strip_prefix("at ") {
            let (x_str, y_str) = coordinates_str.split_once(',')?;
            let x = x_str.parse().ok()?;
            let y = y_str.parse().ok()?;
            Some((
                location.to_string(),
                Description::Absolute(Location { x, y }),
            ))
        } else if let Some((offset_str, source_location)) = description.split_once(" from ") {
            let (x_str, y_str) = offset_str.split_once(',')?;
            let x = x_str.trim_prefix('+').parse().ok()?;
            let y = y_str.trim_prefix('+').parse().ok()?;

            Some((
                location.to_string(),
                Description::Offset {
                    source: source_location.to_string(),
                    offset: Offset { x, y },
                },
            ))
        } else if let Some(locations_str) = description.strip_prefix("between ") {
            let (location_a, location_b) = locations_str.split_once(" and ")?;
            Some((
                location.to_string(),
                Description::Between(location_a.to_string(), location_b.to_string()),
            ))
        } else {
            None
        }
    }

    fn get_location(&self, locations: &HashMap<String, Description>) -> Option<Location> {
        match self {
            Description::Absolute(location) => Some(location.clone()),
            Description::Offset { source, offset } => {
                Some(&locations.get(source)?.get_location(locations)? + offset)
            }
            Description::Between(a, b) => {
                let location_a = locations.get(a)?.get_location(locations)?;
                let location_b = locations.get(b)?.get_location(locations)?;

                let diff = &location_b - &location_a;
                if diff.x % 2 != 0 || diff.y % 2 != 0 {
                    return None;
                }

                Some(
                    &location_a
                        + &Offset {
                            x: diff.x / 2,
                            y: diff.y / 2,
                        },
                )
            }
            Description::Midpoint(a, mid, _) => {
                let location_a = locations.get(a)?.get_location(locations)?;
                let location_mid = locations.get(mid)?.get_location(locations)?;

                let diff = &location_a - &location_mid;
                Some(&location_a + &diff)
            }
        }
    }

    fn get_location_from_facts(
        location_facts: &HashSet<Description>,
        all_facts: &HashMap<String, HashSet<Description>>,
        visited_locations: &HashSet<&str>,
    ) -> Option<Location> {
        let mut new_visited_locations = visited_locations.clone();
        let mut locations: Vec<_> = location_facts
            .iter()
            .filter_map(|description| match description {
                Description::Absolute(location) => Some(location.clone()),
                Description::Offset { source, offset } => {
                    if !new_visited_locations.insert(source) {
                        return None;
                    }
                    Some(
                        &Self::get_location_from_facts(
                            all_facts.get(source)?,
                            all_facts,
                            &new_visited_locations,
                        )? + offset,
                    )
                }
                Description::Between(a, b) => {
                    if !new_visited_locations.insert(a) || !new_visited_locations.insert(b) {
                        return None;
                    }
                    let location_a = Self::get_location_from_facts(
                        all_facts.get(a)?,
                        all_facts,
                        &new_visited_locations,
                    )?;
                    let location_b = Self::get_location_from_facts(
                        all_facts.get(b)?,
                        all_facts,
                        &new_visited_locations,
                    )?;

                    let diff = &location_b - &location_a;

                    Some(
                        &location_a
                            + &Offset {
                                x: diff.x / 2,
                                y: diff.y / 2,
                            },
                    )
                }
                Description::Midpoint(a, mid, is_a) => {
                    if !new_visited_locations.insert(a) || !new_visited_locations.insert(mid) {
                        return None;
                    }
                    let location_mid = Self::get_location_from_facts(
                        all_facts.get(mid)?,
                        all_facts,
                        &new_visited_locations,
                    )?;
                    let location_a = Self::get_location_from_facts(
                        all_facts.get(a)?,
                        all_facts,
                        &new_visited_locations,
                    );

                    let location_a = if let Some(location_a) = location_a {
                        location_a
                    } else {
                        return None;
                    };

                    let diff = &location_a - &location_mid;
                    Some(&location_mid - &diff)
                }
            })
            .collect();

        let Some(location) = locations.pop() else {
            return None;
        };

        if locations
            .iter()
            .all(|derived_location| derived_location == &location)
        {
            Some(location)
        } else {
            dbg!(location_facts);
            panic!("The facts conflicted: {:?} vs {:?}", location, locations);
            // Try continuing anyway
            Some(location)
        }
    }

    fn derive_facts(&self, self_name: &str) -> HashSet<(String, Description)> {
        match self {
            Description::Absolute(_) => HashSet::new(),
            Description::Offset { source, offset } => [(
                source.to_string(),
                Description::Offset {
                    source: self_name.to_string(),
                    offset: -offset,
                },
            )]
            .into(),
            Description::Between(a, b) => [
                (
                    b.to_string(),
                    Description::Midpoint(a.to_string(), self_name.to_string(), true),
                ),
                (
                    a.to_string(),
                    Description::Midpoint(b.to_string(), self_name.to_string(), false),
                ),
            ]
            .into(),
            Description::Midpoint(a, mid, is_a) => {
                if *is_a {
                    [(
                        mid.to_string(),
                        Description::Between(a.to_string(), self_name.to_string()),
                    )]
                    .into()
                } else {
                    [].into()
                }
            }
        }
    }
}

impl Display for Description {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Description::Absolute(location) => write!(f, "is at {},{}", location.x, location.y),
            Description::Offset { source, offset } => {
                write!(f, "is {},{} from {}", offset.x, offset.y, source)
            }
            Description::Between(a, b) => write!(f, "is between {a} and {b}"),
            Description::Midpoint(a, mid, _) => write!(f, "is opposite {a} relative to {mid}"),
        }
    }
}

fn parse(buf: &mut dyn Read) -> impl Iterator<Item = Option<(String, Description)>> + use<'_> {
    let buf_read = BufReader::new(buf);
    buf_read.lines().map(|line| {
        let line = line.ok()?;
        Description::parse_location_description(&line)
    })
}

fn part1(buf: &mut dyn Read) {
    let location_descriptions: HashMap<_, _> = parse(buf).collect::<Option<_>>().unwrap();

    let shovel_location = location_descriptions
        .get("SHOVEL")
        .unwrap()
        .get_location(&location_descriptions)
        .unwrap();
    println!("Part 1: {},{}", shovel_location.x, shovel_location.y);
}

fn part2(buf: &mut dyn Read) {
    let mut all_facts: HashMap<String, HashSet<Description>> = HashMap::new();
    for (location, fact) in parse(buf).flatten() {
        all_facts.entry(location).or_default().insert(fact);
    }

    loop {
        let mut additional_facts: HashMap<String, HashSet<Description>> = HashMap::new();

        let mut new_facts_count: usize = 0;

        for (location, facts) in all_facts.iter() {
            for (new_location, new_fact) in facts
                .iter()
                .flat_map(|fact| fact.derive_facts(location.as_str()))
            {
                additional_facts
                    .entry(new_location)
                    .or_default()
                    .insert(new_fact);
            }

            for (location_b, offset_a) in facts.iter().filter_map(|fact| match fact {
                Description::Offset { source, offset } => Some((source, offset)),
                _ => None,
            }) {
                let facts_b = all_facts.get(location_b);
                let offsets = facts_b
                    .iter()
                    .copied()
                    .flatten()
                    .filter_map(|fact| match fact {
                        Description::Offset { source, offset } => Some((source, offset)),
                        _ => None,
                    });

                for (location_c, offset_b) in offsets {
                    if location == location_c {
                        continue;
                    }

                    additional_facts
                        .entry(location.clone())
                        .or_default()
                        .insert(Description::Offset {
                            source: location_c.clone(),
                            offset: offset_a + offset_b,
                        });
                }

                let betweens = facts_b
                    .iter()
                    .copied()
                    .flatten()
                    .filter_map(|fact| match fact {
                        Description::Between(a, b) => Some((a, b)),
                        _ => None,
                    });

                for (a, c) in betweens {
                    if a == location || c == location {
                        dbg!("IT HAPPENED");
                    }
                    if a == location {
                        additional_facts.entry(c.clone()).or_default().insert(
                            Description::Offset {
                                source: location_b.clone(),
                                offset: offset_a.clone(),
                            },
                        );
                    } else if c == location {
                        additional_facts.entry(a.clone()).or_default().insert(
                            Description::Offset {
                                source: location_b.clone(),
                                offset: -offset_a,
                            },
                        );
                    }
                }
            }
        }

        for (location, new_facts) in additional_facts {
            let facts = all_facts.entry(location).or_default();
            for fact in new_facts {
                if facts.insert(fact) {
                    new_facts_count += 1;
                }
            }
        }

        eprintln!("{new_facts_count} new facts found");
        if new_facts_count == 0 {
            break;
        }
    }

    let mut locations: HashSet<String> = [].into();
    let mut new_locations: VecDeque<String> = ["X".to_string()].into();
    while let Some(location) = new_locations.pop_front() {
        for fact in all_facts.get(&location).unwrap() {
            let referenced_locations = match fact {
                Description::Absolute(_) => vec![],
                Description::Offset { source, offset: _ } => vec![source],
                Description::Between(a, b) => vec![a, b],
                Description::Midpoint(a, b, _) => vec![a, b],
            };
            for new_location in referenced_locations {
                if locations.insert(new_location.clone()) {
                    new_locations.push_back(new_location.clone());
                }
            }
        }
    }

    // let mut locations: Vec<_> = locations.into_iter().collect();
    // locations.sort();

    // for location in locations {
    //     for fact in all_facts.get(&location).unwrap() {
    //         eprintln!("{location} {fact}");
    //     }
    // }

    let x_location = Description::get_location_from_facts(
        all_facts.get("X").unwrap(),
        &all_facts,
        &HashSet::new(),
    );

    println!("Part 2: {:?}", x_location);
}

inventory::submit!(Aoc::new(2026, 7, part1, part2,));

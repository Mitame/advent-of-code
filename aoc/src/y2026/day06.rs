use std::{
    collections::{HashMap, HashSet, VecDeque},
    io::{BufRead, BufReader, Read},
};

use grid::Location;

use crate::Aoc;

fn parse(buf: &mut dyn Read) -> Option<Vec<(u32, Vec<u32>)>> {
    let buf_read = BufReader::new(buf);
    buf_read
        .lines()
        .map(|line| {
            let line = line.ok()?;
            let (source, targets) = line.split_once('-')?;
            let source: u32 = source.parse().ok()?;
            let targets: Vec<u32> = targets
                .split(',')
                .map(|v| v.parse().ok())
                .collect::<Option<_>>()?;

            Some((source, targets))
        })
        .collect::<Option<_>>()
}

fn part1(buf: &mut dyn Read) {
    let edges = parse(buf).unwrap();
    let mut connections: HashMap<u32, HashSet<u32>> = HashMap::new();

    for (source, targets) in edges {
        for target in targets {
            connections.entry(source).or_default().insert(target);
            connections.entry(target).or_default().insert(source);
        }
    }

    let mut distances: HashMap<u32, usize> = HashMap::new();
    let mut queue: VecDeque<u32> = VecDeque::new();
    for (node, node_connections) in &connections {
        if node_connections.len() == 2 {
            queue.push_back(*node);
            distances.insert(*node, 0);
        }
    }

    while let Some(node) = queue.pop_front() {
        let new_distance = distances.get(&node).unwrap() + 1;
        for target in connections.get(&node).unwrap() {
            // I thought .insert wouldn't insert if the key was already present. Apparently not :P
            if distances.contains_key(target) {
                continue;
            }
            if distances.insert(*target, new_distance).is_none() {
                queue.push_back(*target);
            }
        }
    }

    let furthest_from_corners = distances
        .into_iter()
        .max_by_key(|(_node, distance)| *distance)
        .map(|(node, _distance)| node)
        .unwrap();

    println!("Part 1: {}", furthest_from_corners);
}

fn part2(buf: &mut dyn Read) {
    let edges = parse(buf).unwrap();
    let mut connections: HashMap<u32, HashSet<u32>> = HashMap::new();

    for (source, targets) in edges {
        for target in targets {
            connections.entry(source).or_default().insert(target);
            connections.entry(target).or_default().insert(source);
        }
    }

    // Find all the origins
    let origins = connections
        .iter()
        .filter_map(|(node, node_connections)| (node_connections.len() == 2).then_some(node));

    // Find all the corners (origins with the first x and y positions)
    // Each origin has 2 corners, as the x and y could be reversed
    let corners = origins.flat_map(|origin| {
        let mut edges = connections.get(origin).unwrap().iter();
        let edge_a = edges.next().unwrap();
        let edge_b = edges.next().unwrap();

        [(origin, edge_a, edge_b), (origin, edge_b, edge_a)]
    });

    for (origin, initial_x, initial_y) in corners {
        // Build whole edges
        let mut edge_x = vec![origin, initial_x];
        let mut edge_y = vec![origin, initial_y];
        while connections.get(edge_x.last().unwrap()).unwrap().len() != 2 {
            let next_edge = connections
                .get(edge_x.last().unwrap())
                .unwrap()
                .iter()
                .filter(|edge| connections.get(edge).unwrap().len() != 4 && !edge_x.contains(&edge))
                .next()
                .unwrap();
            edge_x.push(next_edge)
        }
        while connections.get(edge_y.last().unwrap()).unwrap().len() != 2 {
            let next_edge = connections
                .get(edge_y.last().unwrap())
                .unwrap()
                .iter()
                .filter(|edge| connections.get(edge).unwrap().len() != 4 && !edge_y.contains(&edge))
                .next()
                .unwrap();
            edge_y.push(next_edge)
        }

        // Check if we got the orientation correct
        let c1 = find_coordinates(&connections, &edge_x, &edge_y, &1);
        let c2 = find_coordinates(&connections, &edge_x, &edge_y, &2);
        let c3 = find_coordinates(&connections, &edge_x, &edge_y, &3);
        let c2026 = find_coordinates(&connections, &edge_x, &edge_y, &2026);

        let target_c1 = Location { x: 47, y: 30 };
        let target_c2 = Location { x: 29, y: 59 };
        let target_c3 = Location { x: 56, y: 35 };

        let offset = &target_c1 - &c1;
        if &c2 + &offset == target_c2 && &c3 + &offset == target_c3 {
            let target_c2026 = &c2026 + &offset;
            println!("Part 2: {},{}", target_c2026.x, target_c2026.y);
            break;
        }
    }
}

fn find_coordinates(
    connections: &HashMap<u32, HashSet<u32>>,
    edge_x: &[&u32],
    edge_y: &[&u32],
    node: &u32,
) -> Location {
    let closest_x = find_closest(connections, edge_x, node);
    let closest_y = find_closest(connections, edge_y, node);
    let x = edge_x
        .into_iter()
        .enumerate()
        .find_map(|(i, v)| (**v == closest_x).then_some(i))
        .unwrap();
    let y = edge_y
        .into_iter()
        .enumerate()
        .find_map(|(i, v)| (**v == closest_y).then_some(i))
        .unwrap();
    Location { x, y }
}

fn find_closest<'a>(
    connections: &HashMap<u32, HashSet<u32>>,
    target: &[&'a u32],
    source: &u32,
) -> u32 {
    let mut queue: VecDeque<_> = [source].into();
    let mut checked = HashSet::new();
    while let Some(node) = queue.pop_front() {
        if target.contains(&node) {
            return *node;
        }
        if !checked.insert(node) {
            continue;
        }

        for connection in connections.get(node).unwrap() {
            queue.push_back(connection);
        }
    }

    unimplemented!()
}

inventory::submit!(Aoc::new(2026, 6, part1, part2,));

use std::{
    clone,
    collections::{HashMap, HashSet, VecDeque},
    fmt::Display,
    io::{BufRead, BufReader, Read},
};

use grid::{Direction, Grid, Location};

use crate::Aoc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Component {
    Open,
    Vertical,
    Horizontal,
    DownLeft,
    LeftUp,
    UpRight,
    RightDown,
    Blocked,
}
impl Display for Component {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let char = match self {
            Component::Open => '.',
            Component::Vertical => '|',
            Component::Horizontal => '-',
            Component::DownLeft => '7',
            Component::LeftUp => 'J',
            Component::UpRight => 'L',
            Component::RightDown => 'F',
            Component::Blocked => '#',
        };

        write!(f, "{}", char)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Connection {
    None,
    Wire,
    Block,
}

impl Component {
    fn connection_on_side(&self, side: Direction) -> Connection {
        match (self, side) {
            (Component::Open, _) => Connection::None,
            (Component::Blocked, _) => Connection::Block,
            (Component::Vertical, Direction::Down | Direction::Up) => Connection::Wire,
            (Component::Horizontal, Direction::Left | Direction::Right) => Connection::Wire,
            (Component::DownLeft, Direction::Down | Direction::Left) => Connection::Wire,
            (Component::LeftUp, Direction::Left | Direction::Up) => Connection::Wire,
            (Component::UpRight, Direction::Up | Direction::Right) => Connection::Wire,
            (Component::RightDown, Direction::Right | Direction::Down) => Connection::Wire,
            _ => Connection::Block,
        }
    }
}

fn parse(buf: &mut dyn Read) -> Result<Grid<Component>, Box<dyn std::error::Error>> {
    let reader = BufReader::new(buf);
    let mut lines = Vec::new();
    let mut line_length = 0;
    for line in reader.lines() {
        let line = line.unwrap();
        line_length = line.len();
        lines.push(line);
    }
    Ok(Grid::new(
        lines.join("").chars().map(|c| match c {
            '.' => Component::Open,
            '|' => Component::Vertical,
            '-' => Component::Horizontal,
            '7' => Component::DownLeft,
            'J' => Component::LeftUp,
            'L' => Component::UpRight,
            'F' => Component::RightDown,
            '#' => Component::Blocked,
            _ => todo!(),
        }),
        line_length,
    ))
}

fn get_side_openings(grid: &Grid<Component>, location: &Location) -> [Connection; 4] {
    [
        Direction::Right,
        Direction::Down,
        Direction::Left,
        Direction::Up,
    ]
    .map(|direction| {
        let component = location
            .to(direction)
            .and_then(|location| grid.get(&location))
            .unwrap_or(&Component::Blocked);

        component.connection_on_side(direction.opposite())
    })
}

fn score_pcb(grid: &Grid<Component>) -> usize {
    grid.iter()
        .map(|(location, component)| {
            let component_cost = match component {
                Component::Blocked | Component::Open => 0,
                Component::Vertical => 2,
                Component::Horizontal => 3,
                Component::RightDown => 5,
                Component::DownLeft => 7,
                Component::LeftUp => 13,
                Component::UpRight => 11,
            };

            let location_cost = 1 + location.y + location.x * 1000;

            component_cost * location_cost
        })
        .sum()
}

fn make_obvious_repairs(pcb: &Grid<Component>) -> Grid<Component> {
    let mut pcb = pcb.clone();
    loop {
        let mut new_pcb = pcb.clone();
        let mut new_components = 0;

        for (location, component) in pcb.iter() {
            if *component != Component::Open {
                continue;
            }

            let side_connections = get_side_openings(&pcb, &location);
            let side_wire_count = side_connections
                .iter()
                .filter(|c| *c == &Connection::Wire)
                .count();
            let side_block_count = side_connections
                .iter()
                .filter(|c| *c == &Connection::Block)
                .count();

            // Where exactly two sides have wires
            let component = if side_wire_count == 2 {
                Some(match side_connections.map(|c| c == Connection::Wire) {
                    [true, true, false, false] => Component::RightDown,
                    [true, false, true, false] => Component::Horizontal,
                    [true, false, false, true] => Component::UpRight,
                    [false, true, true, false] => Component::DownLeft,
                    [false, true, false, true] => Component::Vertical,
                    [false, false, true, true] => Component::LeftUp,
                    _ => unreachable!(),
                })
            } else if side_block_count == 2 {
                Some(match side_connections.map(|c| c != Connection::Block) {
                    [true, true, false, false] => Component::RightDown,
                    [true, false, true, false] => Component::Horizontal,
                    [true, false, false, true] => Component::UpRight,
                    [false, true, true, false] => Component::DownLeft,
                    [false, true, false, true] => Component::Vertical,
                    [false, false, true, true] => Component::LeftUp,
                    _ => unreachable!(),
                })
            } else {
                None
            };

            if let Some(component) = component {
                new_pcb.set(&location, component);
                new_components += 1;
            }
        }

        eprintln!("{new_components} new components");
        if new_components == 0 {
            break;
        }
        pcb = new_pcb;
    }

    pcb
}

fn part1(buf: &mut dyn Read) {
    let pcb = parse(buf).unwrap();

    let repaired_pcb = make_obvious_repairs(&pcb);

    let grid_cost: usize = score_pcb(&repaired_pcb);
    println!("Complete PCB:\n{}", repaired_pcb);
    println!("Part 1: {}", grid_cost);
}

type TraceStep = (Direction, Location, Direction);
fn trace_track(pcb: &Grid<Component>, start: &Location) -> Option<Vec<TraceStep>> {
    let start_item = match pcb.get(start)? {
        Component::Open => return None,
        Component::Blocked => return None,
        Component::Vertical => (Direction::Down, start.clone(), Direction::Up),
        Component::Horizontal => (Direction::Left, start.clone(), Direction::Right),
        Component::DownLeft => (Direction::Down, start.clone(), Direction::Left),
        Component::LeftUp => (Direction::Left, start.clone(), Direction::Up),
        Component::UpRight => (Direction::Up, start.clone(), Direction::Right),
        Component::RightDown => (Direction::Right, start.clone(), Direction::Down),
    };

    // Follow the trace forwards
    let trace_backwards = TrackFollower::new(pcb, &start_item.1, &start_item.0)
        .take_while(|next| next != &start_item);
    let trace_fowards = TrackFollower::new(pcb, &start_item.1, &start_item.2)
        .take_while(|next| next != &start_item);
    let trace_backwards: Vec<_> = trace_backwards.collect();
    let trace = trace_backwards
        .into_iter()
        .rev()
        .map(|(dir_in, location, dir_out)| (dir_out, location, dir_in))
        .chain([start_item.clone()].into_iter())
        .chain(trace_fowards);

    Some(trace.collect())
}

struct TrackFollower<'pcb> {
    pcb: &'pcb Grid<Component>,
    location: Location,
    direction: Direction,
}

impl<'pcb> TrackFollower<'pcb> {
    pub fn new(pcb: &'pcb Grid<Component>, location: &Location, direction: &Direction) -> Self {
        TrackFollower {
            pcb,
            location: location.clone(),
            direction: *direction,
        }
    }
}

impl<'pcb> Iterator for TrackFollower<'pcb> {
    type Item = TraceStep;

    fn next(&mut self) -> Option<Self::Item> {
        let incoming_direction = self.direction.opposite();

        let next_location = self.location.to(self.direction)?;
        let next_component = self.pcb.get(&next_location)?;
        let next_direction = match (next_component, incoming_direction) {
            (Component::Open, _) => None,
            // This should never happen if things are set up correctly.
            (Component::Blocked, _) => None,
            (Component::Vertical, d) => Some(d.opposite()),
            (Component::Horizontal, d) => Some(d.opposite()),
            (Component::DownLeft, Direction::Down) => Some(Direction::Left),
            (Component::DownLeft, Direction::Left) => Some(Direction::Down),
            (Component::LeftUp, Direction::Left) => Some(Direction::Up),
            (Component::LeftUp, Direction::Up) => Some(Direction::Left),
            (Component::UpRight, Direction::Up) => Some(Direction::Right),
            (Component::UpRight, Direction::Right) => Some(Direction::Up),
            (Component::RightDown, Direction::Right) => Some(Direction::Down),
            (Component::RightDown, Direction::Down) => Some(Direction::Right),
            _ => unreachable!(),
        }?;

        self.location = next_location;
        self.direction = next_direction;
        Some((incoming_direction, self.location.clone(), self.direction))
    }
}

fn find_tracks(pcb: &Grid<Component>) -> Vec<((Location, Direction), (Location, Direction))> {
    let mut checked_locations: HashSet<Location> = HashSet::new();
    let mut traces: Vec<((Location, Direction), (Location, Direction))> = vec![];

    for location in pcb.iter_locations() {
        if checked_locations.contains(&location) {
            continue;
        }

        // Find the start and end of the trace
        let Some(track_trace) = trace_track(pcb, &location) else {
            continue;
        };

        // if
        // dbg!(track_trace);

        for (_, location, _) in &track_trace {
            checked_locations.insert(location.clone());
        }
        let start_point = track_trace.first().unwrap();
        let end_point = track_trace.last().unwrap();
        traces.push((
            (start_point.1.clone(), start_point.0),
            (end_point.1.clone(), end_point.2),
        ));
    }

    traces
}

type Track = ((Location, Direction), (Location, Direction));
fn connect_tracks(pcb: &Grid<Component>, (start, end): &Track) -> Option<Grid<Component>> {
    let route = find_route(pcb, &start.0, &end.0)?;

    let pairs = [start].into_iter().chain(route.iter()).zip(route.iter());

    let mut solved_pcb = pcb.clone();

    for ((_, in_direction), (location, out_direction)) in pairs {
        let component = match (in_direction, out_direction) {
            (Direction::Up, Direction::Down) | (Direction::Down, Direction::Up) => {
                Component::Vertical
            }

            (Direction::Up, Direction::Left) | (Direction::Left, Direction::Up) => {
                Component::LeftUp
            }

            (Direction::Up, Direction::Right) | (Direction::Right, Direction::Up) => {
                Component::UpRight
            }

            (Direction::Down, Direction::Left) | (Direction::Left, Direction::Down) => {
                Component::DownLeft
            }

            (Direction::Down, Direction::Right) | (Direction::Right, Direction::Down) => {
                Component::RightDown
            }

            (Direction::Left, Direction::Right) | (Direction::Right, Direction::Left) => {
                Component::Horizontal
            }

            // Invalid pieces
            (Direction::Up, Direction::Up) => todo!(),
            (Direction::Down, Direction::Down) => todo!(),
            (Direction::Left, Direction::Left) => todo!(),
            (Direction::Right, Direction::Right) => todo!(),
        };
        solved_pcb.set(location, component);
    }

    Some(solved_pcb)
}

// This will find a shortest route. It may need to find all possible routes.
fn find_route(
    pcb: &Grid<Component>,
    start: &Location,
    end: &Location,
) -> Option<Vec<(Location, Direction)>> {
    let mut routes: HashMap<Location, Vec<(Location, Direction)>> =
        [(start.clone(), vec![])].into();
    let mut queue: VecDeque<_> = [start.clone()].into();
    while let Some(location) = queue.pop_front()
        && !routes.contains_key(end)
    {
        for direction in [
            Direction::Right,
            Direction::Down,
            Direction::Left,
            Direction::Up,
        ] {
            let Some(next_location) = location.to(direction) else {
                continue;
            };

            // Only finding a shortest route -- no need to continue
            if routes.contains_key(&next_location) {
                continue;
            }

            // Can't go off the edge of the PCB
            let Some(next_component) = pcb.get(&location) else {
                continue;
            };

            if next_component == &Component::Open {
                let mut route = routes.get(&location).unwrap().clone();
                route.push((location.clone(), direction));
                routes.insert(next_location.clone(), route);
                queue.push_back(next_location);
            }
        }
    }
    routes.remove(&end)
}

fn find_reachable(pcb: &Grid<Component>, from_point: Location) -> HashSet<Location> {
    let mut reachable: HashSet<Location> = [from_point.clone()].into();
    let mut queue: VecDeque<_> = [from_point].into();
    while let Some(location) = queue.pop_front() {
        for direction in [
            Direction::Right,
            Direction::Down,
            Direction::Left,
            Direction::Up,
        ] {
            let Some(next_location) = location.to(direction) else {
                continue;
            };

            if reachable.contains(&next_location) {
                continue;
            }

            // Can't go off the edge of the PCB
            let Some(next_component) = pcb.get(&location) else {
                continue;
            };

            if next_component == &Component::Open {
                reachable.insert(next_location.clone());
                queue.push_back(next_location);
            }
        }
    }

    reachable
}

fn find_point_groups(pcb: &Grid<Component>, points: HashSet<Location>) -> Vec<HashSet<Location>> {
    let mut unmatched_points = points;
    let mut groups = vec![];
    while let Some(point) = unmatched_points.iter().next() {
        let point = point.clone();
        let mut group = HashSet::new();
        group.insert(point.clone());

        let reachable = find_reachable(pcb, point);
        let reachable_points: HashSet<Location> =
            unmatched_points.intersection(&reachable).cloned().collect();

        for reachable_point in reachable_points {
            unmatched_points.remove(&reachable_point);
            group.insert(reachable_point);
        }

        groups.push(group);
    }

    groups
}

fn part2(buf: &mut dyn Read) {
    let pcb = parse(buf).unwrap();

    // Make the obvious repairs
    let pcb = make_obvious_repairs(&pcb);
    eprintln!("{}", &pcb);

    // Now make the non-obvious ones...
    // We also have to create one single massive trace
    // So we should
    // - Find all tracks
    let tracks = find_tracks(&pcb);
    // for track in &tracks {
    //     eprintln!("start {:?}: {}", track.0, pcb.get(&track.0.0).unwrap());
    //     eprintln!("end   {:?}: {}", track.1, pcb.get(&track.1.0).unwrap());
    // }
    let endpoint_to_track: HashMap<Location, (Location, Direction)> = tracks
        .iter()
        .flat_map(|track| [track.0.clone(), track.1.clone()])
        .map(|(location, direction)| {
            (
                location.to(direction).unwrap(),
                (location.clone(), direction.clone()),
            )
        })
        .collect();
    let track_endpoint_pairs: HashMap<Location, Location> = tracks
        .iter()
        .flat_map(|(start, end)| {
            let start = start.0.to(start.1).unwrap();
            let end = end.0.to(end.1).unwrap();

            [(start.clone(), end.clone()), (end.clone(), start.clone())]
        })
        .collect();

    // Find all end points that share the same space
    let endpoint_groups = find_point_groups(&pcb, track_endpoint_pairs.keys().cloned().collect());
    for group in &endpoint_groups {
        if group.len() % 2 != 0 {
            panic!("Not an even number of points in group: {:#?}", &group);
        }
    }

    let max_size = endpoint_groups.iter().map(|group| group.len()).max();
    // Start -> End
    // groups ends/start
    let mut pcb = pcb;
    let mut endpoint_groups = endpoint_groups;
    for group in endpoint_groups.extract_if(.., |group| group.len() == 2) {
        let mut group = group.into_iter();
        let start = endpoint_to_track.get(&group.next().unwrap()).unwrap();
        let end = endpoint_to_track.get(&group.next().unwrap()).unwrap();
        pcb = connect_tracks(&pcb, &(start.clone(), end.clone())).unwrap();
        eprintln!("{}", pcb);
    }

    for start_point in track_endpoint_pairs.keys() {
        let solved = solve_pcb(
            &pcb,
            start_point,
            &endpoint_to_track,
            &track_endpoint_pairs,
            &endpoint_groups,
            &HashSet::new(),
        );
        dbg!(solved);
    }

    // dbg!(endpoint_groups);
}

fn solve_pcb(
    pcb: &Grid<Component>,
    start: &Location,
    endpoint_to_track: &HashMap<Location, (Location, Direction)>,
    track_endpoint_pairs: &HashMap<Location, Location>,
    endpoint_groups: &[HashSet<Location>],
    connected_points: &HashSet<Location>,
) -> Option<Grid<Component>> {
    // Get options for endpoint connections
    let endpoint_group = endpoint_groups.iter().find(|group| group.contains(start))?;

    for connection_option in endpoint_group {
        eprintln!(
            "Attempting to connect {:?} to {:?}",
            start, connection_option
        );
        // We can't connect to ourselves
        if connection_option == start {
            continue;
        }

        // Confirm connection option isn't taken
        if connected_points.contains(connection_option) {
            continue;
        }

        let start_track = endpoint_to_track.get(start)?;
        let end_track = endpoint_to_track.get(connection_option)?;

        if let Some(connected_pcb) = connect_tracks(pcb, &(start_track.clone(), end_track.clone()))
        {
            let other_end = track_endpoint_pairs.get(connection_option)?;

            // Check if whole route is connected?
            let mut connected_points = connected_points.clone();
            connected_points.insert(connection_option.clone());
            connected_points.insert(other_end.clone());
            if track_endpoint_pairs
                .keys()
                .all(|point| connected_points.contains(point))
            {
                return Some(connected_pcb);
            }

            let solution = solve_pcb(
                &connected_pcb,
                other_end,
                endpoint_to_track,
                track_endpoint_pairs,
                endpoint_groups,
                &connected_points,
            );
            if let Some(solution) = solution {
                return Some(solution);
            } else {
                eprintln!("Attempted solution failed");
            }
        }
    }

    None
}

inventory::submit!(Aoc::new(2026, 9, part1, part2,));

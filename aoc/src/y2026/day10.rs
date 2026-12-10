use std::{
    collections::HashSet,
    fmt::Display,
    io::{BufRead, BufReader, Read},
};

use grid::{Direction, Grid, Location};

use crate::{Aoc, y2026::day10::a_star::AStar};

mod a_star;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Tile {
    Open,
    Wall,
    Robot,
    Shelter,
}
impl Tile {
    pub fn from_char(c: char) -> Option<Self> {
        match c {
            '.' => Some(Tile::Open),
            '#' => Some(Tile::Wall),
            '@' => Some(Tile::Robot),
            'S' => Some(Tile::Shelter),
            _ => None,
        }
    }
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let char = match self {
            Tile::Open => '.',
            Tile::Wall => '#',
            Tile::Robot => '@',
            Tile::Shelter => 'S',
        };

        write!(f, "{}", char)
    }
}

fn parse(buf: &mut dyn Read) -> Result<Vec<Grid<Tile>>, Box<dyn std::error::Error>> {
    let mut reader = BufReader::new(buf);
    let mut whole_buf = String::new();
    reader.read_to_string(&mut whole_buf)?;

    let grids = whole_buf.split("\n\n");

    Ok(grids
        .map(|grid_str| {
            let mut lines = grid_str.lines().peekable();
            let line_length = lines.peek().map(|line| line.len()).unwrap();

            Grid::new(
                lines
                    .flat_map(|line| line.chars())
                    .map(|c| Tile::from_char(c).unwrap()),
                line_length,
            )
        })
        .collect())
}

fn part1(buf: &mut dyn Read) {
    let grids = parse(buf).unwrap();

    let mut total_score = 1;
    for grid in grids {
        let mut grid_score = 0;
        let robot_locations: HashSet<_> = grid
            .iter()
            .filter_map(|(location, tile)| (*tile == Tile::Robot).then_some(location))
            .collect();
        for robot_location in robot_locations {
            let routes = grid.explore_route(&robot_location, |_, _, tile| *tile != Tile::Wall);
            let mut routes = routes.filter(|(_, tile, _)| **tile == Tile::Shelter);
            let (shortest_route, _tile, _final_location) = routes.next().expect("No route found");

            grid_score += shortest_route.len();
        }

        total_score *= grid_score;
    }

    println!("Part 1: {}", total_score);
}

fn find_shelter(grid: &Grid<Tile>, robot: &Location) -> Option<Location> {
    let routes = grid.explore_route(robot, |_, _, tile| *tile != Tile::Wall);
    let mut routes = routes.filter(|(_, tile, _)| **tile == Tile::Shelter);
    let (_shortest_route, _tile, final_location) = routes.next()?;
    Some(final_location)
}

// Part 2 uses A* search to find the route with the fewest moves.
fn part2(buf: &mut dyn Read) {
    let grids = parse(buf).unwrap();

    let mut total_score = 1;
    for grid in grids {
        let robot_locations: Vec<_> = grid
            .iter()
            .filter_map(|(location, tile)| (*tile == Tile::Robot).then_some(location))
            .collect();
        let shelter_locations: Vec<_> = robot_locations
            .iter()
            .map(|robot| find_shelter(&grid, robot))
            .collect::<Option<_>>()
            .expect("No shelter found");

        let robot_locations_ref = shelter_locations.clone();
        let shelter_locations_ref = shelter_locations.clone();
        let score_state = |locations: &Vec<Location>| -> usize {
            shelter_locations_ref
                .iter()
                .zip(locations)
                .map(|(shelter, robot_location)| robot_location.manhattan_distance(shelter))
                .max()
                .unwrap_or(0)
        };

        let grid_ref = &grid;
        let find_neighbours = move |robot_locations: &Vec<Location>| {
            let states: Vec<_> = [
                Direction::Right,
                Direction::Down,
                Direction::Left,
                Direction::Up,
            ]
            .into_iter()
            .map(move |direction| {
                let new_state: Vec<_> = robot_locations
                    .iter()
                    .map(move |robot| {
                        let Some(next_location) = robot.to(direction) else {
                            return robot.clone();
                        };

                        let Some(next_tile) = grid_ref.get(&next_location) else {
                            return robot.clone();
                        };

                        if *next_tile != Tile::Wall {
                            next_location
                        } else {
                            robot.clone()
                        }
                    })
                    .collect();

                let new_state_score = score_state(&new_state);
                (new_state, 1, new_state_score)
            })
            .collect();

            states.into_iter()
        };

        let initial_state_score = score_state(&robot_locations);
        let mut a_star = AStar::new(
            robot_locations,
            initial_state_score,
            shelter_locations,
            find_neighbours,
        );

        let route = a_star.find_route().expect("No route found");
        let grid_score = route.len() - 1; // Subtract one for the initial state.
        dbg!(grid_score);
        // dbg!(route);
        total_score *= grid_score;
    }

    println!("Part 2: {}", total_score);
}

inventory::submit!(Aoc::new(2026, 10, part1, part2,));

use std::{
    cell,
    io::{BufRead, BufReader, Read},
};

use grid::{Grid, Location, Offset};

use crate::Aoc;

fn parse(buf: &mut dyn Read) -> Result<Grid<bool>, Box<dyn std::error::Error>> {
    let reader = BufReader::new(buf);
    let mut lines = Vec::new();
    let mut line_length = 0;
    for line in reader.lines() {
        let line = line.unwrap();
        line_length = line.len();
        lines.push(line);
    }
    Ok(Grid::new(
        lines.join("").chars().map(|c| c == '#'),
        line_length,
    ))
}

fn part1(buf: &mut dyn Read) {
    let grid = parse(buf).unwrap();

    let mut square_count = 0;

    for loc in grid.iter_locations() {
        let cell_has_tree = grid.get(&loc).copied().unwrap_or_default();
        if !cell_has_tree {
            continue;
        }

        // Scan the rest of the row for trees
        for x2 in (loc.x + 1)..grid.width() {
            if is_square(
                &grid,
                &loc,
                &Offset {
                    x: (x2 - loc.x) as isize,
                    y: 0,
                },
            ) {
                square_count += 1;
            }
        }
    }

    println!("Part 1: {}", square_count)
}

fn part2(buf: &mut dyn Read) {
    let grid = parse(buf).unwrap();

    let mut square_count = 0;

    for loc in grid.iter_locations() {
        square_count += count_squares(&grid, &loc)
    }

    println!("Part 1: {}", square_count)
}

fn count_squares(grid: &Grid<bool>, loc: &Location) -> usize {
    if !grid.get(loc).is_some_and(|c| *c) {
        return 0;
    }

    let max_size = usize::max(grid.width() - loc.x, grid.height() - loc.y) as isize;
    let mut square_count = 0;
    for dy in 0..max_size {
        for dx in 1..max_size {
            if is_square(&grid, loc, &Offset { x: dx, y: dy }) {
                square_count += 1;
            }
        }
    }

    square_count
}

fn is_square(grid: &Grid<bool>, loc: &Location, offset: &Offset) -> bool {
    let corners = [
        loc.clone(),
        (loc + offset),
        (&(loc + offset)
            + &Offset {
                x: -offset.y,
                y: offset.x,
            }),
        (loc + &Offset {
            x: -offset.y,
            y: offset.x,
        }),
    ];
    corners
        .iter()
        .all(|cell| grid.get(cell).is_some_and(|c| *c))
}

inventory::submit!(Aoc::new(2026, 3, part1, part2,));

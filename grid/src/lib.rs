use std::{
    collections::{HashMap, VecDeque},
    fmt::{Debug, Display},
    ops::{Add, Mul, Neg, Sub},
};

#[derive(Debug, Clone, Copy, PartialEq, Hash, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    pub fn turn_left(&self) -> Direction {
        match self {
            Direction::Right => Direction::Up,
            Direction::Down => Direction::Right,
            Direction::Left => Direction::Down,
            Direction::Up => Direction::Left,
        }
    }

    pub fn turn_right(&self) -> Direction {
        match self {
            Direction::Right => Direction::Down,
            Direction::Down => Direction::Left,
            Direction::Left => Direction::Up,
            Direction::Up => Direction::Right,
        }
    }

    pub fn opposite(&self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Hash, Eq)]
pub struct Location {
    pub x: usize,
    pub y: usize,
}

#[derive(Debug, Clone, PartialEq, Hash, Eq)]
pub struct Offset {
    pub x: isize,
    pub y: isize,
}

impl Location {
    pub fn up(&self) -> Option<Location> {
        if self.y > 0 {
            Some(Location {
                x: self.x,
                y: self.y - 1,
            })
        } else {
            None
        }
    }

    pub fn left(&self) -> Option<Location> {
        if self.x > 0 {
            Some(Location {
                x: self.x - 1,
                y: self.y,
            })
        } else {
            None
        }
    }

    pub fn right(&self) -> Location {
        Location {
            x: self.x + 1,
            y: self.y,
        }
    }

    pub fn down(&self) -> Location {
        Location {
            x: self.x,
            y: self.y + 1,
        }
    }

    pub fn to(&self, direction: Direction) -> Option<Location> {
        match direction {
            Direction::Up => self.up(),
            Direction::Right => Some(self.right()),
            Direction::Down => Some(self.down()),
            Direction::Left => self.left(),
        }
    }

    pub fn manhattan_distance(&self, other: &Location) -> usize {
        let diagonal = self.abs_diff(other);
        diagonal.x + diagonal.y
    }

    pub fn abs_diff(&self, other: &Location) -> Location {
        Location {
            x: self.x.abs_diff(other.x),
            y: self.y.abs_diff(other.y),
        }
    }

    pub fn area(&self, other: &Location) -> usize {
        let diagonal = self.abs_diff(other);
        return diagonal.x * diagonal.y;
    }
}

impl Sub<&Location> for &Location {
    type Output = Offset;

    fn sub(self, rhs: &Location) -> Self::Output {
        Offset {
            x: self.x as isize - rhs.x as isize,
            y: self.y as isize - rhs.y as isize,
        }
    }
}

impl Add<&Offset> for &Location {
    type Output = Location;

    fn add(self, rhs: &Offset) -> Self::Output {
        Location {
            x: (self.x as isize + rhs.x) as usize,
            y: (self.y as isize + rhs.y) as usize,
        }
    }
}

impl Mul<isize> for &Offset {
    type Output = Offset;

    fn mul(self, rhs: isize) -> Self::Output {
        Offset {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

impl Sub<&Offset> for &Location {
    type Output = Location;

    fn sub(self, rhs: &Offset) -> Self::Output {
        Location {
            x: (self.x as isize - rhs.x) as usize,
            y: (self.y as isize - rhs.y) as usize,
        }
    }
}

impl Add<&Offset> for &Offset {
    type Output = Offset;

    fn add(self, rhs: &Offset) -> Self::Output {
        Offset {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Neg for &Offset {
    type Output = Offset;

    fn neg(self) -> Self::Output {
        Offset {
            x: -self.x,
            y: -self.y,
        }
    }
}

#[derive(Clone)]
pub struct Grid<T> {
    cells: Vec<T>,
    row_length: usize,
}

impl<T> Debug for Grid<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Grid")
            .field("row_length", &self.row_length)
            .field("height", &(self.cells.len() / self.row_length))
            .finish()
    }
}

impl<T> Display for Grid<T>
where
    T: Display,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Display grid
        let mut last_y = 0;
        for location in self.iter_locations() {
            if location.y != last_y {
                last_y = location.y;
                writeln!(f)?;
            }
            write!(f, "{}", self.get(&location).unwrap())?;
        }
        writeln!(f)?;
        Ok(())
    }
}

impl<T> Grid<T> {
    pub fn new(cells: impl IntoIterator<Item = T>, row_length: usize) -> Grid<T> {
        Grid {
            cells: cells.into_iter().collect(),
            row_length,
        }
    }

    fn get_index_from_location(&self, location: &Location) -> Option<usize> {
        if location.x < self.row_length {
            Some(location.y * self.row_length + location.x)
        } else {
            None
        }
    }

    pub fn get(&self, location: &Location) -> Option<&T> {
        self.get_index_from_location(location)
            .and_then(|i| self.cells.get(i))
    }

    pub fn set(&mut self, location: &Location, value: T) -> bool {
        self.get_index_from_location(location)
            .and_then(|i| self.cells.get_mut(i))
            .map(|cell| std::mem::replace(cell, value))
            .is_some()
    }

    pub fn iter_locations(&self) -> impl Iterator<Item = Location> + '_ {
        (0..self.cells.len()).map(|i| Location {
            x: i % self.row_length,
            y: i / self.row_length,
        })
    }

    pub fn iter(&self) -> impl Iterator<Item = (Location, &'_ T)> + '_ {
        self.iter_locations().zip(self.cells().iter())
    }

    pub fn is_within_bounds(&self, location: &Location) -> bool {
        let max_y = self.cells.len() / self.row_length;
        location.y < max_y && location.x < self.row_length
    }

    pub fn cells(&self) -> &'_ [T] {
        &self.cells
    }

    pub fn into_inner(self) -> Vec<T> {
        self.cells
    }

    pub fn width(&self) -> usize {
        self.row_length
    }

    pub fn height(&self) -> usize {
        self.cells.len().div_ceil(self.width())
    }

    pub fn explore_route(
        &self,
        start_location: &Location,
        can_explore_filter: impl Fn(&Location, Direction, &T) -> bool,
    ) -> impl Iterator<Item = (Vec<(Location, Direction)>, &T, Location)> {
        GridExplorer::new(self, start_location.clone(), can_explore_filter)
    }
}

trait ExploreFilter<T> {
    fn can_explore(&self, location: &Location, enter_direction: Direction, content: &T) -> bool;
}

impl<T, F: Fn(&Location, Direction, &T) -> bool> ExploreFilter<T> for F {
    fn can_explore(&self, location: &Location, enter_direction: Direction, content: &T) -> bool {
        (self)(location, enter_direction, content)
    }
}

struct GridExplorer<'grid, T, F: ExploreFilter<T>> {
    grid: &'grid Grid<T>,
    routes: HashMap<Location, Vec<(Location, Direction)>>,
    queue: VecDeque<Location>,
    pending: VecDeque<Location>,
    can_explore_filter: F,
}

impl<'grid, T, F: ExploreFilter<T>> GridExplorer<'grid, T, F> {
    pub fn new(grid: &'grid Grid<T>, start_location: Location, can_explore_filter: F) -> Self {
        let routes: HashMap<Location, Vec<(Location, Direction)>> =
            [(start_location.clone(), vec![])].into();
        let queue: VecDeque<_> = [start_location.clone()].into();

        Self {
            grid,
            routes,
            queue,
            can_explore_filter,
            pending: [].into(),
        }
    }
}

impl<'grid, T, F: ExploreFilter<T>> Iterator for GridExplorer<'grid, T, F> {
    // TODO: replace the vec here with a slice (lifetimes are being an issue)
    type Item = (Vec<(Location, Direction)>, &'grid T, Location);

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(location) = self.pending.pop_front() {
            // Get route and content
            let route = self.routes.get(&location).unwrap();
            let content = self.grid.get(&location).unwrap();
            return Some((route.clone(), content, location));
        }

        while let Some(location) = self.queue.pop_front() {
            let options: Vec<_> = [
                Direction::Right,
                Direction::Down,
                Direction::Left,
                Direction::Up,
            ]
            .into_iter()
            .filter_map(|direction| {
                let next_location = location.to(direction)?;
                if self.routes.contains_key(&next_location) {
                    return None;
                }

                let content = self.grid.get(&next_location)?;

                // Can we use this component
                let can_explore = self
                    .can_explore_filter
                    .can_explore(&location, direction, content);
                if can_explore {
                    let mut route = self.routes.get(&location).unwrap().clone();
                    route.push((location.clone(), direction));
                    Some((route, next_location))
                } else {
                    None
                }
            })
            .collect();

            // Store all options
            for (route, location) in options {
                self.routes.insert(location.clone(), route);
                self.queue.push_back(location.clone());
                self.pending.push_back(location);
            }
            // If we just added something to the pending list, call the function again to get that item instead.
            if !self.pending.is_empty() {
                return self.next();
            }
        }

        None
    }
}

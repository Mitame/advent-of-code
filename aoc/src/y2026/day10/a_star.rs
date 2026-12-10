use std::cmp::Reverse;
use std::collections::HashMap;
use std::hash::Hash;

use priority_queue::PriorityQueue;

pub trait AStarFindNeighbours<State> {
    /// Find the neighbours of a given state
    /// (
    ///     // neighbour_state
    ///     // neighbour_distance
    ///     // neighbour_h_score (the distance from the target state)
    /// )
    fn get_neighbours(&self, from_state: &State) -> impl Iterator<Item = (State, usize, usize)>;
}

impl<State, I: Iterator<Item = (State, usize, usize)>, F: Fn(&State) -> I>
    AStarFindNeighbours<State> for F
{
    fn get_neighbours(&self, from_state: &State) -> impl Iterator<Item = (State, usize, usize)> {
        (self)(from_state)
    }
}

// Follows the pseudo-code written in https://en.wikipedia.org/wiki/A*_search_algorithm#Pseudocode
pub struct AStar<State, Options>
where
    State: Hash + Clone,
    Options: AStarFindNeighbours<State>,
{
    open_set: PriorityQueue<State, Reverse<usize>>,
    came_from: HashMap<State, State>,
    g_score: HashMap<State, usize>,
    f_score: HashMap<State, usize>,

    find_neighbours: Options,
    target_state: State,
}

impl<State, FindNeighbours> AStar<State, FindNeighbours>
where
    State: Hash + Eq + Clone,
    FindNeighbours: AStarFindNeighbours<State>,
{
    pub fn new(
        starting_state: State,
        starting_state_f_score: usize,
        target_state: State,
        find_neighbours: FindNeighbours,
    ) -> Self {
        let open_set: PriorityQueue<_, _> =
            [(starting_state.clone(), Reverse(starting_state_f_score))]
                .into_iter()
                .collect();
        let came_from = HashMap::new();
        let g_score = [(starting_state.clone(), 0)].into();
        let f_score = [(starting_state.clone(), starting_state_f_score)].into();

        Self {
            open_set,
            came_from,
            g_score,
            f_score,
            find_neighbours,
            target_state,
        }
    }

    pub fn find_route(&mut self) -> Option<Vec<State>> {
        while let Some((state, _)) = self.open_set.pop() {
            if state == self.target_state {
                return self.reconstruct_path(&state);
            }

            let g_score = *self
                .g_score
                .get(&state)
                .expect("Visited node missing g_score");

            for (neighbour, cost, neighbour_h_score) in self.find_neighbours.get_neighbours(&state)
            {
                let neighbour_g_score = g_score + cost;
                let existing_g_score = self.g_score.get(&neighbour).copied();

                if neighbour_g_score < existing_g_score.unwrap_or(usize::MAX) {
                    self.came_from.insert(neighbour.clone(), state.clone());
                    self.g_score.insert(neighbour.clone(), neighbour_g_score);

                    let neighbour_f_score = neighbour_g_score + neighbour_h_score;
                    self.f_score.insert(neighbour.clone(), neighbour_f_score);
                    self.open_set
                        .push(neighbour.clone(), Reverse(neighbour_f_score));
                }
            }
        }

        None
    }

    fn reconstruct_path(&self, state: &State) -> Option<Vec<State>> {
        let mut states = vec![];
        let mut current_state = Some(state);
        while let Some(state) = current_state {
            states.push(state.clone());
            current_state = self.came_from.get(state);
        }

        states.reverse();
        Some(states)
    }
}

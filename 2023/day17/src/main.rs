use std::{cmp::Reverse, collections::BinaryHeap};

use common::{
    grid::{CardinalDirection, Coord, Grid, GridSquare},
    nom::{parse_all, parse_grid, single_digit},
};

common::main!(parse, problem1, problem2);

type Input = Grid<u32>;

fn parse(input: &str) -> Input {
    parse_all(parse_grid(single_digit), input)
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct State {
    heat_loss: u32,
    current: Coord,
    consecutive_steps: u32,
    direction: CardinalDirection,
}

impl State {
    fn new(square: GridSquare<u32>, direction: CardinalDirection, consecutive_steps: u32) -> Self {
        Self {
            current: square.coords,
            heat_loss: *square.data,
            direction,
            consecutive_steps,
        }
    }

    fn get_eligible_directions(&self, min: u32, max: u32) -> Vec<CardinalDirection> {
        use CardinalDirection::*;
        match self.direction {
            // if we're less than min, keep going
            x if self.consecutive_steps < min => vec![x],

            // if we're at max, turn left or right
            North | South if self.consecutive_steps == max => vec![East, West],
            East | West if self.consecutive_steps == max => vec![North, South],

            // otherwise we can go anywhere but where we just came from
            North => vec![North, East, West],
            South => vec![South, East, West],
            East => vec![East, North, South],
            West => vec![West, North, South],
        }
    }
}

fn problem1(input: &Input) -> u32 {
    dijkstra(input, 1, 3)
}

fn problem2(input: &Input) -> u32 {
    dijkstra(input, 4, 10)
}

fn dijkstra(input: &Input, min: u32, max: u32) -> u32 {
    let k = |s: &State| {
        let d = match s.direction {
            CardinalDirection::North => 0,
            CardinalDirection::South => 1,
            CardinalDirection::East => 2,
            CardinalDirection::West => 3,
        };
        let (x, y) = s.current;
        let steps = s.consecutive_steps as usize;

        let dir_index = d * input.height * input.width;
        let y_index = y * input.width;
        let cell: usize = dir_index + y_index + x;

        cell * (max as usize + 1) + steps
    };

    let goal = (input.width - 1, input.height - 1);

    // we're going to pack 4 dimensions in the key: x, y, direction (4), and steps
    let mut seen = vec![u32::MAX; input.height * input.width * 4 * (max as usize + 1)];
    let mut queue: BinaryHeap<Reverse<State>> = BinaryHeap::new();

    // start by going south and east
    let initial_east = State::new(input.get((1, 0)), CardinalDirection::East, 1);
    let initial_south = State::new(input.get((0, 1)), CardinalDirection::South, 1);

    seen[k(&initial_east)] = 0;
    seen[k(&initial_south)] = 0;

    queue.push(Reverse(initial_east));
    queue.push(Reverse(initial_south));

    while let Some(Reverse(state)) = queue.pop() {
        // if we're at the goal, mark this as best available
        if state.current == goal && state.consecutive_steps >= min {
            return state.heat_loss;
        }

        let current = input.get(state.current);

        // get all the eligible neighbors
        for dir in state.get_eligible_directions(min, max) {
            let Some(neighbor) = current.get_neighbor(dir) else {
                continue;
            };

            let heat_loss = state.heat_loss + *neighbor.data;

            let consecutive_steps = if dir == state.direction {
                state.consecutive_steps + 1
            } else {
                1
            };

            let next = State {
                current: neighbor.coords,
                heat_loss,
                consecutive_steps,
                direction: dir,
            };

            // figure out if we should go to the next state
            let prev_cost = seen[k(&next)];
            if next.heat_loss < prev_cost {
                seen[k(&next)] = heat_loss;
                queue.push(Reverse(next));
            }
        }
    }

    unreachable!()
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1, problem2};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, 102)
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 94)
    }
}

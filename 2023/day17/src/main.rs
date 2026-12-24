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

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct State {
    heat_loss: u32,
    current: Coord,
    axis: Axis,
}

impl State {
    fn new(square: GridSquare<u32>, axis: Axis) -> Self {
        Self {
            current: square.coords,
            heat_loss: 0,
            axis,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Axis {
    Vertical,
    Horizontal,
}

impl From<CardinalDirection> for Axis {
    fn from(value: CardinalDirection) -> Self {
        match value {
            CardinalDirection::North | CardinalDirection::South => Self::Vertical,
            CardinalDirection::East | CardinalDirection::West => Self::Horizontal,
        }
    }
}

impl Axis {
    fn turns(&self) -> [CardinalDirection; 2] {
        match self {
            Axis::Vertical => [CardinalDirection::East, CardinalDirection::West],
            Axis::Horizontal => [CardinalDirection::North, CardinalDirection::South],
        }
    }
}

fn problem1(input: &Input) -> u32 {
    search(input, 1, 3)
}

fn problem2(input: &Input) -> u32 {
    search(input, 4, 10)
}

fn search(input: &Input, min: u32, max: u32) -> u32 {
    // we're going to pack 3 dimensions in the key: x, y and axis
    let mut seen = vec![u32::MAX; input.height * input.width * 2];
    let k = |s: &State| {
        let (x, y) = s.current;
        let a = match s.axis {
            Axis::Vertical => 0,
            Axis::Horizontal => 1,
        };

        (y * input.width + x) * 2 + a
    };

    let goal = (input.width - 1, input.height - 1);

    let mut queue: BinaryHeap<Reverse<State>> = BinaryHeap::new();

    // start by going Vertical and Horizontal from start
    let v = State::new(input.get((0, 0)), Axis::Vertical);
    let h = State::new(input.get((0, 0)), Axis::Horizontal);

    seen[k(&v)] = v.heat_loss;
    seen[k(&h)] = h.heat_loss;

    queue.push(Reverse(v));
    queue.push(Reverse(h));

    while let Some(Reverse(state)) = queue.pop() {
        // if we're at the goal, mark this as best available
        if state.current == goal {
            return state.heat_loss;
        }

        // get all the eligible neighbors
        for dir in state.axis.turns() {
            let mut current = input.get(state.current);
            let mut heat_loss = state.heat_loss;

            for steps in 1..=max {
                // we can't step off the grid, so stop going further
                let Some(neighbor) = current.get_neighbor(dir) else {
                    break;
                };

                // keep accumulating heat loss as we go this direction
                heat_loss += *neighbor.data;
                current = neighbor;

                let next = State {
                    heat_loss,
                    current: neighbor.coords,
                    axis: dir.into(),
                };

                let prev_cost = seen[k(&next)];
                // we can only go to the next state if we're above min steps and we've minimized
                // heat loss
                if steps >= min && next.heat_loss < prev_cost {
                    seen[k(&next)] = next.heat_loss;
                    queue.push(Reverse(next));
                }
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

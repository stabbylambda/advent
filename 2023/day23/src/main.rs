use std::collections::{BTreeMap, BTreeSet, VecDeque};

use common::{
    grid::{CardinalDirection, Coord, Grid},
    nom::parse_all,
    tiles,
};

common::main!(parse, problem1, problem2);

type Input = Grid<Tile>;

fn parse(input: &str) -> Input {
    parse_all(Tile::parse_grid, input)
}

tiles! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Tile {
        Forest = '#',
        Path = '.',
        SlopeNorth = '^',
        SlopeSouth = 'v',
        SlopeEast = '>',
        SlopeWest = '<',
    }
}

const DIRECTIONS: [CardinalDirection; 4] = [
    CardinalDirection::North,
    CardinalDirection::West,
    CardinalDirection::East,
    CardinalDirection::South,
];

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct State {
    steps: usize,
    position: usize,
    visited: u64,
}

impl State {
    fn from_start(start: usize) -> Self {
        Self {
            steps: 0,
            position: start,
            visited: 1 << start,
        }
    }

    fn move_to(&self, position: usize, cost: usize) -> Option<Self> {
        let bit = 1 << position;
        (self.visited & bit == 0).then_some(Self {
            steps: self.steps + cost,
            position,
            visited: self.visited | bit,
        })
    }
}

fn get_longest_path<F>(input: &Input, valid: F) -> usize
where
    F: Copy + Fn(Tile, CardinalDirection, Tile) -> bool,
{
    let start = (
        input
            .points
            .first()
            .unwrap()
            .iter()
            .position(|x| x == &Tile::Path)
            .unwrap(),
        0,
    );

    let end = (
        input
            .points
            .last()
            .unwrap()
            .iter()
            .position(|x| x == &Tile::Path)
            .unwrap(),
        input.height - 1,
    );

    let intersections = get_intersections(input, start, end);
    // we can store visited as a bitmask as long as we have less than 64 intersections
    assert!(intersections.len() <= 64);

    let start = intersections[&start];
    let end = intersections[&end];

    // pre-calculate an adjacency matrix so we don't have to index the map constantly
    let edges: Vec<Vec<Coord>> = intersections
        .keys()
        .map(|&c| {
            let edges: Vec<Coord> = get_edges(input, c, &intersections, valid)
                .into_iter()
                .map(|(to, cost)| (intersections[&to], cost))
                .collect();

            // if a node can get to the end, we only want to explore that edge
            match edges.iter().find(|&&(to, _)| to == end) {
                Some(&exit) => vec![exit],
                None => edges,
            }
        })
        .collect();

    let mut longest = 0;
    let mut queue = vec![State::from_start(start)];

    while let Some(state) = queue.pop() {
        if state.position == end {
            longest = longest.max(state.steps);
            continue;
        }

        let Some(next) = edges.get(state.position) else {
            continue;
        };

        for &(next, cost) in next {
            if let Some(new_state) = state.move_to(next, cost) {
                queue.push(new_state);
            }
        }
    }

    longest
}

fn get_edges(
    input: &Input,
    start: Coord,
    intersections: &BTreeMap<Coord, usize>,
    valid: impl Fn(Tile, CardinalDirection, Tile) -> bool,
) -> Vec<(Coord, usize)> {
    let mut results: Vec<(Coord, usize)> = vec![];
    let mut visited: BTreeSet<Coord> = BTreeSet::new();
    let mut queue = VecDeque::new();
    queue.push_back((start, 0));

    while let Some((current, cost)) = queue.pop_front() {
        if intersections.contains_key(&current) && current != start {
            results.push((current, cost));
            continue;
        }

        let current = input.get(current);
        let neighbors = current.neighbors();

        let valid_neighbors = DIRECTIONS
            .iter()
            .filter_map(|d| neighbors.get(*d).map(|n| (d, n)));

        for (d, n) in valid_neighbors {
            if valid(*current.data, *d, *n.data) && visited.insert(n.coords) {
                queue.push_back((n.coords, cost + 1));
            }
        }
    }

    results
}

fn get_intersections(input: &Input, start: Coord, end: Coord) -> BTreeMap<Coord, usize> {
    let mut intersections: BTreeSet<Coord> = input
        .iter()
        .filter(|x| x.data != &Tile::Forest)
        .filter_map(|x| {
            // we only care about non-forest tiles
            let valid_neighbors = x
                .neighbors()
                .iter()
                .filter(|x| x.data != &Tile::Forest)
                .count();

            (valid_neighbors > 2).then_some(x.coords)
        })
        .collect();

    // we also care about the start and end
    intersections.insert(start);
    intersections.insert(end);

    // turn this into an indexed list
    intersections
        .into_iter()
        .enumerate()
        .map(|x| (x.1, x.0))
        .collect()
}

fn problem1(input: &Input) -> usize {
    let valid = |current, dir, next| match (current, dir, next) {
        // can't go into the forest
        (_, _, Tile::Forest) => false,

        // can only go down the corresponding slope
        (Tile::SlopeNorth, d, _) => d == CardinalDirection::North,
        (Tile::SlopeSouth, d, _) => d == CardinalDirection::South,
        (Tile::SlopeEast, d, _) => d == CardinalDirection::East,

        // can't go up the opposing slope
        (_, CardinalDirection::North, Tile::SlopeSouth) => false,
        (_, CardinalDirection::South, Tile::SlopeNorth) => false,
        (_, CardinalDirection::East, Tile::SlopeWest) => false,
        (_, CardinalDirection::West, Tile::SlopeEast) => false,

        _ => true,
    };

    get_longest_path(input, valid)
}

fn problem2(input: &Input) -> usize {
    let valid = |current, dir, next| match (current, dir, next) {
        // can't go into the forest
        (_, _, Tile::Forest) => false,

        _ => true,
    };

    get_longest_path(input, valid)
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1, problem2};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, 94)
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 154)
    }
}

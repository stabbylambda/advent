use common::{
    grid::{CardinalDirection, Coord, Grid},
    nom::parse_all,
    tiles,
};
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet},
};

common::main!(parse, problem1, problem2);

type Input = Grid<Tile>;

tiles! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Tile {
        Start = 'S',
        End = 'E',
        Space = '.',
        Wall = '#',
    }
}

fn parse(input: &str) -> Input {
    parse_all(Tile::parse_grid, input)
}

#[derive(Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
struct Step(Coord, CardinalDirection);

impl Step {
    fn moves(&self, grid: &Grid<Tile>) -> impl Iterator<Item = (Step, usize)> {
        let Step(position, facing) = *self;

        let forward = grid
            .get_neighbor(position, facing)
            .filter(|x| *x.data != Tile::Wall);

        [
            forward.map(|x| (Step(x.coords, facing), 1)),
            Some((Step(position, facing.turn_left()), 1000)),
            Some((Step(position, facing.turn_right()), 1000)),
        ]
        .into_iter()
        .flatten()
    }
}

fn solve(input: &Input) -> (usize, usize) {
    let start = input.find(Tile::Start).unwrap();
    let end = input.find(Tile::End).unwrap();

    let start = Step(start.coords, CardinalDirection::East);
    let mut costs = HashMap::from([(start, 0)]);
    let mut previous: HashMap<Step, Vec<Step>> = HashMap::new();
    let mut queue = BinaryHeap::from([Reverse((0, start))]);

    while let Some(Reverse((cost, node))) = queue.pop() {
        // we've already found a cheaper way to get here
        if cost > costs[&node] {
            continue;
        }

        for (next, step) in node.moves(input) {
            let next_cost = cost + step;
            let known = costs.get(&next).copied().unwrap_or(usize::MAX);

            // we've already found a cheaper way to get to the next node too
            if next_cost > known {
                continue;
            }

            // keep track of backlinks so that we can reconstruct the paths
            previous.entry(next).or_default().push(node);

            if next_cost < known {
                costs.insert(next, next_cost);
                queue.push(Reverse((next_cost, next)));
            }
        }
    }

    // we can arrive at the end facing any direction, only the cheapest ones count
    let ends: Vec<(Step, usize)> = costs
        .iter()
        .filter(|(Step(position, _), _)| *position == end.coords)
        .map(|(&node, &cost)| (node, cost))
        .collect();

    let minimum_cost = ends.iter().map(|&(_, cost)| cost).min().unwrap();

    // walk backwards from the end over every tied route
    let mut stack: Vec<Step> = ends
        .into_iter()
        .filter(|&(_, c)| c == minimum_cost)
        .map(|(node, _)| node)
        .collect();

    let mut visited: HashSet<Step> = stack.iter().copied().collect();

    while let Some(node) = stack.pop() {
        for &p in previous.get(&node).into_iter().flatten() {
            if visited.insert(p) {
                stack.push(p);
            }
        }
    }

    let tiles = visited
        .into_iter()
        .map(|Step(position, _)| position)
        .collect::<HashSet<_>>()
        .len();

    (minimum_cost, tiles)
}

fn problem1(input: &Input) -> usize {
    solve(input).0
}

fn problem2(input: &Input) -> usize {
    solve(input).1
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1, problem2};
    #[test]
    fn first_small() {
        let input = include_str!("../test_small.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, 7036)
    }

    #[test]
    fn first_large() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, 11048)
    }
    #[test]
    fn second_small() {
        let input = include_str!("../test_small.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 45)
    }

    #[test]
    fn second_large() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 64)
    }
}

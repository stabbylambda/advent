use std::{
    collections::{HashMap, VecDeque},
    fmt::Display,
};

use common::{
    astar::shortest_path,
    grid::{CardinalDirection, Coord, Grid, HasNeighbors},
    nom::{parse_all, parse_grid},
};
use itertools::Itertools;
use nom::{
    branch::alt, bytes::complete::tag, character::complete::char, combinator::map,
    multi::separated_list1,
};

use CardinalDirection::*;

common::main!(parse, problem1, problem2);

type Input = Vec<Grid<Tile>>;

fn parse(input: &str) -> Input {
    parse_all(
        separated_list1(
            tag("\n\n"),
            parse_grid(alt((
                map(char('.'), |_| Tile::Path),
                map(char('#'), |_| Tile::Crystal),
                map(char('@'), |_| Tile::Robot),
                map(char('S'), |_| Tile::Shelter),
            ))),
        ),
        input,
    )
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tile {
    Path,
    Robot,
    Crystal,
    Shelter,
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            Tile::Path => '.',
            Tile::Crystal => '#',
            Tile::Robot => '@',
            Tile::Shelter => 'S',
        };
        write!(f, "{c}")
    }
}

fn problem1(input: &Input) -> usize {
    input
        .iter()
        .map(|grid| {
            grid.find_all(Tile::Robot)
                .cartesian_product(grid.find_all(Tile::Shelter))
                .filter_map(|(robot, shelter)| {
                    // run A* on every pairwise robot + shelter,
                    shortest_path(
                        robot.coords,
                        |&node| {
                            // find all neighbors that aren't crystals
                            grid.neighbors(node)
                                .iter()
                                .filter_map(|x| {
                                    (x.data != &Tile::Crystal).then_some(((x.coords), 1))
                                })
                                .collect_vec()
                        },
                        |&node| node == shelter.coords,
                        |_| 0,
                    )
                })
                .sum::<usize>()
        })
        .product()
}

fn broadcast(grid: &Grid<Tile>, current: &[Coord], dir: CardinalDirection) -> Vec<Coord> {
    current
        .iter()
        .map(|c| {
            let current = grid.get(*c);

            current
                .get_neighbor(dir)
                .filter(|n| n.data != &Tile::Crystal)
                .unwrap_or(current)
                .coords
        })
        .collect_vec()
}

fn distance_cache(grid: &Grid<Tile>) -> HashMap<Coord, usize> {
    let mut cache = HashMap::new();
    for shelter in grid.find_all(Tile::Shelter) {
        let mut queue = VecDeque::from([(shelter, 0)]);

        while let Some((x, dist)) = queue.pop_front() {
            cache.insert(x.coords, dist);

            for neighbor in x
                .neighbors()
                .iter()
                .filter(|n| n.data != &Tile::Crystal)
                .filter(|n| !cache.contains_key(&n.coords))
            {
                queue.push_back((*neighbor, dist + 1));
            }
        }
    }

    cache
}

fn problem2(input: &Input) -> usize {
    input
        .iter()
        .map(|grid| {
            let cache = distance_cache(grid);

            shortest_path(
                grid.find_all(Tile::Robot).map(|x| x.coords).collect_vec(),
                |current: &Vec<Coord>| {
                    [North, South, East, West].map(|dir| (broadcast(grid, current, dir), 1))
                },
                |x| {
                    x.iter()
                        .map(|x| grid.get(*x))
                        .all(|x| x.data == &Tile::Shelter)
                },
                |current: &Vec<Coord>| {
                    current
                        .iter()
                        .filter_map(|x| cache.get(x))
                        .max()
                        .cloned()
                        .unwrap()
                },
            )
            .unwrap()
        })
        .product()
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1, problem2};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, 48384);
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 11424)
    }
}

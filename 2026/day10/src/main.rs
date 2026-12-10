use std::fmt::Display;

use common::{
    dijkstra::{Edge, shortest_path},
    grid::Grid,
    nom::{parse_all, parse_grid},
};
use itertools::Itertools;
use nom::{
    branch::alt, bytes::complete::tag, character::complete::char, combinator::map,
    multi::separated_list1,
};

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

fn get_edges(grid: &Grid<Tile>) -> Vec<Vec<Edge>> {
    grid.iter()
        .map(|square| {
            // Crystals have no edges
            if square.data == &Tile::Crystal {
                return vec![];
            }

            square
                .neighbors()
                .iter()
                .filter_map(|n| {
                    if n.data == &Tile::Crystal {
                        return None;
                    }

                    Some(Edge::from_map_square(n))
                })
                .collect()
        })
        .collect()
}

fn problem1(input: &Input) -> usize {
    input
        .iter()
        .map(|grid| {
            let adj_list = get_edges(grid);

            grid.iter()
                .filter(|x| x.data == &Tile::Robot)
                .cartesian_product(
                    grid.iter()
                        .filter(|x| x.data == &Tile::Shelter)
                        .collect_vec(),
                )
                .filter_map(|(robot, shelter)| {
                    // run dijkstra on every pairwise robot + shelter,
                    shortest_path(&adj_list, robot.get_grid_index(), shelter.get_grid_index())
                })
                .sum::<usize>()
        })
        .product()
}

fn problem2(input: &Input) -> u32 {
    0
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
        assert_eq!(result, 0)
    }
}

use std::fmt::Display;

use common::{
    grid::{Grid, Neighbors},
    nom::{parse_all, parse_grid},
};
use nom::{branch::alt, character::complete::char, combinator::map};

use crate::Tile::{
    BottomLeft, BottomRight, Damaged, Horizontal, Obstruction, TopLeft, TopRight, Vertical,
};

common::main!(parse, problem1, problem2);

type Input = Grid<Tile>;

fn parse(input: &str) -> Input {
    parse_all(
        parse_grid(alt((
            map(char('.'), |_| Tile::Damaged),
            map(char('#'), |_| Tile::Obstruction),
            map(char('|'), |_| Tile::Vertical),
            map(char('-'), |_| Tile::Horizontal),
            map(char('F'), |_| Tile::TopLeft),
            map(char('7'), |_| Tile::TopRight),
            map(char('L'), |_| Tile::BottomLeft),
            map(char('J'), |_| Tile::BottomRight),
        ))),
        input,
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Damaged,
    Obstruction,
    Vertical,
    Horizontal,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            Tile::Vertical => '|',
            Tile::Horizontal => '-',
            Tile::TopLeft => 'F',
            Tile::BottomLeft => 'L',
            Tile::TopRight => '7',
            Tile::BottomRight => 'J',
            Tile::Damaged => '.',
            Tile::Obstruction => '#',
        };
        write!(f, "{c}")
    }
}

struct Connections {
    north: Option<bool>,
    south: Option<bool>,
    east: Option<bool>,
    west: Option<bool>,
}

impl Connections {
    fn new(
        (north, east, south, west): (Option<bool>, Option<bool>, Option<bool>, Option<bool>),
    ) -> Self {
        Connections {
            north,
            east,
            south,
            west,
        }
    }
}

impl Tile {
    fn connections(&self) -> Connections {
        match self {
            Damaged => Connections::new((None, None, None, None)),
            Obstruction => Connections::new((Some(false), Some(false), Some(false), Some(false))),
            Vertical => Connections::new((Some(true), Some(false), Some(true), Some(false))),
            Horizontal => Connections::new((Some(false), Some(true), Some(false), Some(true))),
            TopLeft => Connections::new((Some(false), Some(true), Some(true), Some(false))),
            TopRight => Connections::new((Some(false), Some(false), Some(true), Some(true))),
            BottomLeft => Connections::new((Some(true), Some(true), Some(false), Some(false))),
            BottomRight => Connections::new((Some(true), Some(false), Some(false), Some(true))),
        }
    }

    fn deduce(&self, n: Neighbors<Tile>) -> Option<Tile> {
        // if we're not damaged there are no other potential solutions
        if self != &Self::Damaged {
            return None;
        };

        let north = n
            .north
            .map(|x| x.data)
            .unwrap_or(&Tile::Obstruction)
            .connections()
            .south;
        let east = n
            .east
            .map(|x| x.data)
            .unwrap_or(&Tile::Obstruction)
            .connections()
            .west;
        let south = n
            .south
            .map(|x| x.data)
            .unwrap_or(&Tile::Obstruction)
            .connections()
            .north;
        let west = n
            .west
            .map(|x| x.data)
            .unwrap_or(&Tile::Obstruction)
            .connections()
            .east;

        match (north, east, south, west) {
            (Some(false), _, _, Some(false)) => Some(Tile::TopLeft),
            (_, Some(true), Some(true), _) => Some(Tile::TopLeft),

            (Some(false), Some(false), _, _) => Some(Tile::TopRight),
            (_, _, Some(true), Some(true)) => Some(Tile::TopRight),

            (_, _, Some(false), Some(false)) => Some(Tile::BottomLeft),
            (Some(true), Some(true), _, _) => Some(Tile::BottomLeft),

            (_, Some(false), Some(false), _) => Some(Tile::BottomRight),
            (Some(true), _, _, Some(true)) => Some(Tile::BottomRight),

            (Some(true), _, Some(true), _) => Some(Tile::Vertical),
            (_, Some(false), _, Some(false)) => Some(Tile::Vertical),

            (_, Some(true), _, Some(true)) => Some(Tile::Horizontal),
            (Some(false), _, Some(false), _) => Some(Tile::Horizontal),

            _ => None,
        }
    }
}

fn print_time(grid: &Grid<Tile>) -> usize {
    grid.iter()
        .map(|x| {
            let base = match x.data {
                Damaged => 0,
                Obstruction => 0,
                Vertical => 2,
                Horizontal => 3,
                TopLeft => 5,
                TopRight => 7,
                BottomLeft => 11,
                BottomRight => 13,
            };

            let (x, y) = x.coords;
            let position_factor = 1 + y + (1000 * x);

            base * position_factor
        })
        .sum()
}

fn fix_grid(input: &Input) -> Grid<Tile> {
    let mut grid = input.clone();
    let mut updated = true;

    while updated {
        let mut new_grid = grid.clone();
        updated = false;

        for x in grid.iter() {
            if let Some(new) = x.data.deduce(x.neighbors()) {
                new_grid.set(x.coords, new);
                updated = true;
            }
        }

        grid = new_grid;
    }

    grid
}

fn problem1(input: &Input) -> usize {
    let grid = fix_grid(input);
    print_time(&grid)
}

fn problem2(input: &Input) -> u32 {
    let grid = fix_grid(input);
    println!("{grid}");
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
        assert_eq!(result, 1853455);
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 2663193)
    }
}

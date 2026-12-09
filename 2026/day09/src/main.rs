use CardinalDirection::*;
use std::fmt::Display;

use common::{
    grid::{CardinalDirection, Coord, Grid, GridSquare},
    nom::{parse_all, parse_grid},
};
use itertools::Itertools;
use nom::{branch::alt, character::complete::char, combinator::map};

use crate::Tile::{
    BottomLeft, BottomRight, Damaged, Horizontal, Obstruction, TopLeft, TopRight, Vertical,
};

common::main!(parse, problem1, problem2);

type Input = Grid<Tile>;

fn parse(input: &str) -> Input {
    parse_all(
        parse_grid(alt((
            map(char('.'), |_| Damaged),
            map(char('#'), |_| Obstruction),
            map(char('|'), |_| Vertical),
            map(char('-'), |_| Horizontal),
            map(char('F'), |_| TopLeft),
            map(char('7'), |_| TopRight),
            map(char('L'), |_| BottomLeft),
            map(char('J'), |_| BottomRight),
        ))),
        input,
    )
}

const DIRS: [CardinalDirection; 4] = [North, East, South, West];
const TRACES: [Tile; 6] = [
    Vertical,
    Horizontal,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
];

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
            Vertical => '|',
            Horizontal => '-',
            TopLeft => 'F',
            BottomLeft => 'L',
            TopRight => '7',
            BottomRight => 'J',
            Damaged => '.',
            Obstruction => '#',
        };
        write!(f, "{c}")
    }
}

impl Tile {
    fn connects(&self, dir: CardinalDirection) -> Option<bool> {
        match self {
            Damaged => None,
            Obstruction => Some(false),
            Vertical => Some(matches!(dir, North | South)),
            Horizontal => Some(matches!(dir, East | West)),
            TopLeft => Some(matches!(dir, South | East)),
            TopRight => Some(matches!(dir, South | West)),
            BottomLeft => Some(matches!(dir, North | East)),
            BottomRight => Some(matches!(dir, North | West)),
        }
    }

    fn time(&self, (x, y): Coord) -> usize {
        let base = match &self {
            Damaged | Obstruction => 0,
            Vertical => 2,
            Horizontal => 3,
            TopLeft => 5,
            TopRight => 7,
            BottomLeft => 11,
            BottomRight => 13,
        };

        let position_factor = 1 + y + (1000 * x);

        base * position_factor
    }
}

fn candidates(sq: &GridSquare<Tile>) -> Vec<Tile> {
    TRACES
        .into_iter()
        .filter(|x| {
            DIRS.iter().all(|&d| {
                let want = sq
                    .get_neighbor(d)
                    .map(|n| n.data.connects(d.opposite()))
                    .unwrap_or(Some(false));
                want.is_none() || want == x.connects(d)
            })
        })
        .collect_vec()
}

fn print_time(grid: &Grid<Tile>) -> usize {
    grid.iter().map(|x| x.data.time(x.coords)).sum()
}

fn fix_grid(input: &Input) -> Option<(Grid<Tile>, Vec<Coord>)> {
    let mut grid = input.clone();
    let mut updated = true;
    let mut updated_tiles = vec![];

    while updated {
        let mut new_grid = grid.clone();
        updated = false;

        for x in grid.iter().filter(|x| x.data == &Damaged) {
            let possible = candidates(&x);
            if possible.is_empty() {
                return None;
            }

            if let [new] = possible[..] {
                new_grid.set(x.coords, new);
                updated_tiles.push(x.coords);
                updated = true;
            }
        }

        grid = new_grid;
    }

    Some((grid, updated_tiles))
}

fn connecting_neighbors<'a>(map_square: &GridSquare<'a, Tile>) -> Vec<GridSquare<'a, Tile>> {
    DIRS.into_iter()
        .filter(|&d| map_square.data.connects(d) == Some(true))
        .filter_map(|d| {
            map_square
                .get_neighbor(d)
                .filter(|n| n.data.connects(d.opposite()) == Some(true))
        })
        .collect_vec()
}

fn find_path(grid: &Input, start: Coord) -> Option<usize> {
    let (mut prev, mut current, mut len) = (start, start, 0);

    loop {
        let next = connecting_neighbors(&grid.get(current))
            .iter()
            .map(|x| x.coords)
            .find(|&x| x != prev)?;

        (prev, current) = (current, next);
        len += 1;

        // if we got back to where we started, then we have a loop
        if current == start {
            return Some(len);
        }
    }
}

fn solve_trace(input: &Input) -> Option<Grid<Tile>> {
    // first fix as many things as possible?
    let (grid, _) = fix_grid(input)?;

    let trace_count = grid.iter().filter(|x| x.data != &Obstruction).count();

    let mut stack: Vec<Grid<Tile>> = vec![grid];
    while let Some(grid) = stack.pop() {
        // find the first damaged cell we want to work on
        let Some(x) = grid.iter().find(|x| x.data == &Damaged) else {
            // if there are no damaged cells, then we need to find a non-obstruction and check that
            // we have a fully closed trace
            let start = grid.iter().find(|x| x.data != &Obstruction)?;

            // the path is closed and contains all non-obstruction points
            if let Some(n) = find_path(&grid, start.coords)
                && n == trace_count
            {
                return Some(grid);
            }

            continue;
        };

        // get all the candidates for replacing the damaged cell
        for t in candidates(&x) {
            // update the grid with that tile
            let mut new_grid = grid.clone();
            new_grid.set(x.coords, t);

            // run fix_grid so we can trim the search space
            let Some((new_grid, fixed)) = fix_grid(&new_grid) else {
                continue;
            };

            // check if there are any short loops caused by the new fixes
            let short_loop = fixed
                .iter()
                .any(|x| matches!(find_path(&new_grid, *x), Some(n) if n < trace_count));

            if !short_loop {
                stack.push(new_grid);
            }
        }
    }

    None
}

fn problem1(input: &Input) -> usize {
    let (grid, _) = fix_grid(input).unwrap();
    print_time(&grid)
}

fn problem2(input: &Input) -> usize {
    let grid = solve_trace(input).unwrap();
    print_time(&grid)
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

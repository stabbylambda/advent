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

fn candidates(sq: &GridSquare<Tile>) -> impl Iterator<Item = Tile> + use<> {
    let want = DIRS.map(|d| {
        sq.get_neighbor(d)
            .map(|n| n.data.connects(d.opposite()))
            .unwrap_or(Some(false))
    });

    TRACES.into_iter().filter(move |t| {
        DIRS.iter()
            .zip(want)
            .all(|(&d, w)| w.is_none() || w == t.connects(d))
    })
}

fn print_time(grid: &Grid<Tile>) -> usize {
    grid.iter().map(|x| x.data.time(x.coords)).sum()
}

fn propagate(grid: &mut Grid<Tile>, mut queue: Vec<Coord>) -> Option<Vec<Coord>> {
    // take a list of updated tiles and fix neighbor tiles until we can't anymore
    let mut fixed = vec![];

    while let Some(c) = queue.pop() {
        let sq = grid.get(c);
        if sq.data != &Damaged {
            continue;
        }

        match candidates(&sq).at_most_one() {
            Ok(None) => return None,
            Ok(Some(new)) => {
                // setting this tile may force its neighbors
                queue.extend(sq.neighbors().iter().map(|n| n.coords));
                grid.set(c, new);
                fixed.push(c);
            }
            Err(_) => {}
        }
    }

    Some(fixed)
}

fn fix_grid(input: &Input) -> Option<Grid<Tile>> {
    let mut grid = input.clone();
    let damaged = grid.find_all(Damaged).map(|x| x.coords).collect_vec();
    propagate(&mut grid, damaged)?;
    Some(grid)
}

fn find_path(grid: &Input, start: Coord) -> Option<usize> {
    let next = |current: Coord, exclude: Coord| {
        let sq = grid.get(current);

        DIRS.into_iter().find_map(|d| {
            if let Some(true) = sq.data.connects(d)
                && let Some(n) = sq.get_neighbor(d)
                && n.coords != exclude
                && let Some(true) = n.data.connects(d.opposite())
            {
                Some(n.coords)
            } else {
                None
            }
        })
    };

    // Start walking in opposite directions
    let mut a = next(start, start)?;
    let mut b = next(start, a)?;

    let (mut prev_a, mut prev_b) = (start, start);
    let mut len = 2;

    // Walk until we meet or either side hits a dead end
    while a != b {
        (prev_a, a) = (a, next(a, prev_a)?);
        (prev_b, b) = (b, next(b, prev_b)?);
        len += 2;
    }

    Some(len)
}

fn solve_trace(input: &Input) -> Option<Grid<Tile>> {
    // first fix as many things as possible
    let grid = fix_grid(input)?;

    let trace_count = grid.iter().filter(|x| x.data != &Obstruction).count();

    let damaged = grid.find_all(Damaged).map(|sq| sq.coords).collect_vec();
    let mut stack = vec![(grid, damaged.iter())];

    while let Some((grid, mut remaining)) = stack.pop() {
        // find the first damaged cell we want to work on
        let Some(x) = remaining.find_map(|&c| {
            let sq = grid.get(c);
            (*sq.data == Damaged).then_some(sq)
        }) else {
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

            // only the guessed tile's neighbors can be newly forced, so start there
            let neighbors = x.neighbors().iter().map(|n| n.coords).collect_vec();
            let Some(fixed) = propagate(&mut new_grid, neighbors) else {
                continue;
            };

            // check if there are any short loops caused by the new fixes
            let short_loop = fixed
                .iter()
                .any(|x| matches!(find_path(&new_grid, *x), Some(n) if n < trace_count));

            if !short_loop {
                stack.push((new_grid, remaining.clone()));
            }
        }
    }

    None
}

fn problem1(input: &Input) -> usize {
    let grid = fix_grid(input).unwrap();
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

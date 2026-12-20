use common::{
    grid::{CardinalDirection, Grid, Position},
    nom::parse_all,
    tiles,
};
use std::collections::BTreeSet;

common::main!(parse, problem1, problem2);

type Input = Grid<Tile>;

tiles! {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Tile {
        Guard = '^',
        Obstruction = '#',
        Space = '.',
    }
}

fn parse(input: &str) -> Input {
    parse_all(Tile::parse_grid, input)
}

fn walk(grid: &Grid<Tile>, mut position: Position) -> Option<Vec<Position>> {
    let mut visited = vec![];
    let mut turns: BTreeSet<_> = BTreeSet::new();
    visited.push(position);

    while let Some(next) = grid.get_neighbor(position.0, position.1) {
        if next.data == &Tile::Obstruction {
            position = position.turn_right();
            if !turns.insert(position) {
                // we've turned here before, so we're in a loop
                return None;
            }
        } else {
            position = position.step();
            visited.push(position);
        }
    }

    Some(visited)
}

fn get_start(input: &Input) -> Position {
    input
        .find(Tile::Guard)
        .map(|x| Position::new(x.coords, CardinalDirection::North))
        .expect("No guard?")
}

fn problem1(input: &Input) -> usize {
    let position = get_start(input);
    let visited = walk(input, position).expect("Something's wrong with the grid");
    let unique = BTreeSet::from_iter(visited.iter().map(|x| x.0));
    unique.len()
}

fn problem2(input: &Input) -> usize {
    let position = get_start(input);
    let visited = walk(input, position).expect("Something's wrong with the grid");

    let mut grid = input.clone();
    let mut seen = BTreeSet::from([position.0]);
    let mut obstacles = 0;

    // we don't want to start from the guard every time, we can start from the point before the obstacle
    for pair in visited.windows(2) {
        let (prev, next) = (pair[0], pair[1]);
        // if we've been here before, move on
        if !seen.insert(next.0) {
            continue;
        }

        // place the obstacle
        grid.set(next.0, Tile::Obstruction);

        //walk from the position before the obstacle
        if walk(&grid, prev).is_none() {
            obstacles += 1;
        }

        // reset it back to a space
        grid.set(next.0, Tile::Space);
    }

    obstacles
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1, problem2};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, 41)
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 6)
    }
}

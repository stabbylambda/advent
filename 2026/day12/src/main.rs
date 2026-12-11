use std::{collections::HashMap, fmt::Display};

use CardinalDirection::*;
use common::{
    astar::shortest_path,
    grid::{CardinalDirection, Grid},
    nom::{parse_all, parse_grid},
};
use itertools::Itertools;
use nom::{
    Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{anychar, char, none_of},
    combinator::value,
    multi::separated_list1,
    sequence::{delimited, terminated},
};

common::main!(parse, problem1, problem2);

type Input = Vec<Room>;

struct Room {
    id: char,
    recursive: Grid<char>,
    normal: Grid<Tile>,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
enum Tile {
    Space,
    Wall,
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            Tile::Space => '.',
            Tile::Wall => '#',
        };

        write!(f, "{c}")
    }
}

fn parse(input: &str) -> Input {
    parse_all(
        separated_list1(
            tag("\n\n\n"),
            (
                delimited(tag("Room \""), anychar, tag("\":\n\n")),
                terminated(parse_grid(none_of("\n")), tag("\n\n")),
                parse_grid(alt((
                    value(Tile::Space, char('.')),
                    value(Tile::Wall, char('#')),
                ))),
            )
                .map(|(id, recursive, normal)| Room {
                    id,
                    recursive,
                    normal,
                }),
        ),
        input,
    )
}

fn problem1(input: &Input) -> usize {
    // of course there's got to be a dynamic programming problem
    let mut dp: HashMap<(usize, char, CardinalDirection, CardinalDirection), usize> =
        HashMap::new();

    let Grid { width, height, .. } = input[0].normal;

    // I suppose we could have derived this without a priori knowledge, but an inspection of the
    // data reveals that entrances are only ever in the middle of the grids.
    let entrances = [
        (North, (width / 2, 0)),
        (South, (width / 2, height - 1)),
        (West, (0, height / 2)),
        (East, (width - 1, height / 2)),
    ];

    // initial T room + eight recursions
    for depth in 0..=9 {
        for room in input {
            for [&(start_dir, start_coord), &(end_dir, end_coord)] in
                entrances.iter().array_combinations()
            {
                let steps = if depth == 0 {
                    // A* between the two entrances in the normal version of the room
                    shortest_path(
                        start_coord,
                        |x| {
                            room.normal
                                .get(*x)
                                .neighbors()
                                .iter()
                                .filter_map(|n| (n.data == &Tile::Space).then_some((n.coords, 1)))
                                .collect_vec()
                        },
                        |&x| x == end_coord,
                        |_| 0,
                    )
                } else {
                    // A* that takes into account moving between rooms and accumulating the results
                    // from the last level
                    shortest_path(
                        (start_coord, start_dir),
                        |&(coord, dir)| {
                            let square = room.recursive.get(coord);
                            let mut next = vec![];

                            // cross this room to one of its other edges
                            for (&other, &steps) in [North, South, East, West]
                                .iter()
                                .filter(|d| **d != dir)
                                .filter_map(|other| {
                                    // account for the cost of crossing the nested room
                                    dp.get(&(depth - 1, *square.data, dir, *other))
                                        .map(|x| (other, x))
                                })
                            {
                                next.push(((coord, other), steps));
                            }

                            // step through the doorway into the next room
                            if let Some(n) = square.get_neighbor(dir) {
                                next.push(((n.coords, dir.opposite()), 1));
                            }

                            next
                        },
                        |&x| x == (end_coord, end_dir),
                        |_| 0,
                    )
                };

                // we have to account for both directions since array_combinations only produces one
                // direction
                if let Some(steps) = steps {
                    dp.insert((depth, room.id, start_dir, end_dir), steps);
                    dp.insert((depth, room.id, end_dir, start_dir), steps);
                }
            }
        }
    }

    *dp.get(&(9, 'T', West, East)).unwrap()
}

fn problem2(_input: &Input) -> String {
    "Merry Christmas!".to_string()
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, 19472200);
    }
}

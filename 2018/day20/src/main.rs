use std::collections::HashMap;

use common::{
    nom::{parse_all, tile},
    tiles,
};
use nom::{
    IResult, Parser,
    branch::alt,
    character::complete::char,
    combinator::{map, opt},
    multi::{many1, separated_list1},
    sequence::delimited,
};

common::main!(parse, problem1, problem2);

#[derive(Debug)]
enum Step {
    Dir(Direction),
    Branch(Vec<Vec<Step>>),
}
tiles! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Direction {
        North = 'N',
        South = 'S',
        East = 'E',
        West = 'W',
    }
}

impl Direction {
    fn move_room(&self, (x, y): (usize, usize)) -> (usize, usize) {
        match self {
            Direction::North => (x, y - 1),
            Direction::South => (x, y + 1),
            Direction::East => (x + 1, y),
            Direction::West => (x - 1, y),
        }
    }
}

type DistanceMap = HashMap<(usize, usize), usize>;
type Input = DistanceMap;

fn direction(s: &str) -> IResult<&str, Step> {
    map(tile, Step::Dir).parse(s)
}

fn branches(s: &str) -> IResult<&str, Step> {
    map(
        delimited(char('('), separated_list1(char('|'), opt(path)), char(')')),
        |x| Step::Branch(x.into_iter().flatten().collect()),
    )
    .parse(s)
}

fn path(s: &str) -> IResult<&str, Vec<Step>> {
    many1(alt((direction, branches))).parse(s)
}

fn create_map(
    mut from: (usize, usize),
    mut distance: usize,
    steps: &[Step],
    distances: &mut DistanceMap,
) {
    for step in steps {
        match step {
            Step::Dir(d) => {
                let to = d.move_room(from);
                // we went through a door
                distance += 1;

                // get the adjacency list from where we're at
                distances
                    .entry(to)
                    .and_modify(|x| *x = (*x).min(distance))
                    .or_insert(distance);

                from = to;
            }
            Step::Branch(branches) => {
                for branch in branches {
                    create_map(from, distance, branch, distances);
                }
            }
        }
    }
}

/// Walk the whole regex, returning the distance to each room
fn parse(input: &str) -> Input {
    let steps = parse_all(delimited(char('^'), path, char('$')), input);

    // build up the map from the steps, start from 5000, 5000 so we don't have to go in and out of usize's or risk underflow
    let mut distances: DistanceMap = HashMap::new();
    create_map((5000, 5000), 0, &steps, &mut distances);
    distances
}

fn problem1(distances: &Input) -> usize {
    *distances.values().max().unwrap()
}

fn problem2(distances: &Input) -> usize {
    distances.values().filter(|x| **x >= 1000).count()
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1};
    #[test]
    fn first() {
        let cases = [
            ("^WNE$", 3),
            ("^ENWWW(NEEE|SSE(EE|N))$", 10),
            ("^ENNWSWW(NEWS|)SSSEEN(WNSE|)EE(SWEN|)NNN$", 18),
            ("^ESSWWN(E|NNENN(EESS(WNSE|)SSS|WWWSSSSE(SW|NNNE)))$", 23),
            (
                "^WSSEESWWWNW(S|NENNEEEENN(ESSSSW(NWSW|SSEN)|WSWWN(E|WWS(E|SS))))$",
                31,
            ),
        ];
        for (input, expected) in cases {
            let input = parse(input);
            let result = problem1(&input);
            assert_eq!(result, expected);
        }
    }
}

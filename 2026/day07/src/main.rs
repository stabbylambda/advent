use std::collections::HashMap;

use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{alpha1, char, isize, newline},
    combinator::map,
    multi::separated_list1,
    sequence::{preceded, separated_pair, terminated},
};

fn main() {
    let input = common::read_input!();
    let input = parse(input);

    let score = problem1(&input);
    println!("problem 1 score: {score}");

    let score = problem2(&input);
    println!("problem 2 score: {score}");
}

type Input<'a> = Vec<(&'a str, Instruction<'a>)>;

#[derive(Clone, Copy, Debug)]
enum Instruction<'a> {
    Absolute(isize, isize),
    Relative(isize, isize, &'a str),
    Between(&'a str, &'a str),
}

fn parse(input: &str) -> Input<'_> {
    let result: IResult<&str, Input> = separated_list1(
        newline,
        alt((
            map(
                (
                    terminated(alpha1, tag(" is at ")),
                    separated_pair(isize, char(','), isize),
                ),
                |(id, (x, y))| (id, Instruction::Absolute(x, y)),
            ),
            map(
                (
                    terminated(alpha1, tag(" is ")),
                    separated_pair(isize, char(','), isize),
                    preceded(tag(" from "), alpha1),
                ),
                |(id, (x, y), from)| (id, Instruction::Relative(x, y, from)),
            ),
            map(
                (
                    terminated(alpha1, tag(" is between ")),
                    terminated(alpha1, tag(" and ")),
                    alpha1,
                ),
                |(id, a, b)| (id, Instruction::Between(a, b)),
            ),
        )),
    )
    .parse(input);

    result.unwrap().1
}

fn search(map: &HashMap<&str, Instruction>, id: &str) -> (isize, isize) {
    let i = map.get(id).unwrap();
    match i {
        Instruction::Absolute(x, y) => (*x, *y),
        Instruction::Relative(x1, y1, other) => {
            let (x2, y2) = search(map, other);
            (x1 + x2, y1 + y2)
        }
        Instruction::Between(a, b) => {
            let (x1, y1) = search(map, a);
            let (x2, y2) = search(map, b);

            ((x1 + x2) / 2, (y1 + y2) / 2)
        }
    }
}

fn problem1(input: &Input) -> String {
    let map: HashMap<&str, Instruction> = HashMap::from_iter(input.iter().map(|(id, x)| (*id, *x)));

    let (x, y) = search(&map, "SHOVEL");

    format!("{x},{y}")
}

fn problem2(_input: &Input) -> String {
    // I know I'm going to have to use either z3 or a lineaer algebra library here
    // or some god awful DFS
    todo!()
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, "10185,13797");
    }
}

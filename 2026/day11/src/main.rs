use common::nom::parse_all;
use nom::{
    Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{i64, newline},
    combinator::{map, opt},
    multi::separated_list1,
    sequence::{delimited, preceded},
};

common::main!(parse, problem1, problem2);

type Input = Vec<Instruction>;

#[derive(Debug)]
enum Instruction {
    Add(i64, Option<Condition>),
    Subtract(i64, Option<Condition>),
}

#[derive(Debug)]
enum Condition {
    LessThan(i64),
    GreaterThan(i64),
}

fn parse(input: &str) -> Input {
    let condition = |s| {
        alt((
            map(preceded(tag(" if acc < "), i64), |x| Condition::LessThan(x)),
            map(preceded(tag(" if acc > "), i64), |x| {
                Condition::GreaterThan(x)
            }),
        ))
        .parse(s)
    };

    parse_all(
        separated_list1(
            newline,
            alt((
                map(
                    (preceded(tag("acc = acc + "), i64), opt(condition)),
                    |(x, c)| Instruction::Add(x, c),
                ),
                map(
                    (delimited(tag("acc = "), i64, tag(" - acc")), opt(condition)),
                    |(x, c)| Instruction::Subtract(x, c),
                ),
            )),
        ),
        input,
    )
}

fn problem1(input: &Input) -> i64 {
    let mut acc = 2026;
    for instruction in input {
        match instruction {
            Instruction::Add(x, None) => acc += x,
            Instruction::Add(x, Some(Condition::LessThan(y))) if acc < *y => acc += x,
            Instruction::Add(x, Some(Condition::GreaterThan(y))) if acc > *y => acc += x,

            Instruction::Subtract(x, None) => acc = x - acc,
            Instruction::Subtract(x, Some(Condition::LessThan(y))) if acc < *y => acc = x - acc,
            Instruction::Subtract(x, Some(Condition::GreaterThan(y))) if acc > *y => acc = x - acc,

            _ => {}
        }
    }
    acc
}

fn problem2(_input: &Input) -> u32 {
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
        assert_eq!(result, 3545);
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 0)
    }
}

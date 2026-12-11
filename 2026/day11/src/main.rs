use common::nom::parse_all;
use itertools::Itertools;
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
use Condition::*;
use Instruction::*;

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
            map(preceded(tag(" if acc < "), i64), |x| LessThan(x)),
            map(preceded(tag(" if acc > "), i64), |x| GreaterThan(x)),
        ))
        .parse(s)
    };

    parse_all(
        separated_list1(
            newline,
            alt((
                map(
                    (preceded(tag("acc = acc + "), i64), opt(condition)),
                    |(x, c)| Add(x, c),
                ),
                map(
                    (delimited(tag("acc = "), i64, tag(" - acc")), opt(condition)),
                    |(x, c)| Subtract(x, c),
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
            Add(x, None) => acc += x,
            Add(x, Some(LessThan(y))) if acc < *y => acc += x,
            Add(x, Some(GreaterThan(y))) if acc > *y => acc += x,

            Subtract(x, None) => acc = x - acc,
            Subtract(x, Some(LessThan(y))) if acc < *y => acc = x - acc,
            Subtract(x, Some(GreaterThan(y))) if acc > *y => acc = x - acc,

            _ => {}
        }
    }
    acc
}

fn problem2(input: &Input) -> i64 {
    input
        .iter()
        .rev()
        .fold(vec![(2026, 2026)], |ranges, instruction| {
            ranges
                .iter()
                .flat_map(|&(low, high)| {
                    let (new_low, new_high) = match instruction {
                        Add(x, _) => (low - x, high - x),
                        Subtract(x, _) => (x - high, x - low),
                    };

                    // split ranges that have conditions, otherwise pass through
                    match instruction {
                        Add(_, None) | Subtract(_, None) => vec![(new_low, new_high)],
                        Add(_, Some(LessThan(y))) | Subtract(_, Some(LessThan(y))) => {
                            vec![(new_low, new_high.min(y - 1)), (low.max(*y), high)]
                        }
                        Add(_, Some(GreaterThan(y))) | Subtract(_, Some(GreaterThan(y))) => {
                            vec![(new_low.max(y + 1), new_high), (low, high.min(*y))]
                        }
                    }
                })
                //only keep valid ranges
                .filter(|(low, high)| low <= high)
                .sorted()
                // merge ranges together
                .coalesce(|(al, ah), (bl, bh)| {
                    if bl <= ah + 1 {
                        Ok((al, ah.max(bh)))
                    } else {
                        Err(((al, ah), (bl, bh)))
                    }
                })
                .collect_vec()
        })
        .iter()
        // sum all the elements in the ranges
        .map(|&(low, high)| high - low + 1)
        .sum()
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
        assert_eq!(result, 40)
    }
}

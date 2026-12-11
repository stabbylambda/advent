use common::nom::parse_all;
use itertools::Itertools;
use nom::{
    Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{i64, newline},
    combinator::opt,
    multi::separated_list1,
    sequence::{preceded, terminated},
};

common::main!(parse, problem1, problem2);
use Condition::*;
use Operation::*;

type Input = Vec<Instruction>;
type Instruction = (Operation, Option<Condition>);

#[derive(Debug)]
enum Operation {
    Add(i64),
    Subtract(i64),
}

#[derive(Debug)]
enum Condition {
    LessThan(i64),
    GreaterThan(i64),
}

fn parse(input: &str) -> Input {
    let operation = preceded(
        tag("acc = "),
        alt((
            preceded(tag("acc + "), i64).map(Add),
            terminated(i64, tag(" - acc")).map(Subtract),
        )),
    );

    let condition = preceded(
        tag(" if acc "),
        alt((
            preceded(tag("< "), i64).map(LessThan),
            preceded(tag("> "), i64).map(GreaterThan),
        )),
    );

    parse_all(separated_list1(newline, (operation, opt(condition))), input)
}

fn problem1(input: &Input) -> i64 {
    input.iter().fold(2026, |acc, (operation, condition)| {
        let applies = match condition {
            None => true,
            Some(LessThan(y)) => acc < *y,
            Some(GreaterThan(y)) => acc > *y,
        };

        match operation {
            Add(x) if applies => acc + x,
            Subtract(x) if applies => x - acc,
            _ => acc,
        }
    })
}

fn problem2(input: &Input) -> i64 {
    input
        .iter()
        .rev()
        .fold(vec![(2026, 2026)], |ranges, (operation, condition)| {
            ranges
                .iter()
                .flat_map(|&(low, high)| {
                    let (new_low, new_high) = match operation {
                        Add(x) => (low - x, high - x),
                        Subtract(x) => (x - high, x - low),
                    };

                    // split ranges that have conditions, otherwise pass through
                    match condition {
                        None => vec![(new_low, new_high)],
                        Some(LessThan(y)) => {
                            vec![(new_low, new_high.min(y - 1)), (low.max(*y), high)]
                        }
                        Some(GreaterThan(y)) => {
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

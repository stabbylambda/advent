use std::collections::{HashSet, VecDeque};

use common::{digits, nom::single_digit};
use itertools::{Itertools, repeat_n};
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{char, space1},
    combinator::map,
    multi::separated_list1,
    sequence::{delimited, preceded, separated_pair},
};

fn main() {
    let input = common::read_input!();
    let input = parse(input);

    let score = problem1(&input);
    println!("problem 1 score: {score}");

    let score = problem2(&input);
    println!("problem 2 score: {score}");
}

type Input = Vec<Button>;

#[derive(Debug)]
enum Button {
    Digit(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u8, u8),
    Octal,
    Backspace,
}

impl Button {
    fn press(&self, display: u64) -> u64 {
        match self {
            Button::Digit(d) => display * 10 + d,
            Button::Multiply(d) => display * d,
            Button::Divide(d) => display / d,
            Button::Replace(a, b) => {
                // there's probably a much better way to do this
                let d = digits(display as usize);
                let v = d
                    .iter()
                    .map(|x| if x == a { *b as u64 } else { *x as u64 })
                    .collect_vec();
                to_number(&v)
            }
            Button::Octal => format!("{display:o}").parse().unwrap(),
            Button::Backspace => display / 10,
        }
    }
}

pub fn to_number(value: &[u64]) -> u64 {
    value.iter().fold(0, |acc, x| (acc * 10) + x)
}

fn parse(input: &str) -> Input {
    let result: IResult<&str, Input> = separated_list1(
        space1,
        delimited(
            char('['),
            alt((
                map(
                    separated_pair(single_digit, tag("->"), single_digit),
                    |(a, b)| Button::Replace(a as u8, b as u8),
                ),
                map(preceded(char('*'), single_digit), |x| {
                    Button::Multiply(x.into())
                }),
                map(preceded(char('/'), single_digit), |x| {
                    Button::Divide(x.into())
                }),
                map(tag("oct"), |_| Button::Octal),
                map(tag("bksp"), |_| Button::Backspace),
                map(single_digit, |x| Button::Digit(x.into())),
            )),
            char(']'),
        ),
    )
    .parse(input);

    result.unwrap().1
}

fn problem1(input: &Input) -> u64 {
    let set: HashSet<u64> = HashSet::from_iter(
        repeat_n(input, 3)
            .multi_cartesian_product()
            .map(|x| x.iter().fold(0, |acc, b| b.press(acc))),
    );

    set.iter().sum()
}

fn problem2(input: &Input) -> u64 {
    let mut seen = HashSet::new();

    let mut v: VecDeque<u64> = VecDeque::new();
    v.push_back(0);

    while let Some(num) = v.pop_front() {
        if !seen.insert(num) {
            continue;
        }

        for x in input {
            let result = x.press(num);

            if result > 9999 {
                continue;
            }

            v.push_back(result);
        }
    }

    seen.iter().sum()
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1, problem2};

    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, 4268);
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 35332647)
    }
}

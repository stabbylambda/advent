use std::fmt::Display;

use common::nom::{parse_all, single_digit};
use itertools::Itertools;
use nom::multi::many1;

common::main!(parse, problem1, problem2);

#[derive(Debug)]
pub struct Digit {
    digit: u32,
    count: u32,
}

impl Digit {
    fn to_vec(&self) -> Vec<u32> {
        vec![self.count, self.digit]
    }
}

impl Display for Digit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", self.count, self.digit)
    }
}

pub type Input = Vec<u32>;

fn translate_digits(input: Vec<Digit>) -> Vec<u32> {
    input.iter().flat_map(|x| x.to_vec()).collect_vec()
}

fn group_digits(input: &[u32]) -> Vec<Digit> {
    input
        .iter()
        .chunk_by(|x| **x)
        .into_iter()
        .map(|(digit, g)| {
            let count = g.count() as u32;

            Digit { digit, count }
        })
        .collect()
}

fn parse(input: &str) -> Input {
    parse_all(many1(single_digit), input)
}

fn look_and_say(input: &Input, times: usize) -> Vec<u32> {
    (0..times).fold(input.to_owned(), |digits, _| {
        translate_digits(group_digits(&digits))
    })
}

fn problem1(input: &Input) -> usize {
    look_and_say(input, 40).len()
}

fn problem2(input: &Input) -> usize {
    look_and_say(input, 50).len()
}

#[cfg(test)]
mod test {

    use itertools::Itertools;

    use crate::{Digit, group_digits, parse};
    fn digits_to_string(input: Vec<Digit>) -> String {
        input.iter().map(|x| x.to_string()).join("")
    }
    #[test]
    fn first() {
        let results = [
            ("1", "11"),
            ("11", "21"),
            ("21", "1211"),
            ("1211", "111221"),
            ("111221", "312211"),
        ];

        for (input, expected) in results {
            let input = parse(input);
            let result = group_digits(&input);
            let result = digits_to_string(result);

            assert_eq!(result, expected);
        }
    }
}

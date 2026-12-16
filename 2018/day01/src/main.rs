use std::collections::HashSet;

use common::nom::parse_all;
use nom::{
    branch::alt,
    character::complete::{char, i32, newline},
    multi::separated_list1,
    sequence::preceded,
};

common::main!(parse, problem1, problem2);

type Input = Vec<i32>;

fn parse(input: &str) -> Input {
    parse_all(
        separated_list1(newline, alt((preceded(char('+'), i32), i32))),
        input,
    )
}

fn problem1(input: &Input) -> i32 {
    input.iter().sum()
}

fn problem2(input: &Input) -> i32 {
    let mut frequency: i32 = 0;
    let mut seen: HashSet<i32> = HashSet::new();
    for x in input.iter().cycle() {
        frequency += x;

        if !seen.insert(frequency) {
            return frequency;
        }
    }

    unreachable!()
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1, problem2};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, 3)
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 2)
    }
}

use std::cmp::Reverse;

use common::nom::parse_all;
use nom::{
    bytes::complete::tag,
    character::complete::{newline, u32},
    combinator::map,
    multi::separated_list1,
};

common::main!(parse, problem1, problem2);

/// The total calories each elf is carrying, largest first
type Input = Vec<u32>;

fn parse(input: &str) -> Input {
    let elf = map(separated_list1(newline, u32), |x| x.iter().sum());

    let mut calories: Vec<u32> = parse_all(separated_list1(tag("\n\n"), elf), input);
    calories.sort_by_key(|x| Reverse(*x));
    calories
}

fn problem1(cal: &Input) -> u32 {
    *cal.first().unwrap()
}

fn problem2(cal: &Input) -> u32 {
    cal.iter().take(3).sum()
}

#[cfg(test)]
mod test {

    use crate::parse;
    #[test]
    fn first() {
        let lines = include_str!("../test.txt");
        let calories = parse(lines);
        let max = crate::problem1(&calories);
        assert_eq!(max, 24000)
    }

    #[test]
    fn second() {
        let lines = include_str!("../test.txt");
        let calories = parse(lines);
        let max = crate::problem2(&calories);
        assert_eq!(max, 45000)
    }
}

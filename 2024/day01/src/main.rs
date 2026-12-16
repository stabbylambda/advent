use common::nom::parse_all;
use itertools::Itertools;
use nom::{
    bytes::complete::tag,
    character::complete::{newline, u32},
    combinator::map,
    multi::separated_list1,
    sequence::separated_pair,
};

common::main!(parse, problem1, problem2);

type Input = (Vec<u32>, Vec<u32>);

fn parse(input: &str) -> Input {
    parse_all(
        map(
            separated_list1(newline, separated_pair(u32, tag("   "), u32)),
            |x| x.into_iter().unzip(),
        ),
        input,
    )
}

fn problem1((left, right): &Input) -> u32 {
    left.iter()
        .sorted()
        .zip(right.iter().sorted())
        .map(|(l, r)| l.abs_diff(*r))
        .sum()
}

fn problem2((left, right): &Input) -> u32 {
    let counts = right.iter().counts();

    left.iter()
        .map(|l| {
            let times = *counts.get(l).unwrap_or(&0);

            l * (times as u32)
        })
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
        assert_eq!(result, 11);
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 31)
    }
}

use common::nom::parse_all;
use itertools::Itertools;
use nom::{
    character::complete::{newline, u32},
    multi::separated_list1,
};

common::main!(parse, problem1, problem2);

type Input = Vec<u32>;

fn parse(input: &str) -> Input {
    parse_all(separated_list1(newline, u32), input)
}

fn problem1(x: &Input) -> u32 {
    x.iter()
        .counts()
        .iter()
        .sorted_by_key(|x| x.1)
        .rev()
        .take(3)
        .map(|x| **x.0)
        .product()
}

fn problem2(x: &Input) -> u32 {
    x.iter()
        .counts()
        .iter()
        .sorted_by_key(|x| x.1)
        .take(3)
        .map(|x| **x.0)
        .product()
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1, problem2};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, 186276);
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 193050)
    }
}

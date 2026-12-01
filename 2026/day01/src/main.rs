use itertools::Itertools;
use nom::{
    IResult, Parser,
    character::complete::{newline, u32},
    multi::separated_list1,
};

fn main() {
    let input = common::read_input!();
    let input = parse(input);

    let score = problem1(&input);
    println!("problem 1 score: {score}");

    let score = problem2(&input);
    println!("problem 2 score: {score}");
}

type Input = Vec<u32>;

fn parse(input: &str) -> Input {
    let result: IResult<&str, Input> = separated_list1(newline, u32).parse(input);

    result.unwrap().1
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

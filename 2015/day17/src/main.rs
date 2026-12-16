use common::nom::parse_all;
use itertools::Itertools;
use nom::{
    character::complete::{newline, u32 as nom_u32},
    multi::separated_list1,
};

common::main!(parse, problem1, problem2);

type Input = Vec<u32>;

fn parse(input: &str) -> Input {
    parse_all(separated_list1(newline, nom_u32), input)
}

fn count_combinations(input: &Input, total: u32) -> usize {
    input
        .iter()
        .powerset()
        .filter(|x| x.iter().map(|y| **y).sum::<u32>() == total)
        .count()
}

fn count_smallest_combinations(input: &Input, total: u32) -> usize {
    input
        .iter()
        .powerset()
        .filter(|x| x.iter().map(|y| **y).sum::<u32>() == total)
        .min_set_by(|x, y| x.len().cmp(&y.len()))
        .len()
}

fn problem1(input: &Input) -> usize {
    count_combinations(input, 150)
}

fn problem2(input: &Input) -> usize {
    count_smallest_combinations(input, 150)
}

#[cfg(test)]
mod test {

    use crate::{count_combinations, count_smallest_combinations, parse};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = count_combinations(&input, 25);
        assert_eq!(result, 4)
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = count_smallest_combinations(&input, 25);
        assert_eq!(result, 3)
    }
}

use common::nom::parse_all;
use itertools::{Itertools, iterate};
use nom::{
    character::complete::{newline, u64},
    multi::separated_list1,
};

common::main!(parse, problem1, problem2);

type Input = Vec<u64>;

fn parse(input: &str) -> Input {
    parse_all(separated_list1(newline, u64), input)
}

fn mix(secret: u64, value: u64) -> u64 {
    secret ^ value
}

fn prune(secret: u64) -> u64 {
    secret % 16777216
}

fn next(current: &u64) -> u64 {
    let current = mix(*current, current * 64);
    let current = prune(current);
    let current = mix(current, current / 32);
    let current = prune(current);
    let current = mix(current, current * 2048);

    prune(current)
}

fn problem1(input: &Input) -> u64 {
    input
        .iter()
        .flat_map(|buyer| iterate(*buyer, next).nth(2000))
        .sum()
}

fn get_prices(secret: &u64) -> impl Iterator<Item = i8> {
    iterate(*secret, next).take(2001).map(|x| (x % 10) as i8)
}

fn get_deltas(prices: impl Iterator<Item = i8>) -> impl Iterator<Item = (usize, u64)> {
    let mut seen = vec![false; KEY_SIZE];
    prices
        .tuple_windows()
        .map(|(a, b, c, d, e)| (index((b - a, c - b, d - c, e - d)), e as u64))
        .filter(move |&(idx, _)| !std::mem::replace(&mut seen[idx], true))
}

const RANGE: usize = 19; // -9 to 9 which is 19 possible delta values
const KEY_SIZE: usize = RANGE.pow(4); //there are 4 deltas in a key

fn index((a, b, c, d): (i8, i8, i8, i8)) -> usize {
    [a, b, c, d]
        .into_iter()
        .fold(0, |acc, delta| acc * RANGE + (delta + 9) as usize)
}

fn problem2(input: &Input) -> u64 {
    input
        .iter()
        .map(get_prices)
        .flat_map(get_deltas)
        .fold(vec![0; KEY_SIZE], |mut acc, (k, v)| {
            acc[k] += v;
            acc
        })
        .into_iter()
        .max()
        .unwrap()
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1, problem2};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, 37327623)
    }

    #[test]
    fn second() {
        let input = include_str!("../test2.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 23)
    }
}

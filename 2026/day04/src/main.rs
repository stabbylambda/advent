use itertools::Itertools;
use nom::{
    IResult, Parser,
    character::{complete::newline, one_of},
    multi::{many1, separated_list1},
};

fn main() {
    let input = common::read_input!();
    let input = parse(input);

    let score = problem1(&input);
    println!("problem 1 score: {score}");

    let score = problem2(&input);
    println!("problem 2 score: {score}");
}

type Input = Vec<Vec<char>>;

fn parse(input: &str) -> Input {
    let result: IResult<&str, Input> =
        separated_list1(newline, many1(one_of("roygbv?"))).parse(input);

    result.unwrap().1
}

fn cost(barcode: &[char]) -> usize {
    // start at 1 because we can never have zero, and the max is obviously the length of the entire
    // barcode
    (1..=barcode.len())
        .find(|cost| {
            // check every column in the text up to the cost of the current set of instructions
            (0..*cost).all(|y| {
                // starting at the current column, check every nth position, where n is the cost and
                // make sure they're all the same or a wildcard
                barcode[y..]
                    .iter()
                    .step_by(*cost)
                    .filter(|c| **c != '?')
                    .all_equal()
            })
        })
        .unwrap()
}

fn problem1(input: &Input) -> usize {
    input.iter().map(|x| cost(x)).sum()
}

fn problem2(input: &Input) -> usize {
    cost(&input.concat())
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1, problem2};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, 16);
    }

    #[test]
    fn second() {
        let input = include_str!("../test2.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 16)
    }
}

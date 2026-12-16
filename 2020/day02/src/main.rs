use common::nom::{parse_all, usize};
use nom::{
    bytes::complete::tag,
    character::complete::{anychar, newline, not_line_ending},
    combinator::map,
    multi::separated_list1,
    sequence::{separated_pair, terminated},
};

common::main!(parse, problem1, problem2);

type Input = Vec<((usize, usize, char), String)>;

fn parse(input: &str) -> Input {
    parse_all(
        separated_list1(
            newline,
            separated_pair(
                (
                    terminated(usize, tag("-")),
                    terminated(usize, tag(" ")),
                    anychar,
                ),
                tag(": "),
                map(not_line_ending, |x: &str| x.to_string()),
            ),
        ),
        input,
    )
}

fn problem1(input: &Input) -> usize {
    input
        .iter()
        .filter(|((low, high, c), password)| {
            let actual = password.chars().filter(|x| x == c).count();
            *low <= actual && actual <= *high
        })
        .count()
}

fn problem2(input: &Input) -> usize {
    input
        .iter()
        .filter(|((idx1, idx2, c), password)| {
            let first = password.chars().nth(idx1 - 1).unwrap();
            let second = password.chars().nth(idx2 - 1).unwrap();

            (first == *c && second != *c) || (first != *c && second == *c)
        })
        .count()
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1, problem2};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, 2)
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 1)
    }
}

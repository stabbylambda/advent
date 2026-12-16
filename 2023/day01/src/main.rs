use common::nom::parse_all;
use nom::{
    branch::alt,
    character::complete::{alpha1, newline, one_of},
    combinator::map,
    multi::{many1, separated_list1},
};

common::main!(parse, problem1, problem2);

type Document = Vec<Vec<u32>>;
type Input = (Document, Document);

/// The same document, read once with just the digits and once including the spelled out numbers
fn parse(input: &str) -> Input {
    (parse_document(input, false), parse_document(input, true))
}

fn parse_document(input: &str, include_words: bool) -> Document {
    let input = if include_words {
        // this feels so gross, but it's the easiest way to handle overlapping numbers in the input
        input
            .replace("one", "one1one")
            .replace("two", "two2two")
            .replace("three", "three3three")
            .replace("four", "four4four")
            .replace("five", "five5five")
            .replace("six", "six6six")
            .replace("seven", "seven7seven")
            .replace("eight", "eight8eight")
            .replace("nine", "nine9nine")
            .replace("zero", "zero0zero")
    } else {
        input.to_string()
    };

    parse_all(
        separated_list1(
            newline,
            map(
                many1(alt((
                    map(one_of("1234567890"), |c| c.to_digit(10)),
                    // discard any letters
                    map(alpha1, |_| None),
                ))),
                |nums| nums.iter().filter_map(|x| *x).collect(),
            ),
        ),
        &input,
    )
}

fn make_number(digits: &[u32]) -> u32 {
    let first = digits.first();
    let last = digits.last().or(first);

    first.zip(last).map(|(x, y)| x * 10 + y).unwrap()
}

fn problem1((input, _): &Input) -> u32 {
    input.iter().map(|x| make_number(x)).sum()
}

fn problem2((_, input): &Input) -> u32 {
    input.iter().map(|x| make_number(x)).sum()
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1, problem2};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, 142)
    }

    #[test]
    fn second() {
        let input = include_str!("../test2.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 281)
    }
}

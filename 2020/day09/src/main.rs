use common::nom::parse_all;
use nom::{
    character::complete::{newline, u64},
    multi::separated_list1,
};

common::main!(parse, problem1, problem2);

type Input = Vec<u64>;

fn parse(input: &str) -> Input {
    parse_all(separated_list1(newline, u64), input)
}

fn first_error(input: &[u64], preamble_size: usize) -> u64 {
    // grab the digit after the preamble
    if let Some(digit) = input.get(preamble_size + 1) {
        let preamble = &input[0..=preamble_size];

        // for each digit x in the preamble, check if digit - x  is in the preamble
        let valid = preamble
            .iter()
            .filter_map(|x| digit.checked_sub(*x).filter(|y| x != y))
            .any(|y| preamble.contains(&y));

        return if valid {
            first_error(&input[1..], preamble_size)
        } else {
            *digit
        };
    }

    unreachable!("This code is valid?")
}

fn problem1(input: &Input) -> u64 {
    first_error(input, 25)
}

fn encryption_weakness(input: &Input, goal: u64) -> u64 {
    let idx = input.iter().position(|x| *x == goal).unwrap();

    // this is the naive approach, start from the goal and work backwards, taking decreasing slices and summing them
    // it's fast enough though
    for n in (0..idx).rev() {
        for size in 0..n {
            let slice = &input[size..n];
            let summed: u64 = slice.iter().sum();
            if summed == goal {
                return slice.iter().min().unwrap() + slice.iter().max().unwrap();
            }
        }
    }

    0
}

fn problem2(input: &Input) -> u64 {
    encryption_weakness(input, problem1(input))
}

#[cfg(test)]
mod test {
    use crate::{encryption_weakness, first_error, parse};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = first_error(&input, 5);
        assert_eq!(result, 127)
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = encryption_weakness(&input, 127);
        assert_eq!(result, 62)
    }
}

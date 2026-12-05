use core::fmt;

use common::{digits, nom::single_digit, to_number};
use itertools::{Itertools, repeat_n};
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{char, i32, newline, space1},
    combinator::map,
    multi::separated_list1,
    sequence::{delimited, preceded, separated_pair},
};

fn main() {
    let input = common::read_input!();
    let input = parse(input);

    let score = problem1(&input);
    println!("problem 1 score: {score}");

    let score = problem2(&input);
    println!("problem 2 score: {score}");
}

type Input = Vec<Button>;

#[derive(Debug)]
enum Button {
    Digit(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u8, u8),
    Octal,
    Backspace,
}

fn parse(input: &str) -> Input {
    let result: IResult<&str, Input> = separated_list1(
        space1,
        delimited(
            char('['),
            alt((
                map(
                    separated_pair(single_digit, tag("->"), single_digit),
                    |(a, b)| Button::Replace(a as u8, b as u8),
                ),
                map(preceded(char('*'), single_digit), |x| Button::Multiply(x)),
                map(preceded(char('/'), single_digit), |x| Button::Divide(x)),
                map(tag("oct"), |_| Button::Octal),
                map(tag("bksp"), |_| Button::Backspace),
                map(single_digit, |x| Button::Digit(x)),
            )),
            char(']'),
        ),
    )
    .parse(input);

    result.unwrap().1
}

fn microwave(buttons: &[&Button]) -> u32 {
    let mut display = 0;
    for b in buttons {
        match b {
            Button::Digit(d) => {
                display *= 10;
                display += *d;
            }
            Button::Multiply(d) => {
                display *= *d;
            }
            Button::Divide(d) => {
                display /= *d;
            }
            Button::Replace(a, b) => {
                let d = digits(display as usize);
                let v = d
                    .iter()
                    .map(|x| if x == a { *b as u32 } else { *x as u32 })
                    .collect_vec();
                display = to_number(&v);
            }
            Button::Octal => {
                display = format!("{display:o}").parse().unwrap();
            }
            Button::Backspace => {
                display /= 10;
            }
        };
    }

    display
}

fn problem1(input: &Input) -> u32 {
    let v = repeat_n(input, 3)
        .multi_cartesian_product()
        .map(|x| microwave(&x))
        .sorted()
        .dedup()
        .collect_vec();

    v.iter().sum()
}

fn problem2(_input: &Input) -> u32 {
    todo!()
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1, problem2};

    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, 4268);
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 0)
    }
}

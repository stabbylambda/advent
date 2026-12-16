use common::nom::parse_all;
use nom::{
    IResult, Parser,
    branch::alt,
    character::complete::{char, newline, space1},
    combinator::map,
    multi::separated_list1,
    sequence::separated_pair,
};

common::main!(parse, problem1, problem2);

type Input = (Vec<(Hand, Hand)>, Vec<(Hand, Strategy)>);

/// The same strategy guide, read once with the second column as a hand and once as an outcome
fn parse(input: &str) -> Input {
    // using nom is overkill for this, but I figured there's gonna be a lot more parsing later so might as well
    // get some practice in
    (
        parse_all(
            separated_list1(newline, separated_pair(opponent, space1, response)),
            input,
        ),
        parse_all(
            separated_list1(newline, separated_pair(opponent, space1, strategy)),
            input,
        ),
    )
}

fn opponent(s: &str) -> IResult<&str, Hand> {
    alt((
        map(char('A'), |_| Hand::Rock),
        map(char('B'), |_| Hand::Paper),
        map(char('C'), |_| Hand::Scissors),
    ))
    .parse(s)
}

fn response(s: &str) -> IResult<&str, Hand> {
    alt((
        map(char('X'), |_| Hand::Rock),
        map(char('Y'), |_| Hand::Paper),
        map(char('Z'), |_| Hand::Scissors),
    ))
    .parse(s)
}

fn strategy(s: &str) -> IResult<&str, Strategy> {
    alt((
        map(char('X'), |_| Strategy::Lose),
        map(char('Y'), |_| Strategy::Draw),
        map(char('Z'), |_| Strategy::Win),
    ))
    .parse(s)
}

fn problem1((hands, _): &Input) -> u32 {
    hands.iter().map(|(o, s)| s.score(*o)).sum()
}

fn problem2((_, strategies): &Input) -> u32 {
    strategies
        .iter()
        .map(|(o, s)| s.get_hand(*o).score(*o))
        .sum()
}

#[derive(Clone, Copy)]
enum Hand {
    Rock,
    Paper,
    Scissors,
}

#[derive(Clone, Copy)]
enum Strategy {
    Win = 1,
    Lose = -1,
    Draw = 0,
}

impl Strategy {
    fn get_hand(&self, other: Hand) -> Hand {
        // there's definitely a way to mod math this one too, but I am laaaazy
        match (other, self) {
            (Hand::Rock, Strategy::Win) => Hand::Paper,
            (Hand::Rock, Strategy::Lose) => Hand::Scissors,
            (Hand::Rock, Strategy::Draw) => Hand::Rock,
            (Hand::Paper, Strategy::Win) => Hand::Scissors,
            (Hand::Paper, Strategy::Lose) => Hand::Rock,
            (Hand::Paper, Strategy::Draw) => Hand::Paper,
            (Hand::Scissors, Strategy::Win) => Hand::Rock,
            (Hand::Scissors, Strategy::Lose) => Hand::Paper,
            (Hand::Scissors, Strategy::Draw) => Hand::Scissors,
        }
    }
}

impl Hand {
    fn score(&self, other: Hand) -> u32 {
        let s = *self as u32;
        let o = other as u32;

        let number_score = if o == (s + 1) % 3 {
            0
        } else if o == s {
            3
        } else {
            6
        };

        number_score + s + 1
    }
}

#[cfg(test)]
mod test {

    use crate::{parse, problem1, problem2};
    #[test]
    fn first() {
        let lines = include_str!("../test.txt");
        let answer = problem1(&parse(lines));
        assert_eq!(answer, 15)
    }

    #[test]
    fn second() {
        let lines = include_str!("../test.txt");
        let answer = problem2(&parse(lines));
        assert_eq!(answer, 12)
    }
}

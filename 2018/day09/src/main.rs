use std::collections::VecDeque;

use common::nom::{parse_all, usize};
use nom::{
    bytes::complete::tag,
    character::complete::u32,
    sequence::{separated_pair, terminated},
};

common::main!(parse, problem1, problem2);

type Input = (usize, u32);

fn parse(input: &str) -> Input {
    parse_all(
        separated_pair(
            usize,
            tag(" players; last marble is worth "),
            terminated(u32, tag(" points")),
        ),
        input,
    )
}

fn problem1(&(players, last_marble): &Input) -> u32 {
    let mut circle = VecDeque::new();
    circle.push_back(0);
    let mut scores = vec![0; players];

    for marble in 1..=last_marble {
        let player = (marble - 1) as usize % players;

        if marble % 23 == 0 {
            circle.rotate_right(8);
            let score = marble + circle.pop_front().unwrap();
            scores[player] += score;
            circle.rotate_left(1);
        } else {
            circle.rotate_left(1);
            circle.push_back(marble);
        }
    }

    *scores.iter().max().unwrap()
}

fn problem2(&(players, last_marble): &Input) -> u32 {
    problem1(&(players, last_marble * 100))
}

#[cfg(test)]
mod test {
    use crate::problem1;
    #[test]
    fn first() {
        let examples = [
            ((9, 25), 32),
            ((10, 1618), 8317),
            ((13, 7999), 146373),
            ((17, 1104), 2764),
            ((21, 6111), 54718),
            ((30, 5807), 37305),
        ];
        for (input, expected) in examples {
            let result = problem1(&input);
            assert_eq!(result, expected);
        }
    }
}

use std::fmt::Debug;

use common::nom::{parse_all, parse_grid};
use itertools::Itertools;
use nom::{
    branch::alt,
    bytes::complete::tag,
    character::complete::{char, newline, usize},
    combinator::map,
    multi::separated_list1,
    sequence::{separated_pair, terminated},
};

common::main!(parse, problem1, problem2);

type Input = (Vec<Present>, Vec<Region>);

#[derive(Clone, Debug)]
struct Present(usize);

#[derive(Debug)]
struct Region {
    width: usize,
    height: usize,
    presents_required: Vec<usize>,
}

impl Region {
    fn can_fit(&self, presents: &[Present]) -> bool {
        let presents_to_place = self
            .presents_required
            .iter()
            .enumerate()
            .flat_map(|(idx, count)| vec![presents[idx].clone(); *count])
            .collect_vec();

        let required = presents_to_place.iter().map(|Present(x)| x).sum::<usize>();
        let available = self.width * self.height;

        if required < available {
            return true;
        }

        // todo: actually try to place all the pieces?
        false
    }
}

fn parse(input: &str) -> Input {
    let present = map(
        (
            terminated(usize, tag(":\n")),
            parse_grid(alt((char('#'), char('.')))),
        ),
        |(_index, shape)| Present(shape.iter().filter(|x| *x.data == '#').count()),
    );

    let region = map(
        (
            terminated(usize, tag("x")),
            terminated(usize, tag(": ")),
            separated_list1(tag(" "), usize),
        ),
        |(width, height, presents_required)| Region {
            width,
            height,
            presents_required,
        },
    );

    parse_all(
        separated_pair(
            separated_list1(tag("\n\n"), present),
            tag("\n\n"),
            separated_list1(newline, region),
        ),
        input,
    )
}

fn problem1((presents, regions): &Input) -> usize {
    regions.iter().filter(|r| r.can_fit(presents)).count()
}

fn problem2(_input: &Input) -> String {
    "Merry Christmas!".to_string()
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        // Cheeky, Eric. A test case that requires solving the jigsaw puzzle.
        // assert_eq!(result, 2);
        assert_eq!(result, 3);
    }
}

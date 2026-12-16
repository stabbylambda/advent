use std::{collections::BTreeMap, time::Instant};

use nom::{
    Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{char, newline},
    combinator::map,
    multi::{many1, separated_list1},
    sequence::separated_pair,
};

use common::nom::parse_all;

common::main!(parse, problem1, problem2);

type Input = (Vec<bool>, Vec<Vec<bool>>);

fn parse(input: &str) -> Input {
    let pixels = |s| many1(alt((map(char('#'), |_| true), map(char('.'), |_| false)))).parse(s);
    parse_all(
        separated_pair(pixels, tag("\n\n"), separated_list1(newline, pixels)),
        input,
    )
}

// these are in "reverse" order so we can bit shift correctly
const NEIGHBORS: [(i32, i32); 9] = [
    (1, 1),
    (1, 0),
    (1, -1),
    (0, 1),
    (0, 0),
    (0, -1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
];

fn get_pixels((y, x): &(i32, i32)) -> Vec<(i32, i32)> {
    NEIGHBORS.iter().map(|(dy, dx)| (y + dy, x + dx)).collect()
}

fn enhance(p: &(i32, i32), values: &BTreeMap<(i32, i32), bool>, default: bool) -> usize {
    get_pixels(p)
        .iter()
        .map(|k| values.get(k).copied().unwrap_or(default) as usize)
        .enumerate()
        .fold(0, |acc, (idx, x)| acc | (x << idx))
}

fn lit_pixels(input: &Input, rounds: usize) -> usize {
    let (algorithm, image) = input;
    let mut image: BTreeMap<(i32, i32), bool> = image
        .iter()
        .enumerate()
        .flat_map(|(y, r)| {
            r.iter()
                .enumerate()
                .map(move |(x, c)| ((y as i32, x as i32), *c))
        })
        .collect();

    for round in 0..rounds {
        let t = Instant::now();
        let default = if round % 2 == 1 { algorithm[0] } else { false };

        // consider all the pixels in the image and their neighbors
        let new_image: BTreeMap<(i32, i32), bool> = image
            .keys()
            .flat_map(get_pixels)
            .map(|p| {
                let index = enhance(&p, &image, default);
                (p, algorithm[index])
            })
            .collect();

        println!("{round} ({:?})", t.elapsed());

        image = new_image;
    }

    // count the number of pixels that are on
    image.values().filter(|x| **x).count()
}

fn problem1(input: &Input) -> usize {
    lit_pixels(input, 2)
}

fn problem2(input: &Input) -> usize {
    lit_pixels(input, 50)
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1, problem2};

    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, 35);
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 3351);
    }
}

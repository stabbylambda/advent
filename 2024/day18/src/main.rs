use std::collections::{HashSet, VecDeque};

use common::{
    grid::Coord,
    nom::{parse_all, usize},
};
use nom::{
    character::complete::{char, newline},
    multi::separated_list1,
    sequence::separated_pair,
};

common::main!(parse, problem1, problem2);

type Input = Vec<Coord>;

fn parse(input: &str) -> Input {
    parse_all(
        separated_list1(newline, separated_pair(usize, char(','), usize)),
        input,
    )
}

fn next((x, y): Coord, (max_x, max_y): Coord) -> impl Iterator<Item = Coord> {
    let north = (y > 0).then(|| (x, y - 1));
    let south = (y < max_y - 1).then(|| (x, y + 1));
    let west = (x > 0).then(|| (x - 1, y));
    let east = (x < max_x - 1).then(|| (x + 1, y));

    [north, south, east, west].into_iter().flatten()
}

fn steps_after(input: &Input, size: usize, max: usize) -> Option<usize> {
    let corrupted: HashSet<&Coord> = HashSet::from_iter(&input[..max]);

    let start = (0, 0);
    let end = (size, size);

    let mut queue = VecDeque::new();
    queue.push_back((start, 0));

    let mut seen = HashSet::new();
    seen.insert(start);

    while let Some((current, cost)) = queue.pop_front() {
        if current == end {
            return Some(cost);
        }

        for n in next(current, (size + 1, size + 1)) {
            let next_cost = cost + 1;
            // this is corrupted
            if corrupted.contains(&n) {
                continue;
            }

            // we've already been here
            if !seen.insert(n) {
                continue;
            }

            queue.push_back((n, next_cost));
        }
    }

    None
}

fn first_blocking_byte(input: &Input, size: usize) -> String {
    // binary search over the input to find the first time we block the path
    let indices: Vec<usize> = (0..=input.len()).collect();
    let first_blocking = indices.partition_point(|i| steps_after(input, size, *i).is_some());

    // it's the one right before that
    let (x, y) = input[first_blocking - 1];
    format!("{x},{y}")
}

fn problem1(input: &Input) -> usize {
    steps_after(input, 70, 1024).unwrap()
}

fn problem2(input: &Input) -> String {
    first_blocking_byte(input, 70)
}

#[cfg(test)]
mod test {
    use crate::{first_blocking_byte, parse, steps_after};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = steps_after(&input, 6, 12).unwrap();
        assert_eq!(result, 22)
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = first_blocking_byte(&input, 6);
        assert_eq!(result, "6,1".to_string())
    }
}

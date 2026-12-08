use common::nom::parse_all;
use nom::{
    bytes::complete::tag,
    character::complete::{alpha1, isize, newline},
    sequence::delimited,
};

common::main!(parse, problem1, problem2);

type Input<'a> = (&'a str, isize, isize);

fn parse(input: &str) -> Input<'_> {
    parse_all(
        (
            (delimited(tag("Seed: "), alpha1, newline)),
            (delimited(tag("Password start: "), isize, newline)),
            (delimited(tag("Password length: "), isize, newline)),
        ),
        input,
    )
}

fn problem1((seed, start, length): &Input) -> String {
    ((start - 1)..(start + length - 1))
        .map(|i| reverse_index(seed.len() as isize, i))
        .flat_map(|idx| seed.chars().nth(idx))
        .collect()
}

// find the inverse triangle number index
fn reverse_index(len: isize, mut i: isize) -> usize {
    while i >= len {
        let x = i - len;
        let n = ((8 * x + 1).isqrt() + 1) / 2;
        let offset = x - n * (n - 1) / 2;
        i = 2 * n - 2 - offset;
    }

    i as usize
}

fn problem2((seed, start, length): &Input) -> String {
    let start = start + 100_000_000_000_000;
    problem1(&(seed, start, *length))
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1, problem2};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, "dceacbed");
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, "edebcaac")
    }
}

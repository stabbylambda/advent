use common::nom::parse_all;
use nom::{
    bytes::complete::tag,
    character::complete::{alpha1, newline, usize},
    sequence::delimited,
};

common::main!(parse, problem1, problem2);

type Input<'a> = (&'a str, usize, usize);

fn parse(input: &str) -> Input<'_> {
    parse_all(
        (
            (delimited(tag("Seed: "), alpha1, newline)),
            (delimited(tag("Password start: "), usize, newline)),
            (delimited(tag("Password length: "), usize, newline)),
        ),
        input,
    )
}

fn problem1((seed, start, length): &Input) -> String {
    let mut s = seed.to_string();
    let mut step = 0;

    while s.len() <= start + length {
        let extension = &s[step..step + step + 1].to_string();
        let extension: String = extension.chars().rev().collect();

        s += &extension;
        step += 1;
    }

    s[(start - 1)..(start + length - 1)].to_string()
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
        assert_eq!(result, "dceacbed");
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 0)
    }
}

use std::collections::BTreeSet;

use common::nom::parse_all;
use nom::character::complete::alpha1;

common::main!(parse, problem1, problem2);

fn parse(input: &str) -> &str {
    parse_all(alpha1, input)
}

fn unique_string(count: usize, line: &str) -> u32 {
    let all_chars = line.chars().collect::<Vec<char>>();
    let control = all_chars.windows(count).enumerate().find(|(_, chars)| {
        let set: BTreeSet<&char> = chars.iter().collect();
        set.len() == count
    });

    let (idx, _sequence) = control.unwrap();
    (idx + count) as u32
}

fn problem1(lines: &str) -> u32 {
    unique_string(4, lines)
}

fn problem2(lines: &str) -> u32 {
    unique_string(14, lines)
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1, problem2};
    #[test]
    fn first() {
        let lines = include_str!("../test.txt");
        let result = problem1(parse(lines));
        assert_eq!(result, 7)
    }

    #[test]
    fn second() {
        let lines = include_str!("../test.txt");
        let result = problem2(parse(lines));
        assert_eq!(result, 19)
    }
}

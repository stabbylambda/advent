use std::collections::HashSet;

use common::nom::parse_all;
use nom::{
    character::complete::{alpha1, newline},
    multi::separated_list1,
};

common::main!(parse, problem1, problem2);

type Input<'a> = Vec<&'a str>;

fn parse(input: &str) -> Input<'_> {
    parse_all(separated_list1(newline, alpha1), input)
}

fn exactly(input: &str, count: usize) -> bool {
    input
        .chars()
        .any(|c| input.chars().filter(|x| *x == c).count() == count)
}

fn problem1(input: &Input) -> usize {
    let exactly_two = input.iter().filter(|s| exactly(s, 2)).count();
    let exactly_three = input.iter().filter(|s| exactly(s, 3)).count();

    exactly_two * exactly_three
}

fn problem2(input: &Input) -> String {
    for x in input.iter() {
        for y in input.iter() {
            let xc: HashSet<(usize, char)> = x.chars().enumerate().collect();
            let yc: HashSet<(usize, char)> = y.chars().enumerate().collect();
            let diff: Vec<_> = xc.difference(&yc).collect();

            if diff.len() == 1 {
                let index_to_remove = diff[0].0;
                let (a, b) = x.split_at(index_to_remove);
                let s = format!("{}{}", a, &b[1..]);

                return s;
            }
        }
    }

    unreachable!()
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1, problem2};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, 12)
    }

    #[test]
    fn second() {
        let input = include_str!("../test2.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, "fgij")
    }
}

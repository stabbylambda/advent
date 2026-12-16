use common::nom::parse_all;
use nom::{
    bytes::complete::tag,
    character::complete::{newline, u32},
    multi::separated_list1,
    sequence::separated_pair,
};

common::main!(parse, problem1, problem2);

type Input = Vec<(u32, u32)>;

fn parse(input: &str) -> Input {
    parse_all(
        separated_list1(newline, separated_pair(u32, tag(": "), u32)),
        input,
    )
}

fn sensors_tripped(input: &Input, start: u32) -> Vec<(u32, u32)> {
    input
        .iter()
        .filter_map(|&(t, depth)| {
            let cycle = 2 * (depth - 1);
            (start + t).is_multiple_of(cycle).then_some((t, depth))
        })
        .collect()
}

fn problem1(input: &Input) -> u32 {
    sensors_tripped(input, 0).iter().map(|(x, y)| x * y).sum()
}

fn problem2(input: &Input) -> u32 {
    (0u32..)
        .find(|&n| sensors_tripped(input, n).is_empty())
        .unwrap()
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1, problem2};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, 24)
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 10)
    }
}

use std::collections::HashMap;

use common::nom::parse_all;
use nom::{
    character::complete::{space1, u32},
    multi::separated_list1,
};

common::main!(parse, problem1, problem2);

type Input = Vec<u32>;

fn parse(input: &str) -> Input {
    parse_all(separated_list1(space1, u32), input)
}

/// Both answers come out of the same run
fn redistribute(input: &Input) -> (u32, u32) {
    let mut banks = input.clone();
    let len = banks.len();
    let mut seen: HashMap<Vec<u32>, u32> = HashMap::new();

    for cycle in 0.. {
        // if we've already seen this bank configuration, return the previous cycle we saw it on
        if let Some(previous) = seen.insert(banks.clone(), cycle) {
            return (cycle, cycle - previous);
        }

        // get the max and its position
        let &max = banks.iter().max().unwrap();
        let pos = banks.iter().position(|x| *x == max).unwrap();

        // clear the current position
        banks[pos] = 0;

        // add one to all the other banks in sequence
        for n in 1..=max {
            banks[(pos + (n as usize)) % len] += 1;
        }
    }

    unreachable!("There *must* be a cycle by definition")
}

fn problem1(input: &Input) -> u32 {
    redistribute(input).0
}

fn problem2(input: &Input) -> u32 {
    redistribute(input).1
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1, problem2};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, 5)
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 4)
    }
}

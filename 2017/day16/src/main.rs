use std::collections::HashMap;

use common::nom::parse_all;
use nom::{
    branch::alt,
    character::complete::{anychar, char, u32},
    combinator::map,
    multi::separated_list1,
    sequence::{preceded, separated_pair},
};

common::main!(parse, problem1, problem2);

const PROGRAMS: &str = "abcdefghijklmnop";

type Input = Vec<Instruction>;

#[derive(Clone, Copy, Debug)]
enum Instruction {
    Spin(u32),
    Exchange(u32, u32),
    Partner(char, char),
}

fn parse(input: &str) -> Input {
    parse_all(
        separated_list1(
            char(','),
            alt((
                map(preceded(char('s'), u32), Instruction::Spin),
                map(
                    preceded(char('x'), separated_pair(u32, char('/'), u32)),
                    |(x, y)| Instruction::Exchange(x, y),
                ),
                map(
                    preceded(char('p'), separated_pair(anychar, char('/'), anychar)),
                    |(x, y)| Instruction::Partner(x, y),
                ),
            )),
        ),
        input,
    )
}

fn dance(programs: &str, input: &Input) -> String {
    let mut v: Vec<char> = programs.chars().collect();
    for i in input {
        match i {
            Instruction::Spin(num) => v.rotate_right(*num as usize),
            Instruction::Exchange(a, b) => v.swap(*a as usize, *b as usize),
            Instruction::Partner(a, b) => {
                let a = v.iter().position(|x| x == a).unwrap();
                let b = v.iter().position(|x| x == b).unwrap();

                v.swap(a, b)
            }
        }
    }
    v.iter().collect()
}

fn dance_a_billion_times(programs: &str, input: &Input) -> String {
    let times = 1_000_000_000;
    let mut current = 0;
    let mut map: HashMap<String, u32> = HashMap::new();

    let mut s = programs.to_string();
    while current < times {
        s = dance(&s, input);
        // println!("{current:10} {s}");

        // if we've seen this before, we have a cycle
        if let Some(old_index) = map.insert(s.clone(), current) {
            // skip cycle_count times until we get up close to a billion
            let cycle_size = old_index.abs_diff(current);
            let cycle_count = (times - current) / cycle_size;
            let new_index = current + (cycle_size * cycle_count);

            current = new_index;

            // clear the map so we don't repeatedly find cycles
            map.clear();
        }
        current += 1;
    }

    s
}

fn problem1(input: &Input) -> String {
    dance(PROGRAMS, input)
}

fn problem2(input: &Input) -> String {
    dance_a_billion_times(PROGRAMS, input)
}

#[cfg(test)]
mod test {
    use crate::{dance, dance_a_billion_times, parse};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = dance("abcde", &input);
        assert_eq!(result, "baedc")
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = dance_a_billion_times("abcde", &input);
        assert_eq!(result, "baedc")
    }
}

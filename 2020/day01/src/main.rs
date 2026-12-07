use common::nom::parse_all;
use nom::{
    character::complete::{newline, u32},
    multi::separated_list1,
};

common::main!(parse, problem1, problem2);

type Input = Vec<u32>;

fn parse(input: &str) -> Input {
    parse_all(separated_list1(newline, u32), input)
}

fn problem1(input: &Input) -> u32 {
    for i in 0..input.len() {
        for j in i + 1..input.len() {
            if input[i] + input[j] == 2020 {
                return input[i] * input[j];
            }
        }
    }
    unreachable!()
}

fn problem2(input: &Input) -> u32 {
    for i in 0..input.len() {
        for j in i + 1..input.len() {
            for k in j + 1..input.len() {
                if input[i] + input[j] + input[k] == 2020 {
                    return input[i] * input[j] * input[k];
                }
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
        assert_eq!(result, 514579)
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 241861950)
    }
}

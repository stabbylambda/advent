use common::nom::parse_all;
use nom::{
    character::complete::{i32, newline},
    multi::separated_list1,
};

common::main!(parse, problem1, problem2);

type Input = Vec<i32>;

fn parse(input: &str) -> Input {
    parse_all(separated_list1(newline, i32), input)
}

fn problem1(_input: &Input) -> u32 {
    todo!()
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
        assert_eq!(result, 0);
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 0)
    }
}

use common::nom::{drop_till, parse_all};
use nom::{
    branch::alt,
    bytes::complete::tag,
    character::complete::i32,
    combinator::{map, rest},
    multi::many1,
    sequence::{delimited, separated_pair, terminated},
};

common::main!(parse, problem1, problem2);

#[derive(Debug)]
enum Instruction {
    Mul(i32, i32),
    Enable,
    Disable,
}

type Input = Vec<Instruction>;

fn parse(input: &str) -> Input {
    // the memory is corrupted, so there can be junk after the last instruction
    parse_all(
        terminated(
            many1(drop_till(alt((
                map(
                    delimited(tag("mul("), separated_pair(i32, tag(","), i32), tag(")")),
                    |(a, b)| Instruction::Mul(a, b),
                ),
                map(tag("do()"), |_| Instruction::Enable),
                map(tag("don't()"), |_| Instruction::Disable),
            )))),
            rest,
        ),
        input,
    )
}

fn problem1(input: &Input) -> i32 {
    input
        .iter()
        .map(|x| match *x {
            Instruction::Mul(a, b) => a * b,
            _ => 0,
        })
        .sum()
}

fn problem2(input: &Input) -> i32 {
    let (_, result) = input.iter().fold((true, 0), |(enabled, acc), x| match *x {
        Instruction::Mul(a, b) if enabled => (enabled, acc + a * b),
        Instruction::Enable => (true, acc),
        Instruction::Disable => (false, acc),
        _ => (enabled, acc),
    });
    result
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1, problem2};
    #[test]
    fn first() {
        let input = "xmul(2,4)%&mul[3,7]!@^do_not_mul(5,5)+mul(32,64]then(mul(11,8)mul(8,5))";
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, 161)
    }

    #[test]
    fn second() {
        let input = "xmul(2,4)&mul[3,7]!^don't()_mul(5,5)+mul(32,64](mul(11,8)undo()?mul(8,5))";
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 48)
    }
}

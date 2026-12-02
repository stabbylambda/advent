use nom::{IResult, Parser, branch::alt, character::complete::char, combinator::map, multi::many1};

fn main() {
    let input = common::read_input!();
    let input = parse(input);

    let score = problem1(&input);
    println!("problem 1 score: {score}");

    let score = problem2(&input);
    println!("problem 2 score: {score}");
}

type Input = Vec<u32>;

fn parse(input: &str) -> Input {
    let result: IResult<&str, Input> = many1(alt((
        map(char('r'), |_| 0),
        map(char('o'), |_| 1),
        map(char('y'), |_| 2),
        map(char('g'), |_| 3),
        map(char('b'), |_| 4),
        map(char('v'), |_| 5),
    )))
    .parse(input);

    result.unwrap().1
}

fn problem1(x: &Input) -> u32 {
    x.iter()
        .fold((0, 0), |(curr, total), x| {
            let dist = if *x < curr {
                6 - curr + x
            } else if *x == curr {
                6
            } else {
                x.abs_diff(curr)
            };
            let new_curr = (curr + dist) % 6;
            let new_total = total + dist;

            (new_curr, new_total)
        })
        .1
}

fn problem2(x: &Input) -> u32 {
    todo!()
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1, problem2};
    #[test]
    fn first() {
        let input = "obbvb";
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, 16);
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 0)
    }
}

use common::dijkstra::{Edge, connected_components};
use common::nom::{parse_all, usize};
use nom::{
    bytes::complete::tag,
    character::complete::{newline, u32},
    combinator::map,
    multi::separated_list1,
    sequence::{preceded, terminated},
};

common::main!(parse, problem1, problem2);

type Input = Vec<Vec<Edge>>;

fn parse(input: &str) -> Input {
    parse_all(
        separated_list1(
            newline,
            preceded(
                terminated(u32, tag(" <-> ")),
                separated_list1(tag(", "), map(usize, Edge::new)),
            ),
        ),
        input,
    )
}

fn problem1(input: &Input) -> usize {
    connected_components(input)[&0].len()
}

fn problem2(input: &Input) -> usize {
    connected_components(input).len()
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1, problem2};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, 6)
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 2)
    }
}

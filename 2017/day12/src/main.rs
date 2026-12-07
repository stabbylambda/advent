use common::dijkstra::{Edge, connected_components};
use common::nom::usize;
use common::{answer, nom::parse_all, read_input};
use nom::{
    bytes::complete::tag,
    character::complete::{newline, u32},
    combinator::map,
    multi::separated_list1,
    sequence::{preceded, terminated},
};

fn main() {
    let input = read_input!();
    let input = parse(input);

    let (answer1, answer2) = problem(&input);
    answer!(answer1);
    answer!(answer2);
}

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

fn problem(input: &Input) -> (usize, usize) {
    let connected = connected_components(input);
    let zero_group_len = connected[&0].len();
    let total = connected.len();

    (zero_group_len, total)
}

#[cfg(test)]
mod test {
    use crate::{parse, problem};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let (zero_len, total) = problem(&input);
        assert_eq!(zero_len, 6);
        assert_eq!(total, 2);
    }
}

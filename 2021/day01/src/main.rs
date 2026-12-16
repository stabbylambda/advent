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

fn problem1(measurements: &[i32]) -> usize {
    measurements
        .windows(2)
        .map(|pair| if let [x, y] = pair { y > x } else { false })
        .filter(|x| *x)
        .count()
}

fn problem2(measurements: &[i32]) -> usize {
    let triples: Vec<i32> = measurements
        .windows(3)
        .map(|triple| if let [a, b, c] = triple { a + b + c } else { 0 })
        .collect();

    problem1(&triples)
}

#[test]
fn example1() {
    let input = include_str!("../test.txt");
    let input = parse(input);
    let result = problem1(&input);
    assert_eq!(result, 7);
}

#[test]
fn example2() {
    let input = include_str!("../test.txt");
    let input = parse(input);
    let result = problem2(&input);
    assert_eq!(result, 5);
}

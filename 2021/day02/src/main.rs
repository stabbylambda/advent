use common::nom::parse_all;
use nom::{
    branch::alt,
    bytes::complete::tag,
    character::complete::{i32, newline},
    combinator::map,
    multi::separated_list1,
    sequence::preceded,
};

common::main!(parse, problem1, problem2);

type Input = Vec<Order>;

#[derive(Debug)]
enum Order {
    Up(i32),
    Down(i32),
    Forward(i32),
}

fn parse(input: &str) -> Input {
    parse_all(
        separated_list1(
            newline,
            alt((
                map(preceded(tag("up "), i32), Order::Up),
                map(preceded(tag("down "), i32), Order::Down),
                map(preceded(tag("forward "), i32), Order::Forward),
            )),
        ),
        input,
    )
}

fn problem1(orders: &Input) -> i32 {
    let mut horizontal = 0;
    let mut depth = 0;

    for order in orders {
        match order {
            Order::Up(up) => depth -= up,
            Order::Down(down) => depth += down,
            Order::Forward(forward) => horizontal += forward,
        }
    }

    depth * horizontal
}

fn problem2(orders: &Input) -> i32 {
    let mut horizontal = 0;
    let mut depth = 0;
    let mut aim = 0;

    for order in orders {
        match order {
            Order::Up(x) => aim += x,
            Order::Down(x) => aim -= x,
            Order::Forward(x) => {
                horizontal += x;
                depth += aim * x;
            }
        }
    }

    (depth * horizontal).abs()
}

#[test]
fn first() {
    let input = include_str!("../test.txt");
    let orders = parse(input);
    let result = problem1(&orders);
    assert_eq!(result, 150);
}

#[test]
fn second() {
    let input = include_str!("../test.txt");
    let orders = parse(input);
    let result = problem2(&orders);
    assert_eq!(result, 900);
}

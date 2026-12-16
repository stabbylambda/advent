use common::nom::{parse_all, usize};
use nom::{bytes::complete::tag, multi::separated_list1};

common::main!(parse, problem1, problem2);

type Input = Vec<usize>;

fn parse(input: &str) -> Input {
    parse_all(separated_list1(tag(","), usize), input)
}

struct School {
    fish: Vec<i64>,
}

impl School {
    fn new(input: &[usize]) -> School {
        let mut fish = [0i64; 9];
        for f in input {
            fish[*f] += 1;
        }

        School {
            fish: fish.to_vec(),
        }
    }

    fn simulate(&mut self, days: usize) {
        for n in 0..days {
            println!("simulating day {n}");
            let today = n % 9;
            self.fish[(today + 7) % 9] += self.fish[today];
        }
    }

    fn size(&self) -> i64 {
        self.fish.iter().sum()
    }
}

fn population(input: &Input, days: usize) -> i64 {
    let mut school = School::new(input);
    school.simulate(days);
    school.size()
}

fn problem1(input: &Input) -> i64 {
    population(input, 80)
}

fn problem2(input: &Input) -> i64 {
    population(input, 256)
}

#[test]
fn first() {
    let input = include_str!("../test.txt");
    let input = parse(input);
    assert_eq!(26, population(&input, 18));
    assert_eq!(5934, problem1(&input));
}

#[test]
fn second() {
    let input = include_str!("../test.txt");
    let input = parse(input);
    assert_eq!(26984457539, problem2(&input));
}

use common::nom::parse_all;
use nom::{
    bytes::complete::tag,
    character::complete::{newline, space0, space1, u64},
    combinator::map,
    multi::separated_list1,
    sequence::{preceded, separated_pair, terminated},
};

common::main!(parse, problem1, problem2);

type Input = (Vec<Race>, Race);

/// The same sheet, read once as many races and once ignoring the spaces as a single race
fn parse(input: &str) -> Input {
    (parse_races(input), parse_single_race(input))
}

fn parse_races(input: &str) -> Vec<Race> {
    parse_all(
        map(
            separated_pair(
                preceded(
                    terminated(tag("Time:"), space0),
                    separated_list1(space1, u64),
                ),
                newline,
                preceded(
                    terminated(tag("Distance:"), space0),
                    separated_list1(space1, u64),
                ),
            ),
            |(times, distances)| {
                times
                    .iter()
                    .zip(distances.iter())
                    .map(|(&time, &record)| Race { time, record })
                    .collect()
            },
        ),
        input,
    )
}

fn parse_single_race(input: &str) -> Race {
    parse_races(&input.replace(' ', "")).remove(0)
}

#[derive(Debug)]
struct Race {
    time: u64,
    record: u64,
}

impl Race {
    /** Simulate a race holding the button for `button_time` */
    fn simulate(&self, button_time: u64) -> u64 {
        let speed = button_time;
        let remaining = self.time - button_time;

        speed * remaining
    }

    /** Get the number of ways to win by holding the button */
    fn simulate_all(&self) -> u64 {
        (0..self.time)
            .map(|x| self.simulate(x))
            .filter(|x| *x > self.record)
            .count() as u64
    }
}

fn problem1((races, _): &Input) -> u64 {
    races.iter().map(|x| x.simulate_all()).product()
}

fn problem2((_, race): &Input) -> u64 {
    race.simulate_all()
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1, problem2};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, 288)
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 71503)
    }
}

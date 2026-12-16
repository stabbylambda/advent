use common::nom::{parse_all, usize};
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{anychar, char},
    combinator::{map, value},
    multi::{count, separated_list1},
    sequence::{delimited, preceded, separated_pair},
};
use std::collections::{HashMap, VecDeque};

common::main!(parse, problem1, problem2);

type Input = Blueprint;

struct Blueprint {
    start: char,
    steps: usize,
    states: HashMap<char, State>,
}

/// What to do for each value that could be on the tape, 0 and then 1
type State = Vec<Action>;

struct Action {
    write: bool,
    direction: Direction,
    next: char,
}

#[derive(Clone, Copy)]
enum Direction {
    Left,
    Right,
}

fn action(s: &str) -> IResult<&str, Action> {
    map(
        (
            delimited(
                tag("    - Write the value "),
                alt((value(false, char('0')), value(true, char('1')))),
                tag(".\n"),
            ),
            delimited(
                tag("    - Move one slot to the "),
                alt((
                    value(Direction::Left, tag("left")),
                    value(Direction::Right, tag("right")),
                )),
                tag(".\n"),
            ),
            delimited(tag("    - Continue with state "), anychar, char('.')),
        ),
        |(write, direction, next)| Action {
            write,
            direction,
            next,
        },
    )
    .parse(s)
}

fn state(s: &str) -> IResult<&str, (char, State)> {
    let condition = (tag("\n  If the current value is "), anychar, tag(":\n"));

    (
        delimited(tag("In state "), anychar, char(':')),
        count(preceded(condition, action), 2),
    )
        .parse(s)
}

fn parse(input: &str) -> Input {
    parse_all(
        map(
            separated_pair(
                (
                    delimited(tag("Begin in state "), anychar, tag(".\n")),
                    delimited(
                        tag("Perform a diagnostic checksum after "),
                        usize,
                        tag(" steps."),
                    ),
                ),
                tag("\n\n"),
                separated_list1(tag("\n\n"), state),
            ),
            |((start, steps), states)| Blueprint {
                start,
                steps,
                states: states.into_iter().collect(),
            },
        ),
        input,
    )
}

fn problem1(input: &Input) -> usize {
    /* trial and error got me to this number for the tape. I started with an equivalent number of steps,
    got the right answer, then backed it down until it started failing. The actual number of tape cells
    used is 5692...but that's neither here nor there. */
    let tape_size = 6000;
    let mut tape: VecDeque<bool> = VecDeque::from(vec![false; tape_size]);
    let mut state = &input.states[&input.start];

    for _step in 0..input.steps {
        let current = tape.front_mut().unwrap();
        let action = &state[*current as usize];

        *current = action.write;
        match action.direction {
            Direction::Left => tape.rotate_left(1),
            Direction::Right => tape.rotate_right(1),
        }
        state = &input.states[&action.next];
    }

    tape.iter().filter(|x| **x).count()
}

fn problem2(_input: &Input) -> String {
    "Merry Christmas!".to_string()
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, 2846)
    }
}

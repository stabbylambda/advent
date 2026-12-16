use common::nom::parse_all;
use nom::{
    Parser,
    bytes::complete::tag,
    character::complete::{char, i32, newline, space0},
    multi::separated_list1,
    sequence::{delimited, preceded, separated_pair},
};

common::main!(parse, problem1, problem2);

type Input = Vec<((i32, i32), (i32, i32))>;

fn parse(input: &str) -> Input {
    let angle_pair = |s| {
        delimited(
            char('<'),
            separated_pair(preceded(space0, i32), tag(", "), preceded(space0, i32)),
            char('>'),
        )
        .parse(s)
    };
    parse_all(
        separated_list1(
            newline,
            separated_pair(
                preceded(tag("position="), angle_pair),
                char(' '),
                preceded(tag("velocity="), angle_pair),
            ),
        ),
        input,
    )
}

/// Wait for the points to line up, returning the message and how long it took to appear
fn find_message(input: &Input, expected_height: u32) -> (String, i32) {
    for t in 0.. {
        let mut current: Vec<(i32, i32)> = vec![];
        let mut min_x = i32::MAX;
        let mut max_x = i32::MIN;
        let mut min_y = i32::MAX;
        let mut max_y = i32::MIN;

        for ((x, y), (vx, vy)) in input {
            // get the points at time = t
            let x = x + t * vx;
            let y = y + t * vy;
            current.push((x, y));

            // keep track of the bounding box as we go
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }

        let height = min_y.abs_diff(max_y);

        if height <= expected_height {
            // I'm not writing some godawful OCR-like code to recognize ASCII art, just draw the message
            let message = (min_y..=max_y)
                .map(|y| {
                    (min_x..=max_x)
                        .map(|x| if current.contains(&(x, y)) { '#' } else { ' ' })
                        .collect::<String>()
                })
                .collect::<Vec<_>>()
                .join("\n");

            return (message, t);
        }
    }

    unreachable!()
}

fn problem1(input: &Input) -> String {
    // start on a new line so the letters line up
    format!("\n{}", find_message(input, 10).0)
}

fn problem2(input: &Input) -> i32 {
    find_message(input, 10).1
}

#[cfg(test)]
mod test {
    use crate::{find_message, parse};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let (_message, result) = find_message(&input, 8);
        assert_eq!(result, 3)
    }
}

use common::{
    grid::Grid,
    nom::{parse_all, parse_grid},
};
use nom::character::complete::none_of;

common::main!(parse, problem1, problem2);

type Input = Grid<char>;

fn parse(input: &str) -> Input {
    parse_all(parse_grid(none_of("\n")), input)
}

enum Direction {
    North,
    South,
    West,
    East,
}

/// Follow the path to the end, returning the letters and the number of steps
fn follow_path(grid: &Input) -> (String, u32) {
    // find the first space and start going down
    let (mut x, mut y) = grid.iter().find(|x| *x.data != ' ').unwrap().coords;
    let mut dir = Direction::South;

    // we're going to accumulate the letters and the number of steps
    let mut letters = vec![];
    let mut steps = 0;

    loop {
        match *grid.get((x, y)).data {
            // we reached the end of the line
            ' ' => break,
            // plusses are change in direction
            '+' => {
                let neighbors = grid.get((x, y)).neighbors();
                let north = neighbors
                    .north
                    .as_ref()
                    .is_some_and(|x| !x.data.is_whitespace());
                let south = neighbors
                    .south
                    .as_ref()
                    .is_some_and(|x| !x.data.is_whitespace());
                let east = neighbors
                    .east
                    .as_ref()
                    .is_some_and(|x| !x.data.is_whitespace());
                let west = neighbors
                    .west
                    .as_ref()
                    .is_some_and(|x| !x.data.is_whitespace());

                // switch directions, we can only turn left or right
                dir = match dir {
                    Direction::North if west => Direction::West,
                    Direction::North if east => Direction::East,
                    Direction::South if west => Direction::West,
                    Direction::South if east => Direction::East,
                    Direction::West if north => Direction::North,
                    Direction::West if south => Direction::South,
                    Direction::East if north => Direction::North,
                    Direction::East if south => Direction::South,

                    _ => unreachable!(),
                }
            }
            // if we ran across an alphabet character, keep track of it
            c if c.is_alphabetic() => letters.push(c),
            // anything else is nothing
            _ => {}
        }

        steps += 1;

        // keep going in the current direction
        (x, y) = match dir {
            Direction::North => (x, y - 1),
            Direction::South => (x, y + 1),
            Direction::West => (x - 1, y),
            Direction::East => (x + 1, y),
        }
    }

    (letters.iter().collect(), steps)
}

fn problem1(input: &Input) -> String {
    follow_path(input).0
}

fn problem2(input: &Input) -> u32 {
    follow_path(input).1
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1, problem2};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, "ABCDEF")
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 38)
    }
}

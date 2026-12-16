use common::nom::parse_all;
use ndarray::{Array3, Axis};
use nom::{
    branch::alt,
    character::complete::{char, newline},
    combinator::map,
    multi::{many1, separated_list1},
};

common::main!(parse, problem1, problem2);

type Input = Vec<Vec<bool>>;

/// Make room for every step of the animation, with the initial grid as the first one
fn to_array(grid: &Input, steps: usize) -> Array3<bool> {
    let height = grid.len();
    let width = grid.iter().map(|x| x.len()).max().unwrap();

    let mut new_grid = Array3::from_elem((steps + 1, height, width), false);

    // pack the vec vec into an ndarray
    for (y, row) in grid.iter().enumerate() {
        for (x, cell) in row.iter().enumerate() {
            new_grid[[0, y, x]] = *cell;
        }
    }

    new_grid
}

fn parse(input: &str) -> Input {
    parse_all(
        separated_list1(
            newline,
            many1(alt((map(char('.'), |_| false), map(char('#'), |_| true)))),
        ),
        input,
    )
}

fn animate(input: &Input, steps: usize) -> usize {
    let mut lights = to_array(input, steps);
    let max_y = lights.len_of(Axis(1));
    let max_x = lights.len_of(Axis(2));

    for n in 0usize..steps {
        for y in 0..max_y {
            for x in 0..max_x {
                let current = lights[[n, y, x]];

                let neighbors = [
                    y > 0 && x > 0 && lights[[n, y - 1, x - 1]],
                    y > 0 && lights[[n, y - 1, x]],
                    y > 0 && x < max_x - 1 && lights[[n, y - 1, x + 1]],
                    x > 0 && lights[[n, y, x - 1]],
                    x < max_x - 1 && lights[[n, y, x + 1]],
                    y < max_y - 1 && x > 0 && lights[[n, y + 1, x - 1]],
                    y < max_y - 1 && lights[[n, y + 1, x]],
                    y < max_y - 1 && x < max_x - 1 && lights[[n, y + 1, x + 1]],
                ];

                let on_count = neighbors.iter().filter(|x| **x).count();

                let new_light = match current {
                    true => on_count == 2 || on_count == 3,
                    false => on_count == 3,
                };

                lights[[n + 1, y, x]] = new_light;
            }
        }
    }

    lights
        .index_axis(Axis(0), steps)
        .iter()
        .filter(|x| **x)
        .count()
}

fn animate_with_stuck_corners(input: &Input, steps: usize) -> usize {
    let mut lights = to_array(input, steps);
    let max_y = lights.len_of(Axis(1)) - 1;
    let max_x = lights.len_of(Axis(2)) - 1;

    // prep the four corners
    lights[[0, 0, 0]] = true;
    lights[[0, 0, max_x]] = true;
    lights[[0, max_y, 0]] = true;
    lights[[0, max_y, max_x]] = true;

    for n in 0usize..steps {
        for y in 0..=max_y {
            for x in 0..=max_x {
                let current = lights[[n, y, x]];

                let neighbors = [
                    y > 0 && x > 0 && lights[[n, y - 1, x - 1]],
                    y > 0 && lights[[n, y - 1, x]],
                    y > 0 && x < max_x && lights[[n, y - 1, x + 1]],
                    x > 0 && lights[[n, y, x - 1]],
                    x < max_x && lights[[n, y, x + 1]],
                    y < max_y && x > 0 && lights[[n, y + 1, x - 1]],
                    y < max_y && lights[[n, y + 1, x]],
                    y < max_y && x < max_x && lights[[n, y + 1, x + 1]],
                ];

                let on_count = neighbors.iter().filter(|x| **x).count();

                let new_light = match current {
                    true => on_count == 2 || on_count == 3,
                    false => on_count == 3,
                };

                lights[[n + 1, y, x]] = match (y, x) {
                    (0, 0) => true,
                    (0, x) if x == max_x => true,
                    (y, 0) if y == max_y => true,
                    (y, x) if x == max_x && y == max_y => true,
                    _ => new_light,
                };
            }
        }
    }

    lights
        .index_axis(Axis(0), steps)
        .iter()
        .filter(|x| **x)
        .count()
}

fn problem1(input: &Input) -> usize {
    animate(input, 100)
}

fn problem2(input: &Input) -> usize {
    animate_with_stuck_corners(input, 100)
}

#[cfg(test)]
mod test {

    use crate::{animate, animate_with_stuck_corners, parse};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = animate(&input, 4);
        assert_eq!(result, 4)
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = animate_with_stuck_corners(&input, 5);
        assert_eq!(result, 17)
    }
}

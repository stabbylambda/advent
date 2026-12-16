use std::collections::BTreeSet;

use common::nom::{parse_all, parse_grid};
use itertools::Itertools;
use nom::{
    branch::alt,
    character::complete::char,
    combinator::{map, value},
};

common::main!(parse, problem1, problem2);

type Input = BTreeSet<(isize, isize)>;

fn parse(input: &str) -> Input {
    parse_all(
        map(
            parse_grid(alt((value(true, char('#')), value(false, char('.'))))),
            |x| {
                x.iter()
                    .filter_map(|x| x.data.then_some((x.coords.0 as isize, x.coords.1 as isize)))
                    .collect()
            },
        ),
        input,
    )
}

fn squares(x: &Input) -> impl Iterator<Item = [(isize, isize); 2]> {
    x.iter()
        .array_combinations::<2>()
        .filter_map(|[t1 @ (x1, y1), t2 @ (x2, y2)]| {
            let (dx, dy) = (x2 - x1, y2 - y1);
            //
            // we'll overcount if we allow rotations both ways
            let is_positive_rotation = dx > 0 && dy >= 0;

            // rotate 90 degrees so we get a square
            let t3 = (x1 - dy, y1 + dx);
            let t4 = (x2 - dy, y2 + dx);

            (is_positive_rotation && x.contains(&t3) && x.contains(&t4)).then_some([*t1, *t2])
        })
}

fn problem1(x: &Input) -> usize {
    squares(x)
        .filter(|[(x1, y1), (x2, y2)]| {
            // these are grid-aligned
            x1 == x2 || y1 == y2
        })
        .count()
}

fn problem2(x: &Input) -> usize {
    squares(x).count()
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1, problem2};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, 5);
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 6)
    }
}

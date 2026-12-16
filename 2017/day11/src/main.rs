use common::nom::parse_all;
use nom::{branch::alt, bytes::complete::tag, combinator::map, multi::separated_list1};

common::main!(parse, problem1, problem2);

type Input = Vec<(i32, i32)>;

fn parse(input: &str) -> Input {
    parse_all(
        separated_list1(
            tag(","),
            alt((
                map(tag("ne"), |_| (1, -1)),
                map(tag("nw"), |_| (0, 1)),
                map(tag("se"), |_| (0, -1)),
                map(tag("sw"), |_| (-1, 1)),
                map(tag("n"), |_| (1, 0)),
                map(tag("s"), |_| (-1, 0)),
            )),
        ),
        input,
    )
}

/// The distance from the start after each step
fn distances(input: &Input) -> impl Iterator<Item = i32> {
    /* This is awesome. The hex movement is obviously vector addition, but once you get that, you're
    in hex coordinates with weird rows. I bashed my head against a "normal" hex system for a bit and then found
    https://stackoverflow.com/a/5085274  where the axes are rotated so you can do normal distances between hexes.
    */
    let (mut x, mut y) = (0, 0);

    input.iter().map(move |(dx, dy)| {
        x += dx;
        y += dy;

        if x.signum() == y.signum() {
            (x + y).abs()
        } else {
            x.abs().max(y.abs())
        }
    })
}

fn problem1(input: &Input) -> i32 {
    distances(input).last().unwrap()
}

fn problem2(input: &Input) -> i32 {
    distances(input).max().unwrap()
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1, problem2};
    #[test]
    fn first() {
        let cases = [
            ("ne,ne,ne", 3, 3),
            ("ne,ne,sw,sw", 0, 2),
            ("ne,ne,s,s", 2, 2),
            ("se,sw,se,sw,sw", 3, 3),
        ];
        for (input, expected_distance, expected_max) in cases {
            let input = parse(input);
            assert_eq!(problem1(&input), expected_distance);
            assert_eq!(problem2(&input), expected_max);
        }
    }
}

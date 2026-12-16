use common::nom::parse_all;
use nom::{
    bytes::complete::tag,
    character::complete::u64,
    sequence::{delimited, preceded},
};

common::main!(parse, problem1, problem2);

/// The row and column of the code we need
type Input = (u64, u64);

fn parse(input: &str) -> Input {
    parse_all(
        preceded(
            tag("To continue, please consult the code grid in the manual.  Enter the code at "),
            (
                delimited(tag("row "), u64, tag(", ")),
                delimited(tag("column "), u64, tag(".")),
            ),
        ),
        input,
    )
}

fn triangle(row: u64, col: u64) -> u64 {
    let triangle = (row + col - 1) * (row + col) / 2;
    triangle - row + 1
}

fn problem1(&(row, col): &Input) -> u64 {
    let idx = triangle(row, col);
    let code = 20_151_125;

    (1..idx).fold(code, |acc, _x| (acc * 252_533) % 33_554_393)
}

fn problem2(_input: &Input) -> String {
    "Merry Christmas!".to_string()
}

#[cfg(test)]
mod test {

    use crate::problem1;
    #[test]
    fn first() {
        let result = problem1(&(2981, 3075));
        assert_eq!(result, 9_132_360)
    }
}

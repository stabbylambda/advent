// Public so `tiles!` can name it without the calling crate needing its own `nom` dependency.
#[doc(hidden)]
pub use nom::IResult;
use nom::{
    Input, Parser,
    bytes::complete::{tag, take},
    character::complete::{anychar, multispace0, newline, u32},
    combinator::{all_consuming, map, map_opt},
    error::ParseError,
    multi::{many_till, many1, separated_list1},
    sequence::{separated_pair, terminated},
};

use crate::grid::{CharTile, Coord, Grid};

/// Runs `parser` over the whole of `input` and returns its output.
///
/// Trailing whitespace is allowed, but anything else left unparsed is a panic rather than a
/// silently truncated result.
pub fn parse_all<'a, O>(
    parser: impl Parser<&'a str, Output = O, Error = nom::error::Error<&'a str>>,
    input: &'a str,
) -> O {
    match all_consuming(terminated(parser, multispace0)).parse(input) {
        Ok((_, output)) => output,
        Err(nom::Err::Error(e) | nom::Err::Failure(e)) => {
            let consumed = &input[..input.len() - e.input.len()];
            let line = consumed.matches('\n').count() + 1;
            let rest: String = e.input.chars().take(40).collect();
            panic!("parse failed ({:?}) on line {line} at {rest:?}", e.code)
        }
        Err(nom::Err::Incomplete(_)) => panic!("parse failed: incomplete input"),
    }
}

pub fn parse_grid<I, O, E: ParseError<I>, F: Parser<I, Output = O, Error = E>>(
    f: F,
) -> impl Parser<I, Output = Grid<O>, Error = E>
where
    I: Clone + Input,
    O: Copy,
    <I as Input>::Item: nom::AsChar,
{
    map(separated_list1(newline, many1(f)), Grid::new)
}

/// Parses a single [`CharTile`], failing on any character the tile doesn't define.
pub fn tile<T: CharTile>(s: &str) -> IResult<&str, T> {
    map_opt(anychar, T::from_char).parse(s)
}

/// Parses a whole [`Grid`] of [`CharTile`]s, typically an enum defined with
/// [`tiles!`](crate::tiles), which also exposes this as `Tile::parse_grid`.
pub fn tile_grid<T: CharTile + Copy>(s: &str) -> IResult<&str, Grid<T>> {
    parse_grid(tile).parse(s)
}

pub fn drop_till<I, O, E: ParseError<I>, F>(parser: F) -> impl Parser<I, Output = O, Error = E>
where
    I: Clone + Input,
    F: Parser<I, Output = O, Error = E>,
{
    map(many_till(take(1u8), parser), |(_, matched)| matched)
}

pub fn single_digit(s: &str) -> IResult<&str, u32> {
    map_opt(anychar, |c| c.to_digit(10)).parse(s)
}

pub fn single_digit_u64(s: &str) -> IResult<&str, u64> {
    map_opt(anychar, |c| c.to_digit(10).map(|x| x.into())).parse(s)
}

pub fn coord(s: &str) -> IResult<&str, Coord> {
    map(separated_pair(u32, tag(","), u32), |(x, y)| {
        (x as usize, y as usize)
    })
    .parse(s)
}

pub fn usize(s: &str) -> IResult<&str, usize> {
    map(u32, |x| x as usize).parse(s)
}

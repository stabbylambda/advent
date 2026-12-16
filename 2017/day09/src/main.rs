use common::nom::parse_all;
use nom::{
    IResult, Parser,
    branch::alt,
    character::complete::{anychar, char, none_of},
    combinator::{map, value},
    multi::{fold_many0, separated_list0},
    sequence::{delimited, preceded},
};

common::main!(parse, problem1, problem2);

type Input = Thing;

enum Thing {
    Group(Vec<Thing>),
    /// Garbage only needs to keep track of how many uncancelled characters it had
    Garbage(u32),
}

impl Thing {
    fn score(&self, depth: u32) -> u32 {
        match self {
            Thing::Group(things) => depth + things.iter().map(|x| x.score(depth + 1)).sum::<u32>(),
            Thing::Garbage(_) => 0,
        }
    }

    fn garbage_count(&self) -> u32 {
        match self {
            Thing::Group(things) => things.iter().map(|x| x.garbage_count()).sum(),
            Thing::Garbage(count) => *count,
        }
    }
}

fn garbage(s: &str) -> IResult<&str, Thing> {
    let canceled = value(0, preceded(char('!'), anychar));
    let character = value(1, none_of(">"));

    map(
        delimited(
            char('<'),
            fold_many0(alt((canceled, character)), || 0, |acc, x| acc + x),
            char('>'),
        ),
        Thing::Garbage,
    )
    .parse(s)
}

fn group(s: &str) -> IResult<&str, Thing> {
    map(
        delimited(char('{'), separated_list0(char(','), thing), char('}')),
        Thing::Group,
    )
    .parse(s)
}

fn thing(s: &str) -> IResult<&str, Thing> {
    alt((group, garbage)).parse(s)
}

fn parse(input: &str) -> Input {
    parse_all(thing, input)
}

fn problem1(input: &Input) -> u32 {
    input.score(1)
}

fn problem2(input: &Input) -> u32 {
    input.garbage_count()
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1, problem2};
    #[test]
    fn first() {
        let cases = [
            (r#"{}"#, 1),
            (r#"{{{}}}"#, 6),
            (r#"{{},{}}"#, 5),
            (r#"{{{},{},{{}}}}"#, 16),
            (r#"{<a>,<a>,<a>,<a>}"#, 1),
            (r#"{{<ab>},{<ab>},{<ab>},{<ab>}}"#, 9),
            (r#"{{<!!>},{<!!>},{<!!>},{<!!>}}"#, 9),
            (r#"{{<a!>},{<a!>},{<a!>},{<ab>}}"#, 3),
        ];
        for (input, expected) in cases {
            let input = parse(input);
            let result = problem1(&input);
            assert_eq!(result, expected);
        }
    }

    #[test]
    fn second() {
        let cases = [
            (r#"<>"#, 0),
            (r#"<random characters>"#, 17),
            (r#"<<<<>"#, 3),
            (r#"<{!>}>"#, 2),
            (r#"<!!>"#, 0),
            (r#"<!!!>>"#, 0),
            (r#"<{o"i!a,<{i<a>"#, 10),
        ];
        for (input, expected) in cases {
            let input = parse(input);
            let result = problem2(&input);
            assert_eq!(result, expected);
        }
    }
}

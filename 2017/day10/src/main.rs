use advent_2017_10::{SparseHash, hash};
use common::nom::parse_all;
use nom::{bytes::complete::tag, character::complete::u8, multi::separated_list1};

common::main!(parse, problem1, problem2);

type Input<'a> = (Vec<u8>, &'a str);

/// Part 1 wants a list of lengths, but part 2 uses the raw characters
fn parse(input: &str) -> Input<'_> {
    (
        parse_all(separated_list1(tag(","), u8), input),
        input.trim_end(),
    )
}

fn check_rope(lengths: &[u8], max: usize) -> u8 {
    let rope = hash(lengths.to_vec(), max, 1);
    rope.check()
}

fn knot_hash(input: &str) -> String {
    let mut input: Vec<u8> = input.bytes().collect();
    input.extend_from_slice(&[17, 31, 73, 47, 23]);
    let sparse = hash(input, 256, 64);

    sparse.to_dense()
}

fn problem1((lengths, _): &Input) -> u8 {
    check_rope(lengths, 256)
}

fn problem2((_, raw): &Input) -> String {
    knot_hash(raw)
}

#[cfg(test)]
mod test {
    use crate::{check_rope, knot_hash, parse};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let (lengths, _) = parse(input);
        let result = check_rope(&lengths, 5);
        assert_eq!(result, 12)
    }

    #[test]
    fn second() {
        let cases = [
            ("", "a2582a3a0e66e6e86e3812dcb672a272"),
            ("AoC 2017", "33efeb34ea91902bb2f59c9920caa6cd"),
            ("1,2,3", "3efbe78a8d82f29979031a4aa0b16a9d"),
            ("1,2,4", "63960835bcdc130f0b66d7ff4f6a5a8e"),
        ];
        for (input, expected) in cases {
            let result = knot_hash(input);
            assert_eq!(result, expected)
        }
    }
}

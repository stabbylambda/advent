use common::nom::parse_all;
use md5::{Digest, Md5};
use nom::character::complete::alpha1;
use rayon::prelude::*;

common::main!(parse, problem1, problem2);

type Input<'a> = &'a str;

fn parse(input: &str) -> Input<'_> {
    parse_all(alpha1, input)
}

const BATCH: u32 = 100_000;

fn hash<F>(input: &str, f: F) -> u32
where
    F: Fn(&[u8]) -> bool + Sync,
{
    (0u32..)
        .step_by(BATCH as usize)
        .find_map(|start| {
            (start..start + BATCH).into_par_iter().find_first(|i| {
                let mut hasher = Md5::new();
                hasher.update(input);
                hasher.update(i.to_string());

                f(&hasher.finalize())
            })
        })
        .unwrap()
}

fn problem1(input: &Input) -> u32 {
    hash(input, |output| output[..2] == [0, 0] && output[2] >> 4 == 0)
}

fn problem2(input: &Input) -> u32 {
    hash(input, |output| output[..3] == [0, 0, 0])
}

#[cfg(test)]
mod test {

    use crate::{problem1, problem2};
    #[test]
    fn first() {
        let result = problem1(&"abcdef");
        assert_eq!(result, 609043)
    }

    #[test]
    fn second() {
        let result = problem2(&"abcdef");
        assert_eq!(result, 6742839)
    }
}

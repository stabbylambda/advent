use common::nom::parse_all;
use nom::character::complete::u32;

common::main!(parse, problem1, problem2);

type Input = u32;

fn parse(input: &str) -> Input {
    parse_all(u32, input)
}

// return a number with only the most significant bit set
fn msb(n: u32) -> u32 {
    let mut count = 0;
    let mut num = n;
    while num > 0 {
        count += 1;
        num >>= 1;
    }

    1 << (count - 1)
}

fn problem1(input: &Input) -> u32 {
    // https://en.wikipedia.org/wiki/Josephus_problem#Bitwise
    !msb(input * 2) & ((input << 1) | 1)
}

fn problem2(input: &Input) -> u32 {
    let mut i = 1;

    while i * 3 < *input {
        i *= 3;
    }

    input - i
}

#[cfg(test)]
mod test {
    use crate::problem1;
    #[test]
    fn first() {
        assert_eq!(problem1(&5), 3)
    }
}

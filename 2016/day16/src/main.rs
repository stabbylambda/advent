use common::nom::parse_all;
use nom::character::complete::digit1;

common::main!(parse, problem1, problem2);

type Input<'a> = &'a str;

fn parse(input: &str) -> Input<'_> {
    parse_all(digit1, input)
}

/* This is a garbage solution that is slow for problem 2. The better solution is
 * https://www.reddit.com/r/adventofcode/comments/5ititq/2016_day_16_c_how_to_tame_your_dragon_in_under_a/
 */
fn checksum(initial: &str, length: usize) -> String {
    let mut data = String::with_capacity(length);
    data.push_str(initial);

    // generate the string
    while data.len() < length {
        let b: String = data
            .chars()
            .rev()
            // this could probably be done using bitwise not, but our final doesn't fit in a u128
            // let's see if we can cheat this way
            .map(|c| match c {
                '0' => '1',
                '1' => '0',
                _ => unreachable!(),
            })
            .collect();

        data.push_str(&format!("0{b}"));
    }

    // trim down to the amount we need to fill
    let mut v: Vec<char> = data.chars().take(length).collect();
    while v.len().is_multiple_of(2) {
        v = v
            .chunks(2)
            .map(|x| match (x[0], x[1]) {
                ('0', '0') | ('1', '1') => '1',
                _ => '0',
            })
            .collect();
    }

    v.iter().collect()
}

fn problem1(input: &Input) -> String {
    checksum(input, 272)
}

fn problem2(input: &Input) -> String {
    checksum(input, 35_651_584)
}

#[cfg(test)]
mod test {

    use crate::checksum;
    #[test]
    fn first() {
        assert_eq!(checksum("110010110100", 12), "100");
        assert_eq!(checksum("10000", 20), "01100");
    }
}

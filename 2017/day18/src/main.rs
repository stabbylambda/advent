pub mod part1;
pub mod part2;

common::main!(parse, problem1, problem2);

type Input = (part1::Input, part2::Input);

/// `snd` and `rcv` mean completely different things in each part, so they have their own instructions
fn parse(input: &str) -> Input {
    (part1::parse(input), part2::parse(input))
}

fn problem1((instructions, _): &Input) -> i64 {
    part1::recover_sound(instructions)
}

fn problem2((_, instructions): &Input) -> u32 {
    part2::count_sends(instructions)
}

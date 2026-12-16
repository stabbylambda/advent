use std::collections::BTreeSet;

use advent_2018_19::{ElfCode, Opcode};

common::main!(ElfCode::parse, problem1, problem2);

type Input = ElfCode;

/// Run the program, yielding each value that would make it halt if it was in register 0
fn halting_values(elfcode: &Input) -> impl Iterator<Item = usize> {
    let mut registers = vec![0; 6];
    let mut ip = 0;

    std::iter::from_fn(move || {
        while let Some(instruction) = elfcode.program.get(ip) {
            registers[elfcode.bound] = ip;
            registers = instruction.execute(&registers);
            ip = registers[elfcode.bound] + 1;

            // only the eqrr line matters, so we need to look at the values coming out of that register
            if instruction.opcode == Opcode::Eqrr {
                return Some(registers[instruction.input_a]);
            }
        }

        None
    })
}

fn problem1(input: &Input) -> usize {
    halting_values(input).next().unwrap()
}

fn problem2(input: &Input) -> usize {
    // once we hit a cycle, it's the value before the cycle
    let mut seen = BTreeSet::new();
    halting_values(input)
        .take_while(|x| seen.insert(*x))
        .last()
        .unwrap()
}

#[cfg(test)]
mod test {
    use advent_2018_19::ElfCode;

    use crate::problem1;
    #[test]
    #[ignore = "input files aren't available in CI"]
    fn first() {
        let input = common::read_input!();
        let input = ElfCode::parse(input);
        let result = problem1(&input);
        assert_eq!(result, 3941014)
    }
}

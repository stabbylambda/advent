use common::{
    nom::{parse_all, tile},
    tiles,
};
use nom::{
    character::complete::newline,
    multi::{many1, separated_list1},
};

common::main!(parse, problem1, problem2);

tiles! {
    #[derive(Clone, Copy)]
    enum Instruction {
        Up = 'U',
        Down = 'D',
        Left = 'L',
        Right = 'R',
    }
}

type Input = Vec<Vec<Instruction>>;

fn parse(input: &str) -> Input {
    parse_all(separated_list1(newline, many1(tile)), input)
}

fn problem1(input: &Input) -> u32 {
    let mut code = 0;
    let mut position = 5;

    for (idx, line) in input.iter().enumerate() {
        position = line
            .iter()
            .fold(position, |position, instruction| match instruction {
                Instruction::Up if position == 1 || position == 2 || position == 3 => position,
                Instruction::Down if position == 7 || position == 8 || position == 9 => position,
                Instruction::Left if position == 1 || position == 4 || position == 7 => position,
                Instruction::Right if position == 3 || position == 6 || position == 9 => position,

                Instruction::Up => position - 3,
                Instruction::Down => position + 3,
                Instruction::Left => position - 1,
                Instruction::Right => position + 1,
            });
        code += 10u32.pow((input.len() - idx - 1) as u32) * position;
    }

    code
}

tiles! {
    #[derive(Clone, Copy)]
    enum Keypad {
        One = '1',
        Two = '2',
        Three = '3',
        Four = '4',
        Five = '5',
        Six = '6',
        Seven = '7',
        Eight = '8',
        Nine = '9',
        A = 'A',
        B = 'B',
        C = 'C',
        D = 'D',
    }
}

impl Keypad {
    fn shift(&self, instruction: &Instruction) -> Keypad {
        match (self, instruction) {
            (Keypad::One, Instruction::Down) => Self::Three,
            (Keypad::One, _) => Self::One,

            (Keypad::Two, Instruction::Right) => Self::Three,
            (Keypad::Two, Instruction::Down) => Self::Six,
            (Keypad::Two, _) => Self::Two,

            (Keypad::Three, Instruction::Up) => Self::One,
            (Keypad::Three, Instruction::Down) => Self::Seven,
            (Keypad::Three, Instruction::Left) => Self::Two,
            (Keypad::Three, Instruction::Right) => Self::Four,

            (Keypad::Four, Instruction::Down) => Self::Eight,
            (Keypad::Four, Instruction::Left) => Self::Three,
            (Keypad::Four, _) => Self::Four,

            (Keypad::Five, Instruction::Right) => Self::Six,
            (Keypad::Five, _) => Self::Five,

            (Keypad::Six, Instruction::Up) => Self::Two,
            (Keypad::Six, Instruction::Down) => Self::A,
            (Keypad::Six, Instruction::Left) => Self::Five,
            (Keypad::Six, Instruction::Right) => Self::Seven,

            (Keypad::Seven, Instruction::Up) => Self::Three,
            (Keypad::Seven, Instruction::Down) => Self::B,
            (Keypad::Seven, Instruction::Left) => Self::Six,
            (Keypad::Seven, Instruction::Right) => Self::Eight,

            (Keypad::Eight, Instruction::Up) => Self::Four,
            (Keypad::Eight, Instruction::Down) => Self::C,
            (Keypad::Eight, Instruction::Left) => Self::Seven,
            (Keypad::Eight, Instruction::Right) => Self::Nine,

            (Keypad::Nine, Instruction::Left) => Self::Eight,
            (Keypad::Nine, _) => Self::Nine,

            (Keypad::A, Instruction::Up) => Self::Six,
            (Keypad::A, Instruction::Right) => Self::B,
            (Keypad::A, _) => Self::A,

            (Keypad::B, Instruction::Up) => Self::Seven,
            (Keypad::B, Instruction::Down) => Self::D,
            (Keypad::B, Instruction::Left) => Self::A,
            (Keypad::B, Instruction::Right) => Self::C,

            (Keypad::C, Instruction::Up) => Self::Eight,
            (Keypad::C, Instruction::Left) => Self::B,
            (Keypad::C, _) => Self::C,

            (Keypad::D, Instruction::Up) => Self::B,
            (Keypad::D, _) => Self::D,
        }
    }
}

fn problem2(input: &Input) -> String {
    let mut code = String::new();
    let mut position = Keypad::Five;

    for line in input.iter() {
        position = line.iter().fold(position, |position, instruction| {
            position.shift(instruction)
        });
        code = format!("{code}{position}");
    }

    code
}

#[cfg(test)]
mod test {

    use crate::{parse, problem1, problem2};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, 1985)
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, "5DB3")
    }
}

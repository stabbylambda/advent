use common::nom::parse_all;
use ndarray::{Array2, s};
use nom::{
    branch::alt,
    bytes::complete::tag,
    character::complete::{char, newline, u32},
    combinator::map,
    multi::separated_list1,
    sequence::{preceded, separated_pair},
};

const WIDTH: usize = 50;
const HEIGHT: usize = 6;

common::main!(parse, problem1, problem2);

type Input = Vec<Instruction>;

#[derive(Debug)]
enum Instruction {
    Rectangle { width: usize, height: usize },
    RotateRow { index: usize, amount: usize },
    RotateColumn { index: usize, amount: usize },
}

fn parse(input: &str) -> Input {
    parse_all(
        separated_list1(
            newline,
            alt((
                map(
                    preceded(tag("rect "), separated_pair(u32, char('x'), u32)),
                    |(width, height)| Instruction::Rectangle {
                        width: width as usize,
                        height: height as usize,
                    },
                ),
                map(
                    preceded(tag("rotate row y="), separated_pair(u32, tag(" by "), u32)),
                    |(index, amount)| Instruction::RotateRow {
                        index: index as usize,
                        amount: amount as usize,
                    },
                ),
                map(
                    preceded(
                        tag("rotate column x="),
                        separated_pair(u32, tag(" by "), u32),
                    ),
                    |(index, amount)| Instruction::RotateColumn {
                        index: index as usize,
                        amount: amount as usize,
                    },
                ),
            )),
        ),
        input,
    )
}

fn run(input: &Input, width: usize, height: usize) -> Array2<bool> {
    let mut arr: Array2<bool> = Array2::default((height, width));

    for instruction in input {
        match instruction {
            Instruction::Rectangle { width, height } => {
                // get the mutable slice in the upper left and fill with true
                arr.slice_mut(s![0..*height, 0..*width]).fill(true);
            }
            Instruction::RotateRow { index, amount } => {
                let shifted: Vec<bool> = arr
                    .row(*index)
                    .into_iter()
                    .copied()
                    .cycle()
                    .skip(width - *amount)
                    .take(width)
                    .collect();

                for (idx, v) in arr.row_mut(*index).indexed_iter_mut() {
                    *v = shifted[idx];
                }
            }
            Instruction::RotateColumn { index, amount } => {
                let shifted: Vec<bool> = arr
                    .column(*index)
                    .into_iter()
                    .copied()
                    .cycle()
                    .skip(height - *amount)
                    .take(height)
                    .collect();

                for (idx, v) in arr.column_mut(*index).indexed_iter_mut() {
                    *v = shifted[idx];
                }
            }
        }
    }

    arr
}

fn count_lit(screen: &Array2<bool>) -> u32 {
    screen.fold(0, |acc, x| acc + u32::from(*x))
}

fn problem1(input: &Input) -> u32 {
    count_lit(&run(input, WIDTH, HEIGHT))
}

fn problem2(input: &Input) -> String {
    // start each row on a new line so the letters line up
    run(input, WIDTH, HEIGHT)
        .rows()
        .into_iter()
        .map(|row| {
            let row: String = row.iter().map(|x| if *x { '█' } else { ' ' }).collect();
            format!("\n{row}")
        })
        .collect()
}

#[cfg(test)]
mod test {

    use crate::{count_lit, parse, run};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = count_lit(&run(&input, 7, 3));
        assert_eq!(result, 6)
    }
}

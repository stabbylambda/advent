use ansi_term::Colour::Green;

use std::fmt::Display;

use common::nom::parse_all;
use nom::{
    IResult, Parser,
    bytes::complete::tag,
    character::complete::{char, i32, newline, space0},
    combinator::map,
    multi::{many1, separated_list1},
    sequence::{preceded, separated_pair},
};

common::main!(parse, problem1, problem2);

fn parse_board(input: &str) -> IResult<&str, Board> {
    // single digit numbers are padded, so there can be extra spaces before any number
    let row = many1(preceded(space0, i32));

    map(separated_list1(newline, row), |rows| Board::new(&rows)).parse(input)
}

fn parse(input: &str) -> Bingo {
    parse_all(
        map(
            separated_pair(
                separated_list1(char(','), i32),
                tag("\n\n"),
                separated_list1(tag("\n\n"), parse_board),
            ),
            |(call_order, boards)| Bingo { call_order, boards },
        ),
        input,
    )
}

#[derive(Clone, Debug)]
struct Bingo {
    call_order: Vec<i32>,
    boards: Vec<Board>,
}
#[derive(Clone, Copy, Default, Debug)]
struct Cell {
    value: i32,
    marked: bool,
}

impl Cell {
    fn mark(&mut self) {
        self.marked = true
    }
}

impl Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = if self.marked {
            Green.paint(self.value.to_string()).to_string()
        } else {
            self.value.to_string()
        };

        write!(f, "{value: >2} ")
    }
}

#[derive(Clone, Copy, Default, Debug)]
struct Board {
    cells: [[Cell; 5]; 5],
    done: bool,
}

impl Display for Board {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in 0..5 {
            for col in 0..5 {
                let value = self.cells[row][col];
                write!(f, "{value}").expect("couldn't write a cell");
            }
            writeln!(f, " ").expect("couldn't write the newline");
        }

        f.write_str("")
    }
}

enum MarkResult {
    Win(i32),
    InProgress,
    AlreadyDone,
}

impl Board {
    fn new(rows: &[Vec<i32>]) -> Board {
        let mut cells = [[Cell::default(); 5]; 5];
        for row in 0..5 {
            (0..5).for_each(|col| {
                let cell = Cell {
                    value: rows[row][col],
                    marked: false,
                };
                cells[row][col] = cell;
            });
        }
        Board { cells, done: false }
    }

    fn is_a_winner(&self) -> bool {
        for idx in 0..5 {
            // check the row
            let row = self.cells[idx];
            let row_winner = row.iter().all(|x| x.marked);

            // gather the column and check it
            let col_winner = (0..5).map(|y| self.cells[y][idx]).all(|c| c.marked);

            if row_winner || col_winner {
                return true;
            }
        }

        false
    }

    fn play(&mut self, number: i32) -> MarkResult {
        // don't mark more if it's already won
        if self.done {
            return MarkResult::AlreadyDone;
        }

        // mark all of the current number as scored
        for x in 0..5 {
            for y in 0..5 {
                if self.cells[x][y].value == number {
                    self.cells[x][y].mark();
                }
            }
        }

        // check if we're a winner and mark done
        if self.is_a_winner() {
            self.done = true;
            MarkResult::Win(self.score(number))
        } else {
            MarkResult::InProgress
        }
    }

    fn score(&self, winning_number: i32) -> i32 {
        // add all the unmarked cells
        let sum = self.cells.iter().fold(0, |acc, x| {
            x.iter().filter(|c| !c.marked).fold(acc, |a, b| a + b.value)
        });
        sum * winning_number
    }
}

impl Bingo {
    fn play(&mut self) -> i32 {
        for d in &self.call_order {
            for b in &mut self.boards[..] {
                match b.play(*d) {
                    MarkResult::Win(score) => {
                        println!("winner on {d}!\n{b}");
                        return score;
                    }
                    _ => continue,
                };
            }
        }
        panic!("No winners!")
    }

    fn determine_last_winner(&mut self) -> i32 {
        for d in &self.call_order {
            let loser_count;
            {
                let losers = self.boards.iter().filter(|b| !b.is_a_winner());
                loser_count = losers.count();
            }

            for b in &mut self.boards[..] {
                match b.play(*d) {
                    MarkResult::Win(score) => {
                        if loser_count == 1 {
                            return score;
                        }
                    }
                    _ => continue,
                }
            }
        }
        panic!("No winners!")
    }
}

fn problem1(input: &Bingo) -> i32 {
    input.clone().play()
}

fn problem2(input: &Bingo) -> i32 {
    input.clone().determine_last_winner()
}

#[test]
fn first() {
    let input = include_str!("../test.txt");
    let result = problem1(&parse(input));
    assert_eq!(4512, result);
}

#[test]
fn second() {
    let input = include_str!("../test.txt");
    let result = problem2(&parse(input));
    assert_eq!(1924, result);
}

#[test]
fn winner() {
    let b = Board::new(&vec![vec![0, 1, 2, 3, 4]; 5]);

    let mut col = b;
    for x in 0..5 {
        col.cells[0][x].mark();
    }
    assert!(col.is_a_winner());

    let mut row = b;
    for x in 0..5 {
        row.cells[x][2].mark();
    }
    assert!(row.is_a_winner());
}

#[test]
fn score() {
    let b = Board::new(&[
        vec![14, 21, 17, 24, 4],
        vec![10, 16, 15, 9, 19],
        vec![18, 8, 23, 26, 20],
        vec![22, 11, 13, 6, 5],
        vec![2, 0, 12, 3, 7],
    ]);

    let draws = vec![7, 4, 9, 5, 11, 17, 23, 2, 0, 14, 21, 24];
    let mut bingo = Bingo {
        boards: vec![b],
        call_order: draws,
    };

    let result = bingo.play();

    assert_eq!(4512, result);
}

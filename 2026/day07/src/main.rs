use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{alpha1, char, isize, newline},
    combinator::map,
    multi::separated_list1,
    sequence::{preceded, separated_pair, terminated},
};
use z3::{Solver, ast::Real};

fn main() {
    let input = common::read_input!();
    let input = parse(input);

    let score = problem1(&input);
    println!("problem 1 score: {score}");

    let score = problem2(&input);
    println!("problem 2 score: {score}");
}

type Input = Solver;

fn parse(input: &str) -> Input {
    // I normally hate setting up something like a Z3 solver in the parse method, but I decided to
    // ditch the Instruction enum I had created and use the solver for both parts since I was going
    // to be using z3 for part 2 anyway. So...here I set up the solver in the parse method. Oh well.
    let result: IResult<&str, Input> = map(
        separated_list1(
            newline,
            alt((
                map(
                    (
                        terminated(alpha1, tag(" is at ")),
                        separated_pair(isize, char(','), isize),
                    ),
                    |(id, (x, y))| (point(id), (real(x), real(y))),
                ),
                map(
                    (
                        terminated(alpha1, tag(" is ")),
                        separated_pair(isize, char(','), isize),
                        preceded(tag(" from "), alpha1),
                    ),
                    |(id, (dx, dy), from)| {
                        let (fx, fy) = point(from);

                        (point(id), (fx + real(dx), fy + real(dy)))
                    },
                ),
                map(
                    (
                        terminated(alpha1, tag(" is between ")),
                        terminated(alpha1, tag(" and ")),
                        alpha1,
                    ),
                    |(id, a, b)| {
                        let (ax, ay) = point(a);
                        let (bx, by) = point(b);

                        (point(id), ((ax + bx).div(real(2)), (ay + by).div(real(2))))
                    },
                ),
            )),
        ),
        |input| {
            let solver = Solver::new();
            for ((px, py), (x, y)) in input {
                solver.assert(px.eq(x));
                solver.assert(py.eq(y));
            }

            solver
        },
    )
    .parse(input);

    result.unwrap().1
}

fn check_and_get_point(input: &Input, name: &str) -> (i64, i64) {
    // neat, this time around I learned that tuples implement Solvable, so I'll get both x and y in
    // one shot
    let (x, y) = input.check_and_get_model(point(name), true).unwrap();
    let (x, _) = x.as_rational().unwrap();
    let (y, _) = y.as_rational().unwrap();

    (x, y)
}

fn real(n: isize) -> Real {
    Real::from_rational(n as i64, 1)
}

fn point(id: &str) -> (Real, Real) {
    let x = Real::new_const(format!("{id}x"));
    let y = Real::new_const(format!("{id}y"));

    (x, y)
}

fn problem1(input: &Input) -> String {
    let (x, y) = check_and_get_point(input, "SHOVEL");
    format!("{x},{y}")
}

fn problem2(input: &Input) -> String {
    let (x, y) = check_and_get_point(input, "X");
    format!("{x},{y}")
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, "10185,13797");
    }
}

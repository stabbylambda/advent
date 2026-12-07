use intcode::Intcode;

common::main!(Intcode::parse, problem1, problem2);

type Input = Intcode;

fn problem1(input: &Input) -> i64 {
    let mut p = input.clone();
    p.execute_simple(1)
}

fn problem2(input: &Input) -> i64 {
    let mut p = input.clone();
    p.execute_simple(2)
}

#[cfg(test)]
mod test {
    use intcode::Intcode;

    use crate::problem1;
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = Intcode::parse(input);
        let result = problem1(&input);
        assert_eq!(result, 1125899906842624)
    }
}

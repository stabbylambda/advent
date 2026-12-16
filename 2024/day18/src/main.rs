use common::{
    dijkstra::{Edge, shortest_path},
    grid::{Coord, Grid},
    nom::{parse_all, usize},
};
use nom::{
    character::complete::{char, newline},
    multi::separated_list1,
    sequence::separated_pair,
};

common::main!(parse, problem1, problem2);

type Input = Vec<Coord>;

fn parse(input: &str) -> Input {
    parse_all(
        separated_list1(newline, separated_pair(usize, char(','), usize)),
        input,
    )
}

fn get_edges(grid: &Grid<bool>) -> Vec<Vec<Edge>> {
    grid.iter()
        .map(|square| {
            //corrupted squares have no edges
            if !square.data {
                return vec![];
            }

            square
                .neighbors()
                .iter()
                .filter(|&n| *n.data)
                .map(|n| Edge::from_map_square(n))
                .collect()
        })
        .collect()
}

fn steps_after(input: &Input, size: usize, max: usize) -> usize {
    let mut grid = Grid::new(vec![vec![true; size + 1]; size + 1]);
    let start = grid.get_grid_index((0, 0));
    let goal = grid.get_grid_index((size, size));

    for &x in &input[0..max] {
        grid.set(x, false);
    }

    let edges = get_edges(&grid);
    let result = shortest_path(&edges, start, goal);

    result.unwrap()
}

fn first_blocking_byte(input: &Input, size: usize) -> String {
    let mut grid = Grid::new(vec![vec![true; size + 1]; size + 1]);
    let start = grid.get_grid_index((0, 0));
    let goal = grid.get_grid_index((size, size));

    for &x in input {
        // let the byte fall
        grid.set(x, false);

        let edges = get_edges(&grid);
        if shortest_path(&edges, start, goal).is_none() {
            return format!("{},{}", x.0, x.1);
        }
    }

    unreachable!()
}

fn problem1(input: &Input) -> usize {
    steps_after(input, 70, 1024)
}

fn problem2(input: &Input) -> String {
    first_blocking_byte(input, 70)
}

#[cfg(test)]
mod test {
    use crate::{first_blocking_byte, parse, steps_after};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = steps_after(&input, 6, 12);
        assert_eq!(result, 22)
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = first_blocking_byte(&input, 6);
        assert_eq!(result, "6,1".to_string())
    }
}

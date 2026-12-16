use std::collections::HashSet;

use common::{
    dijkstra::{Edge, shortest_path},
    grid::{Coord, Grid},
    nom::{parse_all, usize},
};

common::main!(parse, problem1, problem2);

/// The office designer's favorite number
type Input = usize;

fn parse(input: &str) -> Input {
    parse_all(usize, input)
}

const PADDING: usize = 60;
fn generate_maze(favorite_number: usize) -> Grid<bool> {
    let max_x = PADDING;
    let max_y = PADDING;

    let mut result = vec![vec![false; max_x + 1]; max_y];
    (0..max_x).for_each(|x| {
        (0..max_y).for_each(|y| {
            let mut z = x * x + 3 * x + 2 * x * y + y + y * y;
            z += favorite_number;
            // odd is a wall
            result[y][x] = z.count_ones() % 2 != 0;
        });
    });

    Grid::new(result)
}

fn print_maze(maze: &Grid<bool>, seen: &HashSet<(usize, usize)>) {
    for (y, row) in maze.points.iter().enumerate() {
        for (x, cell) in row.iter().enumerate() {
            match cell {
                true => print!("#"),
                false if seen.contains(&(x, y)) => print!("O"),
                false => print!("."),
            }
        }
        println!();
    }
}

fn get_edges(maze: &Grid<bool>) -> Vec<Vec<Edge>> {
    maze.iter()
        .map(|square| {
            // walls have no edges
            if *square.data {
                return vec![];
            }

            square
                .neighbors()
                .iter()
                .filter_map(|n| {
                    if *n.data {
                        return None;
                    }

                    Some(Edge::from_map_square(n))
                })
                .collect()
        })
        .collect()
}

fn steps_to(favorite_number: usize, target: Coord) -> usize {
    let maze = generate_maze(favorite_number);
    let edges = get_edges(&maze);

    shortest_path(
        &edges,
        maze.get((1, 1)).get_grid_index(),
        maze.get(target).get_grid_index(),
    )
    .unwrap()
}

fn problem1(input: &Input) -> usize {
    steps_to(*input, (31, 39))
}

fn problem2(input: &Input) -> usize {
    let maze = generate_maze(*input);
    let edges = get_edges(&maze);

    let mut seen: HashSet<(usize, usize)> = HashSet::new();

    let start = maze.get((1, 1)).get_grid_index();

    for x in 0..PADDING {
        for y in (0..(PADDING - x)).rev() {
            if let Some(dist) = shortest_path(&edges, start, maze.get((x, y)).get_grid_index())
                && dist <= 50
            {
                seen.insert((x, y));
            }
        }
    }

    print_maze(&maze, &seen);
    seen.len()
}

#[cfg(test)]
mod test {

    use crate::{problem2, steps_to};

    #[test]
    fn first() {
        let result = steps_to(10, (7, 4));
        assert_eq!(result, 11)
    }

    #[test]
    fn second() {
        let result = problem2(&10);
        assert_eq!(result, 151)
    }
}

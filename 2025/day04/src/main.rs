use common::{
    grid::{Grid, GridSquare},
    nom::parse_all,
    tiles,
};

common::main!(parse, problem1, problem2);

type Input = Grid<Tile>;

tiles! {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Tile {
        Roll = '@',
        Empty = '.',
    }
}

fn parse(input: &str) -> Input {
    parse_all(Tile::parse_grid, input)
}

fn removable<'a>(grid: &'a Grid<Tile>) -> Vec<GridSquare<'a, Tile>> {
    grid.iter()
        .filter(|x| x.data == &Tile::Roll)
        .filter(|x| {
            let rolls = x
                .all_neighbors()
                .iter()
                .filter(|n| n.data == &Tile::Roll)
                .count();
            rolls < 4
        })
        .collect::<Vec<_>>()
}

fn problem1(x: &Input) -> usize {
    removable(x).len()
}

fn remove_rolls(count: usize, grid: &Grid<Tile>) -> usize {
    let r = removable(grid);
    let new_count = r.len();
    if new_count == 0 {
        return count;
    }

    let mut new_grid = grid.clone();
    for x in r {
        new_grid.set(x.coords, Tile::Empty);
    }

    remove_rolls(count + new_count, &new_grid)
}

fn problem2(x: &Input) -> usize {
    remove_rolls(0, x)
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1, problem2};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, 13);
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 43)
    }
}

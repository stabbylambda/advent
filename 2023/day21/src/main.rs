use std::collections::{BTreeMap, BTreeSet, VecDeque, btree_map::Entry};

use common::{
    grid::{Coord, Grid, HasNeighbors},
    nom::parse_all,
    tiles,
};

common::main!(parse, problem1, problem2);

type Input = Grid<Tile>;

fn parse(input: &str) -> Input {
    parse_all(Tile::parse_grid, input)
}

tiles! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Tile {
        Rock = '#',
        Garden = '.',
        StartingPosition = 'S',
    }
}

fn count_plots(input: &Input, step_goal: u32) -> usize {
    let starting_position = input
        .iter()
        .find_map(|x| (x.data == &Tile::StartingPosition).then_some(x.coords))
        .unwrap();

    let mut queue: VecDeque<(u32, Coord)> = VecDeque::new();
    queue.push_back((step_goal, starting_position));

    let mut ending: BTreeSet<Coord> = BTreeSet::new();
    let mut seen: BTreeSet<(u32, Coord)> = BTreeSet::new();

    while let Some((steps_left, position)) = queue.pop_front() {
        // if we're done on this path, just quit
        if steps_left == 0 {
            ending.insert(position);
            continue;
        }

        for n in input
            .neighbors(position)
            .iter()
            .filter(|x| x.data != &Tile::Rock)
        {
            let state = (steps_left - 1, n.coords);

            // only explore the space if we haven't been here before with the exact same steps left
            if seen.insert(state) {
                queue.push_back(state);
            }
        }
    }

    ending.len()
}

fn infinite_neighbors((x, y): (isize, isize)) -> Vec<(isize, isize)> {
    [(0, -1), (0, 1), (-1, 0), (1, 0)]
        .into_iter()
        .map(|(dx, dy)| (x + dx, y + dy))
        .collect()
}

fn find_cycles(input: &Input, step_goal: usize) -> Vec<usize> {
    let sample_step = |n: usize| step_goal % input.width + n * input.width;
    let max_steps = sample_step(2);

    let starting_position = input
        .iter()
        .find_map(|x| (x.data == &Tile::StartingPosition).then_some(x.coords))
        .map(|(x, y)| (x as isize, y as isize))
        .unwrap();

    let mut queue: VecDeque<((isize, isize), usize)> = VecDeque::new();
    queue.push_back((starting_position, 0));

    let mut distance: BTreeMap<(isize, isize), usize> = BTreeMap::new();
    distance.insert(starting_position, 0);

    while let Some((position, steps)) = queue.pop_front() {
        if steps == max_steps {
            continue;
        }

        for neighbor @ (nx, ny) in infinite_neighbors(position) {
            let x = (nx.rem_euclid(input.width as isize)) as usize;
            let y = (ny.rem_euclid(input.height as isize)) as usize;

            if let Tile::Rock = input.get((x, y)).data {
                continue;
            }

            // only explore the space if we haven't been here before
            if let Entry::Vacant(e) = distance.entry(neighbor) {
                e.insert(steps + 1);
                queue.push_back((neighbor, steps + 1));
            }
        }
    }

    (0..3)
        .map(|i| {
            let n = sample_step(i);
            distance
                .values()
                .filter(|&&d| d <= n && d % 2 == n % 2)
                .count()
        })
        .collect()
}

fn count_infinite_plots(input: &Input, step_goal: usize) -> usize {
    let terms = find_cycles(input, step_goal);

    let x = step_goal / input.width;

    let b0 = terms[0];
    let b1 = terms[1] - terms[0];
    let b2 = terms[2] - terms[1];

    b0 + b1 * x + (x * (x - 1) / 2) * (b2 - b1)
}

fn problem1(input: &Input) -> usize {
    count_plots(input, 64)
}

fn problem2(input: &Input) -> usize {
    count_infinite_plots(input, 26501365)
}

#[cfg(test)]
mod test {
    use crate::{count_plots, parse};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = count_plots(&input, 6);
        assert_eq!(result, 16)
    }
}

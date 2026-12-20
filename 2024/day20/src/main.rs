use common::{
    extensions::PointExt,
    grid::{Coord, Grid},
    nom::parse_all,
    tiles,
};
use std::collections::{BTreeMap, VecDeque};

common::main!(parse, problem1, problem2);

type Input = Grid<Tile>;

fn parse(input: &str) -> Input {
    parse_all(Tile::parse_grid, input)
}

tiles! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Tile {
        Track = '.',
        Start = 'S',
        End = 'E',
        Wall = '#',
    }
}

fn get_base_costs(input: &Input) -> Grid<Option<u64>> {
    let end = input.find(Tile::End).map(|x| x.coords).unwrap();

    let mut base_cost: Grid<Option<u64>> = Grid::new(vec![vec![None; input.width]; input.height]);
    let mut queue: VecDeque<(Coord, u64)> = VecDeque::from_iter([(end, 0)]);

    while let Some((current, picoseconds)) = queue.pop_front() {
        base_cost.set(current, Some(picoseconds));

        for next in input.get(current).neighbors().iter() {
            if (next.data == &Tile::Track || next.data == &Tile::Start)
                && base_cost.get(next.coords).data.is_none()
            {
                queue.push_back((next.coords, picoseconds + 1));
            }
        }
    }

    base_cost
}

fn get_candidates(
    base_costs: &Grid<Option<u64>>,
    (x, y): Coord,
    within: usize,
) -> impl Iterator<Item = (Coord, u64)> {
    let within = within as isize;
    let (x, y) = (x as isize, y as isize);

    ((-1 * within)..=within).flat_map(move |dx| {
        ((-1 * within)..=within).filter_map(move |dy| {
            // take into account manhattan distance
            if dx.abs() + dy.abs() > within {
                return None;
            }

            // see if it's in the grid
            let Some(n) = base_costs.get_opt(((x + dx) as usize, (y + dy) as usize)) else {
                return None;
            };

            // see if it has a cost
            let Some(cost) = n.data else {
                return None;
            };

            Some((n.coords, *cost))
        })
    })
}

fn get_all_saved(input: &Input, within: usize) -> BTreeMap<u64, u64> {
    let base_costs = get_base_costs(input);
    let mut all_saved = BTreeMap::new();

    for (start, start_cost) in base_costs
        .iter()
        .filter_map(|x| x.data.map(|cost| (x.coords, cost)))
    {
        for (end, end_cost) in get_candidates(&base_costs, start, within) {
            let dist = start.manhattan(&end) as u64;
            if let Some(saved) = start_cost.checked_sub(end_cost) {
                let key = saved - dist;
                if key > 0 {
                    all_saved.entry(key).and_modify(|x| *x += 1).or_insert(1);
                }
            }
        }
    }

    all_saved
}

fn problem1(input: &Input) -> u64 {
    let all_saved = get_all_saved(input, 2);
    all_saved.iter().filter(|x| x.0 >= &100).map(|x| x.1).sum()
}

fn problem2(input: &Input) -> u64 {
    let all_saved = get_all_saved(input, 20);
    all_saved.iter().filter(|x| x.0 >= &100).map(|x| x.1).sum()
}

#[cfg(test)]
mod test {
    use std::collections::BTreeMap;

    use crate::{get_all_saved, parse};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let all_saved = get_all_saved(&input, 2);
        let expected = BTreeMap::from_iter([
            (2, 14),
            (4, 14),
            (6, 2),
            (8, 4),
            (10, 2),
            (12, 3),
            (20, 1),
            (36, 1),
            (38, 1),
            (40, 1),
            (64, 1),
        ]);
        assert_eq!(all_saved, expected)
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = get_all_saved(&input, 20);
        let result: BTreeMap<_, _> = result.into_iter().filter(|x| x.0 >= 50).collect();
        assert_eq!(
            result,
            BTreeMap::from_iter([
                (50, 32),
                (52, 31),
                (54, 29),
                (56, 39),
                (58, 25),
                (60, 23),
                (62, 20),
                (64, 19),
                (66, 12),
                (68, 14),
                (70, 12),
                (72, 22),
                (74, 4),
                (76, 3),
            ])
        );
    }
}

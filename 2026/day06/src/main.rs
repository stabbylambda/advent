use std::iter::successors;

use common::{
    dijkstra::{Edge, shortest_path, shortest_route},
    grid::Grid,
};
use itertools::Itertools;
use nom::{
    IResult, Parser,
    character::complete::{char, newline, usize},
    multi::separated_list1,
    sequence::separated_pair,
};

fn main() {
    let input = common::read_input!();
    let input = parse(input);

    let score = problem1(&input);
    println!("problem 1 score: {score}");

    let score = problem2(&input);
    println!("problem 2 score: {score}");
}

type Input = Vec<(usize, Vec<usize>)>;

fn parse(input: &str) -> Input {
    let result: IResult<&str, Input> = separated_list1(
        newline,
        separated_pair(usize, char('-'), separated_list1(char(','), usize)),
    )
    .parse(input);

    result.unwrap().1
}

fn get_route_mid(adj_list: &[Vec<Edge>], start: usize, goal: usize) -> Option<usize> {
    let route = shortest_route(adj_list, start, goal)?;
    route.get(route.len() / 2).cloned()
}
fn problem1(input: &Input) -> usize {
    let (light_adjacency_list, c1, c2, c3, c4) = get_corners(input);

    // now get the mids from the two opposing edges and then the mid between their mids is the true
    // middle
    let mid1 = get_route_mid(&light_adjacency_list, c1, c2).unwrap();
    let mid2 = get_route_mid(&light_adjacency_list, c3, c4).unwrap();
    get_route_mid(&light_adjacency_list, mid1, mid2).unwrap()
}

fn get_corners(input: &Input) -> (Vec<Vec<Edge>>, usize, usize, usize, usize) {
    let maxid = input
        .iter()
        .flat_map(|(id, connected)| connected.iter().chain([id]))
        .max()
        .unwrap();

    let mut light_adjacency_list = vec![vec![]; maxid + 1];
    for (id, connected) in input {
        for &other in connected {
            light_adjacency_list[*id].push(Edge::new(other));
            light_adjacency_list[other].push(Edge::new(*id));
        }
    }

    // the corners are the only lights with 2 connections (instead of 3, which is an edge or 4,
    // which is somewhere in the middle)
    let corners = light_adjacency_list
        .iter()
        .enumerate()
        .filter_map(|(k, v)| (v.len() == 2).then_some(k))
        .collect_vec();

    // hello dijkstra my old friend
    // pick a corner, then sort the others by distance so we get corner 2 and 3 as the close ones
    // and corner 4 as the diagonal
    let corner1 = corners[0];
    let (corner2, corner3, corner4) = corners
        .iter()
        .skip(1)
        .copied()
        .sorted_by_key(|&c| shortest_path(&light_adjacency_list, corner1, c).unwrap())
        .collect_tuple()
        .unwrap();

    (light_adjacency_list, corner1, corner2, corner3, corner4)
}

fn problem2(input: &Input) -> String {
    let (adj_list, c1, c2, _, _) = get_corners(input);

    //find a whole edge so that we can use it as the first row in the grid
    let first_edge = shortest_route(&adj_list, c1, c2).unwrap();
    let len = first_edge.len();

    // build a grid by placing any neighbor that hasn't already been placed in the next row
    let mut v: Vec<Vec<usize>> = vec![first_edge];
    for i in 1..len {
        let next = v[i - 1]
            .iter()
            .map(|prev| {
                adj_list[*prev]
                    .iter()
                    .find_map(|x| (v.iter().all(|r| !r.contains(&x.node))).then_some(x.node))
                    .unwrap()
            })
            .collect_vec();

        v.push(next);
    }

    // now we use our normal grid rotation/transposition code
    let grid = Grid::new(v);
    let gt = grid.transpose();

    // generate all the translations and then find the one that's aligned correctly
    vec![grid, gt]
        .into_iter()
        .flat_map(|g| successors(Some(g), |g| Some(g.rotate())).take(4))
        .find_map(|grid| {
            let (x1, y1) = grid.find(1)?.coords;
            let (x2, y2) = grid.find(2)?.coords;
            let (x3, y3) = grid.find(3)?.coords;
            let (x2026, y2026) = grid.find(2026)?.coords;

            // we have to do all this in isize because the points extend off the grid
            let (x_offset, y_offset) = (47 - x1 as isize, 30 - y1 as isize);
            let actual2 = (x2 as isize + x_offset, y2 as isize + y_offset);
            let actual3 = (x3 as isize + x_offset, y3 as isize + y_offset);

            (actual2 == (29, 59) && actual3 == (56, 35)).then(|| {
                // we know that 1, 2, and 3 are positioned correctly so get the 2026 coords
                let (x2026, y2026) = (x2026 as isize + x_offset, y2026 as isize + y_offset);

                format!("{x2026},{y2026}")
            })
        })
        .unwrap()
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, 6);
    }
}

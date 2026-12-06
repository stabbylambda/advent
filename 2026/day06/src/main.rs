use std::collections::{HashMap, VecDeque};

use common::dijkstra::{Edge, shortest_route};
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

fn get_edge_midpoints(lights: &HashMap<usize, Vec<usize>>) -> Vec<(usize, usize, usize)> {
    // the corners are the only lights with 2 connections (instead of 3, which is an edge or 4,
    // which is the middle)
    let corners = lights
        .iter()
        .filter_map(|(k, v)| (v.iter().count() == 2).then_some(*k))
        .collect_vec();

    let mut edges: HashMap<(usize, usize), Vec<&usize>> = HashMap::new();
    let mut search: VecDeque<(&usize, &usize, &usize, Vec<&usize>)> = VecDeque::from_iter(
        corners
            .iter()
            .permutations(2)
            .map(|v| {
                // order the corners lexicographically so we don't have to dedup the edges later
                let start = v[1].min(v[0]);
                let end = v[0].max(v[1]);
                (start, start, end, vec![v[0]])
            })
            .dedup(),
    );

    while let Some((start, current, end, seen)) = search.pop_front() {
        // we have all 4 edges, bail on the search
        if edges.len() == 4 {
            continue;
        }

        // we got to the other corner
        if current == end {
            edges.insert((*start, *end), seen.clone());
            continue;
        }

        if edges.keys().contains(&(*start, *end)) || edges.keys().contains(&(*end, *start)) {
            continue;
        }

        let next_ids = lights.get(current).unwrap();

        // we don't want to go into the grid yet
        if next_ids.len() > 3 {
            continue;
        }

        for next in next_ids {
            if seen.contains(&next) {
                continue;
            }
            let mut new_seen = seen.clone();
            new_seen.push(next);
            search.push_back((start, next, end, new_seen));
        }
    }

    edges
        .iter()
        .map(|((start, end), v)| (*start, *end, **v.get(v.len() / 2).unwrap()))
        .collect_vec()
}

fn problem1(input: &Input) -> usize {
    let lights = input
        .iter()
        .flat_map(|(id, connected)| {
            connected
                .iter()
                .flat_map(|&b| vec![(*id, b), (b, *id)])
                .collect_vec()
        })
        .into_group_map();

    let maxid = lights.keys().max().unwrap();
    let mut light_adjacency_list = vec![vec![]; *maxid + 1];
    for (k, v) in &lights {
        light_adjacency_list[*k] = v.iter().map(|x| Edge::new(*x)).collect_vec();
    }

    let edges = get_edge_midpoints(&lights);

    // get two opposing edges that don't share endpoints
    let (start1, end1, mid1) = edges[0];
    let (_start2, _end2, mid2) = edges
        .iter()
        .find(|(start, end, _mid)| *start != start1 && *end != end1)
        .unwrap();

    // hello dijkstra my old friend
    let route = shortest_route(&light_adjacency_list, mid1, *mid2).unwrap();

    route[route.len() / 2]
}

fn problem2(_input: &Input) -> usize {
    todo!()
}

#[cfg(test)]
mod test {
    use crate::{parse, problem1, problem2};
    #[test]
    fn first() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem1(&input);
        assert_eq!(result, 6);
    }

    #[test]
    fn second() {
        let input = include_str!("../test.txt");
        let input = parse(input);
        let result = problem2(&input);
        assert_eq!(result, 0)
    }
}

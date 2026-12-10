use std::{cmp::Ordering, collections::BinaryHeap};

use crate::grid::GridSquare;

#[derive(Clone, Copy, Debug)]
pub struct Edge {
    pub node: usize,
    pub cost: usize,
}

impl Edge {
    pub fn new(node: usize) -> Edge {
        Edge { node, cost: 1 }
    }

    pub fn from_map_square<T: Copy>(square: &GridSquare<T>) -> Edge {
        Edge {
            node: square.get_grid_index(),
            cost: 1,
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq)]
pub struct State {
    pub estimate: usize,
    pub cost: usize,
    pub position: usize,
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .estimate
            .cmp(&self.estimate)
            .then_with(|| self.cost.cmp(&other.cost))
            .then_with(|| self.position.cmp(&other.position))
    }
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

type GridIndex = usize;

pub fn shortest_path(
    adj_list: &[Vec<Edge>],
    start: GridIndex,
    goal: GridIndex,
    h: impl Fn(GridIndex) -> usize,
) -> Option<usize> {
    let mut dist: Vec<_> = (0..adj_list.len()).map(|_| usize::MAX).collect();

    let mut heap = BinaryHeap::new();

    dist[start] = 0;
    heap.push(State {
        estimate: h(start),
        cost: 0,
        position: start,
    });

    while let Some(State { cost, position, .. }) = heap.pop() {
        if position == goal {
            return Some(cost);
        }

        if cost > dist[position] {
            continue;
        }

        for edge in &adj_list[position] {
            let next_cost = cost + edge.cost;
            let next = State {
                estimate: next_cost + h(edge.node),
                cost: next_cost,
                position: edge.node,
            };

            if next.cost < dist[next.position] {
                heap.push(next);
                dist[next.position] = next.cost;
            }
        }
    }

    None
}

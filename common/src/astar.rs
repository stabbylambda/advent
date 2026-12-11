use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashMap},
    hash::Hash,
};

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
pub struct State<S> {
    pub estimate: usize,
    pub cost: usize,
    pub position: S,
}

impl<S: Ord> Ord for State<S> {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .estimate
            .cmp(&self.estimate)
            .then_with(|| self.cost.cmp(&other.cost))
            .then_with(|| self.position.cmp(&other.position))
    }
}

impl<S: Ord> PartialOrd for State<S> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn shortest_path<S, I>(
    start: S,
    successors: impl Fn(&S) -> I,
    is_goal: impl Fn(&S) -> bool,
    h: impl Fn(&S) -> usize,
) -> Option<usize>
where
    S: Clone + Eq + Hash + Ord,
    I: IntoIterator<Item = (S, usize)>,
{
    let mut dist: HashMap<S, usize> = HashMap::new();

    let mut heap = BinaryHeap::new();

    dist.insert(start.clone(), 0);
    heap.push(State {
        estimate: h(&start),
        cost: 0,
        position: start,
    });

    while let Some(State { cost, position, .. }) = heap.pop() {
        if is_goal(&position) {
            return Some(cost);
        }

        if dist.get(&position).is_some_and(|&best| cost > best) {
            continue;
        }

        for (next, step_cost) in successors(&position) {
            let next_cost = cost + step_cost;

            if dist.get(&next).is_none_or(|&best| next_cost < best) {
                dist.insert(next.clone(), next_cost);
                heap.push(State {
                    estimate: next_cost + h(&next),
                    cost: next_cost,
                    position: next,
                });
            }
        }
    }

    None
}

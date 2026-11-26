//! [Day 25: Snowverload](https://adventofcode.com/2023/day/25)

use rustc_hash::FxHashMap;
use std::collections::VecDeque;

/// Number of wires to cut, given by the puzzle statement.
const CUT_SIZE: usize = 3;

struct Puzzle {
    /// For each node, the range of its arcs in `arcs`.
    offsets: Vec<usize>,
    /// Arcs grouped by origin node: `(arc id, destination)`.
    /// Each undirected edge `i` gives arcs `2i` and `2i + 1`, so `arc ^ 1` is the reverse arc.
    arcs: Vec<(usize, usize)>,
    nb_arcs: usize,
}

impl Puzzle {
    fn new(data: &str) -> Self {
        let mut nodes = FxHashMap::default();
        let mut edges = Vec::new();

        let mut id = |name| {
            let n = nodes.len();
            *nodes.entry(name).or_insert(n)
        };

        for line in data.lines() {
            let (node, cnx) = line.split_once(": ").unwrap();
            let u = id(node);
            for connection in cnx.split_ascii_whitespace() {
                edges.push((u, id(connection)));
            }
        }

        let nb_nodes = nodes.len();

        // Compressed adjacency lists (CSR)
        let mut offsets = vec![0; nb_nodes + 1];
        for &(u, v) in &edges {
            offsets[u + 1] += 1;
            offsets[v + 1] += 1;
        }
        for i in 0..nb_nodes {
            offsets[i + 1] += offsets[i];
        }

        let mut fill = offsets.clone();
        let mut arcs = vec![(0, 0); edges.len() * 2];
        for (i, &(u, v)) in edges.iter().enumerate() {
            arcs[fill[u]] = (2 * i, v);
            fill[u] += 1;
            arcs[fill[v]] = (2 * i + 1, u);
            fill[v] += 1;
        }

        Self {
            offsets,
            arcs,
            nb_arcs: edges.len() * 2,
        }
    }

    const fn nb_nodes(&self) -> usize {
        self.offsets.len() - 1
    }

    /// Push unit flows from `s` to `t` along shortest augmenting paths (Edmonds-Karp).
    ///
    /// If the max flow is exactly `CUT_SIZE`, `s` and `t` are on both sides of the cut,
    /// and the nodes still reachable from `s` in the residual graph form the side of `s`:
    /// return its size. Otherwise, return `None`.
    fn side_size(&self, s: usize, t: usize) -> Option<usize> {
        let n = self.nb_nodes();

        // flow[arc] is in {-1, 0, 1}; each arc has capacity 1
        let mut flow = vec![0i8; self.nb_arcs];

        // arc used to reach each node during the BFS
        let mut prev = vec![usize::MAX; n];
        let mut visited = vec![false; n];
        let mut queue = VecDeque::with_capacity(n);

        for k in 0..=CUT_SIZE {
            visited.fill(false);
            visited[s] = true;
            queue.clear();
            queue.push_back(s);

            let mut reached = 1;

            'bfs: while let Some(u) = queue.pop_front() {
                for &(arc, v) in &self.arcs[self.offsets[u]..self.offsets[u + 1]] {
                    if !visited[v] && flow[arc] < 1 {
                        visited[v] = true;
                        prev[v] = arc;
                        reached += 1;
                        if v == t {
                            break 'bfs;
                        }
                        queue.push_back(v);
                    }
                }
            }

            if !visited[t] {
                // no more augmenting path: the max flow is k
                return (k == CUT_SIZE).then_some(reached);
            }

            if k == CUT_SIZE {
                // more than CUT_SIZE disjoint paths: s and t are on the same side
                return None;
            }

            // augment along the path found, from t back to s
            let mut v = t;
            while v != s {
                let arc = prev[v];
                flow[arc] += 1;
                flow[arc ^ 1] -= 1;
                // the origin of `arc` is the destination of its reverse arc
                v = self.arc_origin(arc, v);
            }
        }

        unreachable!()
    }

    /// Origin of `arc`, knowing its destination `v`.
    fn arc_origin(&self, arc: usize, v: usize) -> usize {
        let reverse = arc ^ 1;
        self.arcs[self.offsets[v]..self.offsets[v + 1]]
            .iter()
            .find(|&&(a, _)| a == reverse)
            .unwrap()
            .1
    }

    /// Solve part one.
    fn part1(&self) -> usize {
        let n = self.nb_nodes();

        (1..n)
            .find_map(|t| self.side_size(0, t))
            .map(|size| size * (n - size))
            .unwrap()
    }
}

/// # Panics
#[must_use]
pub fn solve(data: &str) -> (usize, aoc::Christmas) {
    let puzzle = Puzzle::new(data);
    (puzzle.part1(), aoc::CHRISTMAS)
}

pub fn main() {
    let args = aoc::parse_args();
    args.run(solve);
}

#[cfg(test)]
mod test {
    use super::*;

    const TEST_INPUT: &str = include_str!("test.txt");

    #[test]
    fn test01() {
        let puzzle = Puzzle::new(TEST_INPUT);
        assert_eq!(puzzle.part1(), 54);
    }
}

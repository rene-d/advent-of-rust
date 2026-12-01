//! [Day 1: Dusty Shed](https://adventofcode.com/2026/day/1)

use rustc_hash::FxHashMap;

struct Puzzle {
    /// IDs ranked from most to least common.
    ranked: Vec<u64>,
}

impl Puzzle {
    /// Initialize from the puzzle input.
    fn new(data: &str) -> Self {
        let mut counts: FxHashMap<u64, usize> = FxHashMap::default();
        for id in data.split_ascii_whitespace() {
            *counts.entry(id.parse().unwrap()).or_default() += 1;
        }

        let mut ranked: Vec<(u64, usize)> = counts.into_iter().collect();

        // descending count, then ascending ID for a deterministic order
        ranked.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));

        Self {
            ranked: ranked.into_iter().map(|(id, _)| id).collect(),
        }
    }

    /// Solve part 1: product of the three most common IDs
    fn part1(&self) -> u64 {
        self.ranked[..3].iter().product()
    }

    /// Solve part 2: product of the three least common IDs
    fn part2(&self) -> u64 {
        self.ranked[self.ranked.len() - 3..].iter().product()
    }
}

/// # Panics
#[must_use]
pub fn solve(data: &str) -> (u64, u64) {
    let puzzle = Puzzle::new(data);
    (puzzle.part1(), puzzle.part2())
}

pub fn main() {
    let args = aoc::parse_args();
    args.run(solve);
}

#[cfg(test)]
mod test {
    use super::*;

    const SAMPLE_1: &str = include_str!("sample_1.txt");

    #[test]
    fn part1() {
        let puzzle = Puzzle::new(SAMPLE_1);
        assert_eq!(puzzle.part1(), 186_276);
    }

    #[test]
    fn part2() {
        let puzzle = Puzzle::new(SAMPLE_1);
        assert_eq!(puzzle.part2(), 193_050);
    }
}

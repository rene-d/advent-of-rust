//! [Day 15: Rambunctious Recitation](https://adventofcode.com/2020/day/15)

#[cfg(target_pointer_width = "16")]
fn usize32(_n: u32) -> usize {
    compile_error!("16-bit architecture not supported");
}

/// Values below this threshold are looked up directly in `last_seen`;
/// larger ones go through the `seen` bitset first.
const SMALL_VALUE_THRESHOLD: u32 = 1 << 16;

struct Puzzle {
    nums: Vec<u32>,
}

impl Puzzle {
    fn new(data: &str) -> Self {
        Self {
            nums: data
                .trim()
                .split(',')
                .map(|s| s.parse::<u32>().unwrap())
                .collect(),
        }
    }

    fn solve(&self, limit: u32) -> u32 {
        let max_start = *self.nums.iter().max().unwrap_or(&0);
        let length = self.nums.iter().map(|_| 1u32).sum();
        let cap = limit.max(max_start + 1);

        // last_seen is far too large for the caches. Small values recur often and
        // their slots stay cached; large values are mostly seen only once, so a
        // compact "already seen" bitset (cache resident) answers them without
        // waiting on a main memory read. The write to last_seen still happens,
        // but stores do not stall the dependency chain.
        let mut last_seen = vec![0u32; cap as usize];
        let mut seen = vec![0u64; (cap as usize).div_ceil(64)];

        for (&n, i) in self.nums.iter().zip(1u32..).take(self.nums.len() - 1) {
            last_seen[n as usize] = i;
            seen[n as usize / 64] |= 1 << (n % 64);
        }

        let mut last_val = *self.nums.last().unwrap();
        let mut turn = length;

        while turn < limit {
            // The assertion below helps LLVM prove that last_val < cap,
            // which removes unnecessary bounds checking and makes the code safe
            assert!(last_val < cap);
            let v = last_val as usize;

            if last_val < SMALL_VALUE_THRESHOLD {
                let seen_at = last_seen[v];
                last_seen[v] = turn;
                last_val = if seen_at != 0 { turn - seen_at } else { 0 };
            } else if seen[v / 64] & (1 << (v % 64)) != 0 {
                let seen_at = last_seen[v];
                last_seen[v] = turn;
                last_val = turn - seen_at;
            } else {
                seen[v / 64] |= 1 << (v % 64);
                last_seen[v] = turn;
                last_val = 0;
            }
            turn += 1;
        }

        last_val
    }

    /// Solve part one.
    fn part1(&self) -> u32 {
        self.solve(2020)
    }

    /// Solve part two.
    fn part2(&self) -> u32 {
        self.solve(30_000_000)
    }
}

/// # Panics
#[must_use]
pub fn solve(data: &str) -> (u32, u32) {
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

    const TEST_INPUT: &str = include_str!("test.txt");

    #[test]
    fn test_part1() {
        let puzzle = Puzzle::new(TEST_INPUT);
        assert_eq!(puzzle.part1(), 436);
    }
}

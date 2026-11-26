//! [Day 14: One-Time Pad](https://adventofcode.com/2016/day/14)

use rayon::prelude::*;

/// Solve the day 14 puzzle.
pub fn main() {
    let args = aoc::parse_args();
    args.run(solve);
}

/// # Panics
#[must_use]
pub fn solve(data: &str) -> (usize, usize) {
    #[cfg(feature = "gpu")]
    if let Some(gpu) = md5gpu::Md5Gpu::new() {
        let salt = data.trim().as_bytes();
        let gpu = &gpu;
        let batch = |stretching: u32| {
            move |start: usize| {
                let start = u32::try_from(start).unwrap();
                gpu.stretch(salt, start, GPU_BATCH_SIZE, stretching)
                    .iter()
                    .map(analyze)
                    .collect()
            }
        };
        return (find_key_with(batch(0)), find_key_with(batch(2016)));
    }

    (find_key(data, 0), find_key(data, 2016))
}

/// Number of indices hashed per GPU dispatch.
#[cfg(feature = "gpu")]
const GPU_BATCH_SIZE: u32 = 1 << 14;

const HEX_DIGITS: [u8; 16] = *b"0123456789abcdef";

#[derive(Clone, Copy)]
struct HashData {
    triplet: Option<u8>, // 0-15 value
    quintuplets: u16,    // bitmask
}

fn compute_hash(salt: &[u8], index: usize, stretching: usize) -> HashData {
    // Construct the input string: salt + index
    // We avoid allocations where reasonable, though MD5 dominates cost.
    let mut engine = md5::Context::new();
    engine.consume(salt);
    engine.consume(index.to_string());
    let mut digest = engine.finalize();

    for _ in 0..stretching {
        let mut hex = [0u8; 32];
        for (i, b) in digest.0.iter().enumerate() {
            hex[i * 2] = HEX_DIGITS[usize::from(b >> 4)];
            hex[i * 2 + 1] = HEX_DIGITS[usize::from(b & 0xf)];
        }
        digest = md5::compute(hex);
    }

    analyze(&digest.0)
}

/// Find the first triplet and all quintuplets of a digest.
fn analyze(digest: &[u8; 16]) -> HashData {
    // Convert final digest to hex for analysis
    let mut hex = [0u8; 32];
    for (i, b) in digest.iter().enumerate() {
        hex[i * 2] = HEX_DIGITS[usize::from(b >> 4)];
        hex[i * 2 + 1] = HEX_DIGITS[usize::from(b & 0xf)];
    }

    let mut triplet = None;
    let mut quintuplets = 0;

    // Scan for triplets and quintuplets
    // We need the *first* triplet for the index validity check.
    // We need *any* quintuplet for the verification check.

    // Optimization: Single pass?
    // We need to look at windows of 3 and 5.

    // Find first triplet
    for i in 0..32 - 2 {
        if hex[i] == hex[i + 1] && hex[i] == hex[i + 2] {
            if triplet.is_none() {
                let val = if hex[i] <= b'9' {
                    hex[i] - b'0'
                } else {
                    hex[i] - b'a' + 10
                };
                triplet = Some(val);
            }

            // Check for quintuplet starting at i
            if i < 32 - 4 && hex[i] == hex[i + 3] && hex[i] == hex[i + 4] {
                let val = if hex[i] <= b'9' {
                    hex[i] - b'0'
                } else {
                    hex[i] - b'a' + 10
                };
                quintuplets |= 1 << val;
            }
        }
    }

    HashData { triplet, quintuplets }
}

fn find_key(data: &str, stretching: usize) -> usize {
    let salt = data.trim().as_bytes();
    let batch_size = 5000;

    find_key_with(|start| {
        (start..start + batch_size)
            .into_par_iter()
            .map(|i| compute_hash(salt, i, stretching))
            .collect()
    })
}

/// Find the index of the 64th key. `next_batch(start)` returns the analysis of
/// the hashes of consecutive indices starting at `start`.
fn find_key_with(mut next_batch: impl FnMut(usize) -> Vec<HashData>) -> usize {
    let mut hashes: Vec<HashData> = Vec::new();
    let mut search_idx = 0;
    let mut keys_found = 0;

    loop {
        // Ensure we have enough hashes to check the next 1000 items
        let needed_len = search_idx + 1000 + 1;
        if hashes.len() < needed_len {
            let new_hashes = next_batch(hashes.len());
            hashes.extend(new_hashes);
        }

        while search_idx + 1000 < hashes.len() {
            let h = hashes[search_idx];
            if let Some(t) = h.triplet {
                let mask = 1 << t;
                // Check if any of the next 1000 hashes has the corresponding quintuplet
                if hashes[search_idx + 1..=search_idx + 1000]
                    .iter()
                    .any(|n| n.quintuplets & mask != 0)
                {
                    keys_found += 1;
                    if keys_found == 64 {
                        return search_idx;
                    }
                }
            }
            search_idx += 1;
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_solve1() {
        assert_eq!(find_key("abc", 0), 22728);
    }

    #[test]
    #[cfg_attr(debug_assertions, ignore = "slow in debug")]
    fn test_solve2() {
        assert_eq!(find_key("abc", 2016), 22551);
    }
}

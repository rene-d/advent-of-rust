//! [Day 5: How About a Nice Game of Chess?](https://adventofcode.com/2016/day/5)

use rayon::prelude::*;

const HEX_DIGITS: &[char] = &[
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'a', 'b', 'c', 'd', 'e', 'f',
];

/// Number of indices scanned per batch. Large enough to keep all cores busy
/// and amortize the synchronization between batches.
const BATCH_SIZE: u32 = 1 << 21;

/// Size of the slice handed to a single rayon task.
const SLICE_SIZE: u32 = 1 << 14;

pub fn main() {
    let args = aoc::parse_args();
    args.run(solve);
}

/// Compute the MD5 of `door_id` followed by the decimal representation of `index`.
#[inline]
fn compute_hash(door_id: &[u8], index: u32) -> [u8; 16] {
    let mut buf = [0u8; 32];
    let index_pos = door_id.len();

    buf[..index_pos].copy_from_slice(door_id);

    // Write the index digits without format! overhead
    let mut digits = [0u8; 10];
    let mut n = 0;
    let mut index_temp = index;
    loop {
        digits[n] = b'0' + (index_temp % 10) as u8;
        n += 1;
        index_temp /= 10;
        if index_temp == 0 {
            break;
        }
    }
    for i in 0..n {
        buf[index_pos + i] = digits[n - 1 - i];
    }

    *md5::compute(&buf[..index_pos + n])
}

/// Return the indices in `start..end` whose hash starts with five zeros,
/// along with the 6th and 7th hex digits.
fn scan_range(door_id: &[u8], start: u32, end: u32) -> Vec<(u32, u8, u8)> {
    (start..end)
        .filter_map(|index| {
            let digest = compute_hash(door_id, index);
            (digest[0] == 0 && digest[1] == 0 && (digest[2] & 0xF0) == 0).then_some((
                index,
                digest[2] & 0x0F,
                digest[3] >> 4,
            ))
        })
        .collect()
}

/// Scan a batch of indices on the CPU, in parallel. Slices are collected in
/// order, so the results are sorted by index.
fn scan_batch_cpu(door_id: &[u8], batch_start: u32) -> Vec<(u32, u8, u8)> {
    let batch_end = batch_start.saturating_add(BATCH_SIZE);
    (batch_start..batch_end)
        .into_par_iter()
        .step_by(SLICE_SIZE as usize)
        .flat_map_iter(|start| scan_range(door_id, start, start.saturating_add(SLICE_SIZE).min(batch_end)))
        .collect()
}

/// Number of indices scanned per GPU dispatch.
#[cfg(feature = "gpu")]
const GPU_BATCH_SIZE: u32 = 1 << 23;

/// Scan a batch of indices on the GPU. The first word of the hash holds bytes
/// 0 to 3 in little-endian order: five leading hex zeros ⇔ `w & 0x00F0_FFFF == 0`.
#[cfg(feature = "gpu")]
fn scan_batch_gpu(gpu: &md5gpu::Md5Gpu, door_id: &[u8], batch_start: u32) -> Vec<(u32, u8, u8)> {
    let count = GPU_BATCH_SIZE.min(u32::MAX - batch_start);
    gpu.search(door_id, batch_start, count, 0x00F0_FFFF)
        .into_iter()
        .map(|(index, w)| (index, ((w >> 16) & 0x0F) as u8, (w >> 28) as u8))
        .collect()
}

#[must_use]
pub fn solve(data: &str) -> (String, String) {
    let door_id = data.trim_ascii().as_bytes();

    #[cfg(feature = "gpu")]
    if let Some(gpu) = md5gpu::Md5Gpu::new() {
        return crack(|start| {
            let r = scan_batch_gpu(&gpu, door_id, start);
            (r, start.saturating_add(GPU_BATCH_SIZE))
        });
    }

    crack(|start| (scan_batch_cpu(door_id, start), start.saturating_add(BATCH_SIZE)))
}

/// Rebuild both passwords. `scan(start)` returns the matching indices found
/// from `start`, sorted, and the start of the next batch.
fn crack(mut scan: impl FnMut(u32) -> (Vec<(u32, u8, u8)>, u32)) -> (String, String) {
    let mut password_part1 = ['_'; 8];
    let mut password_part2 = ['_'; 8];

    let mut found_part1 = 0;
    let mut found_part2 = 0;

    let mut batch_start = 0u32;

    while found_part1 < 8 || found_part2 < 8 {
        let (results, next_start) = scan(batch_start);

        for (_index, sixth, seventh) in results {
            if found_part1 < 8 {
                password_part1[found_part1] = HEX_DIGITS[sixth as usize];
                found_part1 += 1;
            }

            if sixth < 8 && password_part2[sixth as usize] == '_' {
                password_part2[sixth as usize] = HEX_DIGITS[seventh as usize];
                found_part2 += 1;
            }

            if found_part1 == 8 && found_part2 == 8 {
                break;
            }
        }

        batch_start = next_start;
    }

    (password_part1.iter().collect(), password_part2.iter().collect())
}

#[cfg(not(debug_assertions))]
#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_solve() {
        let r = solve("abc");

        assert_eq!(r.0, "18f47a30");
        assert_eq!(r.1, "05ace8e3");
    }
}

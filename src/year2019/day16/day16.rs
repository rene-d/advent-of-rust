//! [Day 16: Flawed Frequency Transmission](https://adventofcode.com/2019/day/16)
//!
//! Solve the day16 puzzle of Advent of Code 2019

/// Get the puzzle input into a vector of integer.
fn parse_data(data: &str) -> Vec<u8> {
    data.chars()
        .filter_map(|x| {
            let digit = (x as u32).wrapping_sub('0' as u32);
            if digit < 10 {
                u8::try_from(digit).ok()
            } else {
                None
            }
        })
        .collect()
}

/// Compute a phase of the Flawed Frequency Transmission (FFT).
///
/// The pattern for output digit `n` is made of runs of `n + 1` identical values
/// (0, 1, 0, -1). With prefix sums, each run costs a single subtraction,
/// so a phase is O(n log n) instead of O(n²).
fn fft(signal: &mut [u8]) {
    let len = signal.len();

    let mut prefix = vec![0i32; len + 1];
    for (i, &digit) in signal.iter().enumerate() {
        prefix[i + 1] = prefix[i] + i32::from(digit);
    }

    for (n, digit) in signal.iter_mut().enumerate() {
        let width = n + 1;
        let mut sum = 0;
        let mut sign = 1;
        let mut start = n; // first run of 1s starts at index n

        while start < len {
            let end = (start + width).min(len);
            sum += sign * (prefix[end] - prefix[start]);
            sign = -sign;
            start += 2 * width;
        }

        *digit = u8::try_from(sum.abs() % 10).unwrap();
    }
}

/// Solve part one: compute the 100th phase of the signal.
fn part1(data: &[u8]) -> u32 {
    let mut p = data.to_owned();
    for _ in 0..100 {
        fft(&mut p);
    }
    p[0..8].iter().fold(0, |acc, d| acc * 10 + u32::from(*d))
}

/// Binomial coefficient C(n, k) modulo 5, using Lucas' theorem.
const fn binomial_mod5(mut n: usize, mut k: usize) -> u32 {
    const PASCAL: [[u32; 5]; 5] = [
        [1, 0, 0, 0, 0],
        [1, 1, 0, 0, 0],
        [1, 2, 1, 0, 0],
        [1, 3, 3, 1, 0],
        [1, 4, 1, 4, 1],
    ];

    let mut r = 1;
    while k > 0 {
        r = r * PASCAL[n % 5][k % 5] % 5;
        if r == 0 {
            break;
        }
        n /= 5;
        k /= 5;
    }
    r
}

/// Solve part two: find the eight-digit message embedded in the final output list.
///
/// The offset lies in the second half of the signal, where a phase is just the
/// suffix sum modulo 10. After 100 phases, the digit at position `i` is:
///
/// `out[i] = Σ_j C(99 + j, j) · p[i + j]  (mod 10)`
///
/// The coefficients modulo 10 are obtained from modulo 2 (Lucas: odd iff `j & 99 == 0`)
/// and modulo 5 (Lucas), recombined with the CRT: `x = 5·a + 6·b (mod 10)`.
fn part2(data: &[u8]) -> u32 {
    const PHASES: usize = 100;

    let offset = data[0..7].iter().fold(0, |acc, d| acc * 10 + (*d as usize));

    let n = data.len() * 10_000 - offset;
    let p: Vec<u8> = (0..n).map(|i| data[(i + offset) % data.len()]).collect();

    let coef: Vec<u32> = (0..n)
        .map(|j| {
            let mod2 = u32::from(j & (PHASES - 1) == 0);
            let mod5 = binomial_mod5(PHASES - 1 + j, j);
            (5 * mod2 + 6 * mod5) % 10
        })
        .collect();

    (0..8).fold(0, |acc, i| {
        let digit = coef
            .iter()
            .zip(&p[i..])
            .map(|(&c, &x)| c * u32::from(x))
            .sum::<u32>()
            % 10;
        acc * 10 + digit
    })
}

/// # Panics
#[must_use]
pub fn solve(data: &str) -> (u32, u32) {
    let data = parse_data(data);

    (part1(&data), part2(&data))
}

pub fn main() {
    let args = aoc::parse_args();
    args.run(solve);
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_parse_data() {
        assert_eq!(parse_data("123"), [1u8, 2u8, 3u8]);
    }

    #[test]
    fn test_part1() {
        // values given as examples in the puzzle
        assert_eq!(
            part1(&parse_data("80871224585914546619083218645595")),
            24_176_176
        );
        assert_eq!(
            part1(&parse_data("19617804207202209144916044189917")),
            73_745_418
        );
        assert_eq!(
            part1(&parse_data("69317163492948606335995924319873")),
            52_432_133
        );
    }

    #[test]
    fn test_part2() {
        // values given as examples in the puzzle
        assert_eq!(
            part2(&parse_data("03036732577212944063491565474664")),
            84_462_026
        );
        assert_eq!(
            part2(&parse_data("02935109699940807407585447034323")),
            78_725_270
        );
        assert_eq!(
            part2(&parse_data("03081770884921959731165446850517")),
            53_553_731
        );
    }

    #[test]
    fn test_fft() {
        // values given as examples in the puzzle

        let mut signal = parse_data("12345678");

        let phases = [
            parse_data("48226158"),
            parse_data("34040438"),
            parse_data("03415518"),
            parse_data("01029498"),
        ];

        for phase in &phases {
            fft(&mut signal);
            assert_eq!(&signal, phase);
        }
    }
}

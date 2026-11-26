#!/usr/bin/env bash
#
# Prepare a puzzle directory: download the input and the samples, create
# the Python and/or Rust stubs (with a standalone Cargo.toml).
#
# The puzzle is taken, in order of priority, from:
#   - the command line: `puzzle.sh [year] day`
#   - the current directory, if it is src/yearYYYY/dayDD
#   - the current directory, if it is src/yearYYYY (then the day is required)
#   - the puzzle of the day (from December 1st 05:00 UTC to the last day)

set -euo pipefail
shopt -s nullglob

rootdir=$(realpath "$(dirname "$0")/..")
features=()
day=
year=
available=

usage()
{
    cat <<EOF
Usage: $(basename "$0") [options] [[year] day]

Options:
  -r, --rust     create the Rust stub and its Cargo.toml
  -p, --python   create the Python stub
  -i, --input    download the puzzle input
  -t, --test     extract the samples from the puzzle page
  -h, --help     show this help

Without option, do everything.
Without year/day, use the current directory (src/yearYYYY/dayDD) or the puzzle of the day.
EOF
    exit "${1:-0}"
}

die()
{
    printf "\033[31m%s\033[0m\n" "$*" >&2
    exit 1
}

# number of puzzles for a given year
puzzles_by_year()
{
    if (( $1 >= 2025 )); then echo 12; else echo 25; fi
}

parse_args()
{
    local args=()
    local i
    for i ; do
        case $i in
            -h|--help) usage ;;
            -r|--rs|--rust) features+=("rust") ;;
            -p|--py|--python) features+=("python") ;;
            -t|--test) features+=("test_samples") ;;
            -i|--input) features+=("input") ;;
            -*) usage 1 ;;
            *) args+=("$i") ;;
        esac
    done

    local cwd dir parent
    cwd=$(basename "$PWD")
    parent=$(basename "$(dirname "$PWD")")

    case ${#args[@]} in
        2)
            year=${args[0]}
            day=${args[1]}
            ;;
        1)
            day=${args[0]}
            if [[ $cwd =~ ^year([0-9]{4})$ ]]; then
                year=${BASH_REMATCH[1]}
            elif [[ $parent =~ ^year([0-9]{4})$ ]]; then
                year=${BASH_REMATCH[1]}
            else
                year=$(date -u +%Y)
            fi
            ;;
        0)
            if [[ $cwd =~ ^day([0-9]+)$ && $parent =~ ^year([0-9]{4})$ ]]; then
                year=${parent#year}
                day=${cwd#day}
            elif ! current_puzzle; then
                die "Not in a dayXX directory and no puzzle of the day: day required."
            fi
            ;;
        *)
            usage 1
            ;;
    esac

    [[ $year =~ ^[0-9]{4}$ ]] || die "Invalid year: $year"
    [[ $day =~ ^[0-9]+$ ]] || die "Invalid day: $day"
    day=$((10#$day))
    (( year >= 2015 )) || die "Invalid year: $year"
    (( day >= 1 && day <= $(puzzles_by_year "$year") )) || die "Invalid day for $year: $day"

    dir=$rootdir/src/year$year/day$day
    mkdir -p "$dir"
    cd "$dir"
    printf "\033[1;36mAdvent of Code %d day %d\033[0m → %s\n" "$year" "$day" "${dir#$rootdir/}"
}

# Set year/day to the puzzle of the day, as AoC defines it: puzzles unlock at
# midnight EST (05:00 UTC), from December 1st to the last day of the event.
# Return 1 outside of this period.
# Optional argument: the timestamp to use (epoch seconds) instead of now.
current_puzzle()
{
    local now=${1:-$(date +%s)}
    local ymd y m d

    # date in EST (UTC-5, no DST in December)
    ymd=$(TZ=Etc/GMT+5 date -r "$now" +%Y%m%d 2>/dev/null || TZ=Etc/GMT+5 date -d "@$now" +%Y%m%d)
    y=${ymd:0:4}
    m=${ymd:4:2}
    d=$((10#${ymd:6:2}))

    [[ $m == 12 ]] && (( d <= $(puzzles_by_year "$y") )) || return 1
    year=$y
    day=$d
}

has_feature()
{
    local f
    (( ${#features[@]} == 0 )) && return 0
    for f in "${features[@]}"; do
        [[ $f == "$1" ]] && return 0
    done
    return 1
}

get_session()
{
    [[ -f $rootdir/.session ]] || die "Missing $rootdir/.session"
    awk '/^[^#]/{ if (!session) session=$1 } END{ print session }' < "$rootdir/.session"
}

# opening time of the puzzle (epoch seconds), BSD or GNU date
opening_time()
{
    local ts
    ts=$(printf "%04d-12-%02dT05:00:00" "$year" "$day")
    date -u -j -f "%Y-%m-%dT%H:%M:%S" "$ts" +%s 2>/dev/null || date -u -d "${ts}Z" +%s
}

check_available()
{
    local waiting
    waiting=$(( $(opening_time) - $(date -u +%s) ))
    if (( waiting <= 0 )); then
        available=1
        return
    fi

    available=
    printf "\033[5;93mPuzzle unavailable: please wait "
    if (( waiting >= 3600 )); then printf "%d hours, " $((waiting / 3600)); fi
    printf "%d minutes and %d seconds.\033[0m\n" $((waiting / 60 % 60)) $((waiting % 60))
}

fetch_input()
{
    has_feature input || return 0
    [[ $available ]] || return 0

    if [[ -s input.txt ]]; then
        printf "\033[33mInput already downloaded.\033[0m\n"
        return
    fi

    curl -fsS "https://adventofcode.com/$year/day/$day/input" \
        -H "Cookie: session=$(get_session)" -o input.txt || {
        rm -f input.txt
        printf "\033[31mCannot download input: run the script again in a few seconds.\033[0m\n"
        return 0
    }
    head -5 input.txt
    wc -l input.txt
}

fetch_samples()
{
    has_feature test_samples || return 0
    [[ $available ]] || return 0

    local page
    page=$(curl -fsS "https://adventofcode.com/$year/day/$day" -H "Cookie: session=$(get_session)") || {
        printf "\033[31mCannot download puzzle page: no samples.\033[0m\n"
        return 0
    }
    python3 -IB -c '
import html, pathlib, re, sys
for i, m in enumerate(re.finditer(r"<pre><code>(.*?)</code></pre>", sys.stdin.read(), re.DOTALL), 1):
    sample = html.unescape(re.sub(r"</?em>", "", m[1]))
    print(f"\033[32mextracting sample {i} ({len(sample)} bytes)\033[0m")
    pathlib.Path(f"sample_{i}.txt").write_text(sample)
' <<<"$page"
}

get_title()
{
    local title=
    if [[ $available ]]; then
        title=$("$rootdir/scripts/answers.py" --get-titles --year "$year" --day "$day" 2>/dev/null || true)
    fi
    echo "${title:-[Day $day](https://adventofcode.com/$year/day/$day)}"
}

create_python()
{
    has_feature python || return 0

    if [[ -f day$day.py ]]; then
        printf "\033[33mPython script already exists.\033[0m\n"
        return
    fi

    cat <<EOF >"day$day.py"
#!/usr/bin/env python3
# $(get_title)

import atexit
import itertools
import math
import re
import sys
import time
from argparse import ArgumentParser
from collections import Counter, defaultdict, deque, namedtuple
from copy import deepcopy
from functools import reduce
from operator import mul
from pathlib import Path

parser = ArgumentParser()
parser.add_argument("-v", "--verbose", action="store_true")
parser.add_argument("-t", "--test", action="store_true")
parser.add_argument("--elapsed", action="store_true")
parser.add_argument("filename", nargs="?", type=Path, default="input.txt")
args = parser.parse_args()
if args.test:
    args.filename = Path("test.txt")

data = args.filename.read_text()

if args.elapsed:
    start_time_ns = time.time_ns()
    atexit.register(lambda: print(f"elapsed: {(time.time_ns() - start_time_ns) / 1_000_000}ms"))
EOF
    chmod a+x "day$day.py"

    printf "\033[32mPython script template created.\033[0m\n"
}

create_cargo_toml()
{
    if [[ -f Cargo.toml ]]; then
        printf "\033[33mCargo.toml already exists.\033[0m\n"
        return
    fi

    # standalone package (empty [workspace]): builds only this day, in ./target
    cat <<EOF >Cargo.toml
[package]
name = "day$day"
version = "0.1.0"
edition = "2024"

[workspace]

[dependencies]
aoc = { path = "../../../crates/aoc" }
rustc-hash = "*"
itertools = "*"

[[bin]]
name = "day$day"
path = "day$day.rs"
EOF
    printf "\033[32mRust Cargo.toml created.\033[0m\n"
}

create_rust()
{
    has_feature rust || return 0

    create_cargo_toml

    if [[ -f day$day.rs ]]; then
        printf "\033[33mRust program already exists.\033[0m\n"
        return
    fi

    cat <<EOF >"day$day.rs"
//! $(get_title)

struct Puzzle {
    //
}

impl Puzzle {
    /// Initialize from the puzzle input.
    const fn new(data: &str) -> Self {
        Self { }
    }

    /// Solve part one.
    fn part1(&self) -> i32 {
        0
    }

    /// Solve part two.
    fn part2(&self) -> i32 {
        0
    }
}

/// # Panics
#[must_use]
pub fn solve(data: &str) -> (i32, i32) {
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

    // const TEST_INPUT: &str = include_str!("test.txt");
EOF

    local sample sample_name
    for sample in sample_*.txt ; do
        sample_name=$(echo "${sample%.txt}" | tr "[:lower:]" "[:upper:]")
        echo "    // const $sample_name: &str = include_str!(\"$sample\");" >>"day$day.rs"
    done

    cat <<EOF >>"day$day.rs"

    // #[test]
    // fn part1() {
    //     let puzzle = Puzzle::new(SAMPLE_1);
    //     assert_eq!(puzzle.part1(), 0);
    // }

    // #[test]
    // fn part2() {
    //     let puzzle = Puzzle::new(SAMPLE_1);
    //     assert_eq!(puzzle.part2(), 0);
    // }
}
EOF

    printf "\033[32mRust program template created.\033[0m\n"
}

parse_args "$@"
check_available
fetch_input
fetch_samples
create_python
create_rust

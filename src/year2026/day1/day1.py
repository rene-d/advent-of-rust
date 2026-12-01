#!/usr/bin/env python3
# [Day 1: Dusty Shed](https://adventofcode.com/2026/day/1)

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


ids = Counter(map(int, data.split()))

ranked = ids.most_common()

# part 1: product of the three most common IDs
print(math.prod(n for n, _ in ranked[:3]))

# part 2: product of the three least common IDs
print(math.prod(n for n, _ in ranked[-3:]))

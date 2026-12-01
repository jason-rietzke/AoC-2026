# 🎄 Advent of Code 2026 🎄

Welcome to my Advent of Code 2026 solutions! This repository contains my attempts at solving the daily programming puzzles from [Advent of Code 2026](https://adventofcode.com/2026).

## 📊 System Specifications

- **CPU:** AMD Ryzen 9 7950X3D 16-Core Processor
- **Threads:** 32
- **OS:** Arch Linux (kernel 7.2.14-arch1-1)
- **Rust:** `rustc 1.88.0 (6b00bc388 2025-06-23)`
- **Runs:** best of 100 per day

## 🏃 Performance Results

All solutions are implemented in Rust and compiled with `--release` optimizations. Every day is timed by the harness in [`aoc/`](aoc/src/lib.rs): reading the input, each part, and every function annotated with `#[timed]` are measured separately.

**⭐ 2 stars · ⏱️ 79.96 µs total** (harness) · 1.50 ms wall time incl. process startup

| Day | ⭐ | Read input | Part 1 | Part 2 | Total | Process | Relative |
|:---|:--:|---:|---:|---:|---:|---:|:---|
| [Day 1](#day-1) | ⭐⭐ | 5.94 µs | 39.22 µs | 33.03 µs | **79.96 µs** | 1.50 ms | `████████████` |
| **Total** | **2** | 5.94 µs | 39.22 µs | 33.03 µs | **79.96 µs** | 1.50 ms | |

*Total* is measured inside the binary (read input + all parts), *Process* is the wall time of the whole process including startup.

### 🔥 Hotspots

The 10 most expensive spans by *self* time (time not covered by nested timed functions) across all days.

| Day | Span | Calls | Self | Total | % of day |
|:---|:---|---:|---:|---:|---:|
| [Day 1](#day-1) | `part 1 › part1 › sort` | 1 | 19.21 µs | 19.21 µs | 24.0% |
| [Day 1](#day-1) | `part 1 › part1 › parse` | 1 | 16.37 µs | 16.37 µs | 20.5% |
| [Day 1](#day-1) | `part 2 › part2 › sort` | 1 | 16.18 µs | 16.18 µs | 20.2% |
| [Day 1](#day-1) | `part 2 › part2 › parse` | 1 | 15.30 µs | 15.30 µs | 19.1% |
| [Day 1](#day-1) | `read input` | 1 | 5.94 µs | 5.94 µs | 7.4% |
| [Day 1](#day-1) | `part 1 › part1 › collect` | 1 | 1.90 µs | 1.90 µs | 2.4% |
| [Day 1](#day-1) | `part 1` | 1 | 1.25 µs | 39.22 µs | 1.6% |
| [Day 1](#day-1) | `part 2 › part2 › collect` | 1 | 982 ns | 982 ns | 1.2% |
| [Day 1](#day-1) | `part 1 › part1` | 1 | 491 ns | 37.97 µs | 0.6% |
| [Day 1](#day-1) | `part 2` | 1 | 310 ns | 33.03 µs | 0.4% |

## 📅 Days

### Day 1

[Puzzle](https://adventofcode.com/2026/day/1) · [Solution](day01/src/main.rs)

```
Part 1: 118738980
Part 2: 151461720
```

```
function          total     self  calls  avg  min  max      %
read input      5.94 µs               1                  7.4%
part 1         39.22 µs  1.25 µs      1                 49.1%
└─ part1       37.97 µs   491 ns      1                 47.5%
   ├─ parse    16.37 µs               1                 20.5%
   ├─ collect   1.90 µs               1                  2.4%
   └─ sort     19.21 µs               1                 24.0%
part 2         33.03 µs   310 ns      1                 41.3%
└─ part2       32.72 µs   261 ns      1                 40.9%
   ├─ parse    15.30 µs               1                 19.1%
   ├─ collect    982 ns               1                  1.2%
   └─ sort     16.18 µs               1                 20.2%
```

*Total: 79.96 µs · Process: 1.50 ms · Input: 7.9 KiB · Instrumentation ≈ 528 ns (11 spans × 48 ns)*

## 🛠️ Building and Running

To run all days and regenerate this README:
```bash
./run-all.sh                # = cargo run -p runner --release
./run-all.sh --runs 5       # best of 5 runs per day
./run-all.sh 3 5            # only days 3 and 5 (README is not touched)
```

To run a specific day (prints answers + timing tree):
```bash
cargo run -p day01 --release
cargo run -p day01 --release -- example.txt   # different input file
```

To start a new day:
```bash
cargo run -p runner -- new 2
```

To run the tests:
```bash
cargo test -p day01
```

## ⏱️ Timing Harness

- `aoc::main!(part1, part2)` generates `main`, reads `data.txt` and runs each part inside its own span (`read input`, `part 1`, `part 2`).
- `#[timed]` on any function records every call: call count, total, average, min and max, nested under its caller. Recursive calls are folded into the outermost call (shown as `+N rec`).
- `aoc::time("label", || ...)` and `let _s = aoc::span("label");` time arbitrary sections.
- *self* = time spent in a span that is not covered by nested spans.
- Each span costs roughly two `Instant::now()` calls; the estimated instrumentation overhead is listed per day. Avoid `#[timed]` on tiny functions called millions of times.
- Spans are recorded per thread – spans opened inside worker threads (e.g. rayon) are not reported.

## 📝 Notes

Each day's solution is organized in its own workspace member with:
- `src/main.rs` - The solution code
- `data.txt` - The puzzle input
- `Cargo.toml` - Day-specific dependencies

---

*Last updated: 2026-12-01 13:11:40*

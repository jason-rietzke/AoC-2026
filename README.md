# 🎄 Advent of Code 2026 🎄

Welcome to my Advent of Code 2026 solutions! This repository contains my attempts at solving the daily programming puzzles from [Advent of Code 2026](https://adventofcode.com/2026).

## 📊 System Specifications

- **CPU:** AMD Ryzen 9 7950X3D 16-Core Processor
- **Threads:** 32
- **OS:** Arch Linux (kernel 7.2.14-arch1-1)
- **Rust:** `rustc 1.88.0 (6b00bc388 2025-06-23)`
- **Runs:** best of 20 per day

## 🏃 Performance Results

All solutions are implemented in Rust and compiled with `--release` optimizations. Every day is timed by the harness in [`aoc/`](aoc/src/lib.rs): reading the input, each part, and every function annotated with `#[timed]` are measured separately.

**⭐ 6 stars · ⏱️ 911.73 µs total** (harness) · 5.37 ms wall time incl. process startup

| Day | ⭐ | Read input | Part 1 | Part 2 | Total | Process | Relative |
|:---|:--:|---:|---:|---:|---:|---:|:---|
| [Day 1](#day-1) | ⭐⭐ | 7.00 µs | 39.17 µs | 33.31 µs | **81.39 µs** | 1.54 ms | `█▏          ` |
| [Day 2](#day-2) | ⭐⭐ | 4.92 µs | 651 ns | 501 ns | **7.83 µs** | 1.50 ms | `▏           ` |
| [Day 3](#day-3) | ⭐⭐ | 10.79 µs | 102.24 µs | 707.33 µs | **822.52 µs** | 2.32 ms | `████████████` |
| **Total** | **6** | 22.71 µs | 142.07 µs | 741.14 µs | **911.73 µs** | 5.37 ms | |

*Total* is measured inside the binary (read input + all parts), *Process* is the wall time of the whole process including startup.

### 🔥 Hotspots

The 10 most expensive spans by *self* time (time not covered by nested timed functions) across all days.

| Day | Span | Calls | Self | Total | % of day |
|:---|:---|---:|---:|---:|---:|
| [Day 3](#day-3) | `part 2` | 1 | 684.61 µs | 707.33 µs | 83.2% |
| [Day 3](#day-3) | `part 1` | 1 | 102.04 µs | 102.24 µs | 12.4% |
| [Day 3](#day-3) | `part 2 › tree_positions` | 1 | 22.56 µs | 22.56 µs | 2.7% |
| [Day 1](#day-1) | `part 1 › sort` | 1 | 19.50 µs | 19.50 µs | 24.0% |
| [Day 1](#day-1) | `part 2 › sort` | 1 | 16.49 µs | 16.49 µs | 20.3% |
| [Day 1](#day-1) | `part 1 › parse` | 1 | 16.22 µs | 16.22 µs | 19.9% |
| [Day 1](#day-1) | `part 2 › parse` | 1 | 15.30 µs | 15.30 µs | 18.8% |
| [Day 3](#day-3) | `read input` | 1 | 10.79 µs | 10.79 µs | 1.3% |
| [Day 1](#day-1) | `read input` | 1 | 7.00 µs | 7.00 µs | 8.6% |
| [Day 2](#day-2) | `read input` | 1 | 4.92 µs | 4.92 µs | 62.9% |

## 📅 Days

### Day 1

[Puzzle](https://adventofcode.com/2026/day/1) · [Solution](day01/src/main.rs)

```
Part 1: 118738980
Part 2: 151461720
```

```
function       total     self  calls  avg  min  max      %
read input   7.00 µs               1                  8.6%
part 1      39.17 µs  1.55 µs      1                 48.1%
├─ parse    16.22 µs               1                 19.9%
├─ collect   1.90 µs               1                  2.3%
└─ sort     19.50 µs               1                 24.0%
part 2      33.31 µs   541 ns      1                 40.9%
├─ parse    15.30 µs               1                 18.8%
├─ collect    982 ns               1                  1.2%
└─ sort     16.49 µs               1                 20.3%
```

*Total: 81.39 µs · Process: 1.54 ms · Input: 7.9 KiB · Instrumentation ≈ 432 ns (9 spans × 48 ns)*

### Day 2

[Puzzle](https://adventofcode.com/2026/day/2) · [Solution](day02/src/main.rs)

```
Part 1: 3756
Part 2: 6247
```

```
function      total  self  calls  avg  min  max      %
read input  4.92 µs            1                 62.9%
part 1       651 ns            1                  8.3%
part 2       501 ns            1                  6.4%
```

*Total: 7.83 µs · Process: 1.50 ms · Input: 1.0 KiB · Instrumentation ≈ 144 ns (3 spans × 48 ns)*

### Day 3

[Puzzle](https://adventofcode.com/2026/day/3) · [Solution](day03/src/main.rs)

```
Part 1: 306
Part 2: 1254
```

```
function               total       self  calls  avg  min  max      %
read input          10.79 µs                 1                  1.3%
part 1             102.24 µs  102.04 µs      1                 12.4%
└─ parse              200 ns                 1                  0.0%
part 2             707.33 µs  684.61 µs      1                 86.0%
├─ parse              150 ns                 1                  0.0%
└─ tree_positions   22.56 µs                 1                  2.7%
```

*Total: 822.52 µs · Process: 2.32 ms · Input: 19.6 KiB · Instrumentation ≈ 288 ns (6 spans × 48 ns)*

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

*Last updated: 2026-12-03 22:05:28*

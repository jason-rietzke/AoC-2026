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

**⭐ 4 stars · ⏱️ 86.97 µs total** (harness) · 3.03 ms wall time incl. process startup

| Day | ⭐ | Read input | Part 1 | Part 2 | Total | Process | Relative |
|:---|:--:|---:|---:|---:|---:|---:|:---|
| [Day 1](#day-1) | ⭐⭐ | 6.35 µs | 38.61 µs | 32.82 µs | **79.53 µs** | 1.54 ms | `████████████` |
| [Day 2](#day-2) | ⭐⭐ | 4.56 µs | 652 ns | 511 ns | **7.43 µs** | 1.49 ms | `█▏          ` |
| **Total** | **4** | 10.91 µs | 39.27 µs | 33.33 µs | **86.97 µs** | 3.03 ms | |

*Total* is measured inside the binary (read input + all parts), *Process* is the wall time of the whole process including startup.

### 🔥 Hotspots

The 10 most expensive spans by *self* time (time not covered by nested timed functions) across all days.

| Day | Span | Calls | Self | Total | % of day |
|:---|:---|---:|---:|---:|---:|
| [Day 1](#day-1) | `part 1 › sort` | 1 | 18.72 µs | 18.72 µs | 23.5% |
| [Day 1](#day-1) | `part 1 › parse` | 1 | 16.23 µs | 16.23 µs | 20.4% |
| [Day 1](#day-1) | `part 2 › sort` | 1 | 16.06 µs | 16.06 µs | 20.2% |
| [Day 1](#day-1) | `part 2 › parse` | 1 | 15.30 µs | 15.30 µs | 19.2% |
| [Day 1](#day-1) | `read input` | 1 | 6.35 µs | 6.35 µs | 8.0% |
| [Day 2](#day-2) | `read input` | 1 | 4.56 µs | 4.56 µs | 61.3% |
| [Day 1](#day-1) | `part 1 › collect` | 1 | 2.18 µs | 2.18 µs | 2.7% |
| [Day 1](#day-1) | `part 1` | 1 | 1.48 µs | 38.61 µs | 1.9% |
| [Day 1](#day-1) | `part 2 › collect` | 1 | 972 ns | 972 ns | 1.2% |
| [Day 2](#day-2) | `part 1` | 1 | 652 ns | 652 ns | 8.8% |

## 📅 Days

### Day 1

[Puzzle](https://adventofcode.com/2026/day/1) · [Solution](day01/src/main.rs)

```
Part 1: 118738980
Part 2: 151461720
```

```
function       total     self  calls  avg  min  max      %
read input   6.35 µs               1                  8.0%
part 1      38.61 µs  1.48 µs      1                 48.6%
├─ parse    16.23 µs               1                 20.4%
├─ collect   2.18 µs               1                  2.7%
└─ sort     18.72 µs               1                 23.5%
part 2      32.82 µs   491 ns      1                 41.3%
├─ parse    15.30 µs               1                 19.2%
├─ collect    972 ns               1                  1.2%
└─ sort     16.06 µs               1                 20.2%
```

*Total: 79.53 µs · Process: 1.54 ms · Input: 7.9 KiB · Instrumentation ≈ 432 ns (9 spans × 48 ns)*

### Day 2

[Puzzle](https://adventofcode.com/2026/day/2) · [Solution](day02/src/main.rs)

```
Part 1: 3756
Part 2: 6233
```

```
function      total  self  calls  avg  min  max      %
read input  4.56 µs            1                 61.3%
part 1       652 ns            1                  8.8%
part 2       511 ns            1                  6.9%
```

*Total: 7.43 µs · Process: 1.49 ms · Input: 1.0 KiB · Instrumentation ≈ 144 ns (3 spans × 48 ns)*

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

*Last updated: 2026-12-02 17:36:43*

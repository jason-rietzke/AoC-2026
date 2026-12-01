//! Generates README.md from the collected day results.

use std::fmt::Write as _;
use std::time::Duration;

use aoc::Report;
use aoc::report::{fmt_bytes, fmt_count, fmt_duration};

use crate::DayResult;
use crate::sysinfo::SystemInfo;

const YEAR: u32 = 2026;
const BAR_WIDTH: usize = 12;
const HOTSPOTS: usize = 10;

pub fn generate(results: &[DayResult], info: &SystemInfo, runs: u32) -> String {
    let mut md = String::new();
    let w = &mut md;

    let _ = writeln!(w, "# 🎄 Advent of Code {YEAR} 🎄\n");
    let _ = writeln!(
        w,
        "Welcome to my Advent of Code {YEAR} solutions! This repository contains my attempts at solving the daily programming puzzles from [Advent of Code {YEAR}](https://adventofcode.com/{YEAR}).\n"
    );

    // ------------------------------------------------------------ system
    let _ = writeln!(w, "## 📊 System Specifications\n");
    let _ = writeln!(w, "- **CPU:** {}", info.cpu);
    let _ = writeln!(w, "- **Threads:** {}", info.threads);
    match &info.kernel {
        Some(k) => {
            let _ = writeln!(w, "- **OS:** {} (kernel {k})", info.os);
        }
        None => {
            let _ = writeln!(w, "- **OS:** {}", info.os);
        }
    }
    let _ = writeln!(w, "- **Rust:** `{}`", info.rustc);
    let _ = writeln!(
        w,
        "- **Runs:** {}\n",
        if runs > 1 { format!("best of {runs} per day") } else { "single run per day".into() }
    );

    // ------------------------------------------------------------ overview
    let ok: Vec<(&DayResult, &Report)> = results
        .iter()
        .filter_map(|r| r.outcome.as_ref().ok().map(|rep| (r, rep)))
        .collect();
    let stars: usize = ok
        .iter()
        .map(|(_, rep)| rep.parts.iter().filter(|p| p.answer.is_ok()).count())
        .sum();
    let total: Duration = ok.iter().map(|(_, rep)| rep.total).sum();
    let wall: Duration = ok.iter().map(|(r, _)| r.wall).sum();
    let read: Duration = ok.iter().map(|(_, rep)| rep.read_input()).sum();
    let p1: Duration = ok.iter().filter_map(|(_, rep)| rep.part_time(1)).sum();
    let p2: Duration = ok.iter().filter_map(|(_, rep)| rep.part_time(2)).sum();
    let max_day = ok.iter().map(|(_, rep)| rep.total).max().unwrap_or_default();

    let _ = writeln!(w, "## 🏃 Performance Results\n");
    let _ = writeln!(
        w,
        "All solutions are implemented in Rust and compiled with `--release` optimizations. \
         Every day is timed by the harness in [`aoc/`](aoc/src/lib.rs): reading the input, each part, \
         and every function annotated with `#[timed]` are measured separately.\n"
    );
    let _ = writeln!(w, "**⭐ {stars} stars · ⏱️ {} total** (harness) · {} wall time incl. process startup\n", fmt_duration(total), fmt_duration(wall));

    let _ = writeln!(w, "| Day | ⭐ | Read input | Part 1 | Part 2 | Total | Process | Relative |");
    let _ = writeln!(w, "|:---|:--:|---:|---:|---:|---:|---:|:---|");
    for r in results {
        let day = r.day.number;
        let link = format!("[Day {day}](#day-{day})");
        match &r.outcome {
            Ok(rep) => {
                let star = |n| match rep.part(n) {
                    Some(p) if p.answer.is_ok() => "⭐",
                    Some(p) if p.is_todo() => "⏳",
                    Some(_) => "❌",
                    None => "",
                };
                let part = |n| rep.part_time(n).map(fmt_duration).unwrap_or_default();
                let _ = writeln!(
                    w,
                    "| {link} | {}{} | {} | {} | {} | **{}** | {} | `{}` |",
                    star(1),
                    star(2),
                    fmt_duration(rep.read_input()),
                    part(1),
                    part(2),
                    fmt_duration(rep.total),
                    fmt_duration(r.wall),
                    bar(rep.total, max_day),
                );
            }
            Err(_) => {
                let _ = writeln!(w, "| {link} | ❌ | | | | failed | | |");
            }
        }
    }
    let _ = writeln!(
        w,
        "| **Total** | **{stars}** | {} | {} | {} | **{}** | {} | |\n",
        fmt_duration(read),
        fmt_duration(p1),
        fmt_duration(p2),
        fmt_duration(total),
        fmt_duration(wall),
    );
    let _ = writeln!(
        w,
        "*Total* is measured inside the binary (read input + all parts), *Process* is the wall time of the whole process including startup.\n"
    );

    // ------------------------------------------------------------ hotspots
    let mut hot: Vec<(u32, String, &aoc::report::Node, Duration)> = Vec::new();
    for (r, rep) in &ok {
        for idx in 1..rep.nodes.len() {
            let n = &rep.nodes[idx];
            let children: Duration = n.children.iter().map(|&c| rep.nodes[c].total).sum();
            hot.push((r.day.number, path(rep, idx), n, n.total.saturating_sub(children)));
        }
    }
    hot.sort_by(|a, b| b.3.cmp(&a.3));
    if !hot.is_empty() {
        let _ = writeln!(w, "### 🔥 Hotspots\n");
        let _ = writeln!(
            w,
            "The {HOTSPOTS} most expensive spans by *self* time (time not covered by nested timed functions) across all days.\n"
        );
        let _ = writeln!(w, "| Day | Span | Calls | Self | Total | % of day |");
        let _ = writeln!(w, "|:---|:---|---:|---:|---:|---:|");
        for (day, path, n, self_time) in hot.iter().take(HOTSPOTS) {
            let day_total = ok
                .iter()
                .find(|(r, _)| r.day.number == *day)
                .map_or(Duration::ZERO, |(_, rep)| rep.total);
            let _ = writeln!(
                w,
                "| [Day {day}](#day-{day}) | `{path}` | {} | {} | {} | {:.1}% |",
                fmt_count(n.calls),
                fmt_duration(*self_time),
                fmt_duration(n.total),
                pct(*self_time, day_total),
            );
        }
        let _ = writeln!(w);
    }

    // ------------------------------------------------------------ per day
    let _ = writeln!(w, "## 📅 Days\n");
    for r in results {
        let day = r.day.number;
        let _ = writeln!(w, "### Day {day}\n");
        let _ = writeln!(
            w,
            "[Puzzle](https://adventofcode.com/{YEAR}/day/{day}) · [Solution]({}/src/main.rs)\n",
            r.day.name
        );
        match &r.outcome {
            Ok(rep) => {
                let _ = writeln!(w, "```\n{}```\n", rep.render_answers());
                let _ = writeln!(w, "```\n{}```\n", rep.render_tree());
                let _ = writeln!(
                    w,
                    "*Total: {} · Process: {} · Input: {} · Instrumentation ≈ {} ({} spans × {})*\n",
                    fmt_duration(rep.total),
                    fmt_duration(r.wall),
                    fmt_bytes(rep.input_bytes),
                    fmt_duration(rep.instrumentation_overhead()),
                    fmt_count(rep.span_count()),
                    fmt_duration(rep.span_overhead),
                );
            }
            Err(e) => {
                let _ = writeln!(w, "```\n❌ {e}\n```\n");
            }
        }
    }

    // ------------------------------------------------------------ footer
    let _ = write!(
        w,
        r#"## 🛠️ Building and Running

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

*Last updated: {}*
"#,
        info.date
    );

    md
}

fn path(rep: &Report, mut idx: usize) -> String {
    let mut parts = Vec::new();
    while idx != 0 {
        parts.push(rep.nodes[idx].name.as_str());
        idx = rep.nodes[idx].parent;
    }
    parts.reverse();
    parts.join(" › ")
}

fn pct(part: Duration, whole: Duration) -> f64 {
    if whole.is_zero() { 0.0 } else { part.as_secs_f64() / whole.as_secs_f64() * 100.0 }
}

fn bar(value: Duration, max: Duration) -> String {
    const EIGHTHS: [char; 8] = [' ', '▏', '▎', '▍', '▌', '▋', '▊', '▉'];
    if max.is_zero() {
        return " ".repeat(BAR_WIDTH);
    }
    let units = (value.as_secs_f64() / max.as_secs_f64() * (BAR_WIDTH * 8) as f64).round() as usize;
    let units = units.max(1);
    let mut s = "█".repeat(units / 8);
    if units % 8 > 0 {
        s.push(EIGHTHS[units % 8]);
    }
    let len = s.chars().count();
    s + &" ".repeat(BAR_WIDTH.saturating_sub(len))
}

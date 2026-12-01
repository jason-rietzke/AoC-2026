//! Advent of Code harness: input loading, per-function timing and reporting.
//!
//! A day looks like this:
//!
//! ```ignore
//! use aoc::timed;
//!
//! aoc::main!(part1, part2);
//!
//! fn part1(input: &str) -> u64 { parse(input).len() as u64 }
//! fn part2(input: &str) -> u64 { 0 }
//!
//! #[timed]
//! fn parse(input: &str) -> Vec<&str> { input.lines().collect() }
//! ```
//!
//! Every day automatically gets spans for `read input`, `part 1` and `part 2`.
//! Functions annotated with `#[timed]`, blocks wrapped in [`time`] and guards
//! from [`span`] appear nested below them.

mod profiler;
pub mod report;

use std::fmt::Display;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Instant;

pub use aoc_macros::timed;
pub use profiler::{SpanGuard, span, time};
pub use report::Report;

/// Answer of one part, type-erased so days can return any `Display` type.
pub type Answer = Box<dyn Display>;

/// Generates `fn main()` for a day. Accepts one or more part functions
/// (`fn(&str) -> impl Display`).
#[macro_export]
macro_rules! main {
    ($($part:path),+ $(,)?) => {
        fn main() {
            $crate::run(
                env!("CARGO_MANIFEST_DIR"),
                &[$(&|input: &str| -> $crate::Answer { ::std::boxed::Box::new($part(input)) }),+],
            );
        }
    };
}

/// Environment variable the runner sets to receive the machine-readable report.
pub const REPORT_ENV: &str = "AOC_REPORT";

/// Runs all parts of a day and prints the report.
///
/// The input file is `<day>/data.txt` unless a path is given as first CLI
/// argument (`cargo run -p day01 -- example.txt`).
pub fn run(manifest_dir: &str, parts: &[&dyn Fn(&str) -> Answer]) {
    let span_overhead = profiler::calibrate();

    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| format!("{manifest_dir}/data.txt"));

    let start = Instant::now();
    let input = time("read input", || std::fs::read_to_string(&path));
    let input = match input {
        Ok(input) => input,
        Err(e) => {
            eprintln!("failed to read input file {path}: {e}");
            std::process::exit(1);
        }
    };

    let mut answers = Vec::with_capacity(parts.len());
    for (i, part) in parts.iter().enumerate() {
        let number = i + 1;
        let span_name: &'static str = match number {
            1 => "part 1",
            2 => "part 2",
            n => Box::leak(format!("part {n}").into_boxed_str()),
        };
        let guard = span(span_name);
        let result = catch_unwind(AssertUnwindSafe(|| part(&input)));
        drop(guard);
        answers.push(report::Part {
            number,
            answer: result.map(|a| a.to_string()).map_err(panic_message),
        });
    }
    let total = start.elapsed();

    let mut report = Report::from_profiler(profiler::take());
    report.parts = answers;
    report.total = total;
    report.span_overhead = span_overhead;
    report.input_bytes = input.len();

    if std::env::var_os(REPORT_ENV).is_some_and(|v| v == "machine") {
        print!("{}", report.encode());
    } else {
        print!("{}", report.render_answers());
        println!();
        print!("{}", report.render_tree());
        println!();
        println!(
            "total {} · input {} · instrumentation ≈ {} ({} spans × {})",
            report::fmt_duration(report.total),
            report::fmt_bytes(report.input_bytes),
            report::fmt_duration(report.instrumentation_overhead()),
            report::fmt_count(report.span_count()),
            report::fmt_duration(report.span_overhead),
        );
    }

    if report.parts.iter().any(|p| p.answer.is_err()) {
        std::process::exit(101);
    }
}

fn panic_message(payload: Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        s.to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "panicked".to_string()
    }
}

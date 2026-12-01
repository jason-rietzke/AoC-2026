//! Builds and runs all days, prints their timing trees and generates README.md.
//!
//! ```text
//! cargo run -p runner --release                      # all days, writes README.md
//! cargo run -p runner --release -- 3 5               # only day 3 and 5 (README untouched)
//! cargo run -p runner --release -- --runs 5          # best of 5 runs per day
//! cargo run -p runner --release -- new 4             # scaffold day04
//! ```

mod readme;
mod scaffold;
mod sysinfo;

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::{Duration, Instant};

use aoc::Report;
use aoc::report::{fmt_bytes, fmt_count, fmt_duration};

pub struct Day {
    pub number: u32,
    pub name: String,
}

pub struct DayResult {
    pub day: Day,
    /// Wall time of the whole process (incl. startup), best run.
    pub wall: Duration,
    pub outcome: Result<Report, String>,
}

struct Options {
    days: Vec<u32>,
    runs: u32,
    readme: Option<bool>,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let root = workspace_root();

    if args.first().map(String::as_str) == Some("new") {
        return match args.get(1).and_then(|d| d.parse::<u32>().ok()) {
            Some(day) => match scaffold::create(&root, day) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            },
            None => {
                eprintln!("usage: runner new <day>");
                ExitCode::FAILURE
            }
        };
    }

    let opts = match parse_args(&args) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("error: {e}\n\nusage: runner [DAY...] [--runs N] [--readme | --no-readme]\n       runner new <DAY>");
            return ExitCode::FAILURE;
        }
    };

    let mut days = discover_days(&root);
    if !opts.days.is_empty() {
        days.retain(|d| opts.days.contains(&d.number));
    }
    if days.is_empty() {
        eprintln!("no days found – create one with `cargo run -p runner -- new 1`");
        return ExitCode::FAILURE;
    }

    if let Err(e) = build(&days) {
        eprintln!("error: {e}");
        return ExitCode::FAILURE;
    }

    let bin_dir = target_dir(&root).join("release");
    let mut results = Vec::new();
    for day in days {
        println!("=== Day {} ===", day.number);
        let result = run_day(&root, &bin_dir, day, opts.runs);
        print_result(&result);
        results.push(result);
    }
    let wall_total: Duration = results.iter().map(|r| r.wall).sum();
    let harness_total: Duration = results
        .iter()
        .filter_map(|r| r.outcome.as_ref().ok())
        .map(|r| r.total)
        .sum();
    println!(
        "All days: {} (harness) · {} (wall incl. process startup{})",
        fmt_duration(harness_total),
        fmt_duration(wall_total),
        if opts.runs > 1 { format!(", best of {} runs", opts.runs) } else { String::new() }
    );

    let write_readme = opts.readme.unwrap_or(opts.days.is_empty());
    if write_readme {
        let info = sysinfo::collect();
        let content = readme::generate(&results, &info, opts.runs);
        match std::fs::write(root.join("README.md"), content) {
            Ok(()) => println!("\n✅ README.md generated"),
            Err(e) => {
                eprintln!("failed to write README.md: {e}");
                return ExitCode::FAILURE;
            }
        }
    }

    if results.iter().all(|r| r.outcome.is_ok()) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut opts = Options { days: Vec::new(), runs: 1, readme: None };
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--runs" | "-n" => {
                opts.runs = it
                    .next()
                    .and_then(|n| n.parse().ok())
                    .filter(|&n| n > 0)
                    .ok_or("--runs expects a positive number")?;
            }
            "--readme" => opts.readme = Some(true),
            "--no-readme" => opts.readme = Some(false),
            day => opts.days.push(
                day.trim_start_matches("day")
                    .parse()
                    .map_err(|_| format!("unknown argument {day:?}"))?,
            ),
        }
    }
    Ok(opts)
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("runner lives inside the workspace")
        .to_path_buf()
}

fn target_dir(root: &Path) -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| root.join("target"), PathBuf::from)
}

fn discover_days(root: &Path) -> Vec<Day> {
    let mut days: Vec<Day> = std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().join("Cargo.toml").is_file())
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            let number = name.strip_prefix("day")?.parse().ok()?;
            Some(Day { number, name })
        })
        .collect();
    days.sort_by_key(|d| d.number);
    days
}

fn build(days: &[Day]) -> Result<(), String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let mut cmd = Command::new(cargo);
    cmd.args(["build", "--release"]);
    for day in days {
        cmd.args(["-p", &day.name]);
    }
    let status = cmd.status().map_err(|e| format!("failed to run cargo: {e}"))?;
    if status.success() { Ok(()) } else { Err("build failed".into()) }
}

fn run_day(root: &Path, bin_dir: &Path, day: Day, runs: u32) -> DayResult {
    let bin = bin_dir.join(format!("{}{}", day.name, std::env::consts::EXE_SUFFIX));
    let mut best: Option<(Duration, Report)> = None;
    let mut best_wall = Duration::MAX;

    for _ in 0..runs {
        let start = Instant::now();
        let output = Command::new(&bin)
            .env(aoc::REPORT_ENV, "machine")
            .current_dir(root)
            .stdin(Stdio::null())
            .output();
        let wall = start.elapsed();

        let output = match output {
            Ok(o) => o,
            Err(e) => return failed(day, format!("failed to start {}: {e}", bin.display())),
        };
        let stdout = String::from_utf8_lossy(&output.stdout);
        let report = match Report::decode(&stdout) {
            Ok(r) => r,
            Err(e) => {
                let stderr = String::from_utf8_lossy(&output.stderr);
                return failed(day, format!("{e} ({})\n{}", output.status, stderr.trim_end()));
            }
        };
        best_wall = best_wall.min(wall);
        if best.as_ref().is_none_or(|(t, _)| report.total < *t) {
            best = Some((report.total, report));
        }
    }

    let (_, report) = best.expect("at least one run");
    DayResult { day, wall: best_wall, outcome: Ok(report) }
}

fn failed(day: Day, msg: String) -> DayResult {
    DayResult { day, wall: Duration::ZERO, outcome: Err(msg) }
}

fn print_result(result: &DayResult) {
    match &result.outcome {
        Ok(report) => {
            print!("{}", report.render_answers());
            println!();
            print!("{}", report.render_tree());
            println!(
                "=== Day {} took {} (process {}) · input {} · instrumentation ≈ {} ({} spans) ===\n",
                result.day.number,
                fmt_duration(report.total),
                fmt_duration(result.wall),
                fmt_bytes(report.input_bytes),
                fmt_duration(report.instrumentation_overhead()),
                fmt_count(report.span_count()),
            );
        }
        Err(e) => println!("❌ {e}\n"),
    }
}

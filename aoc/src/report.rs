//! The result of running one day: answers + timing tree.
//!
//! Day binaries print the report in a small line-based format when run by the
//! runner (`AOC_REPORT=machine`); the runner decodes it and renders the
//! README. Only lines starting with `@aoc\t` belong to the protocol, so any
//! debug output on stdout does not break anything.

use std::fmt::Write as _;
use std::time::Duration;

use crate::profiler::{Profiler, ROOT};

const PREFIX: &str = "@aoc\t";

#[derive(Clone, Debug)]
pub struct Node {
    pub name: String,
    pub parent: usize,
    pub children: Vec<usize>,
    /// Entries including recursive ones.
    pub calls: u64,
    /// Entries while the function was already active (folded into the outer call).
    pub recursive: u64,
    /// Inclusive time of all (outermost) calls.
    pub total: Duration,
    pub min: Duration,
    pub max: Duration,
}

impl Part {
    pub fn is_todo(&self) -> bool {
        matches!(&self.answer, Err(e) if e.starts_with("not yet implemented"))
    }

    /// Answer text, or the panic message prefixed with ⏳ (`todo!()`) / ❌.
    pub fn display(&self) -> String {
        match &self.answer {
            Ok(a) => a.clone(),
            Err(e) if self.is_todo() => format!("⏳ {e}"),
            Err(e) => format!("❌ {e}"),
        }
    }
}

impl Node {
    /// Calls that were timed individually (non-recursive entries).
    pub fn timed_calls(&self) -> u64 {
        self.calls - self.recursive
    }

    pub fn avg(&self) -> Duration {
        match self.timed_calls() {
            0 => Duration::ZERO,
            n => self.total / n as u32,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Part {
    pub number: usize,
    /// `Ok(answer)` or `Err(panic message)`.
    pub answer: Result<String, String>,
}

#[derive(Clone, Debug, Default)]
pub struct Report {
    pub parts: Vec<Part>,
    /// Node 0 is a synthetic root; its children are the top-level spans
    /// (`read input`, `part 1`, `part 2`).
    pub nodes: Vec<Node>,
    /// Time from start of `aoc::run` until all parts finished.
    pub total: Duration,
    /// Measured cost of one span (enter + exit).
    pub span_overhead: Duration,
    pub input_bytes: usize,
}

impl Report {
    pub(crate) fn from_profiler(profiler: Profiler) -> Self {
        let nodes = profiler
            .nodes
            .into_iter()
            .map(|n| Node {
                name: n.name.to_string(),
                parent: n.parent,
                children: n.children,
                calls: n.calls,
                recursive: n.recursive,
                total: n.total,
                min: if n.min == Duration::MAX { Duration::ZERO } else { n.min },
                max: n.max,
            })
            .collect();
        Report { nodes, ..Default::default() }
    }

    /// Top-level span by name (`"read input"`, `"part 1"`, ...).
    pub fn top_level(&self, name: &str) -> Option<&Node> {
        self.nodes
            .get(ROOT)?
            .children
            .iter()
            .map(|&c| &self.nodes[c])
            .find(|n| n.name == name)
    }

    pub fn read_input(&self) -> Duration {
        self.top_level("read input").map_or(Duration::ZERO, |n| n.total)
    }

    pub fn part_time(&self, part: usize) -> Option<Duration> {
        self.top_level(&format!("part {part}")).map(|n| n.total)
    }

    /// Total number of span entries (≈ how often instrumentation ran).
    pub fn span_count(&self) -> u64 {
        self.nodes.iter().skip(1).map(|n| n.timed_calls()).sum()
    }

    /// Estimated time spent in the instrumentation itself.
    pub fn instrumentation_overhead(&self) -> Duration {
        self.span_overhead * self.span_count().min(u32::MAX as u64) as u32
    }

    pub fn part(&self, number: usize) -> Option<&Part> {
        self.parts.iter().find(|p| p.number == number)
    }

    // ---------------------------------------------------------------- encode

    pub fn encode(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(
            out,
            "{PREFIX}meta\t{}\t{}\t{}",
            self.total.as_nanos(),
            self.span_overhead.as_nanos(),
            self.input_bytes
        );
        for part in &self.parts {
            let (kind, text) = match &part.answer {
                Ok(a) => ("ok", a),
                Err(e) => ("err", e),
            };
            let _ = writeln!(out, "{PREFIX}part\t{}\t{kind}\t{}", part.number, escape(text));
        }
        for n in self.nodes.iter().skip(1) {
            let _ = writeln!(
                out,
                "{PREFIX}node\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                n.parent,
                escape(&n.name),
                n.calls,
                n.recursive,
                n.total.as_nanos(),
                n.min.as_nanos(),
                n.max.as_nanos()
            );
        }
        out
    }

    pub fn decode(text: &str) -> Result<Self, String> {
        let mut report = Report {
            nodes: vec![Node {
                name: "<root>".into(),
                parent: ROOT,
                children: Vec::new(),
                calls: 0,
                recursive: 0,
                total: Duration::ZERO,
                min: Duration::ZERO,
                max: Duration::ZERO,
            }],
            ..Default::default()
        };
        let mut seen_meta = false;
        for line in text.lines().filter_map(|l| l.strip_prefix(PREFIX)) {
            let f: Vec<&str> = line.split('\t').collect();
            let bad = || format!("malformed report line: {line:?}");
            let num = |s: &str| s.parse::<u64>().map_err(|_| bad());
            let dur = |s: &str| num(s).map(Duration::from_nanos);
            match f.as_slice() {
                ["meta", total, overhead, bytes] => {
                    report.total = dur(total)?;
                    report.span_overhead = dur(overhead)?;
                    report.input_bytes = num(bytes)? as usize;
                    seen_meta = true;
                }
                ["part", n, kind, text] => {
                    let text = unescape(text);
                    report.parts.push(Part {
                        number: num(n)? as usize,
                        answer: if *kind == "ok" { Ok(text) } else { Err(text) },
                    });
                }
                ["node", parent, name, calls, rec, total, min, max] => {
                    let parent = num(parent)? as usize;
                    let idx = report.nodes.len();
                    report.nodes.get_mut(parent).ok_or_else(bad)?.children.push(idx);
                    report.nodes.push(Node {
                        name: unescape(name),
                        parent,
                        children: Vec::new(),
                        calls: num(calls)?,
                        recursive: num(rec)?,
                        total: dur(total)?,
                        min: dur(min)?,
                        max: dur(max)?,
                    });
                }
                _ => return Err(bad()),
            }
        }
        if !seen_meta {
            return Err("no report found in output".into());
        }
        Ok(report)
    }

    // ---------------------------------------------------------------- render

    /// `Part 1: 1234` lines (multi-line answers are indented).
    pub fn render_answers(&self) -> String {
        let mut out = String::new();
        for part in &self.parts {
            let text = part.display();
            let mut lines = text.lines();
            let _ = writeln!(out, "Part {}: {}", part.number, lines.next().unwrap_or(""));
            for l in lines {
                let _ = writeln!(out, "        {l}");
            }
        }
        out
    }

    /// The timing tree as an aligned text table.
    pub fn render_tree(&self) -> String {
        struct Row<'a> {
            label: String,
            node: &'a Node,
            self_time: Duration,
        }
        let mut rows = Vec::new();
        fn walk<'a>(r: &'a Report, idx: usize, prefix: &str, rows: &mut Vec<Row<'a>>) {
            let children = &r.nodes[idx].children;
            for (i, &c) in children.iter().enumerate() {
                let last = i + 1 == children.len();
                let node = &r.nodes[c];
                let (branch, cont) = match (idx == ROOT, last) {
                    (true, _) => ("", ""),
                    (false, true) => ("└─ ", "   "),
                    (false, false) => ("├─ ", "│  "),
                };
                let child_sum: Duration = node.children.iter().map(|&g| r.nodes[g].total).sum();
                rows.push(Row {
                    label: format!("{prefix}{branch}{}", node.name),
                    node,
                    self_time: node.total.saturating_sub(child_sum),
                });
                walk(r, c, &format!("{prefix}{cont}"), rows);
            }
        }
        walk(self, ROOT, "", &mut rows);

        let headers = ["total", "self", "calls", "avg", "min", "max", "%"];
        let cells: Vec<[String; 7]> = rows
            .iter()
            .map(|row| {
                let n = row.node;
                let multi = n.timed_calls() > 1;
                let opt = |d: Duration| if multi { fmt_duration(d) } else { String::new() };
                let calls = if n.recursive > 0 {
                    format!("{} (+{} rec)", fmt_count(n.timed_calls()), fmt_count(n.recursive))
                } else {
                    fmt_count(n.calls)
                };
                let pct = if self.total.is_zero() {
                    0.0
                } else {
                    n.total.as_secs_f64() / self.total.as_secs_f64() * 100.0
                };
                [
                    fmt_duration(n.total),
                    if n.children.is_empty() { String::new() } else { fmt_duration(row.self_time) },
                    calls,
                    opt(n.avg()),
                    opt(n.min),
                    opt(n.max),
                    format!("{pct:.1}%"),
                ]
            })
            .collect();

        let label_w = rows
            .iter()
            .map(|r| r.label.chars().count())
            .chain(["function".len()])
            .max()
            .unwrap_or(0);
        let mut widths = headers.map(str::len);
        for row in &cells {
            for (w, c) in widths.iter_mut().zip(row) {
                *w = (*w).max(c.chars().count());
            }
        }

        let mut out = String::new();
        let _ = write!(out, "{:<label_w$}", "function");
        for (h, w) in headers.iter().zip(widths) {
            let _ = write!(out, "  {h:>w$}");
        }
        out.push('\n');
        for (row, cells) in rows.iter().zip(&cells) {
            let pad = label_w - row.label.chars().count();
            let _ = write!(out, "{}{}", row.label, " ".repeat(pad));
            for (c, w) in cells.iter().zip(widths) {
                let pad = w - c.chars().count();
                let _ = write!(out, "  {}{c}", " ".repeat(pad));
            }
            out.truncate(out.trim_end().len());
            out.push('\n');
        }
        out
    }
}

/// Human friendly duration with two decimals: `12.34 µs`, `1.20 s`.
pub fn fmt_duration(d: Duration) -> String {
    let ns = d.as_nanos() as f64;
    if ns < 1e3 {
        format!("{ns:.0} ns")
    } else if ns < 1e6 {
        format!("{:.2} µs", ns / 1e3)
    } else if ns < 1e9 {
        format!("{:.2} ms", ns / 1e6)
    } else {
        format!("{:.2} s", ns / 1e9)
    }
}

/// `1234567` -> `1,234,567`
pub fn fmt_count(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

pub fn fmt_bytes(n: usize) -> String {
    match n {
        n if n < 1024 => format!("{n} B"),
        n if n < 1024 * 1024 => format!("{:.1} KiB", n as f64 / 1024.0),
        n => format!("{:.1} MiB", n as f64 / (1024.0 * 1024.0)),
    }
}

fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\t', "\\t").replace('\n', "\\n").replace('\r', "\\r")
}

fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('t') => out.push('\t'),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some(other) => out.push(other),
            None => out.push('\\'),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_roundtrip() {
        for s in ["plain", "tab\there", "multi\nline\r\n", "back\\slash\\t"] {
            assert_eq!(unescape(&escape(s)), s);
        }
    }

    #[test]
    fn counts() {
        assert_eq!(fmt_count(0), "0");
        assert_eq!(fmt_count(999), "999");
        assert_eq!(fmt_count(1000), "1,000");
        assert_eq!(fmt_count(1234567), "1,234,567");
    }
}

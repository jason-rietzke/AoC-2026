//! A tiny hierarchical profiler.
//!
//! Every [`span`] becomes a node in a call tree. Nodes are keyed by
//! `(parent, name)`, so repeated calls of the same function from the same
//! caller are aggregated (call count, total, min, max) instead of producing
//! one node per call.
//!
//! Recursion is folded into the outermost frame: a recursive call only bumps
//! the call counter, and the time is measured once by the outermost call.
//! This keeps the tree small and the inclusive times correct.
//!
//! The profiler is thread-local. Spans opened on other threads (e.g. inside
//! rayon closures) are recorded in that thread's profiler and are not part of
//! the report – wrap the parallel section itself in a span on the main thread.

use std::cell::RefCell;
use std::marker::PhantomData;
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub(crate) struct RawNode {
    pub name: &'static str,
    pub parent: usize,
    pub children: Vec<usize>,
    /// Number of entries, including recursive ones.
    pub calls: u64,
    /// Number of entries that happened while the same function was already
    /// on the stack (not timed separately).
    pub recursive: u64,
    pub total: Duration,
    pub min: Duration,
    pub max: Duration,
}

struct Frame {
    node: usize,
    start: Option<Instant>,
    /// Direct recursive re-entries of this frame's function.
    reentries: u32,
}

pub(crate) struct Profiler {
    pub nodes: Vec<RawNode>,
    stack: Vec<Frame>,
}

pub(crate) const ROOT: usize = 0;

impl Profiler {
    fn new() -> Self {
        Profiler {
            nodes: vec![RawNode {
                name: "<root>",
                parent: ROOT,
                children: Vec::new(),
                calls: 0,
                recursive: 0,
                total: Duration::ZERO,
                min: Duration::MAX,
                max: Duration::ZERO,
            }],
            stack: Vec::new(),
        }
    }

    #[inline]
    fn enter(&mut self, name: &'static str) {
        // Fast path: direct recursion.
        if let Some(top) = self.stack.last_mut() {
            let node = &mut self.nodes[top.node];
            if node.name == name {
                top.reentries += 1;
                node.calls += 1;
                node.recursive += 1;
                return;
            }
        }
        // Indirect recursion (a -> b -> a): attribute to the active frame.
        if let Some(active) = self.stack.iter().rev().find(|f| self.nodes[f.node].name == name) {
            let node = active.node;
            self.nodes[node].calls += 1;
            self.nodes[node].recursive += 1;
            self.stack.push(Frame { node, start: None, reentries: 0 });
            return;
        }

        let parent = self.stack.last().map_or(ROOT, |f| f.node);
        let node = match self.nodes[parent]
            .children
            .iter()
            .copied()
            .find(|&c| self.nodes[c].name == name)
        {
            Some(node) => node,
            None => {
                let idx = self.nodes.len();
                self.nodes.push(RawNode {
                    name,
                    parent,
                    children: Vec::new(),
                    calls: 0,
                    recursive: 0,
                    total: Duration::ZERO,
                    min: Duration::MAX,
                    max: Duration::ZERO,
                });
                self.nodes[parent].children.push(idx);
                idx
            }
        };
        self.nodes[node].calls += 1;
        self.stack.push(Frame { node, start: Some(Instant::now()), reentries: 0 });
    }

    #[inline]
    fn exit(&mut self) {
        let end = Instant::now();
        let Some(top) = self.stack.last_mut() else { return };
        if top.reentries > 0 {
            top.reentries -= 1;
            return;
        }
        let frame = self.stack.pop().expect("non-empty stack");
        if let Some(start) = frame.start {
            let elapsed = end - start;
            let node = &mut self.nodes[frame.node];
            node.total += elapsed;
            node.min = node.min.min(elapsed);
            node.max = node.max.max(elapsed);
        }
    }
}

thread_local! {
    static PROFILER: RefCell<Profiler> = RefCell::new(Profiler::new());
}

/// RAII guard returned by [`span`]; the span ends when it is dropped.
#[must_use = "the span ends as soon as the guard is dropped"]
pub struct SpanGuard {
    _not_send: PhantomData<*const ()>,
}

impl Drop for SpanGuard {
    #[inline]
    fn drop(&mut self) {
        PROFILER.with_borrow_mut(|p| p.exit());
    }
}

/// Start a named span. It ends when the returned guard is dropped.
///
/// ```ignore
/// let _span = aoc::span("build graph");
/// ```
#[inline]
pub fn span(name: &'static str) -> SpanGuard {
    PROFILER.with_borrow_mut(|p| p.enter(name));
    SpanGuard { _not_send: PhantomData }
}

/// Run `f` inside a named span and return its result.
///
/// ```ignore
/// let links = aoc::time("calculate links", || calculate_links(&nodes));
/// ```
#[inline]
pub fn time<T>(name: &'static str, f: impl FnOnce() -> T) -> T {
    let _guard = span(name);
    f()
}

/// Take the recorded tree out of the profiler and reset it.
pub(crate) fn take() -> Profiler {
    PROFILER.with_borrow_mut(|p| std::mem::replace(p, Profiler::new()))
}

/// Estimate the cost of one (non-recursive) span enter + exit.
pub(crate) fn calibrate() -> Duration {
    const N: u32 = 20_000;
    let start = Instant::now();
    for _ in 0..N {
        let _guard = span("calibration");
    }
    let elapsed = start.elapsed();
    take();
    elapsed / N
}

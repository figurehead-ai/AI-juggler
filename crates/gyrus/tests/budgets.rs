//! The budgets as tests (ADR-0038 §3): each operation's p95 at 10k, 100k
//! and 1M links must stay within its budget, so a regression fails the
//! build. Budgets are for an optimised build: in a debug build the 10k
//! run only checks the workload runs. CI runs
//! `cargo test -p gyrus --release --test budgets -- --include-ignored
//! --test-threads=1` (one size at a time, so the runs don't disturb each other).
//!
//! `AIJ_BUDGET_FACTOR` (ADR-0038 §3, amended 2026-11-27) multiplies every
//! budget: the budgets are the reference Mac's, and GitHub's shared macOS
//! runner measured up to 4× them (seed 16.2 ms against 5 at 100k links), so
//! CI runs at factor 4, which still fails a gross regression. Unset, the
//! factor is 1: the exact gate, `just gyrus-budgets`, a step of the full
//! local preflight (`scripts/preflight.sh --full`) on the reference Mac.
//!
//! The p95s are of the thread's CPU time, not the wall clock (the
//! coordinator's ruling, 2026-12-15): on the shared Mac a wall-clock p95
//! measured the machine's load (shipped 0.5.9 missed seed's 5 ms at load
//! 19 by more than the branch did). The wall clock is printed beside it.
//! Two tests keep the measure honest: an extra cost on every node fails
//! the seed budget, and waiting off the CPU doesn't.

#![allow(
    missing_docs,
    clippy::print_stdout,
    reason = "a gate prints what it measured"
)]

use std::time::Duration;

#[path = "../benches/workload.rs"]
mod workload;

/// The factor every budget is multiplied by: `AIJ_BUDGET_FACTOR`, a number
/// of at least 1, else 1 (the exact budgets).
fn factor() -> f64 {
    std::env::var("AIJ_BUDGET_FACTOR")
        .ok()
        .and_then(|value| value.trim().parse::<f64>().ok())
        .filter(|factor| factor.is_finite() && *factor >= 1.0)
        .unwrap_or(1.0)
}

/// Seed's budget, ms, times the factor.
fn seed_budget(factor: f64) -> f64 {
    workload::BUDGETS
        .iter()
        .find(|(name, _)| *name == "seed")
        .map_or(f64::INFINITY, |(_, b)| *b)
        * factor
}

/// Prints each operation's timings against its budget × `factor` and
/// returns the ones over it.
fn judged(measured: &[workload::Timing], factor: f64) -> Vec<String> {
    let mut over = Vec::new();
    for t in measured {
        let budget = workload::BUDGETS
            .iter()
            .find(|(name, _)| *name == t.op)
            .map_or(f64::INFINITY, |(_, b)| *b)
            * factor;
        println!(
            "  {}: p50 {:.3} ms, p95 {:.3} ms of CPU time (budget {budget} ms, factor {factor}); wall p50 {:.3} ms, p95 {:.3} ms",
            t.op, t.p50, t.p95, t.wall_p50, t.wall_p95
        );
        if t.p95 > budget {
            over.push(format!(
                "{} p95 {:.3} ms of CPU time > {budget} ms (the budget × factor {factor}, AIJ_BUDGET_FACTOR)",
                t.op, t.p95
            ));
        }
    }
    over
}

fn gate(links: usize) {
    let factor = factor();
    let w = workload::world(links);
    let measured = workload::measure(&w, 200);
    println!(
        "{links} links, {} nodes, built in {:.0} ms",
        w.nodes,
        w.build.as_secs_f64() * 1000.0
    );
    let over = judged(&measured, factor);
    if cfg!(debug_assertions) {
        return;
    }
    assert!(over.is_empty(), "over budget at {links} links: {over:?}");
}

/// Keeps this thread on the CPU for `d` of its own CPU time.
fn burn(d: Duration) {
    let began = cpu_time::ThreadTime::now();
    while began.elapsed() < d {
        std::hint::spin_loop();
    }
}

/// Burns an extra slice on every node of `w`'s graph, twice seed's budget
/// × `factor` in all: the injected regression.
fn injected(w: &workload::World, factor: f64) -> impl FnMut(usize) + use<> {
    let nodes = u32::try_from(w.nodes).unwrap_or(u32::MAX).max(1);
    let per_node = Duration::from_secs_f64(2.0 * seed_budget(factor) / 1000.0) / nodes;
    move |_| {
        for _ in 0..nodes {
            burn(per_node);
        }
    }
}

/// A regression the gate must catch, in every build: each seed costs an
/// extra slice on every node of the graph, twice seed's budget in all.
/// (`scripts/gyrus_budgets.py` shows its A/B mode fails on it too.)
#[test]
fn an_extra_cost_on_every_node_fails_the_seed_budget() {
    let factor = factor();
    let w = workload::world(10_000);
    let measured = workload::measure_with(&w, 40, injected(&w, factor));
    let over = judged(&measured, factor);
    assert!(
        over.iter().any(|o| o.starts_with("seed ")),
        "an extra cost on each of {} nodes must fail seed's budget: {over:?}",
        w.nodes
    );
}

/// The A/B's measurement (ADR-0038 §3, amended 2026-12-15): on a loaded
/// Mac `scripts/gyrus_budgets.py` runs this from the last release's gyrus
/// and the tip's, alternating, and judges the tip against the base. It
/// runs only when the gate sets `AIJ_GYRUS_AB_LINKS` (the size), prints
/// one `ab:` line per operation and asserts nothing itself;
/// `AIJ_GYRUS_AB_INJECT=1` adds the injected cost to every seed, which the
/// gate's A/B must fail.
#[test]
fn ab_measure() {
    let Some(links) = std::env::var("AIJ_GYRUS_AB_LINKS")
        .ok()
        .and_then(|v| v.trim().parse::<usize>().ok())
    else {
        return;
    };
    let w = workload::world(links);
    let measured = if std::env::var("AIJ_GYRUS_AB_INJECT").is_ok_and(|v| v == "1") {
        workload::measure_with(&w, 200, injected(&w, 1.0))
    } else {
        workload::measure(&w, 200)
    };
    for t in &measured {
        println!(
            "ab: {} {:.4} {:.4} {:.4} {:.4}",
            t.op, t.p50, t.p95, t.wall_p50, t.wall_p95
        );
    }
}

/// The machine's load doesn't count: a seed that waits off the CPU for
/// twice its budget (as one does behind other work on a busy Mac) is over
/// on the wall clock and within on its CPU time.
#[test]
#[ignore = "release builds only: cargo test -p gyrus --release --test budgets -- --include-ignored"]
fn waiting_off_the_cpu_does_not_count() {
    let budget = seed_budget(factor());
    let w = workload::world(10_000);
    let wait = Duration::from_secs_f64(2.0 * budget / 1000.0);
    let measured = workload::measure_with(&w, 20, |_| std::thread::sleep(wait));
    let seed = measured.iter().find(|t| t.op == "seed");
    assert!(
        seed.is_some_and(|t| t.wall_p95 > budget && t.p95 <= budget),
        "a {wait:?} wait must be over on the wall clock and within on CPU time: {seed:?}"
    );
}

#[test]
fn budgets_at_10k_links() {
    gate(10_000);
}

#[test]
#[ignore = "release builds only: cargo test -p gyrus --release --test budgets -- --include-ignored"]
fn budgets_at_100k_links() {
    gate(100_000);
}

#[test]
#[ignore = "release builds only: cargo test -p gyrus --release --test budgets -- --include-ignored"]
fn budgets_at_1m_links() {
    gate(1_000_000);
}

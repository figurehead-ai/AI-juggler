//! 0.5.10 (AJ-E3886, Bot memory v2 §13's gate): the per-turn cost of the
//! world model's smart context on the maintainer's shape (13 Accounts
//! over 7 tools and 20 folders, 60 projects, 1,500 sessions, 80 pools,
//! 400 tasks, 40 things said), before and after: a turn whose records
//! didn't change no longer diffs the whole world, and the context stays
//! within its size and time budget with every piece on.
//!
//! Debug build, a shared machine: the budgets are several times what it
//! measures, so a slow neighbour never fails it; the numbers it measured
//! are printed (`--no-capture`) for the evidence.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation,
    reason = "a test: a failed step fails the test"
)]

use std::time::{Duration, Instant};

use super::assemble::{Ask, SHARE_TOKENS, TOP_K, assemble};
use super::tests::state;
use crate::features::bot::dto::{BotRowInfo, BotRowKind, BotState};
use crate::features::bot::world::{Named, World, tests_support::row};

/// A question asked with nothing on screen, no topic and no history: the
/// budget runs' one shape.
fn bare_ask<'a>(question: &'a str, world: &'a World, observed: bool) -> Ask<'a> {
    Ask {
        question,
        world,
        rows: &[],
        screen: None,
        vector: None,
        topic: None,
        recent: &[],
        observed,
        facets: &[],
        about_user: false,
        room: 0,
        skip: &[],
    }
}

const NOW: i64 = 1_795_521_600_000;

/// The most a turn whose records didn't change may spend before its
/// context (it was a whole-world diff).
const UNCHANGED_TURN: Duration = Duration::from_millis(60);
/// The most one context build may take.
const CONTEXT: Duration = Duration::from_millis(400);
// 0.5.10 (the coordinator: no "known flaky" in the full preflight): the
// per-turn budgets are measured as this thread's CPU time (`cpu_time`,
// as `sessions::read_model` measures its budget), the work a turn does;
// wall time failed under the shared Mac's load (~12) while the work
// stayed well inside them. The first sync's wall time is only printed.

const TOOLS: [&str; 7] = [
    "claude-code",
    "codex",
    "zcode",
    "gemini",
    "grok",
    "kimi",
    "opencode",
];

/// The maintainer's shape, generic names only.
fn shape() -> World {
    let accounts: Vec<BotRowInfo> = (0..13)
        .map(|n| BotRowInfo {
            id: format!("acct-{n}"),
            provider: Some(TOOLS[n % TOOLS.len()].to_owned()),
            used_percent: Some(u32::try_from(n * 7 % 100).unwrap()),
            window: Some("five_hour".into()),
            // 20 folders over 13 Accounts: the Claude ones have a profile
            // or two each.
            folders: if n < 7 {
                vec![format!("acct-{n}"), format!("profile-{n}")]
            } else {
                vec![format!("acct-{n}")]
            },
            ..row(BotRowKind::Account, &format!("Account {n} Max"), None)
        })
        .collect();
    let projects: Vec<Named> = (0..60)
        .map(|n| Named {
            id: format!("p-{n}"),
            name: format!("project-{n}"),
        })
        .collect();
    let pools: Vec<BotRowInfo> = (0..80)
        .map(|n| BotRowInfo {
            id: format!("pool-{n}"),
            project_id: Some(format!("p-{}", n % 60)),
            ..row(
                BotRowKind::Pool,
                &format!("team {n} \u{b7} all sessions"),
                None,
            )
        })
        .collect();
    let states = [
        BotState::Working,
        BotState::Idle,
        BotState::Ended,
        BotState::AsksYou,
        BotState::Finished,
    ];
    let sessions: Vec<BotRowInfo> = (0..1500)
        .map(|n| BotRowInfo {
            id: format!("s-{n}"),
            project_id: Some(format!("p-{}", n % 60)),
            app_id: Some(format!("app-{}", n % 20)),
            folders: vec![if n % 20 < 7 {
                format!("profile-{}", n % 20)
            } else {
                format!("acct-{}", n % 13)
            }],
            at_ms: Some(NOW - i64::try_from(n).unwrap() * 60_000),
            ..row(
                BotRowKind::Session,
                &format!("task-{n}-fix"),
                Some(states[n % states.len()]),
            )
        })
        .collect();
    let tasks: Vec<BotRowInfo> = (0..400)
        .map(|n| BotRowInfo {
            id: format!("t-{n}"),
            pool_id: Some(format!("pool-{}", n % 80)),
            project_id: Some(format!("p-{}", n % 60)),
            ..row(
                BotRowKind::Task,
                &format!("ticket {n}"),
                Some(BotState::InReview),
            )
        })
        .collect();
    World {
        now_ms: NOW,
        accounts,
        projects,
        pools,
        sessions,
        tasks,
        ..World::default()
    }
}

#[test]
fn the_context_stays_within_its_budget_on_the_maintainers_shape() {
    let (_dir, state) = state();
    let world = shape();
    for n in 0..40 {
        crate::features::bot::memory::remember(
            &state,
            &world,
            &format!(
                "remember project-{n} ships on fridays with Account {} Max",
                n % 13
            ),
            &format!("t{n}"),
        )
        .unwrap();
    }
    // The first sync, until every record is in (the upkeep's cap is per
    // pass).
    let first = Instant::now();
    while super::maintain::sync_entities(&state, &world, &|| false) > 0 {}
    let first = first.elapsed();
    // Before (0.5.9): every turn diffed the whole world against the index.
    let before = cpu_time::ThreadTime::now();
    assert_eq!(super::maintain::sync_entities(&state, &world, &|| false), 0);
    let before = before.elapsed();
    // After: a turn whose records didn't change reads their fingerprint
    // (the whole sync above noted it).
    let after = cpu_time::ThreadTime::now();
    assert!(!super::maintain::sync_if_changed(&state, &world));
    let after = after.elapsed();
    assert!(after < before, "{after:?} vs {before:?}");
    assert!(after < UNCHANGED_TURN, "{after:?}");
    let questions = [
        "how much room is left on Account 3 Max",
        "what is task-42-fix doing",
        "which sessions run on Account 9 Max",
        "anything new in team 12",
        "when does project-7 ship",
        "is ticket 17 still in review",
        "what needs me now",
        "thx",
    ];
    let mut slowest = Duration::ZERO;
    let mut largest = 0;
    for (n, question) in questions.iter().enumerate() {
        for on_device in [false, true] {
            let took = cpu_time::ThreadTime::now();
            let context = assemble(&state, &bare_ask(question, &world, on_device));
            let took = took.elapsed();
            slowest = slowest.max(took);
            let size = crate::features::ai::run::estimate(&context.text);
            largest = largest.max(size);
            assert!(!context.warming);
            assert!(
                context.lines.len() <= TOP_K,
                "{question}: {:?}",
                context.lines
            );
            // Its share, and at most two short questions beside it.
            assert!(size <= SHARE_TOKENS + 80, "{question}: {size} tokens");
            assert!(took < CONTEXT, "{question}: {took:?}");
            if n < 6 {
                assert!(!context.lines.is_empty(), "{question} found nothing");
            }
        }
    }
    println!(
        "budget (maintainer's shape, debug build): first sync {first:?}; per turn before {before:?}, after {after:?}; context slowest {slowest:?}, largest {largest} tokens (share {SHARE_TOKENS})"
    );
}

/// 0.5.10 (AJ-E3888, Bot memory v2 §13's gate: "a per-turn cost budget,
/// measured before and after"): the same shape with Bot memory v2's own
/// memories in it — three weeks of limit notices on every Account (Account
/// n hit its limit n times, a burst one day), counted into Events and
/// Patterns by an upkeep pass, and each project's usual Account said and
/// then changed (60 States closed, 60 current) — and a turn's whole cost
/// beside its context: the records' fingerprint, then the context, on
/// either engine, with memory questions among the asked. It fails when a
/// turn goes over AJ-E3886's budget: an unchanged turn's sync under 60 ms,
/// a context build under 400 ms, the context within its share and two
/// short questions.
#[test]
fn a_turn_with_bot_memory_stays_within_its_budget() {
    let (_dir, state) = state();
    let world = shape();
    while super::maintain::sync_entities(&state, &world, &|| false) > 0 {}
    for (n, account) in world.accounts.iter().enumerate() {
        for k in 0..n {
            let ago = i64::try_from(k).unwrap() * 2 * 86_400_000 + 3_600_000;
            crate::features::bot::personas::maintainer::limit_hit(&state, &account.id, NOW - ago);
        }
    }
    let pass = super::maintain::pass_over(&state, &|| false, &|| Some(world.clone()));
    assert_eq!(pass.events, (0..13).sum::<usize>(), "{pass:?}");
    for (n, project) in world.projects.iter().enumerate() {
        for (k, ago) in [(n, 20), (n + 1, 2)] {
            crate::features::bot::personas::maintainer::said_usual(
                &state,
                &project.id,
                &world.accounts[k % 13].id,
                NOW - ago * 86_400_000,
            );
        }
    }
    assert!(!super::maintain::sync_if_changed(&state, &world));
    let questions = [
        "when did Account 12 Max last hit its limit",
        "how often did Account 7 Max hit its limit this week",
        "which account does project-9 usually run on",
        "what do you remember about Account 3 Max",
        "what is task-42-fix doing",
        "anything new in team 12",
        "what needs me now",
        "thx",
    ];
    let (mut sync, mut slowest, mut largest) = (Duration::ZERO, Duration::ZERO, 0);
    for (n, question) in questions.iter().enumerate() {
        for on_device in [false, true] {
            let took = cpu_time::ThreadTime::now();
            assert!(!super::maintain::sync_if_changed(&state, &world));
            let synced = took.elapsed();
            let context = assemble(&state, &bare_ask(question, &world, on_device));
            let built = took.elapsed() - synced;
            sync = sync.max(synced);
            slowest = slowest.max(built);
            let size = crate::features::ai::run::estimate(&context.text);
            largest = largest.max(size);
            assert!(synced < UNCHANGED_TURN, "{question}: sync {synced:?}");
            assert!(built < CONTEXT, "{question}: context {built:?}");
            assert!(size <= SHARE_TOKENS + 80, "{question}: {size} tokens");
            assert!(context.lines.len() <= TOP_K, "{question}");
            // The memory questions carry their memory (the gate would be
            // empty if they didn't), on the larger engine's ten places. On
            // this computer's five, this shape's Account names ("Account 7
            // Max") all match the word "account" and fill them: a ranking
            // limit of the synthetic shape, written down in AJ-E3888's
            // manifest; the persona bank's memory rows check this
            // computer's row on real-shaped names.
            let said = |words: &str| context.lines.iter().any(|l| l.contains(words));
            match n {
                _ if on_device => {}
                0 => assert!(
                    said("12 times on 12 days"),
                    "{question}: {:#?}",
                    context.lines
                ),
                2 => assert!(said("usually runs on"), "{question}: {:#?}", context.lines),
                _ => {}
            }
        }
    }
    println!(
        "budget with Bot memory (maintainer's shape, debug build): {} events, unchanged turn's sync slowest {sync:?}, context slowest {slowest:?}, largest {largest} tokens (share {SHARE_TOKENS})",
        pass.events
    );
}

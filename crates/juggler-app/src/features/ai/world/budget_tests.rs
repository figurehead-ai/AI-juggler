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
use crate::features::bot::world::tests_support::row;
use crate::features::bot::world::{Named, World};

const NOW: i64 = 1_795_521_600_000;

/// The most a turn whose records didn't change may spend before its
/// context (it was a whole-world diff).
const UNCHANGED_TURN: Duration = Duration::from_millis(60);
/// The most one context build may take.
const CONTEXT: Duration = Duration::from_millis(400);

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
    let before = Instant::now();
    assert_eq!(super::maintain::sync_entities(&state, &world, &|| false), 0);
    let before = before.elapsed();
    // After: a turn whose records didn't change reads their fingerprint
    // (the whole sync above noted it).
    let after = Instant::now();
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
            let took = Instant::now();
            let context = assemble(
                &state,
                &Ask {
                    question,
                    world: &world,
                    rows: &[],
                    screen: None,
                    vector: None,
                    topic: None,
                    recent: &[],
                    observed: on_device,
                    facets: &[],
                },
            );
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

//! 0.5.7 (item 1c, part 1): the world model's upkeep on an install-like
//! fixture. On the maintainer's Nightly every hourly pass refused all of
//! its 189 writes: a Claude Desktop app's id holds a space (its folder,
//! ".../Application Support/Claude"), gyrus refuses a key with one, and
//! the gate refused the whole chunk with it. Generic names and paths only.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::features::bot::dto::{BotRowInfo, BotRowKind, BotState};
use crate::features::bot::world::tests_support::row;
use crate::features::bot::world::{Named, World};
use crate::state::AppState;

use super::tests::state;

/// 2026-12-06 12:00 UTC.
const NOW: i64 = 1_796_558_400_000;

/// A Claude Desktop app's id: its folder, with the space macOS puts in it.
pub(super) const DESKTOP_APP: &str =
    "app:claude-app:/Volumes/Fixture/Library/Application Support/Claude";

/// A profile whose folder makes the key longer than gyrus's 256 bytes.
pub(super) fn long_app() -> String {
    format!(
        "app:claude-app:/Volumes/Fixture/Library/Application Support/ClaudeProfiles/{}",
        "a-very-long-profile-name-".repeat(10)
    )
}

/// A task of the reviewers pool, in the web project.
fn task(id: &str, title: &str, state: BotState) -> BotRowInfo {
    BotRowInfo {
        id: id.into(),
        pool: Some("reviewers".into()),
        pool_id: Some("pool-rev".into()),
        project: Some("web".into()),
        project_id: Some("proj-web".into()),
        ..row(BotRowKind::Task, title, Some(state))
    }
}

fn session(id: &str, app: &str, project: &str, desktop: bool) -> BotRowInfo {
    BotRowInfo {
        id: id.into(),
        app_id: Some(app.into()),
        app_label: Some(if desktop { "Claude app" } else { "Terminal" }.into()),
        desktop,
        project: Some(project.into()),
        project_id: Some(format!("proj-{project}")),
        at_ms: Some(NOW - 60_000),
        ..row(BotRowKind::Session, id, Some(BotState::Idle))
    }
}

/// An install like the maintainer's, in generic names: Desktop sessions in
/// the Claude app (its id with a space) and a long-named profile, CLI
/// sessions, projects, a pool with tasks, Accounts.
pub(super) fn install() -> World {
    let long = long_app();
    World {
        now_ms: NOW,
        sessions: vec![
            session(
                "conversation:claude-code-1:c-desk-1",
                DESKTOP_APP,
                "web",
                true,
            ),
            session(
                "conversation:claude-code-1:c-desk-2",
                DESKTOP_APP,
                "api",
                true,
            ),
            session("conversation:claude-code-2:c-prof-1", &long, "docs", true),
            session("s-cli-1", "cli:claude-code-1", "web", false),
            session("s-cli-2", "cli:codex-3", "api", false),
        ],
        tasks: vec![
            task("task-1", "Review the cart", BotState::InReview),
            task("task-2", "Fix the footer", BotState::Working),
        ],
        accounts: vec![
            BotRowInfo {
                id: "claude-code-1".into(),
                ..row(BotRowKind::Account, "Work", None)
            },
            BotRowInfo {
                id: "codex-3".into(),
                ..row(BotRowKind::Account, "Codex", None)
            },
        ],
        projects: ["web", "api", "docs", "quiet"]
            .iter()
            .map(|p| Named {
                id: format!("proj-{p}"),
                name: (*p).to_owned(),
            })
            .collect(),
        pools: vec![BotRowInfo {
            id: "pool-rev".into(),
            project_id: Some("proj-web".into()),
            ..row(BotRowKind::Pool, "reviewers", None)
        }],
        ..World::default()
    }
}

/// The stored nodes, by kind.
pub(super) fn nodes_by_kind(state: &Arc<AppState>) -> BTreeMap<String, i64> {
    let storage = state.storage.lock().unwrap();
    let conn = storage.raw_conn();
    let mut stmt = conn
        .prepare("SELECT kind, COUNT(*) FROM gyrus_nodes GROUP BY kind")
        .unwrap();
    stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap()
}

/// The world refusals logged.
fn refusals(state: &Arc<AppState>) -> i64 {
    let storage = state.storage.lock().unwrap();
    storage
        .raw_conn()
        .query_row(
            "SELECT COUNT(*) FROM ai_log WHERE verb = 'refused' AND payload LIKE '%\"world\"%'",
            [],
            |r| r.get(0),
        )
        .unwrap()
}

/// The pass on the install-like fixture: the index is built, every entity
/// write is stored (none refused), and each kind of the user's world has
/// its nodes: Apps (the Desktop one with its space, the long one), CLI
/// Apps, projects, sessions, tasks, pools and Accounts.
#[test]
fn an_upkeep_pass_on_an_install_writes_every_entity() {
    let (_dir, state) = state();
    let world = install();
    let passed = super::maintain::pass_over(&state, &|| false, &|| Some(world.clone()));
    let nodes = nodes_by_kind(&state);
    eprintln!(
        "install fixture: built {} entities {} writes {} accepted {} refused {} refusals logged {}; nodes {nodes:?}",
        passed.built,
        passed.entities,
        passed.writes,
        passed.accepted,
        passed.refused,
        refusals(&state)
    );
    // Before 0.5.7 the same pass wrote nothing: the plain `app:{id}` key
    // of the Desktop App (its space) and of the long profile failed
    // gyrus's key check, and the gate refused the whole chunk with them.
    let bad_before = world
        .sessions
        .iter()
        .filter_map(|s| s.app_id.as_deref())
        .filter(|app| !gyrus::key_like(&format!("app:{app}")))
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    eprintln!(
        "before 0.5.7: {bad_before} bad keys refused the chunk: accepted 0 refused {}",
        passed.writes
    );
    assert_eq!(bad_before, 2);
    assert!(passed.built, "{passed:?}");
    assert_eq!(passed.refused, 0, "{passed:?}");
    assert!(
        passed.accepted >= passed.entities && passed.entities > 0,
        "{passed:?}"
    );
    assert_eq!(refusals(&state), 0);
    let want = [
        ("app", 4),
        ("project", 4),
        ("session", 5),
        ("task", 2),
        ("pool", 1),
        ("account", 2),
    ];
    for (kind, n) in want {
        assert_eq!(
            nodes.get(kind).copied().unwrap_or(0),
            n,
            "{kind}: {nodes:?}"
        );
    }
    // A second pass over the same records writes nothing more.
    let again = super::maintain::pass_over(&state, &|| false, &|| Some(world.clone()));
    assert_eq!(again.entities, 0, "{again:?}");
}

/// A Chat turn about the Desktop App and the long-named profile writes
/// whole (before 0.5.7 its `app:` key refused the turn and its topic too),
/// and the walk's resolver reads each App node back by the same key.
#[test]
fn a_turn_about_a_desktop_app_writes_and_resolves() {
    use juggler_core::storage::memory::world::entity_key;
    let (_dir, state) = state();
    let world = install();
    let long = long_app();
    let storage = state.storage.lock().unwrap();
    state.world.ready(&state, &storage).unwrap();
    let batch = super::link::turn_batch(
        "turn-1",
        "topic-1",
        &[
            (BotRowKind::App, DESKTOP_APP.to_owned()),
            (BotRowKind::App, long.clone()),
            (BotRowKind::Session, world.sessions[0].id.clone()),
        ],
        NOW,
    );
    let (accepted, refused) = state.world.write_counted(&state, &storage, &batch, NOW);
    assert_eq!((accepted, refused), (batch.ops.len(), 0));
    for app in [DESKTOP_APP, long.as_str()] {
        let key = entity_key("app", app);
        assert!(gyrus::key_like(&key), "{key}");
        let resolved = super::resolve::resolve(&storage, &world, &key, None).unwrap();
        assert_eq!(resolved.plain, super::resolve::Plain::App);
        let real: String = storage
            .raw_conn()
            .query_row(
                "SELECT json_extract(props, '$.id') FROM gyrus_nodes WHERE key = ?1",
                [&key],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(real, app, "the real id kept in its props");
    }
}

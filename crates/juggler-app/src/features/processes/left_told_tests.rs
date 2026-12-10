//! The processes a closed session left running are told once per session,
//! for every session alike: a CLI app's and a Desktop app's, by their source
//! keys; a conversation with a session record, once, under the record's id;
//! a session paused at its usage limit, never.

use super::*;
use crate::features::processes::model::{Graph, Origin};
use crate::features::processes::roles::Role;
use crate::test_support::{OWN_APP_SESSIONS, closed_session, graph_of, leftover_node};

const TOOL: &str = juggler_adapters::CLAUDE_CODE_ID;

fn lab(dir: &std::path::Path) -> (Arc<AppState>, i64) {
    let state = crate::test_support::claude_state(dir, false);
    let now = crate::commands::now_millis();
    crate::test_support::own_app_sessions(&state, dir, dir, now - 120_000);
    (state, now)
}

fn theirs(id: &str, pid: u32) -> crate::features::processes::model::SessionNode {
    closed_session(
        Origin::Theirs,
        (TOOL, id),
        None,
        vec![leftover_node(pid, 1_000, "node (vite)", Role::DevServer)],
    )
}

/// Every tick from `now` for `secs` seconds (2 s apart): the keys told.
fn ticks(state: &Arc<AppState>, graph: &Graph, now: i64, secs: i64) -> Vec<(String, u32)> {
    (0..=secs / 2)
        .flat_map(|tick| tell(state, graph, now + tick * 2_000))
        .collect()
}

#[test]
fn a_closed_cli_and_desktop_session_each_tell_their_leftovers_once() {
    let dir = tempfile::tempdir().unwrap();
    let (state, now) = lab(dir.path());
    let [(cli, cli_id), (desk, desk_id)] = OWN_APP_SESSIONS;
    let graph = graph_of(vec![theirs(cli_id, 4_101), theirs(desk_id, 4_102)], now);
    let mut told = ticks(&state, &graph, now, 60);
    told.sort();
    let mut expected = vec![
        (crate::features::sessions::seen::source_key(cli, cli_id), 1),
        (
            crate::features::sessions::seen::source_key(desk, desk_id),
            1,
        ),
    ];
    expected.sort();
    assert_eq!(told, expected, "one notification each, by its key");
    // Still left: never again. Gone, then left again: news again.
    assert!(ticks(&state, &graph, now + 62_000, 30).is_empty());
    assert!(tell(&state, &graph_of(Vec::new(), now), now + 100_000).is_empty());
    let again = ticks(&state, &graph, now + 102_000, 12);
    assert_eq!(again.len(), 2, "{again:?}");
}

#[test]
fn a_conversation_with_a_session_record_is_told_once_under_the_records_id() {
    let dir = tempfile::tempdir().unwrap();
    let (state, now) = lab(dir.path());
    let [(cli, cli_id), _] = OWN_APP_SESSIONS;
    {
        let storage = state.storage.lock().unwrap();
        storage
            .profiles()
            .insert(&crate::test_support::launch_settings("p-cli", "cli", cli))
            .unwrap();
        let mut record = crate::test_support::instance(
            "s-linked",
            "p-cli",
            juggler_core::model::SessionStatus::Finished,
            dir.path().to_path_buf(),
        );
        record.conversation = Some(juggler_core::model::ConversationId::new(cli_id));
        storage.sessions().insert(&record).unwrap();
    }
    let ours = closed_session(
        Origin::Ours,
        (TOOL, "s-linked"),
        Some(cli),
        vec![leftover_node(4_201, 1_000, "node", Role::Helper)],
    );
    let graph = graph_of(vec![theirs(cli_id, 4_202), ours], now);
    let told = ticks(&state, &graph, now, 60);
    assert_eq!(
        told,
        [("s-linked".to_owned(), 2)],
        "exactly one, by the record"
    );
}

#[test]
fn a_session_paused_at_its_limit_keeps_its_leftovers_untold() {
    let dir = tempfile::tempdir().unwrap();
    let (state, now) = lab(dir.path());
    let [(_, cli_id), _] = OWN_APP_SESSIONS;
    let mut paused = theirs(cli_id, 4_301);
    paused.rollup.paused = paused.rollup.to_clean;
    assert!(ticks(&state, &graph_of(vec![paused], now), now, 60).is_empty());
}

//! 0.5.2 G45 (RW1 W1): a conversation-index session (a `claude` in
//! the user's own terminal, on an App they added) is watchable as any
//! session: it is open in its project and App (so "Is idle for" is
//! offered there, G32's rule), it is a target of its own by its key, and
//! what the live look sees it do reaches a watch on it and is told.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use juggler_core::storage::memory::Writers;

use super::*;
use crate::features::ai::memory::RedactionSecrets;
use crate::features::conversations::scan::State;
use crate::features::sessions::seen;
use crate::features::watches::commands;
use crate::features::watches::runtime::Facts;
use crate::features::watches::store::{Origin, WatchStore};
use crate::state::AppState;

const ACCOUNT: &str = "acct-work";
const CONVERSATION: &str = "c-outside-1";
const TITLE: &str = "Update the summary cell in the report notebook";

/// The Claude Code adapter, App `cli:acct-work` ("work") added by the
/// user, project "docs", and in the index a conversation started in the
/// user's own terminal in docs, on that App's folder (no AI Juggler
/// session runs it).
fn lab(dir: &Path) -> (Arc<AppState>, String) {
    let mut registry = juggler_adapter::AdapterRegistry::new();
    registry.register(Arc::new(juggler_adapters::ClaudeCodeAdapter::with_bin(
        dir.join("no-claude"),
    )));
    let state = Arc::new(AppState::init_with_registry(dir.join("data"), registry).unwrap());
    let docs = dir.join("repos/docs");
    std::fs::create_dir_all(docs.join(".git")).unwrap();
    let docs = docs.canonicalize().unwrap();
    let project = {
        let storage = state.storage.lock().unwrap();
        storage
            .accounts()
            .insert(&crate::test_support::account(
                ACCOUNT,
                juggler_adapters::CLAUDE_CODE_ID,
                "work",
                dir.join("work"),
            ))
            .unwrap();
        storage.projects().ensure(&docs).unwrap().id.to_string()
    };
    crate::test_support::outside_conversation(
        &state,
        (ACCOUNT, juggler_adapters::CLAUDE_CODE_ID),
        CONVERSATION,
        TITLE,
        &docs,
        crate::commands::now_millis() - 30_000,
    );
    (state, project)
}

/// One live look: the conversation open in a terminal in `state`, or
/// (`None`) nothing open.
fn look(state: &Arc<AppState>, open: Option<State>) {
    let open: Vec<_> = open
        .map(|state| {
            (
                ACCOUNT,
                juggler_adapters::CLAUDE_CODE_ID,
                CONVERSATION,
                state,
            )
        })
        .into_iter()
        .collect();
    crate::test_support::live_look(state, &open);
}

fn offered(state: &Arc<AppState>, target: &WatchTarget) -> Vec<String> {
    commands::watches_catalogue_impl(state, target, Lang::En)
        .unwrap()
        .into_iter()
        .map(|entry| entry.code)
        .collect()
}

fn key() -> String {
    seen::source_key(ACCOUNT, CONVERSATION)
}

#[test]
fn a_session_in_the_users_own_app_is_open_in_its_project_and_app_and_a_target_of_its_own() {
    let dir = tempfile::tempdir().unwrap();
    let (state, project) = lab(dir.path());
    let app = WatchTarget::App(juggler_core::storage::cli_app_id(ACCOUNT));
    let docs = WatchTarget::Project(project.clone());
    // Not open: the group targets can't count idle from it.
    look(&state, None);
    assert!(!offered(&state, &docs).contains(&"idle_for".to_owned()));
    // Open and idle, as Open now lists it.
    look(&state, Some(State::Idle));
    let open = seen::outside_open(&state);
    assert_eq!(open.len(), 1, "{open:?}");
    assert_eq!(seen::key_of(&open[0]), key());
    assert_eq!(open[0].project_id.as_deref(), Some(project.as_str()));
    assert_eq!(
        open[0].app.as_deref(),
        Some(juggler_core::storage::cli_app_id(ACCOUNT).as_str())
    );
    for target in [&docs, &app, &WatchTarget::Any] {
        let codes = offered(&state, target);
        assert!(
            codes.contains(&"idle_for".to_owned()),
            "{target:?}: {codes:?}"
        );
    }
    // A target of its own: what the live look sees of it (its state, its
    // limit stops, the processes it leaves), never a restart (keep alive
    // restarts an App, not one of its sessions).
    let own = offered(&state, &WatchTarget::Session(key()));
    for code in [
        "idle_for",
        "finishes",
        "asks_you",
        "ends",
        "hits_limit",
        "leaves_processes",
    ] {
        assert!(own.contains(&code.to_owned()), "{code}: {own:?}");
    }
    assert!(!own.contains(&"restarted".to_owned()), "{own:?}");
    // Its subject is the one an observation about it resolves to, and a
    // group target's open members hold it (G32's arm_open).
    let storage = state.storage.lock().unwrap();
    let facts = Facts::new(&storage, &state).with_outside(open);
    let subject = facts.session_subject(&key());
    assert_eq!(subject.project.as_deref(), Some(project.as_str()));
    assert_eq!(subject.account.as_deref(), Some(ACCOUNT));
    assert!(
        facts.open_subjects().iter().any(
            |s| super::super::engine::covers(&docs, s) && super::super::engine::covers(&app, s)
        )
    );
    assert_eq!(facts.exists(&WatchTarget::Session(key())), Some(true));
    assert_eq!(
        facts.exists(&WatchTarget::Session(seen::source_key(ACCOUNT, "gone"))),
        Some(false)
    );
}

/// 0.5.7 (D-176): every session is treated alike, however it started. A
/// session in the user's own app can be a pool member and hold tasks, so
/// AI Juggler observes its pool messages and task moves as it does a
/// launched session's; and what it does in a pool through AI Juggler's
/// connector (its attested id) is about it, by its key.
#[test]
fn a_session_in_the_users_own_app_is_observed_in_its_pools_like_any() {
    let dir = tempfile::tempdir().unwrap();
    let (state, project) = lab(dir.path());
    look(&state, Some(State::Idle));
    {
        let storage = state.storage.lock().unwrap();
        let observes = Facts::new(&storage, &state).observes(&WatchTarget::Session(key()));
        assert!(
            observes.contains(juggler_adapter::Observes::AI_JUGGLER_OWN),
            "{observes:?}"
        );
    }
    {
        let storage = state.storage.lock().unwrap();
        storage.attested().put(crate::test_support::desktop_facts(
            &juggler_core::storage::cli_app_id(ACCOUNT),
            ACCOUNT,
            CONVERSATION,
        ));
    }
    let open = seen::outside_open(&state);
    let storage = state.storage.lock().unwrap();
    let facts = Facts::new(&storage, &state).with_outside(open);
    let attested = juggler_core::storage::attested::attested_id(ACCOUNT, CONVERSATION);
    let subject = facts.session_subject(attested.as_str());
    assert_eq!(subject.session.as_deref(), Some(key().as_str()));
    assert_eq!(subject.project.as_deref(), Some(project.as_str()));
    assert!(super::super::engine::covers(
        &WatchTarget::Session(key()),
        &subject
    ));
}

#[test]
fn what_the_live_look_sees_it_do_reaches_a_watch_on_it_and_is_told_by_its_name() {
    let dir = tempfile::tempdir().unwrap();
    let (state, _) = lab(dir.path());
    // The look at the start: what was open all along is told nothing.
    look(&state, Some(State::Idle));
    let writers = Writers::for_tests();
    let now = crate::commands::now_millis();
    {
        let storage = state.storage.lock().unwrap();
        let registry = Registry::shipped();
        let mut w = watch(
            "w-6a45",
            vec![WatchTarget::Session(key())],
            vec![cond("finishes")],
            Lifetime::Once,
        );
        w.created_ms = now;
        w.even_in_quiet_hours = true;
        WatchStore::new(&storage, &registry)
            .create(
                &writers.watches,
                &RedactionSecrets,
                &w,
                &Origin::WatchesView,
                now,
            )
            .unwrap();
    }
    look(&state, Some(State::Working));
    look(&state, Some(State::Idle));
    let started = Instant::now();
    let told = loop {
        let told: Vec<(String, String)> = {
            let storage = state.storage.lock().unwrap();
            let mut stmt = storage
                .raw_conn()
                .prepare("SELECT key, title FROM notices WHERE kind = 'watch' ORDER BY id")
                .unwrap();
            stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap()
        };
        if !told.is_empty() || started.elapsed() > Duration::from_secs(10) {
            break told;
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    assert_eq!(told.len(), 1, "its turn's end told once: {told:?}");
    assert!(told[0].0.starts_with("watch:w-6a45:"), "{told:?}");
    assert!(told[0].1.contains(TITLE), "named as its row: {told:?}");
}

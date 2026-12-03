//! AJ-E3704 (V58, `docs/design/feed-journal-gaps.md`): the feed's
//! measured times and counts.
//!
//! - The upgrade, from the 0.4 schema (V53) and from V57, keeps every row
//!   and leaves the two new columns `NULL` (no backfill).
//! - A build that knows fewer versions refuses a newer database.
//! - G2: each switch transition stamps the time it is given; the feed
//!   pages a finished edge at its finish, an edge from before V58 at its
//!   start (no finish said), two edges at one time in a total order, and
//!   its read walks the expression index made on open.

#![allow(
    clippy::disallowed_methods,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic,
    reason = "a test (QUALITY.md §2): its fixtures unwrap and panic on a broken setup"
)]

use juggler_core::error::CoreError;
use juggler_core::model::{
    AccountId, EdgeActor, EdgeState, Epoch, EpochId, FailureStage, HarnessId, SwitchEdge,
    SwitchEdgeId, SwitchMechanism, Timestamp, WorkItemId,
};
use juggler_core::storage::Storage;
use juggler_core::storage::feed::{FeedKey, FeedScope};
use rusqlite::Connection;

/// Builds a database at `version` and returns its path.
fn database_at(dir: &std::path::Path, version: usize) -> std::path::PathBuf {
    let path = dir.join("juggler.sqlite");
    let conn = Connection::open(&path).unwrap();
    conn.pragma_update(None, "foreign_keys", "OFF").unwrap();
    for (index, sql) in Storage::migrations().iter().enumerate().take(version) {
        conn.execute_batch(sql).unwrap();
        conn.pragma_update(None, "user_version", i64::try_from(index).unwrap() + 1)
            .unwrap();
    }
    conn.execute_batch(
        "INSERT INTO switch_edges (id, work_id, from_epoch, to_epoch, from_account, to_account,
             from_provider, to_provider, mechanism, state, actor, created_at)
         VALUES ('edge-old', 'w-1', 'ep-a', 'ep-b', 'acc-a', 'acc-b', 'claude-code', 'codex',
             'transplant', 'confirmed', 'user', 1000);
         INSERT INTO instance_lifecycle (session_id, event, at_ms)
         VALUES ('s-1', 'ended: finished', 2000), ('s-1', 'reviewed', 3000);",
    )
    .unwrap();
    path
}

fn upgrade_keeps_rows_from(version: usize) {
    let dir = tempfile::tempdir().unwrap();
    let path = database_at(dir.path(), version);
    drop(Storage::open(&path).unwrap());
    let conn = Connection::open(&path).unwrap();
    let at: i64 = conn
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap();
    assert_eq!(at, Storage::schema_version());
    let edge: (String, i64, Option<i64>) = conn
        .query_row(
            "SELECT state, created_at, state_changed_at FROM switch_edges WHERE id = 'edge-old'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(
        edge,
        ("confirmed".to_owned(), 1000, None),
        "kept, no finish time made up"
    );
    let lifecycle: Vec<(String, i64, Option<String>)> = conn
        .prepare("SELECT event, at_ms, facts FROM instance_lifecycle ORDER BY rowid")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        lifecycle,
        vec![
            ("ended: finished".to_owned(), 2000, None),
            ("reviewed".to_owned(), 3000, None)
        ]
    );
}

#[test]
fn the_upgrade_from_the_0_4_schema_keeps_every_row_and_leaves_the_new_columns_empty() {
    upgrade_keeps_rows_from(53);
}

#[test]
fn the_upgrade_from_v57_keeps_every_row_and_leaves_the_new_columns_empty() {
    upgrade_keeps_rows_from(57);
}

/// H51: V58 is safe to run again. An open that recovers after a crash or a
/// quit during the upgrade, or a re-run from an older version, runs it a
/// second time over tables that already have its columns.
#[test]
fn v58_is_safe_to_run_again() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("juggler.sqlite");
    drop(Storage::open(&db).unwrap());
    Connection::open(&db)
        .unwrap()
        .pragma_update(None, "user_version", 57)
        .unwrap();
    let storage = Storage::open(&db).expect("V58 again");
    assert_eq!(storage.user_version().unwrap(), Storage::schema_version());
}

#[test]
fn a_database_newer_than_this_build_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("juggler.sqlite");
    drop(Storage::open(&path).unwrap());
    Connection::open(&path)
        .unwrap()
        .pragma_update(None, "user_version", Storage::schema_version() + 1)
        .unwrap();
    match Storage::open(&path) {
        Err(CoreError::SchemaTooNew { found, supported }) => {
            let newest = Storage::schema_version();
            assert_eq!((found, supported), (newest + 1, newest));
        }
        other => panic!("not refused: {other:?}"),
    }
}

/// A project, a work item and its two epochs.
fn seeded(storage: &Storage) -> (WorkItemId, EpochId, EpochId) {
    let project = storage
        .projects()
        .touch(std::path::Path::new("/w/web-app"), None)
        .unwrap()
        .id;
    let work = storage
        .switch_graph()
        .create_work(&project, "Ship the export")
        .unwrap();
    let epoch = |id: &str, account: &str| Epoch {
        id: EpochId::new(id),
        work: work.id.clone(),
        session_ref: None,
        native_id: None,
        account: AccountId::new(account),
        provider: HarnessId::new("claude-code"),
        resumed_from_epoch: None,
        machine: None,
    };
    let (a, b) = (epoch("ep-a", "acc-a"), epoch("ep-b", "acc-b"));
    storage.switch_graph().insert_epoch(&a).unwrap();
    storage.switch_graph().insert_epoch(&b).unwrap();
    (work.id, a.id, b.id)
}

fn staged(work: &WorkItemId, id: &str, from: &EpochId, created_ms: i64) -> SwitchEdge {
    SwitchEdge {
        id: SwitchEdgeId::new(id),
        work: work.clone(),
        from_epoch: from.clone(),
        to_epoch: None,
        from_account: AccountId::new("acc-a"),
        to_account: AccountId::new("acc-b"),
        from_provider: HarnessId::new("claude-code"),
        to_provider: HarnessId::new("claude-code"),
        mechanism: SwitchMechanism::Transplant,
        pack_id: None,
        fidelity_shown: Some("full".to_owned()),
        manifest_sha256: None,
        state: EdgeState::Staged,
        actor: EdgeActor::User,
        parent_edge_a: None,
        parent_edge_b: None,
        created_at: Timestamp::from_millis(created_ms),
        to_machine: None,
    }
}

fn changed_at(storage: &Storage, id: &str) -> Option<i64> {
    storage
        .raw_conn()
        .query_row(
            "SELECT state_changed_at FROM switch_edges WHERE id = ?1",
            [id],
            |row| row.get(0),
        )
        .unwrap()
}

#[test]
fn each_transition_stamps_the_time_it_is_given() {
    let storage = Storage::open_in_memory().unwrap();
    let (work, a, b) = seeded(&storage);
    let graph = storage.switch_graph();
    graph
        .append_edge(&staged(&work, "e-ok", &a, 1_000))
        .unwrap();
    assert_eq!(changed_at(&storage, "e-ok"), None, "staged: no change yet");
    graph
        .mark_launched_at(
            &SwitchEdgeId::new("e-ok"),
            &b,
            Timestamp::from_millis(31_000),
        )
        .unwrap();
    assert_eq!(changed_at(&storage, "e-ok"), Some(31_000));
    graph
        .mark_confirmed_at(&SwitchEdgeId::new("e-ok"), Timestamp::from_millis(41_000))
        .unwrap();
    assert_eq!(changed_at(&storage, "e-ok"), Some(41_000));
    graph
        .append_edge(&staged(&work, "e-bad", &a, 2_000))
        .unwrap();
    graph
        .mark_failed_at(
            &SwitchEdgeId::new("e-bad"),
            FailureStage::Launch,
            "the target didn't start",
            Timestamp::from_millis(9_000),
        )
        .unwrap();
    assert_eq!(changed_at(&storage, "e-bad"), Some(9_000));
    // An illegal transition changes nothing, the time included.
    assert!(
        graph
            .mark_confirmed_at(&SwitchEdgeId::new("e-bad"), Timestamp::from_millis(99_000))
            .is_err()
    );
    assert_eq!(changed_at(&storage, "e-bad"), Some(9_000));
}

#[test]
fn the_feed_pages_a_switch_at_its_finish_and_an_old_one_at_its_start() {
    let storage = Storage::open_in_memory().unwrap();
    let (work, a, b) = seeded(&storage);
    let graph = storage.switch_graph();
    // Staged first, finished last: it sits at its finish, above the rest.
    graph
        .append_edge(&staged(&work, "e-new", &a, 1_000))
        .unwrap();
    graph
        .mark_launched_at(
            &SwitchEdgeId::new("e-new"),
            &b,
            Timestamp::from_millis(5_000),
        )
        .unwrap();
    graph
        .mark_confirmed_at(&SwitchEdgeId::new("e-new"), Timestamp::from_millis(50_000))
        .unwrap();
    // An edge from before V58: confirmed, with no time of its own.
    graph
        .append_edge(&staged(&work, "e-old", &a, 20_000))
        .unwrap();
    graph
        .mark_launched(&SwitchEdgeId::new("e-old"), &b)
        .unwrap();
    graph.mark_confirmed(&SwitchEdgeId::new("e-old")).unwrap();
    storage
        .raw_conn()
        .execute(
            "UPDATE switch_edges SET state_changed_at = NULL WHERE id = 'e-old'",
            [],
        )
        .unwrap();
    let rows = storage
        .feed()
        .switches(None, &FeedScope::default(), 10)
        .unwrap();
    let ids: Vec<(&str, i64, Option<i64>)> = rows
        .iter()
        .map(|row| (row.id.as_str(), row.key.at_ms, row.finished_ms))
        .collect();
    assert_eq!(
        ids,
        vec![("e-new", 50_000, Some(50_000)), ("e-old", 20_000, None)]
    );
    assert_eq!(rows[0].started_ms, 1_000);
    // The next page starts after the finished one's place.
    let next = storage
        .feed()
        .switches(Some(rows[0].key), &FeedScope::default(), 10)
        .unwrap();
    assert_eq!(next.len(), 1);
    assert_eq!(next[0].id, "e-old");
}

#[test]
fn two_switches_at_one_time_stay_in_a_total_order() {
    let storage = Storage::open_in_memory().unwrap();
    let (work, a, b) = seeded(&storage);
    let graph = storage.switch_graph();
    for id in ["e-1", "e-2", "e-3"] {
        graph.append_edge(&staged(&work, id, &a, 1_000)).unwrap();
        graph
            .mark_launched_at(&SwitchEdgeId::new(id), &b, Timestamp::from_millis(7_000))
            .unwrap();
        graph
            .mark_confirmed_at(&SwitchEdgeId::new(id), Timestamp::from_millis(7_000))
            .unwrap();
    }
    let mut seen = Vec::new();
    let mut before: Option<FeedKey> = None;
    loop {
        let page = storage
            .feed()
            .switches(before, &FeedScope::default(), 1)
            .unwrap();
        let Some(row) = page.first() else { break };
        seen.push(row.id.clone());
        before = Some(row.key);
    }
    assert_eq!(seen, vec!["e-3", "e-2", "e-1"], "each once, by row id");
}

#[test]
fn the_switch_read_walks_the_index_made_on_open() {
    let storage = Storage::open_in_memory().unwrap();
    let plan: Vec<String> = storage
        .raw_conn()
        .prepare(
            "EXPLAIN QUERY PLAN SELECT e.id FROM switch_edges e \
             WHERE e.state IN ('confirmed', 'failed') \
             ORDER BY COALESCE(e.state_changed_at, e.created_at) DESC, e.rowid DESC LIMIT 5",
        )
        .unwrap()
        .query_map([], |row| row.get::<_, String>(3))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert!(
        plan.iter()
            .any(|step| step.contains("idx_switch_edges_changed")),
        "{plan:?}"
    );
}

/// A finished session of a seeded folder and launch settings.
fn ended_session(storage: &Storage) -> juggler_core::model::SessionId {
    use juggler_core::model::{
        Account, InstanceKind, InstanceRecord, MachineId, PlanTier, Profile, ProfileId, SessionId,
        SessionStatus, SettingsOverlay,
    };
    let account = Account {
        id: AccountId::new("work"),
        harness: HarnessId::new("claude-code"),
        label: "work".into(),
        plan: Some(PlanTier::new("max-20x")),
        state_dir: std::path::PathBuf::from("/tmp/work"),
        cleanup_opt_in: false,
        renewal_date: None,
        preview_opt_in: false,
        import_source_path: None,
        import_origin: None,
        imported_at: None,
        in_place: false,
    };
    storage.accounts().insert(&account).unwrap();
    storage
        .profiles()
        .insert(&Profile {
            id: ProfileId::new("work-profile"),
            account: account.id.clone(),
            name: "work".into(),
            settings_overlay: SettingsOverlay::default(),
            default_cwd: None,
        })
        .unwrap();
    let id = SessionId::new("s-done");
    storage
        .sessions()
        .insert(&InstanceRecord {
            id: id.clone(),
            conversation: None,
            profile: ProfileId::new("work-profile"),
            machine: MachineId::new("this-mac"),
            kind: InstanceKind::Terminal,
            project: None,
            cwd: std::path::PathBuf::from("/tmp/done"),
            status: SessionStatus::Finished,
            started_at: Timestamp::from_millis(1),
            last_activity: None,
            usage: Default::default(),
            transcript_ref: None,
            attention: None,
            running: None,
            window: None,
        })
        .unwrap();
    id
}

#[test]
fn an_ending_keeps_its_facts_and_its_edited_count_is_set_once() {
    let storage = Storage::open_in_memory().unwrap();
    let id = ended_session(&storage);
    let sessions = storage.sessions();
    let (row, _) = sessions
        .record_ending(&id, "ended: finished", Some(r#"{"dirty_files":3}"#))
        .unwrap();
    assert!(sessions.set_end_fact(row, "edited_files", 5).unwrap());
    assert!(
        !sessions.set_end_fact(row, "edited_files", 9).unwrap(),
        "set once"
    );
    let facts: serde_json::Value =
        serde_json::from_str(&sessions.end_facts(row).unwrap().unwrap()).unwrap();
    assert_eq!(
        facts,
        serde_json::json!({"dirty_files": 3, "edited_files": 5})
    );
    // An ending with no facts known keeps NULL until one is set.
    let (bare, _) = sessions.record_ending(&id, "ended: error", None).unwrap();
    assert_eq!(sessions.end_facts(bare).unwrap(), None);
    // A mark isn't an ending: it takes no end fact.
    sessions.record_lifecycle(&id, "reviewed").unwrap();
    let mark = storage.raw_conn().last_insert_rowid();
    assert!(!sessions.set_end_fact(mark, "edited_files", 1).unwrap());
    // The feed reads the facts with the ending.
    let rows = storage
        .feed()
        .lifecycle(None, &FeedScope::default(), &["ended: ".to_owned()], 10)
        .unwrap();
    let kept: Vec<Option<&str>> = rows.iter().map(|row| row.facts.as_deref()).collect();
    assert_eq!(kept.len(), 2);
    assert_eq!(kept[0], None);
    assert!(kept[1].is_some_and(|facts| facts.contains("\"edited_files\":5")));
}

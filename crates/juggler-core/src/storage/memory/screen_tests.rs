#![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

use super::*;
use crate::storage::Storage;
use crate::storage::memory::{Actor, NewEvent, NewTurn, Stream};

const NOW: i64 = 1_800_000_000_000;
const HOUR: i64 = 3_600_000;

#[expect(clippy::too_many_arguments, reason = "a test row, column by column")]
fn node(
    storage: &Storage,
    kind: &str,
    key: &str,
    record: Option<&str>,
    label: &str,
    tier: &str,
    as_of: i64,
    archived_at: Option<i64>,
) {
    let props = record.map_or_else(
        || "{}".to_owned(),
        |r| serde_json::json!({ "record": r }).to_string(),
    );
    storage
        .conn
        .execute(
            "INSERT INTO gyrus_nodes (kind, key, label, props, tier, authority, as_of,
                 archived_at, created)
             VALUES (?1, ?2, ?3, ?4, ?5, 'user', ?6, ?7, ?6)",
            rusqlite::params![kind, key, label, props, tier, as_of, archived_at],
        )
        .unwrap();
}

fn seeded() -> Storage {
    let storage = Storage::open_in_memory().unwrap();
    node(
        &storage,
        "memory",
        "memory:a",
        Some("note"),
        "",
        "long",
        NOW - 3 * HOUR,
        None,
    );
    node(
        &storage,
        "memory",
        "memory:b",
        Some("observed"),
        "",
        "mid",
        NOW - 2 * HOUR,
        None,
    );
    node(
        &storage,
        "turn_summary",
        "turn:t1",
        None,
        "",
        "short",
        NOW - HOUR,
        None,
    );
    node(
        &storage,
        "fact",
        "fact:x",
        None,
        "the build waits on notes",
        "short",
        NOW,
        None,
    );
    node(
        &storage,
        "memory",
        "memory:c",
        Some("note"),
        "",
        "short",
        NOW - 5 * HOUR,
        Some(NOW),
    );
    // A pointer: never listed.
    node(
        &storage,
        "session",
        "session:s1",
        None,
        "",
        "long",
        NOW,
        None,
    );
    storage
}

#[test]
fn counts_hold_each_tier_and_source_and_leave_pointers_out() {
    let storage = seeded();
    let counts = storage.memory_screen().counts().unwrap();
    assert_eq!(
        counts,
        ScreenCounts {
            short: 2,
            mid: 1,
            long: 1,
            away: 1,
            told: 1,
            noticed: 1,
            asked: 1,
            facts: 1,
        }
    );
}

/// 0.5.7: the records the world model holds, by kind, what the upkeep
/// put away left out (Bot says them when asked what it knows).
#[test]
fn record_nodes_count_each_kind_still_held() {
    let storage = seeded();
    for (key, archived) in [("session:s2", None), ("session:s3", Some(NOW))] {
        node(&storage, "session", key, None, "", "long", NOW, archived);
    }
    node(
        &storage,
        "account",
        "account:a1",
        None,
        "",
        "long",
        NOW,
        None,
    );
    let held = storage.memory_screen().record_nodes().unwrap();
    assert_eq!(held, [("account".to_owned(), 1), ("session".to_owned(), 2)]);
}

#[test]
fn a_page_is_newest_use_first_and_the_cursor_never_repeats_a_row() {
    let storage = seeded();
    let screen = storage.memory_screen();
    let all = ScreenFilter::default();
    let first = screen.page(&all, None, 2).unwrap();
    let keys: Vec<&str> = first.iter().map(|r| r.key.as_str()).collect();
    assert_eq!(keys, ["fact:x", "turn:t1"]);
    let last = first.last().unwrap();
    let next = screen.page(&all, Some((last.rank(), last.id)), 2).unwrap();
    let keys: Vec<&str> = next.iter().map(|r| r.key.as_str()).collect();
    assert_eq!(keys, ["memory:b", "memory:a"]);
    assert_eq!(screen.total(&all).unwrap(), 4);
}

#[test]
fn filters_by_tier_source_and_put_away() {
    let storage = seeded();
    let screen = storage.memory_screen();
    let short = ScreenFilter {
        tier: Some(ScreenTier::Short),
        ..ScreenFilter::default()
    };
    assert_eq!(screen.total(&short).unwrap(), 2);
    let away = ScreenFilter {
        tier: Some(ScreenTier::Away),
        ..ScreenFilter::default()
    };
    let rows = screen.page(&away, None, 20).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].key, "memory:c");
    assert_eq!(rows[0].archived_at, Some(NOW));
    let noticed = ScreenFilter {
        source: Some(Source::Noticed),
        ..ScreenFilter::default()
    };
    let rows = screen.page(&noticed, None, 20).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].source(), Source::Noticed);
}

#[test]
fn words_find_a_label_and_a_question_and_like_signs_are_literal() {
    let storage = seeded();
    storage
        .chat()
        .append(&NewTurn {
            at_ms: NOW,
            question: "how is the deploy going",
            outcome: "rows",
            shown: None,
            cites: "[]",
            entities: "{}",
            has_agent_words: false,
        })
        .unwrap();
    let turn_id: String = storage
        .conn
        .query_row("SELECT id FROM chat_turns LIMIT 1", [], |row| row.get(0))
        .unwrap();
    node(
        &storage,
        "turn_summary",
        &format!("turn:{turn_id}"),
        None,
        "",
        "short",
        NOW,
        None,
    );
    let screen = storage.memory_screen();
    let find = |words: &str| {
        let filter = ScreenFilter {
            words: Some(words),
            ..ScreenFilter::default()
        };
        screen
            .page(&filter, None, 20)
            .unwrap()
            .into_iter()
            .map(|r| r.key)
            .collect::<Vec<_>>()
    };
    assert_eq!(find("BUILD waits"), ["fact:x"]);
    assert_eq!(find("deploy"), [format!("turn:{turn_id}")]);
    assert!(find("%").is_empty());
    assert!(find("_").is_empty());
}

#[test]
fn passes_page_newest_first_with_the_window_before_each() {
    let storage = Storage::open_in_memory().unwrap();
    let log = storage.ai_log();
    let pass = |at: i64, archived: u32| {
        let mut event = NewEvent::new(at, Stream::Memory, "maintained", Actor::App);
        event.payload = serde_json::json!({ "world": { "archived": archived, "promoted": 0 } });
        log.append(&event, None).unwrap()
    };
    pass(NOW - 2 * HOUR, 0);
    pass(NOW - HOUR, 1);
    let last = pass(NOW, 0);
    node(
        &storage,
        "memory",
        "memory:old",
        Some("note"),
        "",
        "short",
        NOW - 9 * HOUR,
        Some(NOW - HOUR - 5),
    );
    node(
        &storage,
        "memory",
        "memory:new",
        Some("note"),
        "",
        "short",
        NOW - 9 * HOUR,
        Some(NOW - HOUR / 2),
    );
    let screen = storage.memory_screen();
    let all = screen.passes(None, false, 20).unwrap();
    assert_eq!(all.len(), 3);
    assert_eq!(all[0].seq, last);
    assert_eq!(all[0].after_ms, Some(NOW - HOUR));
    assert_eq!(all[2].after_ms, None);
    let changed = screen.passes(None, true, 20).unwrap();
    assert_eq!(changed.len(), 1);
    assert_eq!(changed[0].at_ms, NOW - HOUR);
    assert_eq!(screen.pass_count(true).unwrap(), 1);
    assert_eq!(screen.pass_count(false).unwrap(), 3);
    let older = screen.passes(Some(last), false, 20).unwrap();
    assert_eq!(older.len(), 2);
    // What the middle pass put away: after the pass before it, up to its end.
    let (rows, n) = screen
        .put_away(changed[0].after_ms, changed[0].at_ms, 10)
        .unwrap();
    assert_eq!(n, 1);
    assert_eq!(rows[0].key, "memory:old");
}

#[test]
fn used_in_leaves_out_the_turn_it_came_from() {
    let storage = Storage::open_in_memory().unwrap();
    let chat = storage.chat();
    for (n, q) in ["remember a note", "what was the note"].iter().enumerate() {
        chat.append(&NewTurn {
            at_ms: NOW + i64::try_from(n).unwrap(),
            question: q,
            outcome: "rows",
            shown: None,
            cites: "[]",
            entities: "{}",
            has_agent_words: false,
        })
        .unwrap();
    }
    let ids: Vec<String> = storage
        .conn
        .prepare("SELECT id FROM chat_turns ORDER BY at_ms")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    for id in &ids {
        storage.memory().link_turn(id, "subj").unwrap();
    }
    let (rows, n) = storage
        .memory_screen()
        .used_in("subj", Some(&ids[0]), 5)
        .unwrap();
    assert_eq!(n, 1);
    assert_eq!(rows[0].question, "what was the note");
}

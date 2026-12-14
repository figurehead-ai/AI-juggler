#![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

use super::*;
use crate::storage::Storage;
use crate::storage::memory::{Actor, NewEvent, NewTurn, Stream};

const NOW: i64 = 1_800_000_000_000;
const HOUR: i64 = 3_600_000;

/// A test's own listing (the app passes the registry's; here generic
/// kind names, so this crate's test reads no registry).
fn listing() -> Listing {
    let row = |kind: &str, record: Option<&str>, sort: &str, label: bool| ListedKind {
        kind: kind.to_owned(),
        record: record.map(str::to_owned),
        sort: sort.to_owned(),
        label,
    };
    Listing::new(
        &[
            row("memory", Some("note"), "note", false),
            row("memory", Some("observed"), "pattern", false),
            row("pattern", None, "pattern", false),
            row("state", None, "state", false),
            row("fact", None, "state", true),
        ],
        &[("limit_hit", 2), ("signed_out", 1)],
        &[("limit_hit", "{subject} hit its usage limit")],
        "user:me",
        "reflection",
    )
}

struct Node<'a> {
    kind: &'a str,
    key: &'a str,
    label: &'a str,
    props: serde_json::Value,
    tier: &'a str,
    authority: &'a str,
    as_of: i64,
    archived_at: Option<i64>,
}

impl<'a> Node<'a> {
    fn new(kind: &'a str, key: &'a str, as_of: i64) -> Self {
        Self {
            kind,
            key,
            label: "",
            props: serde_json::json!({}),
            tier: "short",
            authority: "app",
            as_of,
            archived_at: None,
        }
    }

    fn put(&self, storage: &Storage) {
        storage
            .conn
            .execute(
                "INSERT INTO gyrus_nodes (kind, key, label, props, tier, authority, as_of,
                     archived_at, created)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?7)",
                rusqlite::params![
                    self.kind,
                    self.key,
                    self.label,
                    self.props.to_string(),
                    self.tier,
                    self.authority,
                    self.as_of,
                    self.archived_at
                ],
            )
            .unwrap();
    }
}

fn pattern(storage: &Storage, key: &str, event: &str, subject: &str, count: i64, as_of: i64) {
    Node {
        props: serde_json::json!({ "event": event, "subject": subject, "count": count }),
        ..Node::new("pattern", key, as_of)
    }
    .put(storage);
}

fn entity(storage: &Storage, key: &str, name: &str) {
    Node {
        props: serde_json::json!({ "name": name }),
        tier: "long",
        ..Node::new(key.split(':').next().unwrap(), key, 1)
    }
    .put(storage);
}

/// Two accounts, a project and the user; patterns about them, one under
/// its event kind's line; a told note, an observed record, a question
/// (not a listed record kind), an insight the model wrote, a closed fact,
/// another agent's fact, an entity.
fn seeded() -> Storage {
    let storage = Storage::open_in_memory().unwrap();
    entity(&storage, "account:a-work", "Work");
    entity(&storage, "account:a-home", "Home");
    entity(&storage, "project:p-web", "web");
    pattern(
        &storage,
        "pattern:limit_hit:account:a-work",
        "limit_hit",
        "account:a-work",
        7,
        NOW - HOUR,
    );
    pattern(
        &storage,
        "pattern:limit_hit:account:a-home",
        "limit_hit",
        "account:a-home",
        1,
        NOW,
    );
    pattern(
        &storage,
        "pattern:signed_out:account:a-home",
        "signed_out",
        "account:a-home",
        1,
        NOW - 2 * HOUR,
    );
    // About an account with no name snapshot: never a row ("A account").
    Node::new("account", "account:a-anon", 1).put(&storage);
    pattern(
        &storage,
        "pattern:limit_hit:account:a-anon",
        "limit_hit",
        "account:a-anon",
        9,
        NOW,
    );
    for (key, record, tier, at) in [
        ("memory:n1", "note", "long", NOW - 3 * HOUR),
        ("memory:o1", "observed", "mid", NOW - 4 * HOUR),
        ("memory:q1", "asked", "short", NOW - 5 * HOUR),
    ] {
        Node {
            props: serde_json::json!({ "record": record }),
            tier,
            authority: "user",
            ..Node::new("memory", key, at)
        }
        .put(&storage);
    }
    Node {
        props: serde_json::json!({ "predicate": "insight", "subject": "project:p-web", "object": "web ships Fridays" }),
        authority: "model",
        ..Node::new("state", "state:insight:project:p-web:x", NOW - 6 * HOUR)
    }
    .put(&storage);
    Node {
        label: "the build waits on notes",
        ..Node::new("fact", "fact:x", NOW - 7 * HOUR)
    }
    .put(&storage);
    Node::new("fact", "fact:empty", NOW).put(&storage);
    storage
        .conn
        .execute(
            "INSERT INTO gyrus_nodes (kind, key, label, untrusted, tier, authority, as_of, created)
             VALUES ('fact', 'fact:agent', 'an agent says so', 1, 'short', 'agent', ?1, ?1)",
            [NOW],
        )
        .unwrap();
    storage
        .conn
        .execute(
            "INSERT INTO gyrus_nodes (kind, key, label, tier, authority, as_of, created, valid_to)
             VALUES ('fact', 'fact:closed', 'no longer so', 'short', 'app', ?1, ?1, ?1)",
            [NOW],
        )
        .unwrap();
    Node {
        props: serde_json::json!({ "record": "note" }),
        authority: "user",
        archived_at: Some(NOW - HOUR),
        ..Node::new("memory", "memory:away", NOW - 30 * HOUR)
    }
    .put(&storage);
    storage
}

fn keys(rows: &[ItemRow]) -> Vec<&str> {
    rows.iter().map(|r| r.key.as_str()).collect()
}

/// Rows are the listing's memories only: no entity, no question asked,
/// no pattern under its event kind's line, none about a thing without a
/// name, no other agent's words, no
/// closed fact, no label kind without its words.
#[test]
fn rows_are_the_listings_memories_only() {
    let storage = seeded();
    let listing = listing();
    let screen = storage.memory_screen();
    let listed = screen.listed(&listing);
    let rows = listed.page(&ScreenFilter::default(), None, 50).unwrap();
    let mut got = keys(&rows);
    got.sort_unstable();
    assert_eq!(
        got,
        [
            "fact:x",
            "memory:n1",
            "memory:o1",
            "pattern:limit_hit:account:a-work",
            "pattern:signed_out:account:a-home",
            "state:insight:project:p-web:x",
        ]
    );
    assert_eq!(listed.total(&ScreenFilter::default()).unwrap(), 6);
    let counts = listed.counts().unwrap();
    assert_eq!(
        (counts.short, counts.mid, counts.long, counts.away),
        (4, 1, 1, 1)
    );
    assert_eq!(
        counts.sort("pattern"),
        3,
        "two patterns and the observed record"
    );
    assert_eq!(counts.sort("note"), 1);
    assert_eq!(counts.sort("state"), 1, "the fact");
    assert_eq!(counts.sort("reflection"), 1, "what the model wrote");
    let item = listed
        .item("state:insight:project:p-web:x")
        .unwrap()
        .unwrap();
    assert_eq!(item.sort.as_deref(), Some("reflection"));
    assert_eq!(item.subject.as_deref(), Some("project:p-web"));
    assert!(
        listed.item("account:a-work").unwrap().is_none(),
        "an entity is no row"
    );
    assert_eq!(
        listed
            .item("memory:n1")
            .unwrap()
            .unwrap()
            .subject
            .as_deref(),
        Some("user:me"),
        "the user's own words are about them"
    );
}

/// A page is grouped by subject, newest use first in each; the cursor
/// never repeats or skips a row.
#[test]
fn a_page_is_grouped_by_subject_and_the_cursor_never_repeats_a_row() {
    let storage = seeded();
    let listing = listing();
    let screen = storage.memory_screen();
    let listed = screen.listed(&listing);
    let all = listed.page(&ScreenFilter::default(), None, 50).unwrap();
    let subjects: Vec<&str> = all.iter().map(|r| r.subject.as_deref().unwrap()).collect();
    let mut grouped = subjects.clone();
    grouped.sort_unstable();
    assert_eq!(subjects, grouped, "one run per subject");
    let mut seen = Vec::new();
    let mut after: Option<(String, i64, i64)> = None;
    loop {
        let page = listed
            .page(
                &ScreenFilter::default(),
                after.as_ref().map(|(s, r, i)| (s.as_str(), *r, *i)),
                2,
            )
            .unwrap();
        let Some(last) = page.last() else { break };
        after = Some((last.subject.clone().unwrap(), last.rank(), last.id));
        seen.extend(page.iter().map(|r| r.key.clone()));
    }
    assert_eq!(seen, keys(&all));
}

/// Filters: tier, put away, sort, the reflection code, subject; words are
/// found in the subject's name, the event's sentence and a label, every
/// word, and `%` or `_` are plain letters.
#[test]
fn filters_by_tier_sort_subject_and_words() {
    let storage = seeded();
    let listing = listing();
    let screen = storage.memory_screen();
    let listed = screen.listed(&listing);
    let find = |filter: ScreenFilter<'_>| {
        let mut k: Vec<String> = listed
            .page(&filter, None, 50)
            .unwrap()
            .into_iter()
            .map(|r| r.key)
            .collect();
        k.sort_unstable();
        k
    };
    assert_eq!(
        find(ScreenFilter {
            tier: Some(ScreenTier::Away),
            ..ScreenFilter::default()
        }),
        ["memory:away"]
    );
    assert_eq!(
        find(ScreenFilter {
            tier: Some(ScreenTier::Mid),
            ..ScreenFilter::default()
        }),
        ["memory:o1"]
    );
    assert_eq!(
        find(ScreenFilter {
            sort: Some("reflection"),
            ..ScreenFilter::default()
        }),
        ["state:insight:project:p-web:x"]
    );
    assert_eq!(
        find(ScreenFilter {
            subject: Some("account:a-home"),
            ..ScreenFilter::default()
        }),
        ["pattern:signed_out:account:a-home"]
    );
    let words = |w: &'static str| {
        find(ScreenFilter {
            words: Some(w),
            ..ScreenFilter::default()
        })
    };
    assert_eq!(words("work LIMIT"), ["pattern:limit_hit:account:a-work"]);
    assert_eq!(words("BUILD waits"), ["fact:x"]);
    assert_eq!(words("fridays"), ["state:insight:project:p-web:x"]);
    assert!(words("work fridays").is_empty(), "every word");
    assert!(words("%").is_empty());
    assert!(words("_").is_empty());
}

/// The subjects side list: most rows first, paged by its cursor.
#[test]
fn subjects_are_counted_most_first_and_paged() {
    let storage = seeded();
    let listing = listing();
    let screen = storage.memory_screen();
    let listed = screen.listed(&listing);
    let all = listed.subjects(&ScreenFilter::default(), None, 50).unwrap();
    assert_eq!(
        all[0],
        SubjectRow {
            key: "user:me".into(),
            rows: 3
        }
    );
    assert_eq!(all.len(), 4);
    assert_eq!(listed.subject_count(&ScreenFilter::default()).unwrap(), 4);
    let first = listed.subjects(&ScreenFilter::default(), None, 2).unwrap();
    let last = first.last().unwrap();
    let rest = listed
        .subjects(&ScreenFilter::default(), Some((last.rows, &last.key)), 10)
        .unwrap();
    let mut both: Vec<SubjectRow> = first.into_iter().chain(rest).collect();
    assert_eq!(both.len(), 4);
    both.dedup();
    assert_eq!(both, all);
}

/// Names and links are read in one go per page.
#[test]
fn entities_and_their_links_are_read_in_one_go() {
    let storage = seeded();
    let screen = storage.memory_screen();
    let named = screen
        .entities(&["account:a-work", "project:p-web", "account:gone"])
        .unwrap();
    assert_eq!(named.len(), 2);
    assert!(
        named
            .iter()
            .any(|e| e.props["name"] == "Work" && e.kind == "account")
    );
    storage
        .conn
        .execute(
            "INSERT INTO gyrus_links (src, dst, kind, created) SELECT s.id, d.id, 'involves', 1
             FROM gyrus_nodes s, gyrus_nodes d
             WHERE s.key = 'pattern:limit_hit:account:a-work' AND d.key = 'account:a-work'",
            [],
        )
        .unwrap();
    let links = screen
        .linked_from(&["pattern:limit_hit:account:a-work"], &["involves"], 4)
        .unwrap();
    assert_eq!(
        links,
        [(
            "pattern:limit_hit:account:a-work".to_owned(),
            "account:a-work".to_owned()
        )]
    );
    assert_eq!(
        screen.record_nodes(&["account", "project"]).unwrap().len(),
        2
    );
    assert_eq!(screen.count_kinds(&["account"]).unwrap(), 3, "named or not");
    let work = named.iter().find(|e| e.key == "account:a-work").unwrap();
    let id: i64 = storage
        .conn
        .query_row(
            "SELECT id FROM gyrus_nodes WHERE key = 'account:a-work'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    let by_id = screen.items_by_id(&[id, 999_999]).unwrap();
    assert_eq!(by_id.len(), 1);
    assert_eq!(by_id[0].key, work.key);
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
    for (key, away) in [
        ("memory:old", NOW - HOUR - 5),
        ("memory:new", NOW - HOUR / 2),
    ] {
        Node {
            props: serde_json::json!({ "record": "note" }),
            archived_at: Some(away),
            ..Node::new("memory", key, NOW - 9 * HOUR)
        }
        .put(&storage);
    }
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
    assert_eq!(all[0].reflected, None);
    // What the middle pass put away: after the pass before it, up to its end.
    let listing = listing();
    let (rows, n) = screen
        .listed(&listing)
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

/// Bot memory v2's upkeep: a pass that only rolled events up, or whose
/// reflections kept an insight, changed something; its reflections are
/// the `memory.reflected` event logged right after it.
#[test]
fn a_pass_that_moved_items_or_kept_an_insight_changed_something() {
    let storage = Storage::open_in_memory().unwrap();
    let log = storage.ai_log();
    let event = |at: i64, verb: &'static str, payload: serde_json::Value| {
        let mut e = NewEvent::new(at, Stream::Memory, verb, Actor::App);
        e.payload = payload;
        log.append(&e, None).unwrap()
    };
    event(
        NOW - 3 * HOUR,
        "maintained",
        serde_json::json!({ "world": { "promoted": 0 } }),
    );
    event(
        NOW - 2 * HOUR,
        "maintained",
        serde_json::json!({ "world": { "rolled_up": 2, "moved": [{ "key": "event:x", "verb": "rolled_up" }] } }),
    );
    event(NOW - HOUR, "maintained", serde_json::json!({ "world": {} }));
    event(
        NOW - HOUR + 5,
        "reflected",
        serde_json::json!({ "kept": ["state:insight:x"], "dropped": 1, "failed": 0 }),
    );
    let screen = storage.memory_screen();
    let changed = screen.passes(None, true, 20).unwrap();
    assert_eq!(changed.len(), 2, "{changed:?}");
    assert_eq!(changed[0].reflected.as_ref().unwrap()["dropped"], 1);
    assert_eq!(changed[1].payload["world"]["rolled_up"], 2);
    assert_eq!(screen.pass_count(true).unwrap(), 2);
}

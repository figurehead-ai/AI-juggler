#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]

use super::*;
use crate::storage::memory::world as w;
use gyrus::{Batch, Graph, KindSpec, Label, LinkSpec, NewLink, NewNode, Pack};

fn pack() -> Pack {
    Pack::builder()
        .kind(KindSpec::new("memory"))
        .kind(KindSpec::new("session").not_searchable())
        .kind(KindSpec::new("turn_summary").not_searchable())
        .kind(KindSpec::new("topic").not_searchable())
        .link(LinkSpec::new("about", &["memory"], &["session"]))
        .link(LinkSpec::new("part_of", &["turn_summary"], &["topic"]))
        .build()
        .unwrap()
}

fn graph(storage: &Storage) -> Graph {
    let graph = Graph::new(pack());
    graph.build(&storage.conn).unwrap();
    graph
}

fn world_writer() -> KindWriter {
    Writers::for_tests().world
}

fn sessions(n: usize) -> Batch {
    let mut b = Batch::new();
    for i in 0..n {
        b.node(NewNode::new(
            "session",
            &format!("session:s{i}"),
            Label::none(),
            NOW,
        ));
    }
    b
}

fn generation(storage: &Storage) -> i64 {
    gyrus::store::generation(&storage.conn).unwrap()
}

#[test]
fn v56_holds_the_world_model_tables() {
    let storage = installed_storage();
    assert!(w::installed(&storage.conn).unwrap());
    // V57 (AJ-E2027's schedules) follows.
    assert!(Storage::schema_version() >= 56);
    assert_eq!(Storage::migrations()[55], gyrus::SCHEMA_V1);
    // V63: the memory score's columns (0.5.7).
    assert_eq!(Storage::migrations()[62], gyrus::SCHEMA_V2);
    let scored: bool = storage
        .conn
        .query_row(
            "SELECT COUNT(*) = 5 FROM pragma_table_info('gyrus_nodes')
             WHERE name IN ('importance', 'intensity', 'valence', 'matters', 'rated')",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(scored);
}

/// Every world write passes the gate: the writer, the pack, no secrets;
/// a refusal writes nothing but its log event, which names no words.
#[test]
fn the_world_gate_refuses_and_logs_without_the_words() {
    let storage = installed_storage();
    let graph = graph(&storage);
    let store = storage.memory();
    let before = generation(&storage);
    let watches = Writers::for_tests().watches;
    let refused = |result: Result<w::WorldWritten, MemoryError>| match result {
        Err(MemoryError::Refused(why)) => why,
        other => panic!("not refused: {other:?}"),
    };
    assert_eq!(
        refused(store.write_world(&watches, &Secrets, &graph, &sessions(1), NOW)),
        Refusal::WrongWriter
    );
    let mut planet = Batch::new();
    planet.node(NewNode::new("planet", "planet:x", Label::none(), NOW));
    assert_eq!(
        refused(store.write_world(&world_writer(), &Secrets, &graph, &planet, NOW)),
        Refusal::World(gyrus::Refusal::UndeclaredKind)
    );
    let mut secret = Batch::new();
    secret.node(NewNode::new(
        "memory",
        "memory:x",
        Label::Trusted("my key is sk-qzxsecretcanary".into()),
        NOW,
    ));
    assert_eq!(
        refused(store.write_world(&world_writer(), &Secrets, &graph, &secret, NOW)),
        Refusal::Secret
    );
    // A link to a node that isn't there is refused in the transaction.
    let mut dangling = Batch::new();
    dangling.link(NewLink::new("memory:none", "about", "session:none", "test"));
    assert_eq!(
        refused(store.write_world(&world_writer(), &Secrets, &graph, &dangling, NOW)),
        Refusal::World(gyrus::Refusal::NoSuchNode)
    );
    assert_eq!(
        generation(&storage),
        before,
        "a refused batch wrote something"
    );
    let logged = count(
        &storage,
        "SELECT COUNT(*) FROM ai_log WHERE verb = 'refused' AND payload LIKE '%\"world\"%'",
    );
    assert_eq!(logged, 4);
    assert_eq!(
        count(
            &storage,
            "SELECT COUNT(*) FROM ai_log WHERE payload LIKE '%qzxsecretcanary%'"
        ),
        0
    );
    // 0.5.7: a bad link beside a good node is refused alone; the node is
    // written (one bad op never takes its batch).
    let mut undeclared = sessions(1);
    undeclared.link(NewLink::new("session:s0", "about", "session:s0", "test"));
    assert_eq!(
        store
            .write_world(&world_writer(), &Secrets, &graph, &undeclared, NOW)
            .unwrap(),
        w::WorldWritten {
            accepted: 1,
            refused: 1
        }
    );
    assert_eq!(
        count(
            &storage,
            "SELECT COUNT(*) FROM ai_log WHERE verb = 'refused' AND payload LIKE '%\"world\"%'",
        ),
        5
    );
    // An accepted batch: written, its counts logged, published.
    store
        .write_world(&world_writer(), &Secrets, &graph, &sessions(3), NOW)
        .unwrap();
    assert_eq!(graph.snapshot().unwrap().len(), 3);
    assert!(graph.check(&storage.conn).unwrap());
    assert_eq!(
        count(
            &storage,
            "SELECT COUNT(*) FROM ai_log WHERE verb = 'linked'"
        ),
        2
    );
}

/// A record and its world node commit together (ADR-0038 §1): a batch
/// the world gate refuses takes the record with it.
#[test]
fn a_record_and_its_world_node_commit_together() {
    let storage = installed_storage();
    let graph = graph(&storage);
    let store = storage.memory();
    store
        .write_world(&world_writer(), &Secrets, &graph, &sessions(1), NOW)
        .unwrap();
    let rec = record("note:web", Kind::Note, "web deploys need the staging flag");
    let link = |written: &Remembered| {
        let mut b = Batch::new();
        b.node(NewNode::new(
            "memory",
            &w::memory_key(&written.subject_id),
            Label::none(),
            NOW,
        ))
        .link(NewLink::new(
            &w::memory_key(&written.subject_id),
            "about",
            "session:s0",
            "test",
        ));
        b
    };
    let written = store
        .remember_linked(&all(), &Secrets, &rec, &graph, &link, NOW)
        .unwrap();
    let snap = graph.snapshot().unwrap();
    let node = snap.id_of(&w::memory_key(&written.subject_id)).unwrap();
    assert_eq!(snap.out(node, 0).len(), 1);
    assert!(graph.check(&storage.conn).unwrap());
    // Refused: a link to a session that isn't there; the record isn't kept.
    let other = record("note:docs", Kind::Note, "docs wait on review");
    let bad = |written: &Remembered| {
        let mut b = link(written);
        b.link(NewLink::new(
            &w::memory_key(&written.subject_id),
            "about",
            "session:gone",
            "test",
        ));
        b
    };
    let refused = store.remember_linked(&all(), &Secrets, &other, &graph, &bad, NOW);
    assert!(matches!(
        refused,
        Err(MemoryError::Refused(Refusal::World(
            gyrus::Refusal::NoSuchNode
        )))
    ));
    assert!(store.current("note:docs").unwrap().is_none());
}

/// A forget reaches the world model in the same transaction: the
/// subject's `memory` node and its links go, then the in-memory index.
#[test]
fn forget_reaches_the_world_model() {
    let storage = installed_storage();
    let graph = graph(&storage);
    let store = storage.memory();
    store
        .write_world(&world_writer(), &Secrets, &graph, &sessions(1), NOW)
        .unwrap();
    let rec = record("note:web", Kind::Note, "web deploys need the staging flag");
    let written = store
        .remember_linked(
            &all(),
            &Secrets,
            &rec,
            &graph,
            &|w: &Remembered| {
                let mut b = Batch::new();
                b.node(NewNode {
                    aliases: vec!["staging flag".into()],
                    ..NewNode::new("memory", &w::memory_key(&w.subject_id), Label::none(), NOW)
                })
                .link(NewLink::new(
                    &w::memory_key(&w.subject_id),
                    "about",
                    "session:s0",
                    "t",
                ));
                b
            },
            NOW,
        )
        .unwrap();
    let gone = store
        .forget_with_world("note:web", &Actor::User, NOW, Some(&graph))
        .unwrap();
    assert_eq!(gone.world_nodes, 1);
    let snap = graph.snapshot().unwrap();
    assert!(snap.id_of(&w::memory_key(&written.subject_id)).is_none());
    assert!(!snap.holds_text("staging"));
    assert!(graph.check(&storage.conn).unwrap(), "the index lags SQLite");
    assert_eq!(count(&storage, "SELECT COUNT(*) FROM gyrus_aliases"), 0);
    // Without the graph the index finds itself behind and rebuilds.
    let again = record("note:docs", Kind::Note, "docs wait on review");
    store
        .remember_linked(
            &all(),
            &Secrets,
            &again,
            &graph,
            &|w: &Remembered| {
                let mut b = Batch::new();
                b.node(NewNode::new(
                    "memory",
                    &w::memory_key(&w.subject_id),
                    Label::none(),
                    NOW,
                ));
                b
            },
            NOW,
        )
        .unwrap();
    store.forget("note:docs", &Actor::User, NOW).unwrap();
    assert!(!graph.check(&storage.conn).unwrap());
    assert!(graph.ensure(&storage.conn).unwrap());
    assert_eq!(graph.snapshot().unwrap().len(), 1);
}

/// Clear chat history takes the turns' and topics' world nodes with them;
/// AI Juggler's own copies keep no world model at all.
#[test]
fn clearing_and_own_copies_leave_no_world_nodes() {
    let storage = installed_storage();
    let graph = graph(&storage);
    let mut b = sessions(1);
    b.node(NewNode::new(
        "topic",
        &w::topic_key("c1"),
        Label::none(),
        NOW,
    ))
    .node(NewNode::new(
        "turn_summary",
        &w::turn_key("t1"),
        Label::none(),
        NOW,
    ))
    .link(NewLink::new(
        &w::turn_key("t1"),
        "part_of",
        &w::topic_key("c1"),
        "t",
    ));
    storage
        .memory()
        .write_world(&world_writer(), &Secrets, &graph, &b, NOW)
        .unwrap();
    storage.chat().clear().unwrap();
    assert_eq!(count(&storage, "SELECT COUNT(*) FROM gyrus_nodes"), 1);
    assert_eq!(count(&storage, "SELECT COUNT(*) FROM gyrus_links"), 0);
    scrub_snapshot(&storage.conn, Destination::OwnCopy).unwrap();
    assert_eq!(count(&storage, "SELECT COUNT(*) FROM gyrus_nodes"), 0);
}

/// 0.5.7: an entity's key is made in one place. A code stays as it was
/// (every node stored before keeps its key); a Claude Desktop app's id
/// (its folder, with a space) and a path too long for a key are hashed,
/// always the same, and read back by `entity_matches`.
#[test]
fn entity_keys_take_any_id_and_keep_plain_ones() {
    assert_eq!(w::entity_key("session", "s-1"), "session:s-1");
    assert_eq!(
        w::entity_key("session", "conversation:claude-code-1:c-9"),
        "session:conversation:claude-code-1:c-9"
    );
    let desktop = "app:claude-app:/Volumes/Fixture/Library/Application Support/Claude";
    let key = w::entity_key("app", desktop);
    assert!(gyrus::key_like(&key), "{key}");
    assert!(
        key.starts_with("app:~") && key.len() == "app:~".len() + 32,
        "{key}"
    );
    assert_eq!(key, w::entity_key("app", desktop), "not stable");
    assert_ne!(key, w::entity_key("app", &format!("{desktop}2")));
    assert!(w::entity_matches("app", desktop, &key));
    assert!(!w::entity_matches("app", "cli:claude-code-1", &key));
    assert!(!w::entity_matches("project", desktop, &key));
    assert_eq!(
        w::entity_props("app", desktop),
        serde_json::json!({ "id": desktop })
    );
    assert_eq!(w::entity_props("session", "s-1"), serde_json::json!({}));
    let long = format!("cli:{}", "a".repeat(300));
    assert!(gyrus::key_like(&w::entity_key("app", &long)));
    assert!(w::entity_matches(
        "app",
        &long,
        &w::entity_key("app", &long)
    ));
    // An id that looks hashed is hashed too, so the two never meet.
    assert!(w::entity_key("session", "~abc").starts_with("session:~"));
    assert_ne!(w::entity_key("session", "~abc"), "session:~abc");
    assert!(w::entity_key("session", "").starts_with("session:~"));
}

/// 0.5.7: a bad write is refused alone. A batch with a node whose key
/// gyrus can't take, a link to it, and a link to a node that isn't there
/// stores every other write; the refusals are logged by reason with their
/// counts, never the words.
#[test]
fn one_bad_write_never_takes_its_batch() {
    let storage = installed_storage();
    let graph = graph(&storage);
    let store = storage.memory();
    let mut b = sessions(3);
    b.node(NewNode::new(
        "session",
        "session:has a space",
        Label::none(),
        NOW,
    ))
    .node(NewNode::new("memory", "memory:m1", Label::none(), NOW))
    .link(NewLink::new("memory:m1", "about", "session:s1", "test"))
    .link(NewLink::new(
        "memory:m1",
        "about",
        "session:has a space",
        "test",
    ))
    .link(NewLink::new(
        "memory:m1",
        "about",
        "session:nowhere",
        "test",
    ));
    let written = store
        .write_world(&world_writer(), &Secrets, &graph, &b, NOW)
        .unwrap();
    assert_eq!(
        written,
        w::WorldWritten {
            accepted: 5,
            refused: 3
        }
    );
    assert_eq!(graph.snapshot().unwrap().len(), 4);
    assert!(graph.check(&storage.conn).unwrap(), "the index fell behind");
    assert_eq!(count(&storage, "SELECT COUNT(*) FROM gyrus_links"), 1);
    assert_eq!(
        count(
            &storage,
            "SELECT COUNT(*) FROM ai_log WHERE verb = 'refused' AND payload LIKE '%\"ops\"%'"
        ),
        2,
        "one event per reason: the key and the missing node"
    );
    assert_eq!(
        count(
            &storage,
            "SELECT COUNT(*) FROM ai_log WHERE payload LIKE '%has a space%'"
        ),
        0
    );
    // Nothing that can be stored: the batch is refused, by its first reason.
    let mut bad = Batch::new();
    bad.node(NewNode::new("session", "session:a b", Label::none(), NOW));
    assert!(matches!(
        store.write_world(&world_writer(), &Secrets, &graph, &bad, NOW),
        Err(MemoryError::Refused(Refusal::World(gyrus::Refusal::Key)))
    ));
}

/// V64, the one-off repair: on a database a development build (37d100491)
/// upkept, each outcome node is put back (no intensity, its own time, its
/// tier kept) and its rating cleared, and the outcomes' cursor rewound;
/// what the user stated and every node without either are untouched. On
/// a release's database (none anywhere) it changes nothing.
#[test]
fn v64_puts_back_what_a_development_build_marked_fresh() {
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    for sql in &Storage::migrations()[..63] {
        conn.execute_batch(sql).unwrap();
    }
    assert_eq!(Storage::migrations()[63], w::V64);
    let node = |key: &str, authority: &str, intensity: f64, rated: Option<i64>| {
        conn.execute(
            "INSERT INTO gyrus_nodes (kind, key, label, tier, authority, as_of, created,
                 last_used, intensity, valence, importance, matters, rated)
             VALUES ('session', ?1, '', 'long', ?2, 9000, 100, 150, ?3, -1,
                 CASE WHEN ?4 IS NULL THEN NULL ELSE 1.0 END,
                 CASE WHEN ?4 IS NULL THEN '' ELSE 'critical' END, ?4)",
            rusqlite::params![key, authority, intensity, rated],
        )
        .unwrap();
    };
    node("session:marked", "app", 0.9, Some(8000));
    node("session:plain", "app", 0.0, None);
    node("session:said", "user", 0.9, Some(8000));
    conn.execute(
        "INSERT INTO app_settings (key, value) VALUES ('world.outcomes_after', '76'), ('other', 'x')",
        [],
    )
    .unwrap();
    conn.execute_batch(w::V64).unwrap();
    type Row = (f64, i64, i64, String, Option<f64>, String, Option<i64>);
    let row = |key: &str| -> Row {
        conn.query_row(
            "SELECT intensity, valence, as_of, tier, importance, matters, rated
             FROM gyrus_nodes WHERE key = ?1",
            [key],
            |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                ))
            },
        )
        .unwrap()
    };
    let long = "long".to_owned();
    assert_eq!(
        row("session:marked"),
        (0.0, 0, 150, long.clone(), None, String::new(), None)
    );
    assert_eq!(
        row("session:plain"),
        (0.0, -1, 9000, long.clone(), None, String::new(), None)
    );
    assert_eq!(
        row("session:said"),
        (
            0.9,
            -1,
            9000,
            long,
            Some(1.0),
            "critical".to_owned(),
            Some(8000)
        )
    );
    let settings: Vec<String> = conn
        .prepare("SELECT key FROM app_settings ORDER BY key")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(
        settings,
        vec!["other"],
        "the cursor is rewound, nothing else"
    );
}

/// The Memory screen lists an entity only while the score keeps it for an
/// outcome: the line its SQL spells is the score's engrain line.
#[test]
fn the_memory_screen_lists_an_entity_at_the_engrain_line() {
    assert!(
        (crate::storage::memory::screen::OUTCOME_LINE - gyrus::score::ENGRAIN_MID).abs()
            < f32::EPSILON
    );
    let storage = installed_storage();
    let node = |key: &str, kind: &str, intensity: f64| {
        storage
            .conn
            .execute(
                "INSERT INTO gyrus_nodes (kind, key, label, tier, authority, as_of, created, intensity)
                 VALUES (?1, ?2, '', 'long', 'app', 10, 10, ?3)",
                rusqlite::params![kind, key, intensity],
            )
            .unwrap();
    };
    node("account:a-hard", "account", 0.8);
    node("account:a-line", "account", 0.45);
    node("account:a-slight", "account", 0.3);
    node("session:s-none", "session", 0.0);
    let screen = storage.memory_screen();
    let filter = crate::storage::memory::screen::ScreenFilter::default();
    let keys: Vec<String> = screen
        .page(&filter, None, 50)
        .unwrap()
        .into_iter()
        .map(|r| r.key)
        .collect();
    assert_eq!(keys.len(), 2, "{keys:?}");
    assert!(
        keys.contains(&"account:a-hard".to_owned()) && keys.contains(&"account:a-line".to_owned())
    );
    assert_eq!(screen.counts().unwrap().facts, 2);
}

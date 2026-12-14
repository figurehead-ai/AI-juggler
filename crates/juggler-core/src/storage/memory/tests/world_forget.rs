#![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

use super::*;
use crate::storage::memory::world as w;
use gyrus::{Authority as G, Batch, Graph, KindSpec, Label, LinkSpec, NewLink, NewNode, Pack};

const SORTS: [&str; 3] = ["event", "pattern", "state"];

fn pack() -> Pack {
    let mut b = Pack::builder()
        .kind(KindSpec::new("session").not_searchable())
        .kind(KindSpec::new("memory"));
    for kind in SORTS {
        b = b.kind(KindSpec::new(kind));
    }
    b.link(LinkSpec::new("involves", &SORTS, &["session"]))
        .link(LinkSpec::new("instance_of", &["event"], &["pattern"]))
        .link(LinkSpec::new("derived_from", &["state"], &["pattern"]))
        .link(LinkSpec::new("about", &["memory"], &["session"]))
        .build()
        .unwrap()
}

fn node(kind: &str, key: &str, authority: G, props: serde_json::Value) -> NewNode {
    NewNode {
        authority,
        props,
        ..NewNode::new(kind, key, Label::none(), NOW)
    }
}

const PATTERN: &str = "pattern:limit_hit:session:s0";
const EVENT: &str = "event:limit_hit:2026-12-14:session:s0";
const INSIGHT: &str = "state:insight:session:s0:runs-out";
const STATED: &str = "state:name_is:session:s0:web";
const OTHER: &str = "pattern:action_observed:session:s1";

/// Two sessions; about s0 a pattern with its event, Bot's reflection on
/// it and a fact the user stated; about s1 a pattern learning recorded.
fn world(storage: &Storage) -> Graph {
    let graph = Graph::new(pack());
    graph.build(&storage.conn).unwrap();
    let subject = |s: &str, extra: serde_json::Value| {
        let mut v = serde_json::json!({ "subject": s });
        v.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        v
    };
    let mut b = Batch::new();
    b.node(NewNode::new("session", "session:s0", Label::none(), NOW))
        .node(NewNode::new("session", "session:s1", Label::none(), NOW))
        .node(node(
            "pattern",
            PATTERN,
            G::App,
            subject("session:s0", serde_json::json!({ "event": "limit_hit" })),
        ))
        .node(node(
            "event",
            EVENT,
            G::App,
            subject("session:s0", serde_json::json!({ "event": "limit_hit" })),
        ))
        .node(node(
            "state",
            INSIGHT,
            G::Model,
            subject(
                "session:s1",
                serde_json::json!({ "predicate": "insight", "object": "qzxwvinsight" }),
            ),
        ))
        .node(node(
            "state",
            STATED,
            G::User,
            subject(
                "session:s0",
                serde_json::json!({ "predicate": "name_is", "object": "web" }),
            ),
        ))
        .node(node(
            "pattern",
            OTHER,
            G::App,
            subject(
                "session:s1",
                serde_json::json!({ "event": "action_observed" }),
            ),
        ))
        .link(NewLink::new(EVENT, "instance_of", PATTERN, "t"))
        .link(NewLink::new(EVENT, "involves", "session:s0", "t"))
        .link(NewLink::new(PATTERN, "involves", "session:s0", "t"))
        .link(NewLink::new(INSIGHT, "derived_from", PATTERN, "t"));
    storage
        .memory()
        .write_world(&Writers::for_tests().world, &Secrets, &graph, &b, NOW)
        .unwrap();
    graph
}

fn has(storage: &Storage, key: &str) -> bool {
    count(
        storage,
        &format!("SELECT COUNT(*) FROM gyrus_nodes WHERE key = '{key}'"),
    ) == 1
}

/// Forgetting an entity takes its Events and Patterns, the reflection
/// resting on them, and (only when the user forgets) what the user
/// stated; the other entity's memories stay; each forgotten node leaves a
/// tombstone, so restoring an older copy drops it again.
#[test]
fn forgetting_an_entity_takes_its_memories_and_tombstones_them() {
    let storage = installed_storage();
    let graph = world(&storage);
    let store = storage.memory();
    let about = WorldForget {
        about: &["session:s0"],
        ..WorldForget::default()
    };
    let gone = store
        .forget_world(&about, &Actor::App, NOW, Some(&graph))
        .unwrap();
    assert_eq!((gone.nodes, gone.kept_stated), (3, 1), "{gone:?}");
    for key in [PATTERN, EVENT, INSIGHT] {
        assert!(!has(&storage, key), "{key} is still there");
        assert!(graph.snapshot().unwrap().id_of(key).is_none());
    }
    assert!(
        has(&storage, STATED),
        "only the user forgets what they said"
    );
    assert!(has(&storage, OTHER) && has(&storage, "session:s0"));
    let gone = store
        .forget_world(&about, &Actor::User, NOW, Some(&graph))
        .unwrap();
    assert_eq!(gone.nodes, 1);
    assert!(!has(&storage, STATED));
    assert!(gone.wal_folded);
    // A copy made before the forget, restored: its tombstones drop it.
    store
        .write_world(
            &Writers::for_tests().world,
            &Secrets,
            &graph,
            Batch::new().node(node(
                "pattern",
                PATTERN,
                G::App,
                serde_json::json!({ "subject": "session:s0" }),
            )),
            NOW,
        )
        .unwrap();
    assert!(has(&storage, PATTERN));
    super::super::backup::after_restore(&storage.conn, "main").unwrap();
    assert!(!has(&storage, PATTERN), "the tombstone didn't reach it");
}

/// Forget what Bot learned: every reflection Bot wrote, and the Events and
/// Patterns of the event kinds the app names; nothing the user stated.
#[test]
fn forgetting_what_bot_learned_takes_model_and_learned_memories() {
    let storage = installed_storage();
    let graph = world(&storage);
    let gone = storage
        .memory()
        .forget_world(
            &WorldForget {
                model: true,
                events: &["action_observed"],
                ..WorldForget::default()
            },
            &Actor::User,
            NOW,
            Some(&graph),
        )
        .unwrap();
    assert_eq!(gone.nodes, 2);
    assert!(!has(&storage, INSIGHT) && !has(&storage, OTHER));
    assert!(has(&storage, PATTERN) && has(&storage, EVENT) && has(&storage, STATED));
    assert!(!graph.snapshot().unwrap().holds_text("qzxwvinsight"));
    // By key: a Pattern takes its dated events with it.
    let gone = storage
        .memory()
        .forget_world(
            &WorldForget {
                keys: &[PATTERN],
                ..WorldForget::default()
            },
            &Actor::User,
            NOW,
            Some(&graph),
        )
        .unwrap();
    assert_eq!(gone.nodes, 2);
    assert!(!has(&storage, EVENT));
}

/// Recall by entity reads the world model's `about` links once a record
/// has its node, and `memory_entities` only for one it doesn't hold yet.
#[test]
fn recall_by_entity_goes_through_the_world_model() {
    let storage = installed_storage();
    let graph = world(&storage);
    let store = storage.memory();
    // Linked: its node is `about` session s0, its own rows name s9.
    let mut linked = record("note:linked", Kind::Note, "kept for the release");
    linked.entities = vec![session("s9")];
    store
        .remember_linked(
            &all(),
            &Secrets,
            &linked,
            &graph,
            &|r: &Remembered| {
                let key = w::memory_key(&r.subject_id);
                let mut b = Batch::new();
                b.node(NewNode::new("memory", &key, Label::none(), NOW))
                    .link(NewLink::new(&key, "about", "session:s0", "t"));
                b
            },
            NOW,
        )
        .unwrap();
    // Not linked yet: only its own rows name s0.
    let mut waiting = record("note:waiting", Kind::Note, "not in the graph yet");
    waiting.entities = vec![session("s0")];
    store.remember(&all(), &Secrets, &waiting, NOW).unwrap();
    let recall = |id: &str| {
        let entities = [session(id)];
        KeywordRetriever
            .recall(
                &store,
                &RecallQuery {
                    text: "",
                    entities: &entities,
                    scopes: &[Scope::Global],
                    kinds: &[Kind::Note],
                    min_authority: Authority::Model,
                    limit: 10,
                },
                NOW,
            )
            .unwrap()
            .into_iter()
            .map(|r| r.fact_key)
            .collect::<Vec<_>>()
    };
    let mut s0 = recall("s0");
    s0.sort();
    assert_eq!(s0, ["note:linked", "note:waiting"]);
    assert!(
        recall("s9").is_empty(),
        "a linked record is recalled by its links, not its rows"
    );
}

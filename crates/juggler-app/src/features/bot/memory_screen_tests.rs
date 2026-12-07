#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use std::sync::Arc;

use juggler_core::storage::memory::{Actor, NewEvent, Stream};

use super::*;
use crate::features::bot::dream_log;
use crate::features::bot::dto::{BotRowInfo, BotRowKind, BotState};
use crate::features::bot::memory_map::{self, Namer};
use crate::features::bot::world::World;
use crate::features::bot::world::tests_support::row;
use crate::state::AppState;

use crate::test_support::temp_state as state;

/// The world's clock: 2026-11-19, noon UTC.
const NOW: i64 = 1_795_521_600_000;

/// Generic names only.
fn world() -> World {
    World {
        now_ms: NOW,
        sessions: vec![BotRowInfo {
            id: "s-web".into(),
            project: Some("shop".into()),
            project_id: Some("p-shop".into()),
            ..row(BotRowKind::Session, "web", Some(BotState::Working))
        }],
        ..World::default()
    }
}

fn remember(state: &Arc<AppState>, words: &str) {
    super::super::memory::remember(state, &world(), words, "turn-1")
        .unwrap()
        .unwrap();
}

fn first_page(state: &Arc<AppState>, tier: Option<&str>) -> Page<BotMemoryItemInfo> {
    let storage = state.storage.lock().unwrap();
    let filter = filter_of(tier, None, None).unwrap();
    page(&storage, &filter, &PageRequest::first(PAGE), None).unwrap()
}

/// What the user told Bot is listed with its tier and its words, counted
/// in its tile, and opens with why it's kept and what it's about.
#[test]
fn a_told_memory_is_listed_counted_and_opened() {
    let (_dir, state) = state();
    remember(&state, "call web the payments agent");
    remember(&state, "the release goes out on fridays");
    let summary = summary(&state.storage.lock().unwrap()).unwrap();
    assert_eq!((summary.told, summary.long, summary.short), (2, 2, 0));
    let listed = first_page(&state, None);
    assert_eq!(listed.total, Some(2));
    let alias = listed
        .items
        .iter()
        .find(|i| i.text == "the payments agent")
        .unwrap();
    assert_eq!(
        (alias.source.as_str(), alias.tier.as_str()),
        ("told", "long")
    );
    assert_eq!(alias.memory.as_ref().unwrap().slot, "alias");
    assert!(first_page(&state, Some("short")).items.is_empty());
    // Opened: why, how it moves, and its one step out.
    let storage = state.storage.lock().unwrap();
    // A door from the conversation names the memory by its own key.
    let own = &alias.memory.as_ref().unwrap().key;
    assert_eq!(node_key(&storage, own), alias.key);
    assert_eq!(node_key(&storage, &alias.key), alias.key);
    let graph = state.world.graph().unwrap();
    let snap = state.world.ready(&state, &storage).unwrap();
    let world = world();
    let namer = Namer {
        storage: &storage,
        world: Some(&world),
    };
    let reader = storage.world();
    let labels = |ids: &[gyrus::NodeId]| reader.labels(ids).unwrap_or_default();
    let map = memory_map::around(&snap, graph.pack(), &namer, &labels, &alias.key, 1, 6);
    assert_eq!(map.nodes[0].key, alias.key);
    let web = map.nodes.iter().find(|n| n.key == "session:s-web").unwrap();
    assert_eq!((web.name.as_str(), web.hop, web.item), ("web", 1, false));
    assert_eq!(map.edges[0].words, "about");
    let opened = detail(&storage, Some(graph.pack()), &alias.key, map, None)
        .unwrap()
        .unwrap();
    assert!(opened.why_kept.starts_with("You asked Bot to remember it"));
    assert!(opened.moves.contains("Permanent"), "{}", opened.moves);
    assert!(opened.versions.is_empty());
    // A filter this screen doesn't have is refused, not read as "all".
    assert!(filter_of(Some("forever"), None, None).is_err());
    assert!(filter_of(None, Some("rumours"), None).is_err());
}

/// The map never reads past its bounds: the steps, the links per node
/// per step and the nodes are capped, and what's left out is counted.
#[test]
fn the_map_is_bounded_and_counts_what_it_leaves_out() {
    let (_dir, state) = state();
    let storage = state.storage.lock().unwrap();
    let mut batch = gyrus::Batch::new();
    batch.node(gyrus::NewNode::new(
        "project",
        "project:hub",
        gyrus::Label::none(),
        NOW,
    ));
    for n in 0..40 {
        let key = format!("session:s{n}");
        batch
            .node(gyrus::NewNode::new(
                "session",
                &key,
                gyrus::Label::none(),
                NOW,
            ))
            .link(gyrus::NewLink::new(&key, "part_of", "project:hub", "test"));
    }
    state.world.write(&state, &storage, &batch, NOW).unwrap();
    let graph = state.world.graph().unwrap();
    let snap = state.world.ready(&state, &storage).unwrap();
    let namer = Namer {
        storage: &storage,
        world: None,
    };
    let labels = |_: &[gyrus::NodeId]| std::collections::HashMap::new();
    let map = memory_map::around(&snap, graph.pack(), &namer, &labels, "project:hub", 9, 99);
    // One step out at most 12 of its 40 sessions; a session's only link
    // is the hub, so further steps add nothing.
    assert_eq!(map.nodes.len(), 1 + memory_map::PER_HOP_MAX as usize);
    assert_eq!(map.nodes[0].more, 40 - memory_map::PER_HOP_MAX);
    assert_eq!(map.nodes[1].name, "A session");
    let unknown = memory_map::around(&snap, graph.pack(), &namer, &labels, "session:nope", 2, 6);
    assert!(unknown.nodes.is_empty());
}

/// The upkeep log lists each pass newest first with its counts, and the
/// items it put away by their own put-away time.
#[test]
fn the_upkeep_log_links_what_a_pass_put_away() {
    let (_dir, state) = state();
    remember(&state, "the release goes out on fridays");
    let told = first_page(&state, None).items[0].key.clone();
    let storage = state.storage.lock().unwrap();
    let log = storage.ai_log();
    let pass = |at: i64, archived: u32| {
        let mut event = NewEvent::new(at, Stream::Memory, "maintained", Actor::App);
        event.payload = serde_json::json!({ "world": { "archived": archived, "stopped": false } });
        log.append(&event, None).unwrap();
    };
    // What the user told Bot is never put away (D-174); something Bot
    // noticed is.
    let mut refused = gyrus::Batch::new();
    refused.op(gyrus::Op::Archive { key: told });
    assert!(state.world.write(&state, &storage, &refused, NOW).is_err());
    let key = "behaviour:b-1".to_owned();
    let mut noticed = gyrus::Batch::new();
    noticed.node(gyrus::NewNode {
        authority: gyrus::Authority::App,
        ..gyrus::NewNode::new(
            "behaviour",
            &key,
            gyrus::Label::Trusted("You open shop first".into()),
            NOW - 10,
        )
    });
    state
        .world
        .write(&state, &storage, &noticed, NOW - 10)
        .unwrap();
    pass(NOW - 10, 0);
    let mut away = gyrus::Batch::new();
    away.op(gyrus::Op::Archive { key: key.clone() });
    state.world.write(&state, &storage, &away, NOW).unwrap();
    pass(NOW + 10, 1);
    let all = dream_log::page(&storage, false, &PageRequest::first(20)).unwrap();
    assert_eq!(all.total, Some(2));
    assert_eq!(all.items[0].archived, 1);
    assert_eq!(all.items[0].put_away[0].key, key);
    assert_eq!(all.items[0].put_away[0].away_ms, Some(NOW));
    assert!(all.items[1].put_away.is_empty());
    let changed = dream_log::page(&storage, true, &PageRequest::first(20)).unwrap();
    assert_eq!(changed.items.len(), 1);
    // Put away: out of the tiers' counts, in its own.
    let counts = summary(&storage).unwrap();
    assert_eq!((counts.long, counts.away), (1, 1));
}

/// Forget everything forgets what the user told Bot and what it noticed,
/// with their world nodes (the counts drop at once); watches stay.
#[test]
fn forget_everything_empties_the_tiles() {
    let (_dir, state) = state();
    remember(&state, "call web the payments agent");
    remember(&state, "shop matters most");
    let done = forget_everything(&state).unwrap();
    assert_eq!(done.told, 2);
    let storage = state.storage.lock().unwrap();
    let counts = summary(&storage).unwrap();
    assert_eq!((counts.told, counts.long), (0, 0));
}

/// 0.5.7, the memory score: the list says first why an item is kept
/// (`important`, `failed hard`), and the opened item gives the model's
/// rating with its reason and how much slower its outcome makes it fade.
/// What the user told Bot needs no reason: permanent says it all.
#[test]
fn the_list_and_the_item_say_why_the_score_keeps_it() {
    let (_dir, state) = state();
    remember(&state, "the release goes out on fridays");
    let storage = state.storage.lock().unwrap();
    let key = "behaviour:b-limit".to_owned();
    let mut batch = gyrus::Batch::new();
    batch.node(gyrus::NewNode {
        authority: gyrus::Authority::App,
        ..gyrus::NewNode::new(
            "behaviour",
            &key,
            gyrus::Label::Trusted("You run the api agent on the Work account".into()),
            NOW - 10,
        )
    });
    batch.op(gyrus::Op::Reinforce {
        key: key.clone(),
        intensity: 0.8,
        valence: -1,
        at: None,
    });
    batch.op(gyrus::Op::Rate {
        key: key.clone(),
        importance: 0.8,
        reason: "the limit stopped a release".into(),
    });
    state.world.write(&state, &storage, &batch, NOW).unwrap();
    let filter = filter_of(None, None, None).unwrap();
    let listed = page(&storage, &filter, &PageRequest::first(PAGE), None).unwrap();
    let scored = listed.items.iter().find(|i| i.key == key).unwrap();
    assert_eq!(scored.kept, vec!["important", "failed hard"]);
    let told = listed.items.iter().find(|i| i.permanent).unwrap();
    assert!(told.kept.is_empty(), "{:?}", told.kept);
    let graph = state.world.graph().unwrap();
    let opened = detail(
        &storage,
        Some(graph.pack()),
        &key,
        BotMemoryMapInfo::default(),
        None,
    )
    .unwrap()
    .unwrap();
    assert!(
        opened
            .why_kept
            .contains("Bot rates it 8 of 10 for your work: the limit stopped a release."),
        "{}",
        opened.why_kept
    );
    assert!(
        opened
            .why_kept
            .contains("It failed hard, so it fades 2.6\u{d7} slower."),
        "{}",
        opened.why_kept
    );
    let told = detail(
        &storage,
        Some(graph.pack()),
        &told.key,
        BotMemoryMapInfo::default(),
        None,
    )
    .unwrap()
    .unwrap();
    assert!(!told.why_kept.contains("rates"), "{}", told.why_kept);
}

/// 0.5.7: an entity of the user's work is listed while the score keeps it
/// for what happened in it (at the engrain line), named from the records,
/// with why ("failed hard"); one with a slight outcome stays a pointer.
#[test]
fn an_entity_kept_for_an_outcome_is_listed_by_name_with_why() {
    let (_dir, state) = state();
    let storage = state.storage.lock().unwrap();
    let mut batch = gyrus::Batch::new();
    for (key, x) in [("session:s-web", 0.8), ("session:s-calm", 0.3)] {
        batch.node(gyrus::NewNode {
            authority: gyrus::Authority::App,
            ..gyrus::NewNode::new("session", key, gyrus::Label::none(), NOW)
        });
        batch.op(gyrus::Op::Reinforce {
            key: key.to_owned(),
            intensity: x,
            valence: -1,
            at: None,
        });
    }
    state.world.write(&state, &storage, &batch, NOW).unwrap();
    let filter = filter_of(None, None, None).unwrap();
    let world = world();
    let listed = page(&storage, &filter, &PageRequest::first(PAGE), Some(&world)).unwrap();
    assert_eq!(listed.total, Some(1), "only the one kept for its outcome");
    let web = &listed.items[0];
    assert_eq!(web.text, "Session \u{201c}web\u{201d}");
    assert_eq!(
        (web.source.as_str(), web.kept.clone()),
        ("facts", vec!["failed hard".to_owned()])
    );
    assert!(named_live(web));
    // Without the records it is named by kind (never dropped).
    let plain = page(&storage, &filter, &PageRequest::first(PAGE), None).unwrap();
    assert_eq!(plain.items[0].text, "A session");
    let graph = state.world.graph().unwrap();
    let opened = detail(
        &storage,
        Some(graph.pack()),
        "session:s-web",
        BotMemoryMapInfo::default(),
        Some(&world),
    )
    .unwrap()
    .unwrap();
    assert!(
        opened
            .why_kept
            .starts_with("Bot keeps this for what happened in it."),
        "{}",
        opened.why_kept
    );
    assert!(
        opened
            .why_kept
            .contains("It failed hard, so it fades 2.6\u{d7} slower."),
        "{}",
        opened.why_kept
    );
}

/// 0.5.7: the reason names what happened, from the notices behind it:
/// the outcome, how often or when, and the node, in place of the general
/// word; the detail says it too.
#[test]
fn an_entity_kept_for_an_outcome_says_what_happened_in_plain_words() {
    let (_dir, state) = state();
    let storage = state.storage.lock().unwrap();
    let mut batch = gyrus::Batch::new();
    batch.node(gyrus::NewNode {
        authority: gyrus::Authority::App,
        ..gyrus::NewNode::new("session", "session:s-web", gyrus::Label::none(), NOW)
    });
    batch.op(gyrus::Op::Reinforce {
        key: "session:s-web".to_owned(),
        intensity: 0.8,
        valence: -1,
        at: None,
    });
    state.world.write(&state, &storage, &batch, NOW).unwrap();
    let day = 86_400_000;
    for (key, at) in [("failed:1", NOW - day), ("failed:2", NOW - 2 * day)] {
        storage
            .notices()
            .record(
                &juggler_core::storage::NewNotice {
                    key: key.to_owned(),
                    kind: "failed".to_owned(),
                    origin: "app".to_owned(),
                    title: "A session stopped with an error".to_owned(),
                    data: r#"{"target": {"session_id": "s-web"}}"#.to_owned(),
                    ..juggler_core::storage::NewNotice::default()
                },
                at,
            )
            .unwrap();
    }
    let filter = filter_of(None, None, None).unwrap();
    let world = world();
    let listed = page(&storage, &filter, &PageRequest::first(PAGE), Some(&world)).unwrap();
    let web = &listed.items[0];
    assert_eq!(web.text, "Session \u{201c}web\u{201d}");
    let reason = web.kept.last().unwrap();
    assert!(reason.starts_with("web failed 2 times"), "{reason}");
    assert!(reason.chars().count() <= 60, "{reason}");
    assert!(
        !web.kept.iter().any(|w| w == "failed hard"),
        "{:?}",
        web.kept
    );
    let graph = state.world.graph().unwrap();
    let opened = detail(
        &storage,
        Some(graph.pack()),
        "session:s-web",
        BotMemoryMapInfo::default(),
        Some(&world),
    )
    .unwrap()
    .unwrap();
    assert!(
        opened.why_kept.starts_with(&format!(
            "Bot keeps this for what happened in it: {reason}."
        )),
        "{}",
        opened.why_kept
    );
}

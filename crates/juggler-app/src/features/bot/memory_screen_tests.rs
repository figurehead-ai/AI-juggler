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

/// Session nodes of the user's work, each stopped with an error at the
/// given times, written as Bot memory v2 writes them (0.5.10): the
/// failures are Events and a Pattern linked to the session, which itself
/// carries no score.
fn failed(state: &Arc<AppState>, storage: &Storage, sessions: &[(&str, &[i64])]) {
    use crate::features::ai::world::{gate, outcomes, pack};
    let mut batch = gyrus::Batch::new();
    for &(key, _) in sessions {
        batch.node(gyrus::NewNode {
            authority: gyrus::Authority::App,
            ..gyrus::NewNode::new("session", key, gyrus::Label::none(), NOW)
        });
    }
    state.world.write(state, storage, &batch, NOW).unwrap();
    let mut notices = Vec::new();
    for &(key, times) in sessions {
        let id = key.trim_start_matches("session:");
        for (n, at) in times.iter().enumerate() {
            let notice = juggler_core::storage::NewNotice {
                key: format!("failed:{id}:{n}"),
                kind: "failed".to_owned(),
                origin: "app".to_owned(),
                title: "A session stopped with an error".to_owned(),
                data: format!(r#"{{"target": {{"session_id": "{id}"}}}}"#),
                ..juggler_core::storage::NewNotice::default()
            };
            storage.notices().record(&notice, *at).unwrap();
        }
    }
    notices.extend(storage.notices().after(0, 100).unwrap());
    let snap = state.world.ready(state, storage).unwrap();
    let live = gate::Live {
        snap: &snap,
        reader: storage.world(),
    };
    let (written, _) = outcomes::batch(&notices, &live, &pack::NoAliases, &jiff::tz::TimeZone::UTC);
    drop(snap);
    state.world.write(state, storage, &written, NOW).unwrap();
}

/// The detail of the `web` session's node, named from `world`.
fn web_detail(state: &Arc<AppState>, storage: &Storage, world: &World) -> BotMemoryDetailInfo {
    let graph = state.world.graph().unwrap();
    detail(
        storage,
        Some(graph.pack()),
        "session:s-web",
        BotMemoryMapInfo::default(),
        Some(world),
    )
    .unwrap()
    .unwrap()
}

/// 0.5.10 (the maintainer's screen: "Account … went very well" and
/// "A account", nothing else): an entity is never a memory row of its own
/// (Bot memory v2: it carries no score; what happened to it is a Pattern),
/// named or not; it still opens under its entity, and claims no outcome
/// of its own.
#[test]
fn an_entity_with_only_its_score_is_no_memory_row() {
    let (_dir, state) = state();
    let storage = state.storage.lock().unwrap();
    failed(
        &state,
        &storage,
        &[
            ("session:s-web", &[NOW - 3_600_000]),
            ("session:s-calm", &[]),
        ],
    );
    let filter = filter_of(None, None, None).unwrap();
    let world = world();
    for world in [Some(&world), None] {
        let listed = page(&storage, &filter, &PageRequest::first(PAGE), world).unwrap();
        assert!(
            listed.items.iter().all(|i| !i.key.starts_with("session:")),
            "{:?}",
            listed.items.iter().map(|i| &i.text).collect::<Vec<_>>()
        );
    }
    let opened = web_detail(&state, &storage, &world);
    assert!(
        opened
            .why_kept
            .starts_with("Bot keeps this for what happened in it"),
        "{}",
        opened.why_kept
    );
    assert!(!opened.why_kept.contains("slower"), "{}", opened.why_kept);
}

/// 0.5.10 (Bot memory v2): what happened to an entity is said from the
/// strongest Pattern about it: the outcome, how often, on how many days
/// and since when, with its name; never a general word or a score.
#[test]
fn an_entity_kept_for_an_outcome_says_what_happened_in_plain_words() {
    let (_dir, state) = state();
    let storage = state.storage.lock().unwrap();
    let day = 86_400_000;
    failed(
        &state,
        &storage,
        &[("session:s-web", &[NOW - day, NOW - 2 * day])],
    );
    let world = world();
    let opened = web_detail(&state, &storage, &world);
    let reason = opened
        .why_kept
        .strip_prefix("Bot keeps this for what happened in it: ")
        .and_then(|r| r.split_once(". "))
        .map(|(r, _)| r.to_owned())
        .unwrap_or_default();
    assert!(
        reason.starts_with("web stopped with an error twice on 2 days since "),
        "{}",
        opened.why_kept
    );
    assert!(reason.chars().count() <= 60, "{reason}");
    assert!(!opened.why_kept.contains("slower"), "{}", opened.why_kept);
}

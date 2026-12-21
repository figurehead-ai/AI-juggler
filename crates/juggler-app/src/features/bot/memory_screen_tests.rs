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
use crate::paging::Page;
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

/// The model's `remember` call with `kind` about the record `name` names
/// (0.5.11: no cue words read).
fn remember_about(state: &Arc<AppState>, told: (&str, &str, &str)) {
    super::super::memory::remember_about(state, &world(), told, "turn-1")
        .unwrap()
        .unwrap();
}

fn first_page(state: &Arc<AppState>, tier: Option<&str>) -> Page<BotMemoryItemInfo> {
    let storage = state.storage.lock().unwrap();
    listed(&storage, tier, None)
}

fn listed(storage: &Storage, tier: Option<&str>, sort: Option<&str>) -> Page<BotMemoryItemInfo> {
    let filter = filter_of(tier, sort, None, None).unwrap();
    page(storage, &filter, &PageRequest::first(PAGE), NOW).unwrap()
}

fn opened(state: &Arc<AppState>, storage: &Storage, key: &str) -> BotMemoryDetailInfo {
    let graph = state.world.graph().unwrap();
    detail(
        storage,
        Some(graph.pack()),
        key,
        BotMemoryMapInfo::default(),
        NOW,
    )
    .unwrap()
    .unwrap()
}

/// What the user told Bot is listed as "You said" under You, counted in
/// its sort and tier, and opens with why it's kept and what it's about.
/// The map around `key`, as the screen draws it.
fn map_around(
    state: &Arc<AppState>,
    storage: &Storage,
    key: &str,
    hops: u32,
    per_hop: u32,
) -> memory_map::BotMemoryMapInfo {
    let graph = state.world.graph().unwrap();
    let snap = state.world.ready(state, storage).unwrap();
    let namer = Namer {
        storage,
        now_ms: NOW,
    };
    memory_map::around(&snap, graph.pack(), &namer, key, hops, per_hop)
}

#[test]
fn a_told_memory_is_listed_counted_and_opened() {
    let (_dir, state) = state();
    remember_about(&state, ("alias", "web", "the payments agent"));
    remember(&state, "the release goes out on fridays");
    let summary = summary(&state.storage.lock().unwrap()).unwrap();
    assert_eq!((summary.told, summary.long, summary.short), (2, 2, 0));
    assert_eq!(summary.sorts.len(), 1, "{:?}", summary.sorts);
    assert_eq!(
        (
            summary.sorts[0].sort.as_str(),
            summary.sorts[0].word.as_str(),
            summary.sorts[0].count
        ),
        ("note", "You said", 2)
    );
    let first = first_page(&state, None);
    assert_eq!(first.total, Some(2));
    let alias = first
        .items
        .iter()
        .find(|i| i.text == "the payments agent")
        .unwrap();
    assert_eq!(
        (alias.sort_word.as_str(), alias.tier.as_str()),
        ("You said", "long")
    );
    assert_eq!(
        (alias.subject.name.as_str(), alias.subject.row),
        ("You", None)
    );
    assert!(alias.permanent && alias.forget_blocked.is_none());
    assert_eq!(alias.memory.as_ref().unwrap().slot, "alias");
    assert!(first_page(&state, Some("short")).items.is_empty());
    let storage = state.storage.lock().unwrap();
    // A door from the conversation names the memory by its own key.
    let own = &alias.memory.as_ref().unwrap().key;
    assert_eq!(node_key(&storage, own), alias.key);
    assert_eq!(node_key(&storage, &alias.key), alias.key);
    let map = map_around(&state, &storage, &alias.key, 1, 6);
    assert_eq!(map.nodes[0].key, alias.key);
    assert_eq!(
        map.nodes[0].name, "the payments agent",
        "a memory by its words"
    );
    assert!(map.nodes.iter().any(|n| n.key == "session:s-web"));
    assert_eq!(map.edges[0].words, "about", "the registry's words");
    let graph = state.world.graph().unwrap();
    let opened = detail(&storage, Some(graph.pack()), &alias.key, map, NOW)
        .unwrap()
        .unwrap();
    assert!(opened.why_kept.starts_with("You asked Bot to remember it"));
    assert!(opened.moves.contains("Permanent"), "{}", opened.moves);
    assert!(opened.versions.is_empty() && opened.evidence.is_empty());
    // A filter this screen doesn't have is refused, not read as "all".
    assert!(filter_of(Some("forever"), None, None, None).is_err());
    assert!(filter_of(None, Some("rumours"), None, None).is_err());
    assert!(
        filter_of(None, None, Some("pattern:x:y"), None).is_err(),
        "a subject is a thing"
    );
    assert!(filter_of(None, Some("reflection"), Some("account:a-work"), None).is_ok());
}

/// The map never reads past its bounds: the steps, the links per node
/// per step and the nodes are capped, and what's left out is counted; a
/// node with no name says its kind's word.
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
    let map = map_around(&state, &storage, "project:hub", 9, 99);
    // One step out at most 12 of its 40 sessions; a session's only link
    // is the hub, so further steps add nothing.
    assert_eq!(map.nodes.len(), 1 + memory_map::PER_HOP_MAX as usize);
    assert_eq!(map.nodes[0].more, 40 - memory_map::PER_HOP_MAX);
    assert_eq!(map.nodes[1].name, "A session");
    assert_eq!(map.edges[0].words, "part of");
    let unknown = map_around(&state, &storage, "session:nope", 2, 6);
    assert!(unknown.nodes.is_empty());
}

/// A Rule Bot keeps, written as the app writes a Procedure.
fn rule(state: &Arc<AppState>, storage: &Storage, key: &str, words: &str, at: i64) {
    let mut batch = gyrus::Batch::new();
    batch.node(gyrus::NewNode {
        authority: gyrus::Authority::App,
        ..gyrus::NewNode::new("procedure", key, gyrus::Label::Trusted(words.into()), at)
    });
    state.world.write(state, storage, &batch, at).unwrap();
}

/// The upkeep log lists each pass newest first with its counts, the
/// memories it moved as they are now, Bot's reflections on it, and the
/// items it put away by their own put-away time.
#[test]
fn the_upkeep_log_says_what_each_pass_did() {
    let (_dir, state) = state();
    remember(&state, "the release goes out on fridays");
    let told = first_page(&state, None).items[0].key.clone();
    let storage = state.storage.lock().unwrap();
    let log = storage.ai_log();
    let append = |at: i64, verb: &'static str, payload: serde_json::Value| {
        let mut event = NewEvent::new(at, Stream::Memory, verb, Actor::App);
        event.payload = payload;
        log.append(&event, None).unwrap();
    };
    // What the user told Bot is never put away (D-174); what Bot keeps is.
    let mut refused = gyrus::Batch::new();
    refused.op(gyrus::Op::Archive { key: told });
    assert!(state.world.write(&state, &storage, &refused, NOW).is_err());
    let key = "procedure:p-1".to_owned();
    rule(
        &state,
        &storage,
        &key,
        "When a session stops with an error, Bot tells you",
        NOW - 10,
    );
    append(
        NOW - 10,
        "maintained",
        serde_json::json!({ "world": { "archived": 0, "stopped": false } }),
    );
    let mut away = gyrus::Batch::new();
    away.op(gyrus::Op::Archive { key: key.clone() });
    state.world.write(&state, &storage, &away, NOW).unwrap();
    append(
        NOW + 10,
        "maintained",
        serde_json::json!({ "world": {
            "archived": 1, "events": 4, "rolled_up": 3, "shaped": 1,
            "reflections": { "promoted": 1, "contradicted": 0, "retired": 2 },
            "moved": [{ "key": key, "verb": "rolled_up" }, { "key": "pattern:gone", "verb": "retired" }],
            "moved_more": 7,
        } }),
    );
    append(
        NOW + 11,
        "reflected",
        serde_json::json!({ "kept": ["state:a", "state:b"], "dropped": 1, "failed": false }),
    );
    let all = dream_log::page(&storage, false, &PageRequest::first(20), NOW).unwrap();
    assert_eq!(all.total, Some(2));
    let last = &all.items[0];
    assert_eq!(
        (last.archived, last.events, last.rolled_up, last.shaped),
        (1, 4, 3, 1)
    );
    assert_eq!(
        (
            last.confirmed,
            last.retired,
            last.reflected,
            last.reflected_dropped
        ),
        (1, 2, 2, 1)
    );
    assert_eq!(last.put_away[0].key, key);
    assert_eq!(last.put_away[0].away_ms, Some(NOW));
    assert_eq!(last.moved.len(), 2);
    assert_eq!(last.moved[0].verb, "rolled_up");
    assert_eq!(
        last.moved[0].item.as_ref().map(|i| i.text.as_str()),
        Some("When a session stops with an error, Bot tells you")
    );
    assert!(last.moved[1].item.is_none(), "forgotten since");
    assert_eq!(last.moved_more, 7);
    assert!(all.items[1].put_away.is_empty() && all.items[1].moved.is_empty());
    let changed = dream_log::page(&storage, true, &PageRequest::first(20), NOW).unwrap();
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
    remember_about(&state, ("alias", "web", "the payments agent"));
    remember_about(&state, ("focus", "shop", "shop matters most"));
    // What Bot holds about the user themselves (AJ-E3885): a State from
    // a feed lean the user no longer keeps.
    {
        use crate::features::ai::world::stated;
        let storage = state.storage.lock().unwrap();
        let saved = stated::Saved {
            module: "feed",
            record: "feed:lean-gone",
            version: 1,
            at_ms: NOW,
        };
        let lean = stated::state("feed_leaning", "release posts", &saved);
        assert!(stated::say(&state, &storage, &lean, &saved).is_some());
        assert_eq!(about_you(&storage), 1);
    }
    let done = forget_everything(&state).unwrap();
    assert_eq!(done.told, 2);
    let storage = state.storage.lock().unwrap();
    let counts = summary(&storage).unwrap();
    assert_eq!((counts.told, counts.long), (0, 0));
    assert_eq!(about_you(&storage), 0, "the user's own States go too");
}

/// How many memories are about the user, current or not.
fn about_you(storage: &Storage) -> i64 {
    storage
        .raw_conn()
        .query_row(
            "SELECT COUNT(*) FROM gyrus_nodes WHERE json_extract(props, '$.subject') = 'user:me'",
            [],
            |row| row.get(0),
        )
        .unwrap()
}

/// Session nodes of the user's work, each stopped with an error at the
/// given times, written as Bot memory v2 writes them (0.5.10): the
/// failures are Events and a Pattern linked to the session, which itself
/// carries no score; each session is named by its snapshot but `s-anon`.
fn failed(state: &Arc<AppState>, storage: &Storage, sessions: &[(&str, &[i64])]) {
    use crate::features::ai::world::{gate, outcomes, pack};
    let mut batch = gyrus::Batch::new();
    for &(key, _) in sessions {
        // A session's name snapshot, as the sync writes it (one named
        // `anon` has none: its record never named it).
        let id = key.trim_start_matches("session:");
        batch.node(gyrus::NewNode {
            authority: gyrus::Authority::App,
            props: if id == "s-anon" {
                serde_json::json!({})
            } else {
                serde_json::json!({ "name": id.trim_start_matches("s-") })
            },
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

/// 0.5.10 (the maintainer's screen: "A account · went very well", many
/// times): a row is a named, consolidated fact with its count, days and
/// date, under the thing it is about; never an entity, never a score,
/// never a thing without a name.
#[test]
fn a_pattern_row_says_what_happened_how_often_and_since_when() {
    let (_dir, state) = state();
    let storage = state.storage.lock().unwrap();
    let day = 86_400_000;
    failed(
        &state,
        &storage,
        &[
            ("session:s-web", &[NOW - day, NOW - 2 * day]),
            ("session:s-anon", &[NOW - day, NOW - 3 * day]),
        ],
    );
    let all = listed(&storage, None, None);
    assert!(
        all.items
            .iter()
            .all(|i| i.sort == "pattern" && !i.text.starts_with("A ")),
        "{:?}",
        all.items.iter().map(|i| &i.text).collect::<Vec<_>>()
    );
    assert_eq!(
        all.total,
        Some(1),
        "the unnamed session's pattern is no row"
    );
    let row = &all.items[0];
    assert!(
        row.text.starts_with(
            "Session \u{201c}web\u{201d} stopped with an error twice on 2 days since "
        ),
        "{}",
        row.text
    );
    assert_eq!(
        (row.subject.kind.as_str(), row.subject.name.as_str()),
        ("session", "web")
    );
    assert_eq!(
        (row.subject.row, row.subject.id.as_str()),
        (Some(BotRowKind::Session), "s-web")
    );
    assert_eq!((row.events, row.sort_word.as_str()), (2, "Pattern"));
    assert!(row.forget_blocked.is_none() && !row.permanent);
    // Filtered by its sort, its subject and its words.
    assert_eq!(listed(&storage, None, Some("pattern")).items.len(), 1);
    assert!(listed(&storage, None, Some("note")).items.is_empty());
    let filter = filter_of(None, None, Some("session:s-web"), Some("error")).unwrap();
    assert_eq!(
        page(&storage, &filter, &PageRequest::first(PAGE), NOW)
            .unwrap()
            .items
            .len(),
        1
    );
    let filter = filter_of(None, None, None, Some("usage limit")).unwrap();
    assert!(
        page(&storage, &filter, &PageRequest::first(PAGE), NOW)
            .unwrap()
            .items
            .is_empty()
    );
    // Its subjects column: one thing, named, with its count.
    let filter = filter_of(None, None, None, None).unwrap();
    let subjects = subjects(&storage, &filter, &PageRequest::first(SUBJECTS_PAGE)).unwrap();
    assert_eq!(subjects.items.len(), 1);
    assert_eq!(
        (
            subjects.items[0].subject.name.as_str(),
            subjects.items[0].rows
        ),
        ("web", 1)
    );
    // Opened: the dated events it rests on, with their notices' words.
    let opened = opened(&state, &storage, &row.key);
    assert!(
        opened
            .why_kept
            .starts_with("Bot keeps how often this happens"),
        "{}",
        opened.why_kept
    );
    assert_eq!(opened.evidence.len(), 2);
    assert!(
        opened.evidence[0].at_ms > opened.evidence[1].at_ms,
        "newest first"
    );
    assert!(
        opened
            .evidence
            .iter()
            .all(|e| e.kept && e.words == "A session stopped with an error")
    );
    // Each line opens what its record is from: the session, by its name.
    assert!(
        opened
            .evidence
            .iter()
            .all(|e| e
                .source
                .as_ref()
                .is_some_and(|s| (s.row, s.id.as_str(), s.name.as_str())
                    == (Some(BotRowKind::Session), "s-web", "web")))
    );
    assert_eq!(opened.evidence_more, 0);
    assert!(!opened.why_kept.contains("slower") && !opened.why_kept.contains("rates"));
}

/// A memory Bot keeps is forgotten on its own, its events with it; what
/// the user told Bot is forgotten its own way, and says so.
#[test]
fn forget_one_memory_takes_its_events_with_it() {
    let (_dir, state) = state();
    remember(&state, "the release goes out on fridays");
    {
        let storage = state.storage.lock().unwrap();
        failed(
            &state,
            &storage,
            &[("session:s-web", &[NOW - 1_000, NOW - 2_000])],
        );
    }
    let rows = first_page(&state, None).items;
    let pattern = rows
        .iter()
        .find(|i| i.sort == "pattern")
        .unwrap()
        .key
        .clone();
    let told = rows.iter().find(|i| i.permanent).unwrap().key.clone();
    assert!(
        forget_item(&state, &told).is_err(),
        "the user's words go through their own sheet"
    );
    forget_item(&state, &pattern).unwrap();
    assert!(forget_item(&state, "pattern:nope").is_err());
    let storage = state.storage.lock().unwrap();
    assert!(storage.world().node(&pattern).unwrap().is_none());
    let events = crate::features::ai::world::pack::Sort::Event
        .node_kind()
        .unwrap();
    assert!(
        storage.world().of_kind(events, 0, 10).unwrap().is_empty(),
        "its events went with it"
    );
    assert_eq!(listed(&storage, None, None).total, Some(1));
}

/// 0.5.11: Bot's memory topic reads the rows the list shows, through the
/// list's own reader: what the user said as a told row, a rule as a rule,
/// each in the list's words.
#[test]
fn bot_reads_the_rows_the_list_shows() {
    let (_dir, state) = state();
    remember(&state, "the release goes out on fridays");
    let storage = state.storage.lock().unwrap();
    let told = listed_for_bot(&storage, "note", 50, NOW);
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(listed_for_bot(&storage, "procedure", 50, NOW).is_empty());
    rule(
        &state,
        &storage,
        "procedure:p-1",
        "When a session stops with an error, Bot tells you",
        NOW,
    );
    let rules = listed_for_bot(&storage, "procedure", 50, NOW);
    assert_eq!(rules.len(), 1, "{rules:?}");
    let page = listed(&storage, None, Some("procedure"));
    assert_eq!(rules[0].item, page.items[0]);
}

/// 0.5.10 (W6 left it): an Account notice names a folder, so its evidence
/// line opened nothing; its key now goes through identity, and the line
/// opens the Account the folder belongs to. A session still wins.
#[test]
fn an_account_notice_names_the_account_its_folder_belongs_to() {
    let (_dir, state) = state();
    let storage = state.storage.lock().unwrap();
    let identity = Identity::from_ids([(
        pack::alias_kind("folder").unwrap(),
        crate::features::ai::world::identity::AliasId {
            id: "claude-work".to_owned(),
            strong: Some("acct:anthropic:w1".to_owned()),
            name: "Work Max".to_owned(),
            gone: false,
        },
    )]);
    for (key, target) in [
        ("limit:1", r#"{"target": {"account_id": "claude-work"}}"#),
        (
            "limit:2",
            r#"{"target": {"account_id": "claude-work", "session_id": "s-web"}}"#,
        ),
    ] {
        let notice = juggler_core::storage::NewNotice {
            key: key.to_owned(),
            kind: "limit".to_owned(),
            origin: "app".to_owned(),
            title: "Work hit its usage limit".to_owned(),
            data: target.to_owned(),
            ..juggler_core::storage::NewNotice::default()
        };
        storage.notices().record(&notice, NOW).unwrap();
    }
    let kept = storage.notices().after(0, 10).unwrap();
    let keys: Vec<Option<String>> = kept.iter().map(|n| source_key(n, &identity)).collect();
    let account = pack::entity_key("account", "acct:anthropic:w1");
    let session = pack::entity_key("session", "s-web");
    assert_eq!(keys, vec![account, session]);
}

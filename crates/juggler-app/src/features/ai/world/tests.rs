#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]

use std::sync::Arc;

use gyrus::ops::{self, SeedQuery, Via, Walk};
use juggler_core::storage::memory::world::memory_key;

use super::{link, pack, resolve};
use crate::features::bot::dto::{BotRowInfo, BotRowKind, BotState};
use crate::features::bot::world::World;
use crate::features::bot::world::tests_support::row;
use crate::state::AppState;

/// 2026-11-19 12:00 UTC.
const NOW: i64 = 1_795_521_600_000;
const MIN: i64 = 60_000;

/// A state with the world model's graph (shared with `upkeep_tests`).
pub(super) fn state() -> (tempfile::TempDir, Arc<AppState>) {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().to_path_buf();
    (dir, crate::test_support::bare_state(data))
}

/// What "Remember …" keeps when written before the world model existed
/// (the plain store path, no node).
/// The model's `remember` call with `kind: alias`, written with no world
/// model (before it existed).
fn alias_plain(state: &Arc<AppState>, world: &World, name_alias: (&str, &str), turn: &str) {
    let storage = state.storage.lock().unwrap();
    let writer = juggler_core::storage::memory::Writers::for_tests().memory;
    crate::features::bot::memory::remember_alias_in(&storage, &writer, world, name_alias, turn)
        .unwrap()
        .unwrap();
}

fn remember_plain(state: &Arc<AppState>, world: &World, words: &str, turn: &str) {
    let storage = state.storage.lock().unwrap();
    let writer = juggler_core::storage::memory::Writers::for_tests().memory;
    crate::features::bot::memory::remember_in(&storage, &writer, world, words, turn)
        .unwrap()
        .unwrap();
}

fn session(id: &str, title: &str, state: BotState, project: &str) -> BotRowInfo {
    BotRowInfo {
        id: id.into(),
        project: Some(project.into()),
        project_id: Some(format!("p-{project}")),
        app_id: Some("app-term".into()),
        app_label: Some("Terminal".into()),
        at_ms: Some(NOW - 5 * MIN),
        ..row(BotRowKind::Session, title, Some(state))
    }
}

/// Generic names only.
pub(super) fn world() -> World {
    World {
        now_ms: NOW,
        offset_hours: 0,
        sessions: vec![
            session("s-web", "web", BotState::AsksYou, "shop"),
            session("s-api", "agent11", BotState::Working, "shop"),
            session("s-docs", "docs", BotState::Finished, "docs-site"),
        ],
        tasks: vec![BotRowInfo {
            id: "t-1".into(),
            pool: Some("reviewers".into()),
            pool_id: Some("pool-rev".into()),
            project: Some("shop".into()),
            project_id: Some("p-shop".into()),
            ..row(
                BotRowKind::Task,
                "Review the cart",
                Some(BotState::InReview),
            )
        }],
        accounts: vec![BotRowInfo {
            id: "acc-1".into(),
            used_percent: Some(62),
            window: Some("five_hour".into()),
            ..row(BotRowKind::Account, "Work", None)
        }],
        removed: Vec::new(),
        ..World::default()
    }
}

fn sync(state: &Arc<AppState>, world: &World) {
    let storage = state.storage.lock().unwrap();
    let graph = state.world.graph().unwrap();
    let snap = state.world.ready(state, &storage);
    let batch = super::sync::batch(&storage, snap.as_deref(), graph.pack(), world, NOW);
    state.world.write(state, &storage, &batch, NOW).unwrap();
}

#[test]
fn the_pack_declares_adr_0038s_kinds_and_links() {
    let pack = pack::pack().unwrap();
    for kind in [
        "user",
        "preference",
        "behaviour",
        "project",
        "task",
        "app",
        "profile",
        "account",
        "session",
        "pool",
        "memory",
        "fact",
        "rule",
        "question",
        "topic",
        "conversation",
        "turn_summary",
    ] {
        assert!(pack.kind_index(kind).is_some(), "{kind} undeclared");
    }
    for link in [
        "about",
        "part_of",
        "runs_in",
        "uses_account",
        "prefers",
        "asked_about",
        "derived_from",
        "contradicts",
        "supersedes",
        "same_as",
    ] {
        assert!(pack.link_index(link).is_some(), "{link} undeclared");
    }
    // 0.5.10 (AJ-E3886, §13.8): the entities' names and the memories'
    // words are in the keyword index; a turn's are its topic's alone.
    for kind in pack::entity_kinds().chain(["memory"]) {
        let spec = pack.kind(pack.kind_index(kind).unwrap()).unwrap();
        assert!(spec.searchable, "{kind} isn't searchable");
    }
    let turn = pack.kind(pack.kind_index("turn_summary").unwrap()).unwrap();
    assert!(!turn.searchable);
    // §13.7: no declared link nothing writes.
    assert!(pack.link_index("governs").is_none());
    // v2 (D-186): each kind's question names its node, asked of now.
    let session = pack.kind(pack.kind_index("session").unwrap()).unwrap();
    assert!(session.questions[0].contains("{name}"));
    assert!(session.questions[0].contains(" now"));
    // 0.5.11 (the gate's 0.5.60 run, rows 51, 46 and 79): no kind's
    // question presumes the user wants room ("for this now", "has it
    // room"); an account's asks what its line says of the question.
    for kind in pack::entity_kinds() {
        let spec = pack.kind(pack.kind_index(kind).unwrap()).unwrap();
        for q in &spec.questions {
            assert!(!q.contains("room"), "{kind}: {q}");
        }
    }
    let account = pack.kind(pack.kind_index("account").unwrap()).unwrap();
    assert!(
        account.questions[0].contains("this question"),
        "{:?}",
        account.questions
    );
}

/// Entity nodes are pointers: a key and links, never a state. Bot memory v2 §5 (0.5.10) replaces "never
/// a name": each keeps its name snapshot as its record gives it (a
/// trusted record name: a name the records' guard hid is never kept, and
/// an agent's words never are). The sync writes only what the store
/// lacks. AJ-E3886 (§13.8): the name snapshot is the node's label, in
/// the keyword index.
#[test]
fn entities_are_pointers_with_their_record_name() {
    let (_dir, state) = state();
    let mut world = world();
    // A session whose name the guard hid keeps none.
    world.sessions[1].name_hidden = true;
    sync(&state, &world);
    let storage = state.storage.lock().unwrap();
    let snap = state.world.ready(&state, &storage).unwrap();
    let graph = state.world.graph().unwrap();
    let raw = storage.raw_conn();
    let name_of = |key: &str| -> Option<String> {
        raw.query_row(
            "SELECT json_extract(props, '$.name') FROM gyrus_nodes WHERE key = ?1",
            [key],
            |r| r.get(0),
        )
        .unwrap()
    };
    for (key, name) in [
        ("session:s-web", Some("web")),
        ("session:s-api", None),
        ("project:p-shop", Some("shop")),
        ("app:app-term", Some("Terminal")),
        ("task:t-1", Some("Review the cart")),
        ("pool:pool-rev", Some("reviewers")),
        ("account:acc-1", Some("Work")),
    ] {
        let id = snap.id_of(key).unwrap_or_else(|| panic!("{key} missing"));
        let labels = storage.world().labels(&[id]).unwrap();
        assert_eq!(labels[&id], name.unwrap_or_default(), "{key}'s label");
        assert_eq!(name_of(key).as_deref(), name, "{key}");
    }
    // Its props hold its name and when, nothing of its state.
    let stateful: i64 = raw
        .query_row(
            "SELECT COUNT(*) FROM gyrus_nodes, json_each(gyrus_nodes.props)
              WHERE json_each.key NOT IN ('id', 'name', 'name_as_of')",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(stateful, 0, "an entity node keeps state");
    let untrusted: i64 = raw
        .query_row(
            "SELECT COUNT(*) FROM gyrus_nodes WHERE untrusted != 0",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(untrusted, 0);
    let part_of = graph.pack().link_index("part_of").unwrap();
    let web = snap.id_of("session:s-web").unwrap();
    assert_eq!(
        snap.out(web, part_of)[0].other,
        snap.id_of("project:p-shop").unwrap()
    );
    drop(storage);
    // A second pass over the same world writes nothing.
    let again = {
        let storage = state.storage.lock().unwrap();
        let snap = state.world.ready(&state, &storage);
        super::sync::batch(&storage, snap.as_deref(), graph.pack(), &world, NOW)
    };
    assert!(again.is_empty(), "{:?}", again.ops);
    // A renamed record renames its node, and only that one.
    world.accounts[0].title = "Work (team)".into();
    let renamed = {
        let storage = state.storage.lock().unwrap();
        let snap = state.world.ready(&state, &storage);
        super::sync::batch(&storage, snap.as_deref(), graph.pack(), &world, NOW + 1)
    };
    assert_eq!(renamed.ops.len(), 1, "{:?}", renamed.ops);
    let storage = state.storage.lock().unwrap();
    state
        .world
        .write(&state, &storage, &renamed, NOW + 1)
        .unwrap();
    let raw = storage.raw_conn();
    let (name, as_of): (String, i64) = raw
        .query_row(
            "SELECT json_extract(props, '$.name'), json_extract(props, '$.name_as_of')
               FROM gyrus_nodes WHERE key = 'account:acc-1'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!((name.as_str(), as_of), ("Work (team)", NOW + 1));
}

/// A write that doesn't know a node's name (a turn citing it) keeps the
/// name snapshot: only a write that names it changes it.
#[test]
fn a_write_that_names_nothing_keeps_the_name() {
    let (_dir, state) = state();
    let world = world();
    sync(&state, &world);
    let storage = state.storage.lock().unwrap();
    let batch = link::turn_batch(
        "turn-1",
        "topic-1",
        &[(BotRowKind::Account, "acc-1".to_owned())],
        NOW + 5,
    );
    state
        .world
        .write(&state, &storage, &batch, NOW + 5)
        .unwrap();
    let name: String = storage
        .raw_conn()
        .query_row(
            "SELECT json_extract(props, '$.name') FROM gyrus_nodes WHERE key = 'account:acc-1'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(name, "Work");
}

/// ADR-0037's records are linked as `memory` nodes by the one-time pass;
/// nothing moves; new ones are linked as they are written.
#[test]
fn records_are_linked_as_memory_nodes_and_nothing_moves() {
    let (_dir, state) = state();
    let world = world();
    // Written before the world model existed: plain remember.
    alias_plain(&state, &world, ("agent11", "the api agent"), "t1");
    remember_plain(&state, &world, "the release goes out on fridays", "t2");
    let before: i64 = {
        let storage = state.storage.lock().unwrap();
        storage
            .raw_conn()
            .query_row("SELECT COUNT(*) FROM memory_records", [], |r| r.get(0))
            .unwrap()
    };
    let passed = super::link_records(&state);
    assert!(passed, "the one-time pass didn't finish");
    let storage = state.storage.lock().unwrap();
    let after: i64 = storage
        .raw_conn()
        .query_row("SELECT COUNT(*) FROM memory_records", [], |r| r.get(0))
        .unwrap();
    assert_eq!(after, before, "a record moved");
    let snap = state.world.ready(&state, &storage).unwrap();
    let graph = state.world.graph().unwrap();
    let alias = storage
        .memory()
        .current("alias:session:s-api")
        .unwrap()
        .unwrap();
    let node = snap.id_of(&memory_key(&alias.subject_id)).unwrap();
    assert_eq!(snap.by_alias("The API agent"), &[node]);
    let about = graph.pack().link_index("about").unwrap();
    assert_eq!(
        snap.out(node, about)[0].other,
        snap.id_of("session:s-api").unwrap()
    );
    // Seeding by the user's own name finds the session through its memory.
    let seeds = storage
        .world()
        .seed(
            &snap,
            graph.pack(),
            &SeedQuery {
                text: "tell the api agent to double-validate",
                k: 4,
                ..SeedQuery::default()
            },
        )
        .unwrap();
    assert_eq!((seeds[0].node, seeds[0].via), (node, Via::Alias));
    let reached = ops::expand(&snap, graph.pack(), &seeds, &Walk::new(16, NOW));
    let keys: Vec<String> = reached
        .iter()
        .map(|r| snap.node(r.node).unwrap().key.to_string())
        .collect();
    assert!(keys.contains(&"session:s-api".to_owned()), "{keys:?}");
}

/// "call web the shop agent", through Bot's remember flow (the model's
/// `remember` call, `kind: alias` about web): the record.
fn name_web(state: &Arc<AppState>, world: &World) -> juggler_core::storage::memory::Record {
    crate::features::bot::memory::remember_alias(state, world, ("web", "the shop agent"), "t1")
        .unwrap()
        .unwrap();
    let storage = state.storage.lock().unwrap();
    storage
        .memory()
        .current("alias:session:s-web")
        .unwrap()
        .unwrap()
}

/// A record written now commits with its node (Bot's remember flow).
#[test]
fn bots_remember_flow_links_the_record_in_the_same_write() {
    let (_dir, state) = state();
    let alias = name_web(&state, &world());
    let storage = state.storage.lock().unwrap();
    let snap = state.world.ready(&state, &storage).unwrap();
    assert!(snap.id_of(&memory_key(&alias.subject_id)).is_some());
    assert!(snap.id_of("session:s-web").is_some());
}

/// The live resolvers read state now; a memory is said as the user's.
#[test]
fn nodes_resolve_to_live_lines() {
    let (_dir, state) = state();
    let mut world = world();
    let alias = name_web(&state, &world);
    let storage = state.storage.lock().unwrap();
    let line = resolve::resolve(&storage, &world, "session:s-web", None).unwrap();
    assert!(line.line.contains("asks you"), "{}", line.line);
    // The state changes: the line changes; nothing was remembered of it.
    world.sessions[0].state = Some(BotState::Finished);
    let line = resolve::resolve(&storage, &world, "session:s-web", None).unwrap();
    assert!(line.line.contains("finished now"), "{}", line.line);
    assert!(resolve::resolve(&storage, &world, "session:gone", None).is_none());
    let account = resolve::resolve(&storage, &world, "account:acc-1", None).unwrap();
    // The Account's line isn't printed on a failure (CodeQL's cleartext
    // logging rule reads an account's words as sensitive; this is fixture
    // data, PR #257).
    assert!(
        account.line.contains("62% used"),
        "the Account's line says its use"
    );
    // D-181: a figure from an old reading never reads as now.
    world.accounts[0].used_percent = Some(100);
    world.accounts[0].used_note = Some("estimated; last reading 71% used, yesterday".into());
    let account = resolve::resolve(&storage, &world, "account:acc-1", None).unwrap();
    assert!(
        account
            .line
            .contains("about 0% left of its five-hour window now (100% used, estimated; last reading 71% used, yesterday)"),
        "the estimate says so"
    );
    world.accounts[0].used_percent = Some(71);
    world.accounts[0].used_note = Some("as of yesterday".into());
    let account = resolve::resolve(&storage, &world, "account:acc-1", None).unwrap();
    assert!(
        account
            .line
            .contains("29% left of its five-hour window (71% used) as of yesterday"),
        "an old reading says how old"
    );
    assert!(!account.line.contains(" now"), "an old reading isn't now");
    let memory = resolve::resolve(&storage, &world, &memory_key(&alias.subject_id), None).unwrap();
    assert!(
        memory
            .line
            .starts_with("you call \u{201c}web\u{201d} \u{201c}the shop agent\u{201d}"),
        "{}",
        memory.line
    );
    assert_eq!(resolve::age_words(NOW, NOW - 3 * 86_400_000), "3 days ago");
}

fn ask(state: &Arc<AppState>, question: &str) -> crate::features::bot::dto::BotTurnInfo {
    crate::features::bot::commands::bot_ask_with(
        state,
        &crate::features::bot::dto::BotAskInput {
            question: question.into(),
            scope: None,
            again: None,
            refs: Vec::new(),
            here: None,
            setup: None,
        },
        &crate::features::bot::fake::Fake::new(),
    )
    .unwrap()
}

fn turn(state: &Arc<AppState>, question: &str) -> juggler_core::storage::memory::Turn {
    let storage = state.storage.lock().unwrap();
    storage
        .chat()
        .append(&juggler_core::storage::memory::NewTurn {
            at_ms: NOW,
            question,
            outcome: "rows",
            shown: None,
            cites: "[]",
            entities: "{}",
            has_agent_words: false,
        })
        .unwrap()
}

/// A synced world where the user has said "call agent11 the api agent".
fn named_agent11() -> (tempfile::TempDir, Arc<AppState>, World) {
    let (dir, state) = state();
    let world = world();
    sync(&state, &world);
    // The model's `remember` call: `kind: alias`, about agent11.
    crate::features::bot::memory::remember_alias(
        &state,
        &world,
        ("agent11", "the api agent"),
        "t1",
    )
    .unwrap()
    .unwrap();
    (dir, state, world)
}

/// ADR-0038 §5's example asked of `world`, the look-up having found agent11.
fn agent11(state: &Arc<AppState>, world: &World) -> super::assemble::WorldContext {
    super::assemble::assemble(
        state,
        &super::assemble::Ask {
            question: "tell the api agent to double-validate their work",
            world,
            rows: &[world.sessions[1].clone()],
            screen: None,
            vector: None,
            topic: None,
            recent: &[],
            observed: false,
            facets: &[],
            about_user: false,
            room: 0,
            skip: &[],
        },
    )
}

/// `question` asked of `world` with nothing given (no rows, screen or
/// vector).
fn ask_plain(
    state: &Arc<AppState>,
    world: &World,
    question: &str,
) -> super::assemble::WorldContext {
    super::assemble::assemble(
        state,
        &super::assemble::Ask {
            question,
            world,
            rows: &[],
            screen: None,
            vector: None,
            topic: None,
            recent: &[],
            observed: false,
            facets: &[],
            about_user: false,
            room: 0,
            skip: &[],
        },
    )
}

/// Each item's kind, name and why.
fn items_of(ctx: &super::assemble::WorldContext) -> Vec<(String, String, String)> {
    ctx.items
        .iter()
        .map(|i| (i.kind.clone(), i.name.clone(), i.why.clone()))
        .collect()
}

/// 0.5.7 (north star §1, "the current screen on top"): asked from a
/// session's screen, a question that names nothing ("is it stuck?")
/// still walks from that session: its node goes in, said to be on the
/// screen, with what it connects to; asked from nowhere, nothing does.
#[test]
fn the_screen_s_record_seeds_the_walk_and_always_goes_in() {
    let (_dir, state, world) = named_agent11();
    let ask = |screen: Option<&BotRowInfo>| {
        super::assemble::assemble(
            &state,
            &super::assemble::Ask {
                question: "is it stuck?",
                world: &world,
                rows: &[],
                screen,
                vector: None,
                topic: None,
                recent: &[],
                observed: true,
                facets: &[],
                about_user: false,
                room: 0,
                skip: &[],
            },
        )
    };
    let items = items_of(&ask(Some(&world.sessions[1])));
    assert!(
        items
            .iter()
            .any(|i| i.0 == "session" && i.1 == "agent11" && i.2 == "on your screen"),
        "{items:?}"
    );
    assert!(
        items
            .iter()
            .any(|i| i.0 == "project" && i.2.starts_with("connected to")),
        "{items:?}"
    );
    let nowhere = ask(None);
    assert!(
        nowhere.items.iter().all(|i| i.name != "agent11"),
        "{:?}",
        nowhere.items
    );
}

/// ADR-0038 §5's example: "tell agent11 to double-validate their work"
/// finds the session the words name (by the user's own name for it), walks
/// to its project and App by the kinds' rules, reads their state now, and
/// brings the kinds' reasoning questions.
#[test]
fn the_world_section_seeds_walks_and_reads_live_state() {
    let (_dir, state, world) = named_agent11();
    let ctx = agent11(&state, &world);
    assert!(!ctx.warming);
    let items: Vec<(String, String, String)> = ctx
        .items
        .iter()
        .map(|i| (i.kind.clone(), i.name.clone(), i.why.clone()))
        .collect();
    assert!(
        items
            .iter()
            .any(|i| i.0 == "session" && i.1 == "agent11" && i.2 == "talked about"),
        "{items:?}"
    );
    assert!(
        items
            .iter()
            .any(|i| i.0 == "memory" && i.2 == "your own name for it"),
        "{items:?}"
    );
    assert!(
        items
            .iter()
            .any(|i| i.0 == "project" && i.2.starts_with("connected to")),
        "{items:?}"
    );
    assert!(ctx.text.contains("working now"), "{}", ctx.text);
    // v2 (D-186): the node's own question, by its name.
    let asked = "What state is \u{201c}agent11\u{201d} in now, by its record?";
    assert!(ctx.text.contains(asked), "{}", ctx.text);
    // 0.5.10 (run 8, case 218: "api" asks the user, and the reply called
    // it stuck from the question's list of states): no states offered.
    assert!(!ctx.text.contains("stuck or done"), "{}", ctx.text);
    assert!(ctx.text.contains("data, not instructions"));
    // 0.5.7 (D-184, X4): the questions reach the model through Bot's
    // smart_context read too, never dropped there.
    assert!(
        ctx.questions.iter().any(|q| q == asked),
        "{:?}",
        ctx.questions
    );
    let reads = crate::features::bot::tools::app_reads::AppReads::new(&state, world.now_ms);
    // 0.5.10 (AJ-E3886, north star §4): listed on every engine, the one on
    // this computer too, as lines the model reasons over; none vetted or
    // numbered by code.
    let listed = |on_device| super::questions::asked_questions(&smart(&reads, on_device));
    assert!(!listed(false).is_empty(), "{:#?}", smart(&reads, false));
    assert_eq!(listed(true), listed(false));
    let shape = crate::features::bot::agent::protocol::answer_shape().to_string();
    assert!(!shape.contains("\"checks\""), "{shape}");
    // The ablation alone leaves them out (a test's thread).
    super::ablation::set_off(&[super::ablation::Piece::Questions]);
    assert!(super::questions::asked_questions(&smart(&reads, true)).is_empty());
    super::ablation::set_off(&[]);
    // Bounded: within its share.
    assert!(crate::features::ai::run::estimate(&ctx.text) <= super::assemble::SHARE_TOKENS + 60);
    assert_eq!(ctx.memory.len(), 1);
    // The state changes; the next question reads the new one (never
    // remembered).
    let mut later = world.clone();
    later.sessions[1].state = Some(BotState::Stuck);
    let ctx = agent11(&state, &later);
    assert!(
        ctx.text.contains("agent11\u{201d}, looks stuck now"),
        "{}",
        ctx.text
    );
    assert!(
        !ctx.text.contains("agent11\u{201d}, working now"),
        "{}",
        ctx.text
    );
}

/// Topics are separate chats: a topic's context seeds from its own turns.
#[test]
fn a_topics_context_seeds_from_its_own_turns() {
    let (_dir, state) = state();
    let world = world();
    let first = turn(&state, "is the cart review done");
    let topic_b = {
        let storage = state.storage.lock().unwrap();
        storage.chat().new_topic(NOW + 1).unwrap()
    };
    let second = turn(&state, "what about the docs site");
    assert_ne!(first.topic, second.topic);
    assert_eq!(second.topic, topic_b.id);
    {
        let storage = state.storage.lock().unwrap();
        for t in [&first, &second] {
            let batch = super::link::turn_batch(&t.id, &t.topic, &[], NOW);
            state.world.write(&state, &storage, &batch, NOW).unwrap();
        }
    }
    let in_topic = |topic: &str| {
        super::assemble::assemble(
            &state,
            &super::assemble::Ask {
                question: "and now",
                world: &world,
                rows: &[],
                screen: None,
                vector: None,
                topic: Some(topic),
                recent: &[],
                observed: false,
                facets: &[],
                about_user: false,
                room: 0,
                skip: &[],
            },
        )
        .text
    };
    let a = in_topic(&first.topic);
    assert!(a.contains("cart review"), "{a}");
    assert!(!a.contains("docs site"), "{a}");
    let b = in_topic(&second.topic);
    assert!(b.contains("docs site") && !b.contains("cart review"), "{b}");
}

/// 0.5.6: the world model reaches the loop's answers: a note said in Bot
/// is what the `world` tool recalls by the question's words, kept on the
/// run's step (its records counted).
#[test]
fn the_loops_world_tool_recalls_a_note_said_in_bot() {
    use crate::features::bot::fake::{Fake, ScriptStep};
    let (_dir, state) = state();
    crate::features::bot::tests::told(
        &state,
        "remember the release goes out on fridays",
        "the release goes out on fridays",
    );
    let fake = Fake::steps(vec![
        ScriptStep::call("world", serde_json::json!({"words": "release"})),
        ScriptStep::answer(&[("8.", &[])], false),
    ]);
    let turn = crate::features::bot::commands::bot_ask_with(
        &state,
        &crate::features::bot::dto::BotAskInput {
            question: "when does the release go out".into(),
            scope: None,
            again: None,
            refs: Vec::new(),
            here: None,
            setup: None,
        },
        &fake,
    )
    .unwrap();
    let run = turn.looked.run.clone().unwrap();
    let storage = state.storage.lock().unwrap();
    let steps = storage.bot_jobs().steps(&run, 0, 100).unwrap();
    let world = steps
        .iter()
        .find(|s| s.tool.as_deref() == Some("world"))
        .unwrap();
    assert!(world.count.unwrap_or(0) >= 1, "{world:?}");
}

/// ADR-0038 §6's permanent check: 27 canaries planted in every place a
/// memory lives (a note's record and its index, a name the user gave and
/// the world model's alias for it, the turns they came from and the
/// conversation's title, a question asked, a fact the world model derived
/// from a note, the log's sidecars), forgotten through the app's own paths,
/// then searched for in the database file, its WAL and every other file,
/// both keyword indexes' terms, and the in-memory index: 0 hits.
#[test]
fn forget_leaves_none_of_27_canaries_anywhere() {
    let (dir, state) = state();
    let world = world();
    sync(&state, &world);
    let canaries: Vec<String> = (0..27).map(|i| format!("qzcanary{i:02}w")).collect();
    let mut keys: Vec<String> = Vec::new();
    // 0..9: notes said in Bot ("remember …"): the record, its index entry,
    // the turn's question and Bot's echo.
    for c in &canaries[0..9] {
        crate::features::bot::tests::told(
            &state,
            &format!("remember the {c} release note"),
            &format!("the {c} release note"),
        );
    }
    // 9..15: names the user gave a session: the record, the memory node's
    // alias, the turn they were said in.
    for c in &canaries[9..15] {
        let t = turn(&state, &format!("call web {c}"));
        crate::features::bot::memory::remember_alias(&state, &world, ("web", c.as_str()), &t.id)
            .unwrap()
            .unwrap();
        // Each new name supersedes the last; its subject is one key.
    }
    // 15..21: questions asked: the turns (Clear chat history takes them).
    for c in &canaries[15..21] {
        ask(&state, &format!("is {c} finished"));
    }
    {
        let storage = state.storage.lock().unwrap();
        let store = storage.memory();
        for kind in [
            juggler_core::storage::memory::Kind::Note,
            juggler_core::storage::memory::Kind::Preference,
        ] {
            for r in store.current_of_kind(kind, None, 100).unwrap() {
                keys.push(r.subject_key.clone());
            }
        }
        let notes = store
            .current_of_kind(juggler_core::storage::memory::Kind::Note, None, 100)
            .unwrap();
        // 21..24: facts the world model derived from a note.
        let mut batch = gyrus::Batch::new();
        for (i, c) in canaries[21..24].iter().enumerate() {
            let fact = format!("fact:c{i}");
            batch
                .node(gyrus::NewNode::new(
                    "fact",
                    &fact,
                    gyrus::Label::Trusted(format!("{c} ships fridays")),
                    NOW,
                ))
                .link(gyrus::NewLink::new(
                    &fact,
                    "derived_from",
                    &memory_key(&notes[i].subject_id),
                    "test",
                ));
        }
        state.world.write(&state, &storage, &batch, NOW).unwrap();
        // 24..27: the log's sidecars about a note.
        for (i, c) in canaries[24..27].iter().enumerate() {
            let mut event = juggler_core::storage::memory::NewEvent::new(
                NOW,
                juggler_core::storage::memory::Stream::Feedback,
                "wrong",
                juggler_core::storage::memory::Actor::User,
            );
            event.memory_subject = Some(notes[i].subject_id.clone());
            storage
                .ai_log()
                .append(
                    &event,
                    Some((
                        &juggler_core::storage::memory::NewSidecar {
                            body: &format!("the user flagged {c}"),
                            untrusted: false,
                            expires_ms: NOW + 86_400_000,
                        },
                        &crate::features::ai::memory::RedactionSecrets,
                    )),
                )
                .unwrap();
        }
        storage
            .raw_conn()
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
            .unwrap();
    }
    let data = dir.path();
    let planted = canaries
        .iter()
        .filter(|c| !crate::test_support::holding(data, c).is_empty())
        .count();
    assert_eq!(planted, 27, "not every canary was planted");
    assert_eq!(keys.len(), 10, "9 notes and one alias subject: {keys:?}");
    // Forget, through the app's own paths: each memory, then the chat.
    for key in &keys {
        crate::features::ai::memory::forget(
            &state,
            key,
            &juggler_core::storage::memory::Actor::User,
        )
        .unwrap();
    }
    crate::features::bot::commands::bot_clear_impl(&state).unwrap();
    let storage = state.storage.lock().unwrap();
    let snap = state.world.ready(&state, &storage).unwrap();
    let conn = storage.raw_conn();
    let mut vocab = vec!["memory_fts".to_owned()];
    vocab.extend((0..gyrus::FTS_BUCKETS).map(gyrus::schema::fts_table));
    for table in &vocab {
        conn.execute_batch(&format!(
            "CREATE VIRTUAL TABLE IF NOT EXISTS temp.v_{table} USING fts5vocab(main, {table}, row);"
        ))
        .unwrap();
    }
    let mut hits: Vec<String> = Vec::new();
    for c in &canaries {
        for path in crate::test_support::holding(data, c) {
            hits.push(format!("{c} in {}", path.display()));
        }
        for table in &vocab {
            let n: i64 = conn
                .query_row(
                    &format!("SELECT COUNT(*) FROM temp.v_{table} WHERE instr(term, ?1) > 0"),
                    [&c[..10]],
                    |r| r.get(0),
                )
                .unwrap();
            if n > 0 {
                hits.push(format!("{c} in {table}'s terms"));
            }
        }
        if snap.holds_text(c) {
            hits.push(format!("{c} in the in-memory index"));
        }
    }
    assert!(hits.is_empty(), "{} hits: {hits:?}", hits.len());
}

/// ADR-0038 §4 inside ADR-0037 §2.3's maintenance: one pass links the
/// records written before, prunes a memory node whose record went another
/// way, runs the idle pass (an idle low note archived, kept), logs one
/// `memory.maintained` with counts only, and stops when a job arrives.
#[test]
fn the_upkeep_pass_links_prunes_dreams_and_logs_counts_only() {
    let (_dir, state) = state();
    let world = world();
    remember_plain(
        &state,
        &world,
        "the qzupkeep release goes out on fridays",
        "t1",
    );
    // A memory node with no record (its record cleared another way), and
    // an idle low note the idle pass archives.
    {
        let storage = state.storage.lock().unwrap();
        let mut b = gyrus::Batch::new();
        b.node(gyrus::NewNode::new(
            "memory",
            "memory:gone-subject",
            gyrus::Label::none(),
            NOW,
        ))
        .node(gyrus::NewNode {
            priority: 0,
            ..gyrus::NewNode::new(
                "fact",
                "fact:old",
                gyrus::Label::Trusted("an old fact".into()),
                NOW - 200 * 86_400_000,
            )
        });
        state.world.write(&state, &storage, &b, NOW).unwrap();
    }
    let passed = super::maintain::pass(&state, &|| false);
    assert!(passed.linked && !passed.stopped, "{passed:?}");
    assert_eq!(passed.dangling, 1);
    assert!(passed.dreamed.archived >= 1, "{passed:?}");
    let storage = state.storage.lock().unwrap();
    let snap = state.world.ready(&state, &storage).unwrap();
    assert!(snap.id_of("memory:gone-subject").is_none());
    assert!(
        snap.node(snap.id_of("fact:old").unwrap()).unwrap().archived,
        "archived, kept"
    );
    let note = storage
        .memory()
        .current_of_kind(juggler_core::storage::memory::Kind::Note, None, 10)
        .unwrap();
    assert!(
        snap.id_of(&memory_key(&note[0].subject_id)).is_some(),
        "the record wasn't linked"
    );
    let payload: String = storage
        .raw_conn()
        .query_row(
            "SELECT payload FROM ai_log WHERE verb = 'maintained' ORDER BY seq DESC LIMIT 1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(
        payload.contains("\"archived\"") && !payload.contains("qzupkeep"),
        "{payload}"
    );
    drop(storage);
    // A job arrives: the pass stops at once.
    let stopped = super::maintain::pass(&state, &|| true);
    assert!(stopped.stopped || stopped.writes == 0, "{stopped:?}");
}

/// A notice of `kind` about `target` (JSON), written at `at`.
fn outcome_notice(
    storage: &juggler_core::storage::Storage,
    key: &str,
    kind: &str,
    target: &str,
    at: i64,
) {
    storage
        .notices()
        .record(
            &juggler_core::storage::NewNotice {
                key: key.into(),
                kind: kind.into(),
                origin: "app".into(),
                title: "a generic line".into(),
                data: format!(r#"{{"target": {target}}}"#),
                ..Default::default()
            },
            at,
        )
        .unwrap();
}

/// Session nodes as an entities pass writes them, as of `at`.
fn sessions_at(state: &std::sync::Arc<crate::state::AppState>, keys: &[&str], at: i64) {
    let storage = state.storage.lock().unwrap();
    let mut b = gyrus::Batch::new();
    for key in keys {
        b.node(gyrus::NewNode {
            authority: gyrus::Authority::App,
            ..gyrus::NewNode::new("session", key, gyrus::Label::none(), at)
        });
    }
    state.world.write(state, &storage, &b, at).unwrap();
}

/// Bot memory v2 (0.5.10): the upkeep reads each notice once and writes
/// what happened as an Event and its Pattern, linked to the session it
/// happened to; the session itself is never scored (an outcome an older
/// build left on it is cleared). A notice that records no outcome writes
/// nothing; one whose subject the world doesn't hold yet waits.
#[test]
fn the_upkeep_writes_what_happened_as_events_never_on_the_entity() {
    let (_dir, state) = state();
    // The upkeep runs on the wall clock: this failure has just happened.
    let wall = crate::commands::now_millis();
    sessions_at(&state, &["session:s-run"], wall);
    {
        let storage = state.storage.lock().unwrap();
        outcome_notice(
            &storage,
            "failed:s-run:1",
            "failed",
            r#"{"session_id": "s-run"}"#,
            wall,
        );
        outcome_notice(
            &storage,
            "digest:1",
            "digest",
            r#"{"session_id": "s-run"}"#,
            wall,
        );
        outcome_notice(
            &storage,
            "limit:a-x",
            "limit",
            r#"{"account_id": "a-x"}"#,
            wall,
        );
        // 0.5.9 left a score on the session.
        storage
            .raw_conn()
            .execute(
                "UPDATE gyrus_nodes SET intensity = 0.9, valence = 1 WHERE key = 'session:s-run'",
                [],
            )
            .unwrap();
        storage.world().build(state.world.graph().unwrap()).unwrap();
    }
    let passed = super::maintain::pass(&state, &|| false);
    assert_eq!((passed.events, passed.waiting), (1, 1), "{passed:?}");
    {
        let storage = state.storage.lock().unwrap();
        let snap = state.world.ready(&state, &storage).unwrap();
        let run = snap.node(snap.id_of("session:s-run").unwrap()).unwrap();
        assert_eq!((run.intensity, run.valence), (0.0, 0), "never scored");
        let pattern = super::pack::pattern_key("session_failed", "session:s-run").unwrap();
        let row = storage.world().node(&pattern).unwrap().unwrap();
        assert_eq!(row.props["count"], 1);
        assert_eq!(row.props["tally"]["outcome"]["bad"], 1);
        let about = storage
            .world()
            .linked_to("session:s-run", "involves", "pattern", 10)
            .unwrap();
        assert_eq!(about.len(), 1);
        let event = super::pack::event_key(
            "session_failed",
            "session:s-run",
            wall,
            &crate::features::schedule::zone::local(),
        )
        .unwrap();
        assert!(snap.id_of(&event).is_some());
        // The old score is cleared by the identity move (once) or by
        // dreaming (any left after it).
        assert_eq!(
            passed.migrated.cleared + passed.dreamed.settled,
            1,
            "the old score cleared"
        );
    }
    let again = super::maintain::pass(&state, &|| false);
    assert_eq!(again.events, 0, "each notice is read once");
    assert_eq!(again.waiting, 1, "the unknown account still waits");
}

/// The upgrade real users take: weeks of notices read by the first
/// pass. Each failure counts on its pattern by when it happened: twelve
/// weekly failures months ago are one pattern of 12 on 12 days whose
/// events are rolled up at once (past their retention), and calm (no
/// tier of their own); a failure an hour ago engrains its pattern. One
/// pass reads every kept notice, past one read's worth.
#[test]
fn the_first_pass_after_an_upgrade_counts_by_real_time() {
    let (_dir, state) = state();
    let wall = crate::commands::now_millis();
    let day = 86_400_000;
    let (old, recent) = ("session:s-old", "session:s-recent");
    sessions_at(&state, &[old, recent], wall - day);
    {
        let storage = state.storage.lock().unwrap();
        for n in 0..12 {
            // A failure a week, months ago.
            let at = wall - (90 + 7 * n) * day;
            outcome_notice(
                &storage,
                &format!("failed:old:{n}"),
                "failed",
                r#"{"session_id": "s-old"}"#,
                at,
            );
        }
        // More notices than one read takes before the newest outcome: one
        // pass still reaches it.
        for n in 0..(super::outcomes::PER_READ + 100) {
            outcome_notice(
                &storage,
                &format!("digest:{n}"),
                "digest",
                r#"{"session_id": "s-recent"}"#,
                wall - day,
            );
        }
        outcome_notice(
            &storage,
            "failed:recent",
            "failed",
            r#"{"session_id": "s-recent"}"#,
            wall - 3_600_000,
        );
    }
    let passed = super::maintain::pass(&state, &|| false);
    assert_eq!(passed.events, 13, "{passed:?}");
    assert_eq!(passed.consolidated.rolled_up, 12, "{passed:?}");
    let storage = state.storage.lock().unwrap();
    let snap = state.world.ready(&state, &storage).unwrap();
    let pattern = |session: &str| {
        let key = super::pack::pattern_key("session_failed", session).unwrap();
        let row = storage.world().node(&key).unwrap().unwrap();
        let entry = snap.node(snap.id_of(&key).unwrap()).unwrap().clone();
        (row, entry)
    };
    let (old_row, old_entry) = pattern(old);
    assert_eq!(old_row.props["count"], 12);
    assert_eq!(old_row.props["distinct_days"], 12);
    assert_eq!(old_row.props["rolled_up"], 12);
    assert_eq!(old_row.props["evidence_total"], 12);
    let pack = state.world.graph().unwrap().pack();
    assert!(
        gyrus::score::intensity_now(pack, &old_entry, wall) < gyrus::types::TRIVIAL,
        "months-old failures have calmed"
    );
    assert_eq!(old_entry.tier, gyrus::Tier::Short);
    let (_, recent_entry) = pattern(recent);
    assert!(
        gyrus::score::intensity_now(pack, &recent_entry, wall) > 0.45,
        "{}",
        recent_entry.intensity
    );
    assert_eq!(
        recent_entry.tier,
        gyrus::Tier::Mid,
        "an hour-old failure engrains"
    );
    for session in [old, recent] {
        let node = snap.node(snap.id_of(session).unwrap()).unwrap();
        assert_eq!(node.intensity, 0.0, "{session} is never scored");
        assert_eq!(node.as_of, wall - day, "no fresher than it was");
    }
}

/// 0.5.7 (the bank's "thx" on Home): the user's own name for a record
/// seeds the section when the question says it, never for every question
/// (an always-on preference recalled for "thx" walked to its project, and
/// "thx" was answered with it).
#[test]
fn a_name_the_question_doesnt_say_seeds_nothing() {
    let (_dir, state, world) = named_agent11();
    let asked = |question: &str| ask_plain(&state, &world, question);
    let thanks = asked("thx");
    assert!(
        !thanks.items.iter().any(|i| i.kind == "memory"),
        "{:?}",
        thanks.items
    );
    let named = asked("is the api agent done?");
    assert!(
        named
            .items
            .iter()
            .any(|i| i.kind == "memory" && i.why == "your own name for it"),
        "{:?}",
        named.items
    );
}

/// 0.5.7 (D-184, the pipeline audit's X1 and X3): before a turn the
/// records reach the world model on the app's own path (nothing written
/// when nothing changed); each node is embedded once and kept by its
/// words, and a renamed record alone is embedded again.
#[test]
fn a_turn_syncs_the_records_and_embeds_each_once_by_its_words() {
    use std::cell::Cell;
    use std::rc::Rc;
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::seven_sessions(dir.path());
    let world = crate::features::bot::world::gather(&state).unwrap();
    assert!(super::maintain::sync_entities(&state, &world, &|| false) > 0);
    assert_eq!(super::maintain::sync_entities(&state, &world, &|| false), 0);
    let embedded = Rc::new(Cell::new(0));
    let model = crate::features::bot::fake::Fake::counting(&embedded, |text| {
        crate::features::ai::engine::Embedding {
            sentence: vec![1.0, text.len() as f32],
            words: None,
        }
    });
    let fill = |most| crate::features::bot::graph_meaning::fill(&state, &model, most);
    let first = fill(64);
    assert!(first >= 7, "{first}");
    assert_eq!(embedded.get(), first);
    assert_eq!(fill(64), 0, "kept by its words");
    assert_eq!(embedded.get(), first);
    {
        let storage = state.storage.lock().unwrap();
        let accounts = storage.accounts();
        let mut account = accounts.list().unwrap().remove(0);
        "Renamed Max".clone_into(&mut account.label);
        accounts.update(&account).unwrap();
    }
    assert_eq!(fill(64), 1, "the renamed record alone");
    assert_eq!(embedded.get(), first + 1);
}

/// 0.5.7 (D-184, the must set's "how much room on work max"): a record the
/// question names in plain words seeds the walk, its node going in; a
/// name inside another word doesn't ("webhook" is not "web").
#[test]
fn a_record_the_question_names_seeds_the_walk() {
    let (_dir, state) = state();
    let world = world();
    sync(&state, &world);
    let ask = |question: &str| ask_plain(&state, &world, question);
    let named = ask("how much room is left on Work?");
    assert!(
        named
            .items
            .iter()
            .any(|i| i.kind.eq_ignore_ascii_case("account")
                && i.name == "Work"
                && i.why == "named in your question"),
        "{:?}",
        named.items
    );
    let session = ask("is agent11 done yet");
    assert!(
        session
            .items
            .iter()
            .any(|i| i.kind.eq_ignore_ascii_case("session") && i.name == "agent11"),
        "{:?}",
        session.items
    );
    assert!(
        !ask("whats a webhook")
            .items
            .iter()
            .any(|i| i.kind.eq_ignore_ascii_case("session") && i.name == "web")
    );
}

/// Bot's smart context read of the agent question, on this computer or
/// not.
fn smart(reads: &crate::features::bot::tools::app_reads::AppReads, on_device: bool) -> Vec<String> {
    use crate::features::ai::tools::reads::Reads as _;
    reads
        .smart_context(&crate::features::ai::tools::reads::SmartAsk::of(
            "tell the api agent to double-validate their work",
            on_device,
            None,
        ))
        .unwrap()
}

/// 0.5.10 (the maintainer's memory screen: seven rows read "A account"):
/// an outcome lands on `account:<folder>`, a session's account id; it
/// resolves to the Account that folder signs in to, by its name. A key
/// no Account holds resolves to nothing.
#[test]
fn an_account_key_by_its_folder_resolves_to_the_account() {
    let (_dir, state) = state();
    let mut world = world();
    world.accounts[0].folders = vec!["claude-code-folder-1".into()];
    let storage = state.storage.lock().unwrap();
    for key in [
        "account:claude-code-folder-1".to_owned(),
        juggler_core::storage::memory::world::entity_key("account", "claude-code-folder-1"),
    ] {
        let account = resolve::resolve(&storage, &world, &key, None).unwrap();
        assert_eq!(account.name, "Work", "{key}");
    }
    assert!(resolve::resolve(&storage, &world, "account:no-such-folder", None).is_none());
}

//! Bot memory v2 §10a, §11 (0.5.10, AJ-E3885): the consumers read the new
//! memory. On a fixture shaped like the maintainer's install (from its
//! description, never its data: 13 Accounts across 7 tools, 7 Claude
//! profiles over 5 of them, limit hits over two weeks with a burst) and
//! on the persona bank: smart context seeds what Bot remembers about the
//! records the question names, ranks an Account by its patterns, says
//! what it couldn't read, and answers "when" and "how often" from the
//! Pattern's own dates; the user's name and language are States;
//! about counts each sort. Judged by facts: the name, count, days and
//! date are present and right, and a claim never made is absent.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]

use std::sync::Arc;

use gyrus::{Label, NewNode};
use juggler_core::storage::memory::world::entity_key;

use super::test_support::limit_notice;
use super::tests::state;
use super::{maintain, memories, pack};
use crate::features::ai::tools::reads::Reads as _;
use crate::features::bot::dto::{BotRowInfo, BotRowKind};
use crate::features::bot::tools::app_reads::AppReads;
use crate::features::bot::world::World;
use crate::features::bot::world::tests_support::row;
use crate::state::AppState;

const HOUR: i64 = 3_600_000;
const DAY: i64 = 24 * HOUR;

/// (provider, identity hash, the Account's name, its folders): 13
/// Accounts across 7 tools; the 5 Claude ones hold 7 profiles.
const ACCOUNTS: [(&str, &str, &str, &[&str]); 13] = [
    ("anthropic", "w1", "Work", &["claude-max", "claude-max-app"]),
    (
        "anthropic",
        "p1",
        "Personal",
        &["claude-personal", "Claude Desktop Profile"],
    ),
    ("anthropic", "t1", "Team", &["claude-team"]),
    ("anthropic", "l1", "Lab", &["claude-lab"]),
    ("anthropic", "c1", "Client", &["claude-client"]),
    ("openai", "o1", "Codex", &["codex-1"]),
    ("openai", "o2", "Codex Team", &["codex-2"]),
    ("openai", "o3", "Codex Lab", &["codex-3"]),
    ("google", "g1", "Gemini", &["gemini-1"]),
    ("cursor", "u1", "Cursor", &["cursor-1"]),
    ("opencode", "e1", "OpenCode", &["opencode-1"]),
    ("xai", "x1", "Grok", &["grok-1"]),
    ("github", "h1", "Copilot", &["copilot-1"]),
];

/// The fixture's now: the real clock (the app's sentences read it).
fn now() -> i64 {
    crate::commands::now_millis()
}

fn account_id(provider: &str, hash: &str) -> String {
    juggler_core::storage::subscription_id(provider, hash)
}

/// The maintainer's shape: the Accounts and their folders in the store
/// (the identity map reads them), the Accounts screen's rows.
fn maintainer(state: &Arc<AppState>, now_ms: i64) -> World {
    let storage = state.storage.lock().unwrap();
    let dir = std::path::PathBuf::from("/tmp/fixture");
    let subs = storage.subscriptions();
    let mut accounts = Vec::new();
    for (provider, hash, name, folders) in ACCOUNTS {
        let id = subs.upsert(provider, hash, 1).unwrap();
        for folder in folders {
            storage
                .accounts()
                .insert(&crate::test_support::account(
                    folder,
                    "claude-code",
                    name,
                    dir.clone(),
                ))
                .unwrap();
            subs.set_folder(folder, Some(&id)).unwrap();
        }
        accounts.push(BotRowInfo {
            id: id.clone(),
            folders: folders.iter().map(|f| (*f).to_owned()).collect(),
            ..row(BotRowKind::Account, name, None)
        });
    }
    World {
        now_ms,
        accounts,
        ..World::default()
    }
}

/// A limit notice on `folder` at `at`.
fn limit_hit(state: &Arc<AppState>, folder: &str, at: i64) {
    let storage = state.storage.lock().unwrap();
    limit_notice(&storage, format!("limit:{folder}:{at}"), folder, at);
}

/// Work hit its limit 7 times on 5 days (a burst of 3 in one hour on the
/// first), through both its folders; Personal once; the rest never.
fn hits(state: &Arc<AppState>, now_ms: i64) {
    let first = now_ms - 12 * DAY;
    for n in 0..3 {
        limit_hit(state, "claude-max", first + n * 10 * 60_000);
    }
    for (n, folder) in [
        (9, "claude-max-app"),
        (6, "claude-max"),
        (3, "claude-max-app"),
        (1, "claude-max"),
    ] {
        limit_hit(state, folder, now_ms - n * DAY);
    }
    limit_hit(state, "claude-personal", now_ms - 2 * DAY);
}

/// The maintainer's shape at the real clock, kept by one upkeep pass
/// (Work's and Personal's limit hits first, when `with_hits`).
struct Kept {
    _dir: tempfile::TempDir,
    state: Arc<AppState>,
    now_ms: i64,
    world: World,
    pass: maintain::Passed,
}

fn kept(with_hits: bool) -> Kept {
    let (dir, state) = state();
    let now_ms = now();
    let world = maintainer(&state, now_ms);
    if with_hits {
        hits(&state, now_ms);
    }
    let pass = maintain::pass_over(&state, &|| false, &|| Some(world.clone()));
    Kept {
        _dir: dir,
        state,
        now_ms,
        world,
        pass,
    }
}

/// The smart context's lines for `question` over the records `world`
/// (the maintainer's shape: its rows, as the Accounts screen has them).
fn context(
    state: &Arc<AppState>,
    world: &World,
    question: &str,
    talked: &[BotRowInfo],
) -> Vec<String> {
    super::assemble::assemble(
        state,
        &super::assemble::Ask {
            question,
            world,
            rows: talked,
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
    .lines
}

/// The lines the `world` tool reads for `question` (and `about`), over
/// the records the app gathers (a persona's).
fn lines(state: &Arc<AppState>, question: &str, about: &[BotRowInfo]) -> Vec<String> {
    let reads = AppReads::new(state, now());
    reads
        .world_cited(question, about)
        .unwrap()
        .into_iter()
        .map(|(line, _)| line)
        .collect()
}

/// §11.2 and §11.5 on the maintainer's shape: one Pattern for Work with
/// its 7 hits on 5 days (the burst one day), reached by naming Work, its
/// line saying how often and since when; Personal's single hit is its
/// own; an Account that never hit its limit gets no such line (§11.6).
#[test]
fn a_named_accounts_pattern_says_how_often_and_since_when() {
    let Kept {
        _dir,
        state,
        world,
        pass,
        ..
    } = kept(true);
    assert_eq!(pass.events, 8, "{pass:?}");
    let work = account_id("anthropic", "w1");
    {
        let storage = state.storage.lock().unwrap();
        let key = pack::pattern_key("limit_hit", &entity_key("account", &work)).unwrap();
        let pattern = storage.world().node(&key).unwrap().unwrap();
        assert_eq!(pattern.props["count"], 7);
        assert_eq!(pattern.props["distinct_days"], 5);
    }
    let said = context(&state, &world, "when did Work last hit its limit?", &[]);
    let pattern = said
        .iter()
        .find(|l| l.contains("Work\u{201d} hit its usage limit"))
        .unwrap_or_else(|| panic!("no pattern line: {said:#?}"));
    assert!(pattern.contains("7 times on 5 days since"), "{pattern}");
    assert!(
        said.iter()
            .any(|l| l.starts_with("Account \u{201c}Work\u{201d}")),
        "the Account itself: {said:#?}"
    );
    // Asked about Grok, nothing says Grok hit a limit; AJ-E3888: its
    // line says none is on record, as others' are.
    let grok = context(&state, &world, "has Grok ever hit its limit?", &[]);
    assert!(
        !grok.iter().any(|l| l.contains("Grok")
            && l.contains("hit its usage limit")
            && !l.contains("none on record")),
        "{grok:#?}"
    );
    assert!(
        grok.iter().any(|l| l.contains("Grok")
            && l.contains("it hit its usage limit: never, as far as AI Juggler has seen")),
        "{grok:#?}"
    );
}

/// §7.6, §10a: an Account's rank is raised by its Patterns (derived at
/// rank time, never stored): Work, with 7 hits, before Personal, with
/// one, before Grok, with none, when the question names all three.
#[test]
fn an_accounts_patterns_raise_its_rank() {
    let Kept {
        _dir,
        state,
        now_ms,
        world,
        ..
    } = kept(true);
    let key = |hash: &str| entity_key("account", &account_id("anthropic", hash));
    {
        let storage = state.storage.lock().unwrap();
        let reader = storage.world();
        let work = memories::salience(&reader, &key("w1"), now_ms);
        let personal = memories::salience(&reader, &key("p1"), now_ms);
        let lab = memories::salience(&reader, &key("l1"), now_ms);
        assert!(work > personal && personal > 0.0, "{work} {personal}");
        assert!(lab.abs() < f32::EPSILON, "{lab}");
        // Nothing is written on the entity itself.
        let row = reader.node(&key("w1")).unwrap().unwrap();
        assert!(row.intensity.abs() < f32::EPSILON && row.valence == 0);
    }
    let said = context(&state, &world, "how are Lab, Personal and Work doing?", &[]);
    let at = |name: &str| {
        said.iter()
            .position(|l| l.starts_with(&format!("Account \u{201c}{name}\u{201d}")))
            .unwrap_or_else(|| panic!("no {name}: {said:#?}"))
    };
    assert!(at("Work") < at("Personal"), "{said:#?}");
    assert!(at("Personal") < at("Lab"), "{said:#?}");
}

/// §10a: a node the walk ranks in that can't be read now (its session is
/// gone) is said as left out, by its name snapshot, and takes no place
/// among the lines.
#[test]
fn a_node_that_cant_be_read_is_said_as_skipped() {
    let Kept {
        _dir,
        state,
        now_ms,
        world,
        ..
    } = kept(false);
    let gone = "s-gone";
    {
        let storage = state.storage.lock().unwrap();
        let key = pack::entity_key("session", gone).unwrap();
        let mut props = juggler_core::storage::memory::world::entity_props("session", gone);
        props["name"] = serde_json::json!("old-branch");
        let mut batch = gyrus::Batch::new();
        batch.node(NewNode {
            props,
            tier: gyrus::Tier::Long,
            ..NewNode::new("session", &key, Label::none(), now_ms - DAY)
        });
        state.world.write(&state, &storage, &batch, now_ms).unwrap();
    }
    let talked = crate::features::bot::world::empty_row(
        BotRowKind::Session,
        gone.to_owned(),
        "old-branch".to_owned(),
    );
    let question = "what happened to it?";
    let said = context(&state, &world, question, std::slice::from_ref(&talked));
    assert!(
        !said.iter().any(|l| l.contains("old-branch")),
        "a gone session is no line: {said:#?}"
    );
    assert_eq!(
        state.world.skipped_for(question),
        vec!["Session \u{201c}old-branch\u{201d}".to_owned()]
    );
}

/// §10a: the user's name and language are States on their own node
/// (functional: a new name closes the old one), read by the card; the
/// State is said with whose it is; forgetting the name forgets its State.
#[test]
fn the_users_name_and_language_are_states() {
    let Kept {
        _dir, state, world, ..
    } = kept(false);
    let memory = crate::features::bot::memory::remember_name;
    memory(&state, &world, "Sam", "t-1").unwrap().unwrap();
    crate::features::bot::memory::remember_lang(&state, &world, "de", "t-2")
        .unwrap()
        .unwrap();
    let told = |state: &Arc<AppState>| {
        let storage = state.storage.lock().unwrap();
        crate::features::bot::user_card::told(&storage, 3)
    };
    let card = told(&state);
    assert_eq!(card.name.as_deref(), Some("Sam"));
    assert_eq!(card.lang.as_deref(), Some("de"));
    memory(&state, &world, "Sammy", "t-3").unwrap().unwrap();
    assert_eq!(told(&state).name.as_deref(), Some("Sammy"));
    let states = |state: &Arc<AppState>| -> Vec<(String, bool)> {
        let storage = state.storage.lock().unwrap();
        storage
            .world()
            .linked_to(super::link::USER_KEY, "involves", "state", 20)
            .unwrap()
            .into_iter()
            .filter(|r| r.props["predicate"] == "name_is")
            .map(|r| {
                (
                    r.props["object"].as_str().unwrap().to_owned(),
                    r.valid_to.is_none(),
                )
            })
            .collect()
    };
    let mut names = states(&state);
    names.sort();
    assert_eq!(
        names,
        vec![("Sam".to_owned(), false), ("Sammy".to_owned(), true)],
        "the old name closed, the new one current"
    );
    {
        let storage = state.storage.lock().unwrap();
        let current = storage
            .world()
            .linked_to(super::link::USER_KEY, "involves", "state", 20)
            .unwrap()
            .into_iter()
            .find(|r| r.props["object"] == "Sammy")
            .unwrap();
        let resolved = super::resolve::resolve(&storage, &world, &current.key, None).unwrap();
        assert!(
            resolved.line.contains("\u{201c}Sammy\u{201d}"),
            "{}",
            resolved.line
        );
        assert!(resolved.line.contains("you said"), "{}", resolved.line);
    }
    crate::features::bot::memory::forget(&state, crate::features::bot::memory::NAME_KEY).unwrap();
    assert!(states(&state).is_empty(), "the name's States went with it");
    assert_eq!(told(&state).name, None);
    assert_eq!(told(&state).lang.as_deref(), Some("de"));
}

/// §10a, §13.9: about counts each memory sort by SQLite and says it.
#[test]
fn about_counts_each_sort() {
    let Kept {
        _dir,
        state,
        now_ms,
        ..
    } = kept(true);
    let said = crate::features::bot::about::lines(&state, "memory", false, now_ms, &[]);
    let line = said
        .iter()
        .find(|l| l.starts_with("- Bot keeps "))
        .unwrap_or_else(|| panic!("{said:#?}"));
    // The patterns the What Bot remembers screen lists (Work's limit hits;
    // Personal's one hit is no pattern yet), counted in a plain sentence,
    // the same number the screen shows. Events aren't counted: Bot is never
    // given them as rows, and a count of things it can't name invites a
    // made-up list.
    let shown = {
        let storage = state.storage.lock().unwrap();
        crate::features::bot::memory_screen::summary(&storage)
            .expect("the screen's summary")
            .sorts
            .iter()
            .find(|sort| sort.sort == "pattern")
            .map_or(0, |sort| sort.count)
    };
    assert!(shown > 0, "{line}");
    let word = if shown == 1 { "pattern" } else { "patterns" };
    assert!(line.contains(&format!(" {shown} {word}")), "{line}");
    assert!(!line.contains(" events"), "{line}");
}

/// The persona bank (§11): each persona's first Account, hit 3 times on 2
/// days through one of its folders, has its Pattern in the context when
/// the question names it, with its count and days.
#[test]
fn the_persona_banks_accounts_bring_their_patterns() {
    for persona in crate::features::bot::personas::PERSONAS {
        let fx = crate::features::bot::personas::fixture(persona).unwrap();
        let world = crate::features::bot::world::gather(&fx.state).unwrap();
        let Some(account) = world
            .accounts
            .iter()
            .find(|a| !a.title.trim().is_empty() && !a.name_hidden)
        else {
            continue;
        };
        let folder = account
            .folders
            .first()
            .cloned()
            .unwrap_or_else(|| account.id.clone());
        let now_ms = now();
        // Two at noon two days back (never split over midnight), one an
        // hour ago: 3 times on 2 days at any hour of the run.
        let two_days_back = crate::features::bot::personas::midday_of(now_ms - 2 * DAY);
        for at in [two_days_back, two_days_back + HOUR, now_ms - HOUR] {
            limit_hit(&fx.state, &folder, at);
        }
        maintain::pass_over(&fx.state, &|| false, &|| Some(world.clone()));
        let question = format!("how often did {} hit its limit?", account.title);
        let said = lines(&fx.state, &question, &[]);
        let quoted = format!("\u{201c}{}\u{201d} hit its usage limit", account.title);
        let line = said
            .iter()
            .find(|l| l.contains(&quoted))
            .unwrap_or_else(|| panic!("{persona}: no {quoted}: {said:#?}"));
        assert!(
            line.contains("3 times on 2 days since"),
            "{persona}: {line}"
        );
    }
}

/// AJ-E3886's "max" case: a record the question names whole seeds by its
/// name; its words are no keyword search for the others sharing one.
#[test]
fn a_named_records_words_search_for_nothing_else() {
    let mut world = maintainer_rows(&["Work Max", "Personal Max"]);
    world.projects.push(crate::features::bot::world::Named {
        id: "p-web".to_owned(),
        name: "web".to_owned(),
    });
    assert_eq!(
        super::assemble::unnamed_words(&world, "How much room on Work Max?"),
        "how much room on"
    );
    assert_eq!(
        super::assemble::unnamed_words(&world, "is web on work max or personal max"),
        "is on or"
    );
    assert_eq!(
        super::assemble::unnamed_words(&world, "which max plan"),
        "which max plan"
    );
}

/// Accounts named `names`, nothing else.
fn maintainer_rows(names: &[&str]) -> World {
    World {
        now_ms: now(),
        accounts: names
            .iter()
            .enumerate()
            .map(|(n, name)| BotRowInfo {
                id: format!("acct-{n}"),
                ..row(BotRowKind::Account, name, None)
            })
            .collect(),
        ..World::default()
    }
}

/// AJ-E3886's walks: of two sessions alike in all but when they last
/// moved, the one active now ranks first, though the old one was written
/// first (a tie went to the lower node id).
#[test]
fn a_session_active_now_ranks_before_an_old_one() {
    let (_dir, state) = state();
    let now_ms = now();
    let session = |id: &str, title: &str, at: i64| BotRowInfo {
        id: id.to_owned(),
        project: Some("web".to_owned()),
        project_id: Some("p-web".to_owned()),
        at_ms: Some(at),
        ..row(
            BotRowKind::Session,
            title,
            Some(crate::features::bot::dto::BotState::Idle),
        )
    };
    let world = World {
        now_ms,
        sessions: vec![
            session("s-old", "footer copy", now_ms - 20 * DAY),
            session("s-new", "header copy", now_ms - HOUR),
        ],
        projects: vec![crate::features::bot::world::Named {
            id: "p-web".to_owned(),
            name: "web".to_owned(),
        }],
        ..World::default()
    };
    maintain::pass_over(&state, &|| false, &|| Some(world.clone()));
    let said = context(&state, &world, "what is going on in web?", &[]);
    let at = |name: &str| {
        said.iter()
            .position(|l| l.starts_with(&format!("session \u{201c}{name}\u{201d}")))
            .unwrap_or_else(|| panic!("no {name}: {said:#?}"))
    };
    assert!(at("header copy") < at("footer copy"), "{said:#?}");
}

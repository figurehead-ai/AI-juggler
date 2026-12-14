//! Bot memory v2 §11.3, §12 (0.5.10): the one-time move on a fixture
//! shaped like the maintainer's install (from its description, never its
//! data): 14 account nodes, 7 of them live under folder keys and 7
//! matching nothing; then the lifecycle rules; then the persona bank's
//! data, which must still resolve. Generic names only.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]

use std::collections::BTreeSet;
use std::sync::Arc;

use gyrus::{Batch, Label, NewLink, NewNode};
use juggler_core::model::AccountId;
use juggler_core::storage::Storage;
use juggler_core::storage::memory::world::entity_key;

use super::super::tests::state;
use super::super::{lifecycle, maintain, migrate, sync};
use crate::features::bot::dto::{BotRowInfo, BotRowKind};
use crate::features::bot::world::World;
use crate::features::bot::world::tests_support::row;
use crate::state::AppState;

/// 2026-12-14 12:00 UTC.
const NOW: i64 = 1_797_249_600_000;
const DAY: i64 = 86_400_000;

/// The live folders: (folder, its name, its Account's identity hash, or
/// none). Two of one Account, as a CLI profile and a Desktop app share
/// one; a Desktop app's folder with a space; one signed in to none.
const LIVE: [(&str, &str, Option<&str>); 7] = [
    ("claude-max", "Work Max", Some("w1")),
    ("claude-max-app", "Claude app · Work", Some("w1")),
    ("codex-1", "Codex", Some("c1")),
    ("Claude Desktop Profile", "Personal app", Some("p1")),
    ("gemini-1", "Gemini", Some("g1")),
    ("cursor-1", "Cursor", Some("u1")),
    ("opencode-1", "OpenCode", None),
];

/// The 7 account nodes that match no live folder: a removed folder still
/// signed in to Work, a removed one signed in to none, a removed Account
/// named like a live one, and four ids no record names any more.
const STALE: [&str; 7] = [
    "claude-old",
    "claude-trial",
    "acct:anthropic:gone",
    "acct-x1",
    "acct-x2",
    "claude-tmp",
    "Gone Folder With Space",
];

fn acct(hash: &str) -> String {
    juggler_core::storage::subscription_id("anthropic", hash)
}

/// The Account rows the records hold now (the Accounts screen's).
fn world() -> World {
    let mut accounts: Vec<BotRowInfo> = [
        ("w1", "Work"),
        ("c1", "Codex"),
        ("p1", "Personal"),
        ("g1", "Gemini"),
        ("u1", "Cursor"),
    ]
    .iter()
    .map(|(hash, name)| BotRowInfo {
        id: acct(hash),
        ..row(BotRowKind::Account, name, None)
    })
    .collect();
    accounts.push(BotRowInfo {
        id: "opencode-1".into(),
        ..row(BotRowKind::Account, "OpenCode", None)
    });
    World {
        now_ms: NOW,
        accounts,
        sessions: vec![BotRowInfo {
            id: "s-1".into(),
            ..row(BotRowKind::Session, "release notes", None)
        }],
        ..World::default()
    }
}

/// An entity node as 0.5.9 wrote it. Its folded outcome (`intensity`)
/// is set by [`fold_outcomes`] straight in the store: since 0.5.10 the
/// gate refuses an outcome on an entity (Bot memory v2 §7.6).
fn node(kind: &str, id: &str, _intensity: f32) -> NewNode {
    let key = entity_key(kind, id);
    NewNode {
        props: juggler_core::storage::memory::world::entity_props(kind, id),
        tier: gyrus::Tier::Long,
        ..NewNode::new(kind, &key, Label::none(), NOW - 20 * DAY)
    }
}

/// 0.5.9's graph: the 14 legacy account nodes (each with a 0.5.7
/// outcome folded in), two Accounts 0.5.9 already keyed by their own id,
/// and facts and a turn about the legacy ones. Written before the
/// folders are known, as 0.5.9 wrote them.
/// 0.5.7–0.5.9's outcomes folded into entity nodes, written as those
/// builds left them (the gate refuses them now), the index rebuilt.
fn fold_outcomes(state: &Arc<AppState>, storage: &Storage, outcomes: &[(String, f32)]) {
    for (key, intensity) in outcomes {
        storage
            .raw_conn()
            .execute(
                "UPDATE gyrus_nodes SET intensity = ?1, valence = -1 WHERE key = ?2",
                rusqlite::params![f64::from(*intensity), key],
            )
            .unwrap();
    }
    storage.world().build(state.world.graph().unwrap()).unwrap();
}

fn legacy_graph(state: &Arc<AppState>) {
    let storage = state.storage.lock().unwrap();
    state.world.ready(state, &storage).unwrap();
    let mut b = Batch::new();
    let mut outcomes: Vec<(String, f32)> = LIVE
        .iter()
        .map(|(folder, _, _)| (entity_key("account", folder), 0.6))
        .collect();
    outcomes.extend(STALE.iter().map(|id| (entity_key("account", id), 0.4)));
    outcomes.extend(["w1", "c1"].map(|h| (entity_key("account", &acct(h)), 0.5)));
    outcomes.push((entity_key("session", "s-1"), 0.5));
    for (folder, _, _) in LIVE {
        b.node(node("account", folder, 0.6));
    }
    for id in STALE {
        b.node(node("account", id, 0.4));
    }
    for hash in ["w1", "c1"] {
        b.node(node("account", &acct(hash), 0.5));
    }
    b.node(node("session", "s-1", 0.5))
        .node(NewNode::new("fact", "fact:m1", Label::none(), NOW))
        .node(NewNode::new("fact", "fact:m2", Label::none(), NOW))
        .node(NewNode::new("fact", "fact:m3", Label::none(), NOW))
        .link(NewLink::new(
            "fact:m1",
            "about",
            "account:claude-max",
            "record",
        ))
        .link(NewLink::new(
            "fact:m2",
            "about",
            "account:codex-1",
            "record",
        ))
        .link(NewLink::new(
            "fact:m3",
            "about",
            "account:acct-x1",
            "record",
        ))
        .node(NewNode::new("turn_summary", "turn:t1", Label::none(), NOW))
        .link(NewLink::new(
            "turn:t1",
            "asked_about",
            "account:claude-max-app",
            "turn",
        ));
    let (_, refused) = state
        .world
        .write_counted(state, &storage, &b, NOW - 20 * DAY);
    assert_eq!(refused, 0);
    fold_outcomes(state, &storage, &outcomes);
    storage
        .app_settings()
        .set(super::super::outcomes::AFTER, "50")
        .unwrap();
}

/// The folders and Accounts as the stores keep them.
fn folders(storage: &Storage) {
    let dir = std::path::PathBuf::from("/tmp/fixture");
    let subs = storage.subscriptions();
    let accounts = storage.accounts();
    for (folder, label, hash) in LIVE {
        accounts
            .insert(&crate::test_support::account(
                folder,
                "claude-code",
                label,
                dir.clone(),
            ))
            .unwrap();
        if let Some(hash) = hash {
            let id = subs.upsert("anthropic", hash, 1).unwrap();
            subs.set_folder(folder, Some(&id)).unwrap();
        }
    }
    for (folder, label, hash) in [
        ("claude-old", "Old work", Some("w1")),
        ("claude-trial", "Trial", None),
    ] {
        accounts
            .insert(&crate::test_support::account(
                folder,
                "claude-code",
                label,
                dir.clone(),
            ))
            .unwrap();
        if let Some(hash) = hash {
            subs.set_folder(folder, Some(&acct(hash))).unwrap();
        }
        accounts.mark_removed(&AccountId::new(folder)).unwrap();
    }
    // A removed Account the user had named like a live one.
    let gone = subs.upsert("anthropic", "gone", 1).unwrap();
    assert_eq!(gone, "acct:anthropic:gone");
    subs.rename(&gone, Some("Work")).unwrap();
    storage
        .raw_conn()
        .execute(
            "UPDATE subscriptions SET removed_at = 2 WHERE id = ?1",
            [&gone],
        )
        .unwrap();
}

fn count(storage: &Storage, sql: &str) -> i64 {
    storage.raw_conn().query_row(sql, [], |r| r.get(0)).unwrap()
}

fn prop(storage: &Storage, key: &str, prop: &str) -> Option<String> {
    let value: rusqlite::types::Value = storage
        .raw_conn()
        .query_row(
            &format!("SELECT json_extract(props, '$.{prop}') FROM gyrus_nodes WHERE key = ?1"),
            [key],
            |r| r.get::<_, rusqlite::types::Value>(0),
        )
        .unwrap_or(rusqlite::types::Value::Null);
    match value {
        rusqlite::types::Value::Text(text) => Some(text),
        rusqlite::types::Value::Integer(n) => Some(n.to_string()),
        _ => None,
    }
}

fn linked(storage: &Storage, src: &str, link: &str, dst: &str) -> bool {
    storage
        .raw_conn()
        .query_row(
            "SELECT COUNT(*) FROM gyrus_links l JOIN gyrus_nodes s ON s.id = l.src
               JOIN gyrus_nodes d ON d.id = l.dst
              WHERE s.key = ?1 AND l.kind = ?2 AND d.key = ?3",
            [src, link, dst],
            |r| r.get::<_, i64>(0),
        )
        .unwrap()
        > 0
}

/// §11.3 on the maintainer's shape: the legacy `account:<folder>` nodes
/// move to their Account (no orphan, no "A account", no lost link), each
/// folder is a profile linked to its Account, the folded outcomes are
/// cleared and the notices replay from the start, what no record names is
/// retired, a name match is only a candidate; and a second run changes
/// nothing.
#[test]
fn the_move_on_the_maintainers_shape() {
    let (_dir, state) = state();
    legacy_graph(&state);
    {
        let storage = state.storage.lock().unwrap();
        folders(&storage);
        assert_eq!(
            count(
                &storage,
                "SELECT COUNT(*) FROM gyrus_nodes WHERE kind = 'account'"
            ),
            16
        );
    }
    let world = world();
    let passed = maintain::pass_over(&state, &|| false, &|| Some(world.clone()));
    let moved = passed.migrated;
    assert!(moved.ran, "{passed:?}");
    // 6 live folders signed in to an Account, and the removed one still
    // signed in to Work.
    assert_eq!(moved.merged, 7, "{moved:?}");
    assert_eq!(
        moved.cleared,
        16 - 7 + 1,
        "every account left and the session: {moved:?}"
    );
    let storage = state.storage.lock().unwrap();
    let work = entity_key("account", &acct("w1"));
    let codex = entity_key("account", &acct("c1"));
    for (folder, _, hash) in LIVE {
        let old = entity_key("account", folder);
        let gone = count(
            &storage,
            &format!("SELECT COUNT(*) FROM gyrus_nodes WHERE key = '{old}'"),
        ) == 0;
        assert_eq!(gone, hash.is_some(), "{folder}");
    }
    assert_eq!(
        prop(&storage, "account:claude-old", "name"),
        None,
        "merged, no orphan"
    );
    // No lost link: the facts and the turn now point at the Account.
    assert!(linked(&storage, "fact:m1", "about", &work));
    assert!(linked(&storage, "turn:t1", "asked_about", &work));
    assert!(linked(&storage, "fact:m2", "about", &codex));
    // The folders and the old keys are the Account's aliases.
    let aliases: BTreeSet<String> = storage
        .raw_conn()
        .prepare("SELECT a.alias FROM gyrus_aliases a JOIN gyrus_nodes n ON n.id = a.node WHERE n.key = ?1")
        .unwrap()
        .query_map([&work], |r| r.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    for alias in [
        "claude-max",
        "claude-max-app",
        "claude-old",
        "account:claude-max",
    ] {
        assert!(aliases.contains(alias), "{alias}: {aliases:?}");
    }
    // Each live folder is a profile, linked to its Account.
    for (folder, label, hash) in LIVE {
        let profile = entity_key("profile", folder);
        assert_eq!(
            prop(&storage, &profile, "name").as_deref(),
            Some(label),
            "{folder}"
        );
        if let Some(hash) = hash {
            assert!(
                linked(
                    &storage,
                    &profile,
                    "uses_account",
                    &entity_key("account", &acct(hash))
                ),
                "{folder}"
            );
        }
    }
    // The folded outcomes are gone; the notices are read again.
    assert_eq!(
        count(
            &storage,
            "SELECT COUNT(*) FROM gyrus_nodes WHERE intensity > 0"
        ),
        0
    );
    assert_eq!(
        storage
            .app_settings()
            .get(super::super::outcomes::AFTER)
            .unwrap()
            .as_deref(),
        Some("0")
    );
    // What no record names is retired, its memory with it; a removed
    // folder or Account still named keeps its name, and a name like a
    // live one's is a candidate only.
    assert_eq!(moved.retired, 4, "{moved:?}");
    for id in ["acct-x1", "acct-x2", "claude-tmp", "Gone Folder With Space"] {
        let key = entity_key("account", id);
        assert!(prop(&storage, &key, "retired_at").is_some(), "{id}");
        let closed = count(
            &storage,
            &format!(
                "SELECT COUNT(*) FROM gyrus_nodes WHERE key = '{key}' AND valid_to IS NOT NULL"
            ),
        );
        assert_eq!(closed, 1, "{id}");
    }
    assert_eq!(
        prop(&storage, "account:claude-trial", "name").as_deref(),
        Some("Trial")
    );
    let closed = count(
        &storage,
        "SELECT COUNT(*) FROM gyrus_nodes WHERE key = 'fact:m3' AND valid_to IS NOT NULL",
    );
    assert_eq!(
        closed, 0,
        "the move retires; a memory goes with it only by the lifecycle's rule"
    );
    let gone = entity_key("account", "acct:anthropic:gone");
    assert_eq!(prop(&storage, &gone, "name").as_deref(), Some("Work"));
    assert!(linked(&storage, &gone, "maybe_same", &work), "a candidate");
    assert!(
        count(
            &storage,
            &format!("SELECT COUNT(*) FROM gyrus_nodes WHERE key = '{gone}'")
        ) == 1,
        "never merged on a name"
    );
    // No "A account": every account node still read has its name.
    let unnamed = count(
        &storage,
        "SELECT COUNT(*) FROM gyrus_nodes WHERE kind IN ('account', 'profile')
            AND valid_to IS NULL AND json_extract(props, '$.name') IS NULL",
    );
    assert_eq!(unnamed, 0);
    let before = (
        count(&storage, "SELECT COUNT(*) FROM gyrus_nodes"),
        count(&storage, "SELECT COUNT(*) FROM gyrus_links"),
    );
    // Idempotent: run again, it finds nothing to move, name or clear.
    let graph = state.world.graph().unwrap();
    let again = migrate::run(&state, &storage, graph, &world, NOW);
    assert_eq!(
        (
            again.merged,
            again.cleared,
            again.named,
            again.retired,
            again.candidates
        ),
        (0, 0, 0, 0, 0),
        "{again:?}"
    );
    drop(storage);
    let pass = maintain::pass_over(&state, &|| false, &|| Some(world.clone()));
    assert!(!pass.migrated.ran && pass.entities == 0, "{pass:?}");
    let storage = state.storage.lock().unwrap();
    assert_eq!(
        before,
        (
            count(&storage, "SELECT COUNT(*) FROM gyrus_nodes"),
            count(&storage, "SELECT COUNT(*) FROM gyrus_links"),
        )
    );
}

/// After the move, a writer that still keys an Account by its folder
/// lands on the Account (a world write is made canonical), and a node
/// written past it (straight to the store) is merged by the next pass.
#[test]
fn a_folder_key_written_later_lands_on_the_account() {
    let (_dir, state) = state();
    let world = world();
    {
        let storage = state.storage.lock().unwrap();
        folders(&storage);
    }
    maintain::pass_over(&state, &|| false, &|| Some(world.clone()));
    let work = entity_key("account", &acct("w1"));
    let storage = state.storage.lock().unwrap();
    let mut b = Batch::new();
    b.node(node("account", "claude-max", 0.0))
        .node(NewNode::new("memory", "memory:m9", Label::none(), NOW))
        .link(NewLink::new(
            "memory:m9",
            "about",
            "account:claude-max",
            "record",
        ));
    state.world.write(&state, &storage, &b, NOW).unwrap();
    assert!(linked(&storage, "memory:m9", "about", &work));
    assert_eq!(
        count(
            &storage,
            "SELECT COUNT(*) FROM gyrus_nodes WHERE key = 'account:claude-max'"
        ),
        0
    );
    // Straight to the store, past the canonical write: merged next pass.
    let writer = juggler_core::storage::memory::Writers::for_tests().world;
    let graph = state.world.graph().unwrap();
    storage
        .memory()
        .write_world(
            &writer,
            &crate::features::ai::memory::RedactionSecrets,
            graph,
            &b,
            NOW,
        )
        .unwrap();
    assert_eq!(
        count(
            &storage,
            "SELECT COUNT(*) FROM gyrus_nodes WHERE key = 'account:claude-max'"
        ),
        1
    );
    drop(storage);
    let pass = maintain::pass_over(&state, &|| false, &|| Some(world.clone()));
    assert_eq!(pass.migrated.merged, 1, "{pass:?}");
    let storage = state.storage.lock().unwrap();
    assert_eq!(
        count(
            &storage,
            "SELECT COUNT(*) FROM gyrus_nodes WHERE key = 'account:claude-max'"
        ),
        0
    );
}

/// §5's lifecycle by the kind's row: gone from the records, an entity is
/// marked missing; past its `retire_when` it is retired with its name
/// kept and its memories closed with it (what the user stated stays);
/// where its list is read up to a cap it goes dormant instead; back in
/// the records, the sync writes it back whole.
#[test]
fn an_entity_goes_missing_then_retired_or_dormant_and_comes_back() {
    let (_dir, state) = state();
    let mut world = World {
        now_ms: NOW,
        sessions: vec![BotRowInfo {
            id: "s-1".into(),
            ..row(BotRowKind::Session, "release notes", None)
        }],
        tasks: vec![BotRowInfo {
            id: "t-1".into(),
            ..row(BotRowKind::Task, "Fix the footer", None)
        }],
        ..World::default()
    };
    let graph = state.world.graph().unwrap();
    let write = |batch: &Batch, at: i64| {
        let storage = state.storage.lock().unwrap();
        state.world.write(&state, &storage, batch, at).unwrap();
    };
    let plan = |world: &World, now: i64, partial: &[&'static str]| {
        let storage = state.storage.lock().unwrap();
        let snap = state.world.ready(&state, &storage);
        let identity = super::super::identity::Identity::load(&storage);
        let keys = sync::seen(world, &identity).0.into_keys();
        let known = sync::Known::read(&storage, snap.as_deref());
        lifecycle::batch(
            &known,
            &lifecycle::Presence::of(keys, partial),
            snap.as_deref(),
            graph.pack(),
            now,
        )
    };
    let synced = |world: &World, now: i64| {
        let storage = state.storage.lock().unwrap();
        let snap = state.world.ready(&state, &storage);
        sync::batch(&storage, snap.as_deref(), graph.pack(), world, now)
    };
    write(&synced(&world, NOW), NOW);
    let mut b = Batch::new();
    b.node(NewNode::new("memory", "memory:said", Label::none(), NOW))
        .node(NewNode {
            authority: gyrus::Authority::User,
            ..NewNode::new("memory", "memory:user", Label::none(), NOW)
        })
        .link(NewLink::new(
            "memory:said",
            "about",
            "session:s-1",
            "record",
        ))
        .link(NewLink::new(
            "memory:user",
            "about",
            "session:s-1",
            "record",
        ));
    write(&b, NOW);
    assert!(
        plan(&world, NOW, &[]).0.is_empty(),
        "everything here: nothing to do"
    );
    // Both go from the records.
    world.sessions.clear();
    world.tasks.clear();
    let (b, lived) = plan(&world, NOW, &[]);
    assert_eq!(lived.missing, 2, "{lived:?}");
    write(&b, NOW);
    // 30 days on: the session is retired (its list is whole), the task
    // is dormant (its list is read up to a cap).
    let later = NOW + 31 * DAY;
    let (b, lived) = plan(&world, later, &["task"]);
    assert_eq!(
        (lived.retired, lived.dormant, lived.closed),
        (1, 1, 1),
        "{lived:?}"
    );
    write(&b, later);
    assert!(
        plan(&world, later + DAY, &["task"]).0.is_empty(),
        "each once"
    );
    {
        let storage = state.storage.lock().unwrap();
        assert_eq!(
            prop(&storage, "session:s-1", "name").as_deref(),
            Some("release notes"),
            "its name kept"
        );
        let closed = |key: &str| {
            count(
                &storage,
                &format!(
                    "SELECT COUNT(*) FROM gyrus_nodes WHERE key = '{key}' AND valid_to IS NOT NULL"
                ),
            )
        };
        assert_eq!(closed("session:s-1"), 1);
        assert_eq!(closed("memory:said"), 1, "its memory goes with it");
        assert_eq!(closed("memory:user"), 0, "what the user stated stays");
        assert_eq!(
            count(
                &storage,
                "SELECT COUNT(*) FROM gyrus_nodes WHERE key = 'task:t-1' AND archived_at IS NOT NULL"
            ),
            1
        );
    }
    // Back in the records: written back whole, marks cleared.
    world.sessions.push(BotRowInfo {
        id: "s-1".into(),
        ..row(BotRowKind::Session, "release notes", None)
    });
    world.tasks.push(BotRowInfo {
        id: "t-1".into(),
        ..row(BotRowKind::Task, "Fix the footer", None)
    });
    let back = synced(&world, NOW + 92 * DAY);
    assert_eq!(back.ops.len(), 2, "{:?}", back.ops);
    write(&back, NOW + 92 * DAY);
    let storage = state.storage.lock().unwrap();
    assert_eq!(
        count(
            &storage,
            "SELECT COUNT(*) FROM gyrus_nodes WHERE key IN ('session:s-1', 'task:t-1')
               AND valid_to IS NULL AND archived_at IS NULL
               AND json_extract(props, '$.missing_since') IS NULL
               AND json_extract(props, '$.retired_at') IS NULL
               AND json_extract(props, '$.dormant_since') IS NULL"
        ),
        2
    );
}

/// The persona bank's data still resolves after the move: on every
/// persona's fixture, each Account the Accounts screen lists is one node
/// keyed by its own id, named as the screen names it and resolved live;
/// each of its folders is a profile linked to it; no account node read
/// is nameless.
#[test]
fn the_persona_banks_accounts_still_resolve() {
    for persona in crate::features::bot::personas::PERSONAS {
        let fx = crate::features::bot::personas::fixture(persona).unwrap();
        let world = crate::features::bot::world::gather(&fx.state).unwrap();
        maintain::pass_over(&fx.state, &|| false, &|| Some(world.clone()));
        let storage = fx.state.storage.lock().unwrap();
        let identity = super::super::identity::Identity::load(&storage);
        assert!(!world.accounts.is_empty(), "{persona}");
        for account in &world.accounts {
            let key = identity.key("account", &account.id).unwrap();
            assert_eq!(
                prop(&storage, &key, "name").as_deref(),
                Some(account.title.as_str()),
                "{persona}: {key}"
            );
            let resolved = super::super::resolve::resolve(&storage, &world, &key, None)
                .unwrap_or_else(|| panic!("{persona}: {key} doesn't resolve"));
            assert_eq!(resolved.plain, super::super::resolve::Plain::Account);
            for folder in &account.folders {
                assert!(
                    linked(
                        &storage,
                        &entity_key("profile", folder),
                        "uses_account",
                        &key
                    ) || identity.key("account", folder).as_deref() == Some(key.as_str())
                        && folder == &account.id,
                    "{persona}: {folder} → {key}"
                );
            }
        }
        let unnamed = count(
            &storage,
            "SELECT COUNT(*) FROM gyrus_nodes WHERE kind = 'account'
                AND valid_to IS NULL AND json_extract(props, '$.name') IS NULL",
        );
        assert_eq!(unnamed, 0, "{persona}");
    }
}

/// Bot memory v2 §7 with §12 (0.5.10, AJ-E3884): the notices kept from
/// before the move are replayed by the upkeep as Events onto canonical
/// keys: two limit hits recorded on Work's two folders (a CLI profile and
/// a Desktop app) are one Pattern on the Work Account, counted twice,
/// and no account node carries an outcome after it.
#[test]
fn the_replayed_notices_are_events_on_the_account_a_folder_names() {
    let (_dir, state) = state();
    legacy_graph(&state);
    let world = world();
    {
        let storage = state.storage.lock().unwrap();
        folders(&storage);
        for (n, folder) in ["claude-max", "claude-max-app"].iter().enumerate() {
            let at = NOW - (3 - i64::try_from(n).unwrap()) * DAY;
            storage
                .notices()
                .record(
                    &juggler_core::storage::NewNotice {
                        key: format!("limit:{folder}"),
                        kind: "limit".to_owned(),
                        origin: "app".to_owned(),
                        title: "a generic line".to_owned(),
                        data: format!(r#"{{"target": {{"account_id": "{folder}"}}}}"#),
                        ..Default::default()
                    },
                    at,
                )
                .unwrap();
        }
    }
    let pass = maintain::pass_over(&state, &|| false, &|| Some(world.clone()));
    assert!(pass.migrated.ran, "{pass:?}");
    assert_eq!(pass.events, 2, "{pass:?}");
    let storage = state.storage.lock().unwrap();
    let work = entity_key("account", &acct("w1"));
    let key = super::super::pack::pattern_key("limit_hit", &work).unwrap();
    let pattern = storage.world().node(&key).unwrap().unwrap();
    assert_eq!(pattern.props["count"], 2);
    assert_eq!(pattern.props["distinct_days"], 2);
    assert_eq!(
        count(
            &storage,
            "SELECT COUNT(*) FROM gyrus_nodes WHERE kind = 'account' AND (intensity > 0 OR valence <> 0)"
        ),
        0
    );
}

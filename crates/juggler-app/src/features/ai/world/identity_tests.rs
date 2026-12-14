//! Bot memory v2 §5: one key per thing (the identity rules, one test
//! each). Generic names only.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]

use gyrus::{Batch, Label, NewLink, NewNode, Op};
use juggler_core::storage::memory::world::entity_key;

use super::{AliasId, Identity};
use crate::features::ai::world::pack;

/// A folder's alias row.
fn folder(
    id: &str,
    account: Option<&str>,
    name: &str,
    gone: bool,
) -> (&'static pack::AliasKind, AliasId) {
    (
        pack::alias_kind("folder").unwrap(),
        AliasId {
            id: id.to_owned(),
            strong: account.map(str::to_owned),
            name: name.to_owned(),
            gone,
        },
    )
}

/// Two folders signed in to one Account, one to another, a folder with
/// a space in its id (a Desktop app's), one signed in to none, and a
/// removed one still signed in.
fn identity() -> Identity {
    Identity::from_ids([
        folder("claude-work", Some("acct:anthropic:w1"), "Work Max", false),
        folder(
            "claude-work-2",
            Some("acct:anthropic:w1"),
            "Work (app)",
            false,
        ),
        folder("codex-1", Some("acct:openai:c1"), "Codex", false),
        folder(
            "Claude Desktop",
            Some("acct:anthropic:p1"),
            "Personal",
            false,
        ),
        folder("gemini-1", None, "Gemini", false),
        folder("claude-old", Some("acct:anthropic:w1"), "Old work", true),
    ])
}

/// The one function: a folder id names its Account; an Account's own id
/// and an id that is no alias stay what they are.
#[test]
fn a_folder_names_its_account_and_nothing_else_moves() {
    let id = identity();
    let work = entity_key("account", "acct:anthropic:w1");
    for folder in ["claude-work", "claude-work-2", "claude-old"] {
        assert_eq!(id.key("account", folder).unwrap(), work, "{folder}");
    }
    assert_eq!(id.key("account", "acct:anthropic:w1").unwrap(), work);
    assert_eq!(
        id.key("account", "Claude Desktop").unwrap(),
        entity_key("account", "acct:anthropic:p1")
    );
    // A folder signed in to no Account is its own strong id.
    assert_eq!(
        id.key("account", "gemini-1").unwrap(),
        entity_key("account", "gemini-1")
    );
    // A kind with no aliases takes its id as it is.
    assert_eq!(
        id.key("session", "claude-work").unwrap(),
        "session:claude-work"
    );
    assert_eq!(id.key("account", " "), None);
    assert_eq!(id.key("nothing", "x"), None);
}

/// Every write lands on the canonical key: a node, the links to it, an
/// outcome on it; a hashed old key too; the folder and the old key become
/// the node's aliases, the folder's name isn't taken as the Account's.
#[test]
fn a_write_keyed_by_a_folder_lands_on_the_account() {
    let id = identity();
    let work = entity_key("account", "acct:anthropic:w1");
    let personal = entity_key("account", "acct:anthropic:p1");
    let old_desktop = entity_key("account", "Claude Desktop");
    assert!(
        old_desktop.contains('~'),
        "a space hashes the key: {old_desktop}"
    );
    let mut batch = Batch::new();
    let mut node = NewNode::new("account", "account:claude-work", Label::none(), 1);
    node.props = serde_json::json!({ "name": "Work Max" });
    batch
        .node(node)
        .node(NewNode {
            props: serde_json::json!({ "id": "Claude Desktop" }),
            ..NewNode::new("account", &old_desktop, Label::none(), 1)
        })
        .link(NewLink::new(
            "memory:m1",
            "about",
            "account:claude-work-2",
            "record",
        ))
        .op(Op::Reinforce {
            key: "account:claude-work".into(),
            intensity: 0.6,
            valence: -1,
            at: None,
        })
        .link(NewLink::new(
            "session:s1",
            "part_of",
            "project:p1",
            "records",
        ));
    let out = id.canonical(&batch).unwrap();
    let Op::Upsert(first) = &out.ops[0] else {
        panic!()
    };
    assert_eq!(first.key, work);
    assert!(
        first.props.get("name").is_none(),
        "a folder's name isn't its Account's"
    );
    for alias in [
        "claude-work",
        "account:claude-work",
        "claude-work-2",
        "claude-old",
    ] {
        assert!(
            first.aliases.contains(&alias.to_owned()),
            "{alias}: {:?}",
            first.aliases
        );
    }
    let Op::Upsert(second) = &out.ops[1] else {
        panic!()
    };
    assert_eq!(second.key, personal);
    assert!(
        second.props.get("id").is_none(),
        "a plain key needs no id: {:?}",
        second.props
    );
    let Op::Link(link) = &out.ops[2] else {
        panic!()
    };
    assert_eq!(link.dst, work);
    let Op::Reinforce { key, .. } = &out.ops[3] else {
        panic!()
    };
    assert_eq!(key, &work);
    assert_eq!(out.ops[4], batch.ops[4], "no alias: unchanged");
    // A batch with no alias-keyed write is left alone.
    let mut plain = Batch::new();
    plain.link(NewLink::new(
        "session:s1",
        "part_of",
        "project:p1",
        "records",
    ));
    assert!(id.canonical(&plain).is_none());
}

/// A merge or link of a node into itself after the move is dropped.
#[test]
fn a_write_that_becomes_a_loop_is_dropped() {
    let id = identity();
    let mut batch = Batch::new();
    batch
        .op(Op::Merge {
            from: "account:claude-work".into(),
            into: entity_key("account", "acct:anthropic:w1"),
        })
        .link(NewLink::new(
            "account:claude-work",
            "maybe_same",
            "account:claude-work-2",
            "x",
        ));
    assert!(id.canonical(&batch).unwrap().is_empty());
}

/// §5: each folder is a profile of its own, linked `uses_account` to its
/// Account; a removed one is marked gone; one with no Account links none.
#[test]
fn every_folder_is_a_profile_linked_to_its_account() {
    let id = identity();
    let profiles: Vec<_> = id.alias_entities().collect();
    assert_eq!(profiles.len(), 6);
    assert!(profiles.iter().all(|p| p.kind == "profile"));
    let work = profiles.iter().find(|p| p.id == "claude-work").unwrap();
    assert_eq!(
        work.names,
        Some(("uses_account", "account", "acct:anthropic:w1"))
    );
    assert_eq!(work.name, "Work Max");
    assert!(profiles.iter().find(|p| p.id == "claude-old").unwrap().gone);
    assert_eq!(
        profiles.iter().find(|p| p.id == "gemini-1").unwrap().names,
        None
    );
    // A removed folder's name still names what it named.
    assert_eq!(
        id.alias_name(&entity_key("account", "gemini-1")),
        Some("Gemini")
    );
    assert_eq!(
        id.alias_name(&entity_key("profile", "claude-old")),
        Some("Old work")
    );
}

/// The aliases come from the stored folders, removed ones too.
#[test]
fn the_aliases_are_read_from_every_folder_ever_kept() {
    let (_dir, state) = crate::test_support::temp_state();
    let storage = state.storage.lock().unwrap();
    let dir = std::path::PathBuf::from("/tmp/fixture");
    for (folder, label) in [("claude-a", "Work Max"), ("claude-b", "Old")] {
        storage
            .accounts()
            .insert(&crate::test_support::account(
                folder,
                "claude-code",
                label,
                dir.clone(),
            ))
            .unwrap();
    }
    let subs = storage.subscriptions();
    let acct = subs.upsert("anthropic", "h1", 1).unwrap();
    subs.set_folder("claude-a", Some(&acct)).unwrap();
    subs.set_folder("claude-b", Some(&acct)).unwrap();
    storage
        .accounts()
        .mark_removed(&juggler_core::model::AccountId::new("claude-b"))
        .unwrap();
    let id = Identity::load(&storage);
    let want = entity_key("account", &acct);
    assert_eq!(id.key("account", "claude-a").unwrap(), want);
    assert_eq!(
        id.key("account", "claude-b").unwrap(),
        want,
        "a removed folder still names it"
    );
}

//! 0.5.10 (AJ-E3886, Bot memory v2 §13.7–§13.9): the sync writes the
//! links the pack declares, names every node in the keyword index, takes
//! back a relation the records no longer hold, and a turn skips it when
//! nothing changed.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use std::sync::Arc;

use super::ablation::{Piece, set_off};
use super::relations::Relations;
use super::tests::{state, world};
use crate::features::bot::world::World;
use crate::state::AppState;

const NOW: i64 = 1_795_521_600_000;

/// `world` with its Account's folder, a session on it, and that
/// session's pool.
fn related() -> (World, Relations) {
    let mut world = world();
    world.accounts[0].folders = vec!["acc-1".into(), "work-folder".into()];
    world.accounts[0].folder_names = vec!["Work Max".into()];
    world.sessions[1].folders = vec!["work-folder".into()];
    let relations = Relations::of(&world)
        .with_pools(&[("s-api", &["pool-rev"])])
        .with_tasks(&[("s-api", "t-1")]);
    (world, relations)
}

fn sync_with(state: &Arc<AppState>, world: &World, relations: &Relations) -> usize {
    let storage = state.storage.lock().unwrap();
    let graph = state.world.graph().unwrap();
    let snap = state.world.ready(state, &storage);
    let identity = super::identity::Identity::load(&storage);
    let known = super::sync::Known::read(&storage, snap.as_deref());
    let batch = super::sync::entities_batch(world, &identity, &known, graph.pack(), relations, NOW);
    let n = batch.ops.len();
    state.world.write(state, &storage, &batch, NOW).unwrap();
    n
}

/// The other ends of `src`'s `link` links, by key.
fn out(state: &Arc<AppState>, src: &str, link: &str) -> Vec<String> {
    let storage = state.storage.lock().unwrap();
    let graph = state.world.graph().unwrap();
    let snap = state.world.ready(state, &storage).unwrap();
    let (Some(s), Some(l)) = (snap.id_of(src), graph.pack().link_index(link)) else {
        return Vec::new();
    };
    snap.out(s, l)
        .iter()
        .filter_map(|e| snap.node(e.other).map(|n| n.key.to_string()))
        .collect()
}

#[test]
fn the_declared_links_are_written_from_the_records() {
    let (_dir, state) = state();
    let (world, relations) = related();
    assert!(sync_with(&state, &world, &relations) > 0);
    assert_eq!(
        out(&state, "session:s-api", "uses_account"),
        ["account:acc-1"]
    );
    assert_eq!(out(&state, "session:s-api", "member_of"), ["pool:pool-rev"]);
    assert_eq!(out(&state, "session:s-api", "works_on"), ["task:t-1"]);
    // A session on no known folder uses no Account.
    assert!(out(&state, "session:s-web", "uses_account").is_empty());
    // Once written, the same records write nothing.
    assert_eq!(sync_with(&state, &world, &relations), 0);
}

#[test]
fn a_relation_the_records_no_longer_hold_is_unlinked() {
    let (_dir, state) = state();
    let (mut world, relations) = related();
    sync_with(&state, &world, &relations);
    // The task moves pools; the session leaves its pool.
    world.tasks[0].pool_id = Some("pool-ops".into());
    let moved = Relations::of(&world).with_pools(&[("s-api", &[])]);
    sync_with(&state, &world, &moved);
    let mut pools = out(&state, "task:t-1", "part_of");
    pools.sort();
    assert_eq!(pools, ["pool:pool-ops", "project:p-shop"]);
    assert!(out(&state, "session:s-api", "member_of").is_empty());
    // A task link isn't read whole (the newest only): it stays.
    assert_eq!(out(&state, "session:s-api", "works_on"), ["task:t-1"]);
}

#[test]
fn each_node_is_named_in_the_keyword_index_and_renamed_once() {
    let (_dir, state) = state();
    let (mut world, relations) = related();
    sync_with(&state, &world, &relations);
    let label = |key: &str| {
        let storage = state.storage.lock().unwrap();
        let snap = state.world.ready(&state, &storage).unwrap();
        let id = snap.id_of(key).unwrap();
        storage.world().labels(&[id]).unwrap()[&id].clone()
    };
    assert_eq!(label("account:acc-1"), "Work");
    // A session's label is its name's head, never its detail.
    world.sessions[0].title = "checkout \u{b7} started 2:54 AM".into();
    assert_eq!(
        sync_with(&state, &world, &relations),
        1,
        "renamed: one write"
    );
    assert_eq!(label("session:s-web"), "checkout");
    // The keyword index finds it by a word of its name.
    let storage = state.storage.lock().unwrap();
    let graph = state.world.graph().unwrap();
    let snap = state.world.ready(&state, &storage).unwrap();
    let seeds = storage
        .world()
        .seed(
            &snap,
            graph.pack(),
            &gyrus::ops::SeedQuery {
                text: "how is the checkout going",
                k: 8,
                ..gyrus::ops::SeedQuery::default()
            },
        )
        .unwrap();
    let web = snap.id_of("session:s-web").unwrap();
    assert!(seeds.iter().any(|s| s.node == web), "{seeds:?}");
}

#[test]
fn the_ablation_leaves_its_piece_out_of_the_sync() {
    let (_dir, state) = state();
    let (world, relations) = related();
    set_off(&[Piece::Links, Piece::Index]);
    sync_with(&state, &world, &relations);
    set_off(&[]);
    assert!(out(&state, "session:s-api", "uses_account").is_empty());
    assert!(out(&state, "session:s-api", "member_of").is_empty());
    // The records' own fields still link.
    assert_eq!(out(&state, "session:s-api", "part_of"), ["project:p-shop"]);
}

#[test]
fn a_turn_syncs_only_when_the_records_changed() {
    let (_dir, state) = state();
    let (mut world, _) = related();
    assert!(super::maintain::sync_if_changed(&state, &world));
    assert!(!super::maintain::sync_if_changed(&state, &world));
    // A state or a time changing isn't a change to sync.
    world.sessions[0].state = Some(crate::features::bot::dto::BotState::Working);
    world.sessions[0].at_ms = Some(NOW);
    assert!(!super::maintain::sync_if_changed(&state, &world));
    // A new session is.
    let mut more = world.sessions[0].clone();
    more.id = "s-new".into();
    world.sessions.push(more);
    assert!(super::maintain::sync_if_changed(&state, &world));
    // A node the index lost (a forget) syncs again.
    {
        let storage = state.storage.lock().unwrap();
        storage
            .raw_conn()
            .execute_batch(
                "DELETE FROM gyrus_links WHERE src IN (SELECT id FROM gyrus_nodes WHERE key = 'account:acc-1')
                    OR dst IN (SELECT id FROM gyrus_nodes WHERE key = 'account:acc-1');
                 DELETE FROM gyrus_nodes WHERE key = 'account:acc-1';
                 UPDATE gyrus_meta SET v = v + 1 WHERE k = 'gen';",
            )
            .unwrap();
    }
    assert!(super::maintain::sync_if_changed(&state, &world));
}

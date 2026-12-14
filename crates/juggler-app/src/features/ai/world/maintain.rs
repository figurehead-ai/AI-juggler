//! The world model's upkeep inside ADR-0037's maintenance (§2.3), run by
//! the one scheduler ([`crate::features::schedule::upkeep`]: at an idle
//! moment an hour after the last; the entities alone also two minutes
//! after launch and before each Bot turn, [`sync_entities`]), never while
//! an AI job is starting or answering; each batch at most [`BATCH`] writes in one short
//! writer hold, at most [`PASS`] a pass, stopping as soon as a job
//! arrives (the next pass carries on from its cursor). One
//! `memory.maintained` event per pass, counts only.
//!
//! Each pass, in order: build the index if it isn't (lazily, here, after
//! the paint); apply the queued uses; the one-time linking of ADR-0037's
//! records ([`super::link::link_existing`]); one key per thing (0.5.10,
//! [`super::migrate`]: the one-time move, then any alias-keyed node
//! merged); the entities as the records relate them now, with their names
//! ([`super::sync`]), and their lifecycle ([`super::lifecycle`]); the
//! outcomes; the `memory` nodes whose record is gone, forgotten;
//! then the idle pass ("dreaming": tiers, decay, archive, duplicates,
//! folds, weak links; [`gyrus::dream`]); then, when Bot has AI, the
//! memory score's rating of new items ([`super::rate`], 0.5.7), logged as
//! its own `memory.rated` event, counts only.

use std::sync::Arc;
use std::time::Duration;

use gyrus::dream::{DreamCounts, DreamOpts};
use juggler_core::storage::memory::{Actor, NewEvent, Stream};

use super::link;
use crate::state::AppState;

/// The first pass, after the first paint.
pub const FIRST_AFTER: Duration = Duration::from_secs(120);
/// Then at most hourly.
pub const PERIOD: Duration = Duration::from_secs(3600);
/// The most writes in one hold.
pub const BATCH: usize = 200;
/// The most writes in one pass.
pub const PASS: usize = 2_000;

/// What one pass did (numbers only).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Passed {
    /// The index was built in this pass.
    pub built: bool,
    /// Uses applied.
    pub uses: usize,
    /// Records linked by the one-time pass.
    pub linked: bool,
    /// Entity writes.
    pub entities: usize,
    /// Memory nodes whose record was gone, forgotten.
    pub dangling: usize,
    /// 0.5.7: outcomes written as intensity (the memory score).
    pub outcomes: usize,
    /// The idle pass's counts.
    pub dreamed: DreamCounts,
    /// Writes in all (tried).
    pub writes: usize,
    /// 0.5.7: of them, the writes stored.
    pub accepted: usize,
    /// 0.5.7: of them, the writes the gate refused (each alone: a bad
    /// write never takes its batch with it).
    pub refused: usize,
    /// It stopped early for a job.
    pub stopped: bool,
    /// 0.5.10 (Bot memory v2 §12): the one-time move onto one key per
    /// thing, and the alias-keyed nodes merged since.
    pub migrated: super::migrate::Migrated,
    /// 0.5.10 (§5): entities marked missing, dormant or retired.
    pub lived: super::lifecycle::Lived,
}

fn chunks(batch: &gyrus::Batch) -> Vec<gyrus::Batch> {
    batch
        .ops
        .chunks(BATCH)
        .map(|ops| gyrus::Batch { ops: ops.to_vec() })
        .collect()
}

/// One pass (see the module). `busy` says a job arrived: the pass stops
/// at the next batch.
pub fn pass(state: &Arc<AppState>, busy: &dyn Fn() -> bool) -> Passed {
    let out = pass_over(state, busy, &|| {
        crate::features::bot::world::gather(state).ok()
    });
    if !out.stopped && !busy() {
        rate_new(state, busy);
    }
    out
}

/// The memory score's second step, on Bot's own engine, when Bot has AI
/// (no AI for Bot: nothing is asked).
fn rate_new(state: &Arc<AppState>, busy: &dyn Fn() -> bool) {
    use crate::features::ai::service;
    let routed = service::route_on(
        service::shared(),
        state,
        crate::features::ai::dto::AiJob::Bot.job(),
    );
    if routed.is_err() {
        return;
    }
    let Ok(world) = crate::features::bot::world::gather(state) else {
        return;
    };
    let model = crate::features::bot::model::Live::new(service::shared(), state);
    let rated = super::rate::pass(state, &model, &world, busy);
    if rated == super::rate::Rated::default() {
        return;
    }
    if let Ok(storage) = state.storage.lock() {
        let mut event = NewEvent::new(
            state.notifier.clock().now,
            Stream::Memory,
            "rated",
            Actor::App,
        );
        event.payload = serde_json::json!({
            "asked": rated.asked,
            "rated": rated.rated,
            "gone": rated.gone,
            "failed": rated.failed,
            "stopped": rated.stopped,
        });
        let _ = storage.ai_log().append(&event, None);
    }
}

/// Writes `batch` through the gate, adding its counts to the pass's.
fn counted(
    out: &mut Passed,
    state: &AppState,
    storage: &juggler_core::storage::Storage,
    batch: &gyrus::Batch,
    now_ms: i64,
) {
    let (accepted, refused) = state.world.write_counted(state, storage, batch, now_ms);
    out.accepted += accepted;
    out.refused += refused;
}

/// [`pass`] over the records `world` reads (a test gives its own).
pub fn pass_over(
    state: &Arc<AppState>,
    busy: &dyn Fn() -> bool,
    world: &dyn Fn() -> Option<crate::features::bot::world::World>,
) -> Passed {
    let mut out = Passed::default();
    let Some(graph) = state.world.graph() else {
        return out;
    };
    let now = || state.notifier.clock().now;
    {
        let Ok(storage) = state.storage.lock() else {
            return out;
        };
        let reader = storage.world();
        if !reader.installed() {
            return out;
        }
        out.built = reader.ensure(graph).unwrap_or(false);
        out.uses = storage.memory().flush_world_uses(graph, now()).unwrap_or(0);
    }
    let Some(writer) = state.world.writer(state) else {
        return out;
    };
    // The one-time pass over the records written before this version.
    let mut cursor = Some(0);
    while let Some(after) = cursor {
        if busy() {
            out.stopped = true;
            return finish(state, out);
        }
        let Ok(storage) = state.storage.lock() else {
            return out;
        };
        if storage
            .app_settings()
            .get(link::LINKED_SETTING)
            .ok()
            .flatten()
            .is_some_and(|v| v == "1")
        {
            break;
        }
        cursor = link::link_existing(&storage, graph, writer, after, now());
        out.linked = true;
        out.writes += 1;
    }
    // 0.5.10 (Bot memory v2 §5, §12): one key per thing first, so the
    // sync and the outcomes below land on canonical keys.
    let world = world();
    if busy() {
        out.stopped = true;
        return finish(state, out);
    }
    out.migrated = super::migrate::step(state, graph, world.as_ref(), now());
    // The entities as the records relate them now, then their lifecycle.
    if let Some(world) = &world {
        if !entities_into(state, graph, world, busy, &mut out) {
            return finish(state, out);
        }
        lifecycle_into(state, graph, world, &mut out);
    }
    // 0.5.7: what happened since the last pass, as the intensity of the
    // nodes it happened to (before dreaming, so a strong outcome engrains
    // its node in this pass).
    outcomes(state, graph, &mut out, busy, now());
    // A memory node whose record is gone (cleared another way) goes.
    if let Ok(storage) = state.storage.lock() {
        out.dangling = storage
            .memory()
            .forget_dangling_world(graph, BATCH)
            .unwrap_or(0);
    }
    // The idle pass, batch by batch from its cursor.
    let mut after = 0;
    loop {
        if busy() || out.writes >= PASS {
            out.stopped = busy();
            break;
        }
        let Ok(storage) = state.storage.lock() else {
            break;
        };
        let Ok(snap) = graph.snapshot() else {
            break;
        };
        let opts = DreamOpts {
            after,
            ..DreamOpts::new(now(), BATCH)
        };
        let Ok(planned) = storage.world().dream(&snap, graph.pack(), &opts) else {
            break;
        };
        drop(snap);
        add(&mut out.dreamed, planned.counts);
        out.writes += planned.batch.ops.len();
        if !planned.batch.is_empty() {
            counted(&mut out, state, &storage, &planned.batch, now());
        }
        match planned.next {
            Some(next) => after = next,
            None => break,
        }
    }
    finish(state, out)
}

/// Writes the entities as `world`'s records relate them now (only what
/// the store lacks, [`super::sync::entities_batch`]), batch by batch, adding to
/// `out`; `false` when it stopped (a job arrived, or the pass's cap).
fn entities_into(
    state: &Arc<AppState>,
    graph: &gyrus::Graph,
    world: &crate::features::bot::world::World,
    busy: &dyn Fn() -> bool,
    out: &mut Passed,
) -> bool {
    let now = || state.notifier.clock().now;
    let batch = {
        let Ok(storage) = state.storage.lock() else {
            return false;
        };
        let snap = graph.snapshot().ok();
        super::sync::batch(&storage, snap.as_deref(), graph.pack(), world, now())
    };
    for part in chunks(&batch) {
        if busy() || out.writes >= PASS {
            out.stopped = busy();
            return false;
        }
        let Ok(storage) = state.storage.lock() else {
            return false;
        };
        out.entities += part.ops.len();
        out.writes += part.ops.len();
        counted(out, state, &storage, &part, now());
    }
    true
}

/// 0.5.10 (Bot memory v2 §5): the entities the records no longer hold,
/// marked missing, then dormant or retired by their kind's row
/// ([`super::lifecycle`]).
fn lifecycle_into(
    state: &Arc<AppState>,
    graph: &gyrus::Graph,
    world: &crate::features::bot::world::World,
    out: &mut Passed,
) {
    let now = state.notifier.clock().now;
    let batch = {
        let Ok(storage) = state.storage.lock() else {
            return;
        };
        let identity = super::identity::Identity::load(&storage);
        let snap = graph.snapshot().ok();
        let known = super::sync::Known::read(&storage, snap.as_deref());
        let presence = super::lifecycle::Presence::read(&storage, world, &identity);
        let (batch, lived) =
            super::lifecycle::batch(&known, &presence, snap.as_deref(), graph.pack(), now);
        out.lived = lived;
        batch
    };
    // In short holds, as the sync writes; what the pass's cap leaves is
    // planned again next pass.
    for part in chunks(&batch) {
        if out.writes >= PASS {
            return;
        }
        let Ok(storage) = state.storage.lock() else {
            return;
        };
        out.writes += part.ops.len();
        counted(out, state, &storage, &part, now);
    }
}

/// The scheduler's transient key for the first sync after launch.
pub const SYNC: &str = "world.sync";

/// 0.5.7 (D-184, the pipeline audit's X1: the upkeep first runs an idle
/// hour after the app starts, so on a fresh install Bot's world model
/// held no session, account, pool or project for that hour): the index
/// built if it isn't, the one-time linking of older records, then the
/// entities as `world`'s records relate them now, the same writes as
/// [`pass_over`]'s (nothing else: no dreaming, no rating). Run [`FIRST_AFTER`] after launch through the one scheduler
/// ([`SYNC`]) and before each Bot turn, so the first question already
/// walks the user's records; when nothing changed it writes nothing.
/// Returns the entity writes.
pub fn sync_entities(
    state: &Arc<AppState>,
    world: &crate::features::bot::world::World,
    busy: &dyn Fn() -> bool,
) -> usize {
    let mut out = Passed::default();
    let Some(graph) = state.world.graph() else {
        return 0;
    };
    {
        let Ok(storage) = state.storage.lock() else {
            return 0;
        };
        let reader = storage.world();
        if !reader.installed() {
            return 0;
        }
        out.built = reader.ensure(graph).unwrap_or(false);
    }
    // The records written before this version linked once (an upgraded
    // install's watches and memories to their records), as the pass does.
    if !super::link_records(state) {
        return 0;
    }
    // 0.5.10: one key per thing before the entities are written.
    super::migrate::step(state, graph, Some(world), state.notifier.clock().now);
    entities_into(state, graph, world, busy, &mut out);
    out.entities
}

/// The most batches the first sync embeds (2,048 nodes; the rest a
/// turn at a time).
const SYNC_BATCHES: usize = 32;

/// The first sync after launch ([`SYNC`] came due), off the scheduler's
/// thread: the entities, then, when Bot has AI, every node due its
/// embedding by Bot's own engine
/// ([`crate::features::bot::graph_meaning::fill_all`]), so a turn rarely
/// embeds.
pub fn sync_soon(state: &Arc<AppState>) {
    use crate::features::ai::service;
    let state = Arc::clone(state);
    let _ = std::thread::Builder::new()
        .name("world-sync".to_owned())
        .spawn(move || {
            let Ok(world) = crate::features::bot::world::gather(&state) else {
                return;
            };
            let _ = sync_entities(&state, &world, &|| false);
            let routed = service::route_on(
                service::shared(),
                &state,
                crate::features::ai::dto::AiJob::Bot.job(),
            );
            if routed.is_ok() {
                let model = crate::features::bot::model::Live::new(service::shared(), &state);
                let _ = crate::features::bot::graph_meaning::fill_all(&state, &model, SYNC_BATCHES);
            }
        });
}

/// The notices since the cursor, as reinforcements (see
/// [`super::outcomes`]); the cursor moves past what was read.
fn outcomes(
    state: &Arc<AppState>,
    graph: &gyrus::Graph,
    out: &mut Passed,
    busy: &dyn Fn() -> bool,
    now_ms: i64,
) {
    // Read by chunks until caught up (the first pass after an upgrade
    // reads every kept notice; Dev had 1,342), the lock let go between
    // chunks; a question, or the pass's write budget, stops it, and the
    // cursor keeps the place for the next pass.
    loop {
        if busy() || out.writes >= PASS {
            out.stopped |= busy();
            return;
        }
        let Ok(storage) = state.storage.lock() else {
            return;
        };
        let after = storage
            .app_settings()
            .get(super::outcomes::AFTER)
            .ok()
            .flatten()
            .and_then(|v| v.parse::<i64>().ok())
            .unwrap_or(0);
        let Ok(notices) = storage.notices().after(after, super::outcomes::PER_READ) else {
            return;
        };
        let Ok(snap) = graph.snapshot() else {
            return;
        };
        let (batch, last) = super::outcomes::batch(&notices, &snap);
        drop(snap);
        if !batch.is_empty() {
            out.outcomes += batch.ops.len();
            out.writes += batch.ops.len();
            counted(out, state, &storage, &batch, now_ms);
        }
        let Some(last) = last else {
            return;
        };
        let _ = storage
            .app_settings()
            .set(super::outcomes::AFTER, &last.to_string());
        if notices.len() < super::outcomes::PER_READ {
            return;
        }
    }
}

const fn add(total: &mut DreamCounts, more: DreamCounts) {
    total.scanned += more.scanned;
    total.promoted += more.promoted;
    total.decayed += more.decayed;
    total.salience += more.salience;
    total.archived += more.archived;
    total.folded += more.folded;
    total.proposed += more.proposed;
    total.merged += more.merged;
    total.pruned += more.pruned;
    total.engrained += more.engrained;
}

/// The pass's one log event, counts only.
fn finish(state: &Arc<AppState>, out: Passed) -> Passed {
    if let Ok(storage) = state.storage.lock() {
        let mut event = NewEvent::new(
            state.notifier.clock().now,
            Stream::Memory,
            "maintained",
            Actor::App,
        );
        let d = out.dreamed;
        event.payload = serde_json::json!({
            "world": {
                "built": out.built,
                "uses": out.uses,
                "entities": out.entities,
                "dangling": out.dangling,
                "outcomes": out.outcomes,
                "promoted": d.promoted,
                "decayed": d.decayed,
                "salience": d.salience,
                "archived": d.archived,
                "folded": d.folded,
                "proposed": d.proposed,
                "merged": d.merged,
                "pruned": d.pruned,
                "engrained": d.engrained,
                "writes": out.writes,
                "accepted": out.accepted,
                "refused": out.refused,
                "stopped": out.stopped,
                "migrated": out.migrated.ran,
                "merged": out.migrated.merged,
                "cleared": out.migrated.cleared,
                "named": out.migrated.named,
                "retired": out.migrated.retired + out.lived.retired,
                "missing": out.lived.missing,
                "dormant": out.lived.dormant,
                "closed": out.lived.closed,
            }
        });
        let _ = storage.ai_log().append(&event, None);
    }
    out
}

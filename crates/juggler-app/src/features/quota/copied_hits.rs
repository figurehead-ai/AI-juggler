//! 0.5.5 J26: limit hits two folders hold, counted once, at start: the
//! app's own data repair after the fix that files each hit once
//! (`records::settle_hits`).
//!
//! Before it, a transcript seen in two folders (a conversation moved by an
//! AI Juggler whose journal this one doesn't read, moved by hand, or a
//! folder copied outside AI Juggler) had each hit in it read and filed in
//! every folder it sat in, so an Account's card could show another
//! Account's hits. This pass keeps such a hit only on the folder the move
//! journals (every edition's) say it was spent on, when that folder holds
//! it; every other holder's row goes. Where no record says whose it was,
//! it is no one's: never a wrong one. It touches only those hits' own rows
//! (`limit_hits_held_twice`), runs once (its counts kept under
//! [`RECORD_KEY`]), and running it again changes nothing.

use std::collections::BTreeMap;
use std::path::Path;

use juggler_adapter::AdapterRegistry;
use juggler_core::CoreError;
use juggler_core::storage::Storage;

use crate::features::handover::moved_lines::{Moves, folders_of};

/// Where the pass's counts are kept; once they are, it doesn't run again.
pub const RECORD_KEY: &str = "limits.copied_hits_counted_once";

/// What the pass found and did, in limit hits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Outcome {
    /// Held by more than one folder, before the pass.
    pub held_twice: usize,
    /// Of those, kept on the one folder a move journal names.
    pub kept_once: usize,
    /// Of those, no one's now: no record says whose they were.
    pub cleared: usize,
    /// Rows taken off.
    pub rows_taken: usize,
}

/// The start repair waits for the maintainer's choice (0.5.5 J26): option A
/// takes off a hit no record says whose it was; option B keeps it, linked to
/// no Account (a storage change). Until they answer, start runs nothing and
/// every hit stays where it is. Filing new hits once (`records::settle_hits`)
/// doesn't wait: it never takes anything off.
pub const WAITS_FOR_MAINTAINER: bool = true;

/// At start, once: the pass (unless it [`WAITS_FOR_MAINTAINER`]).
pub fn once_at_start(
    storage: &Storage,
    data_dir: &Path,
    registry: &AdapterRegistry,
) -> Option<Outcome> {
    if WAITS_FOR_MAINTAINER {
        return None;
    }
    run_once_now(storage, data_dir, registry)
}

/// The pass, once per data folder: when it hasn't run on this data yet,
/// its counts kept. `None` when it ran before or couldn't run now (noted:
/// nothing changed, and the next start tries again).
pub fn run_once_now(
    storage: &Storage,
    data_dir: &Path,
    registry: &AdapterRegistry,
) -> Option<Outcome> {
    let outcome = super::past_hits::run_once(storage, RECORD_KEY, "limit hits held twice", || {
        count_once(storage, data_dir, registry)
    })?;
    tracing::info!(
        held_twice = outcome.held_twice,
        kept_once = outcome.kept_once,
        cleared = outcome.cleared,
        rows_taken = outcome.rows_taken,
        "limit hits held twice counted once"
    );
    Some(outcome)
}

/// The pass: each hit more than one folder holds, kept only on the folder
/// the move journals say it was spent on (when that one holds it), taken
/// off every other.
///
/// # Errors
///
/// [`CoreError::Storage`] when the database can't be read or written;
/// nothing changed then (one transaction).
pub fn count_once(
    storage: &Storage,
    data_dir: &Path,
    registry: &AdapterRegistry,
) -> Result<Outcome, CoreError> {
    let usage = storage.usage();
    let twice = usage.limit_hits_held_twice()?;
    let mut outcome = Outcome {
        held_twice: twice.len(),
        ..Outcome::default()
    };
    if twice.is_empty() {
        return Ok(outcome);
    }
    // Whose each moved line was, by the journals (read only when a hit is
    // held twice). A line in two moved files that disagree is no one's.
    let folders = folders_of(&storage.accounts().list()?);
    let mut spent: BTreeMap<(&'static str, i64, Option<i64>), Option<String>> = BTreeMap::new();
    for moved in super::past_hits::carried_hits(&Moves::read_at(data_dir), &folders, registry) {
        let key = (moved.kind.as_str(), moved.hit.ts, moved.hit.resets_at);
        spent
            .entry(key)
            .and_modify(|said| {
                if *said != moved.spent {
                    *said = None;
                }
            })
            .or_insert(moved.spent);
    }
    let mut taken = Vec::new();
    for (kind, hit, holders) in twice {
        let keeper = spent
            .get(&(kind.as_str(), hit.ts, hit.resets_at))
            .cloned()
            .flatten()
            .filter(|on| holders.contains(on));
        if keeper.is_some() {
            outcome.kept_once += 1;
        } else {
            outcome.cleared += 1;
        }
        taken.extend(
            holders
                .into_iter()
                .filter(|holder| Some(holder) != keeper.as_ref())
                .map(|holder| (holder, None, kind, hit)),
        );
    }
    outcome.rows_taken = usage.give_back_limit_hits(&taken)?;
    Ok(outcome)
}

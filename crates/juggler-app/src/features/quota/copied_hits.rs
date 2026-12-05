//! 0.5.5 J26: limit hits two folders hold, counted once, at start: the
//! app's own data repair after the fix that files each hit once
//! (`records::settle_hits`).
//!
//! Before it, a transcript seen in two folders (a conversation moved by an
//! AI Juggler whose journal this one doesn't read, moved by hand, or a
//! folder copied outside AI Juggler) had each hit in it read and filed in
//! every folder it sat in, so an Account's card could show another
//! Account's hits. D-171 (the maintainer's option B): such a hit stays on
//! the folder the move journals (every edition's) say it was spent on,
//! when that folder holds it, and its other rows are linked to no Account.
//! Where no record says whose it was, it is kept once, linked to no Account
//! (`unlinked_at`): on no card, runway, notice or answer, listed under
//! History and Usage's "Not linked to an account", and linked again when a
//! move record later says whose it was. Nothing is ever deleted: a row is
//! only marked. It touches only those hits' own rows
//! (`limit_hits_held_twice`), runs once (its counts kept under
//! [`RECORD_KEY`]), and running it again changes nothing.

use std::collections::BTreeMap;
use std::path::Path;

use juggler_adapter::AdapterRegistry;
use juggler_core::CoreError;
use juggler_core::storage::Storage;

use crate::features::handover::moved_lines::{Moves, folders_of};

/// Where the pass's counts are kept; once they are, it doesn't run again.
/// (D-171's pass: a key of its own, so it runs where the gated pass before
/// it left its key.)
pub const RECORD_KEY: &str = "limits.copied_hits_linked_once";

/// What the pass found and did, in limit hits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Outcome {
    /// Held by more than one folder, before the pass.
    pub held_twice: usize,
    /// Of those, kept on the one folder a move record names.
    pub kept_once: usize,
    /// Of those, kept once linked to no Account: no record says whose they
    /// were.
    pub unattributed: usize,
    /// Rows linked to no Account (none deleted).
    pub rows_unlinked: usize,
}

/// At start, once: the pass, when it hasn't run on this data yet, its
/// counts kept. `None` when it ran before or couldn't run now (noted:
/// nothing changed, and the next start tries again).
pub fn once_at_start(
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
        unattributed = outcome.unattributed,
        rows_unlinked = outcome.rows_unlinked,
        "limit hits held twice counted once"
    );
    Some(outcome)
}

/// The pass: each hit more than one folder holds, kept linked only on the
/// folder the move records say it was spent on (when that one holds it),
/// every other row of it linked to no Account; none linked when no record
/// says whose it was.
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
    let mut unlink = Vec::new();
    for (kind, hit, holders) in twice {
        let keeper = spent
            .get(&(kind.as_str(), hit.ts, hit.resets_at))
            .cloned()
            .flatten()
            .filter(|on| holders.contains(on));
        if keeper.is_some() {
            outcome.kept_once += 1;
        } else {
            outcome.unattributed += 1;
        }
        unlink.extend(
            holders
                .into_iter()
                .filter(|holder| Some(holder) != keeper.as_ref())
                .map(|holder| (holder, kind, hit)),
        );
    }
    let now = juggler_core::model::Timestamp::now().millis();
    outcome.rows_unlinked = usage.unlink_limit_hits(&unlink, now)?;
    Ok(outcome)
}

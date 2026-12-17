//! The user's own settings as Bot's memory (Bot memory v2 §10a, 0.5.10):
//! a watch is a **Commitment** ("You asked to be told: …"); a feed lean
//! and a report preference are **States** on the user's own node
//! (`feed_leaning`, `report_pref`). The screens keep reading their own
//! records; these are what Bot's memory reads.
//!
//! - **Written by code with the user's authority**, through the write path
//!   ([`super::memories::batch_for`]), provenance the user's own setting
//!   ([`Provenance::Setting`]): its evidence names the setting's record
//!   and version (`watches:w-1@v2`).
//! - **One current memory per setting:** a setting said again in other
//!   words (a watch edited, a lean turned around) closes the memory its
//!   older version wrote; a removed, paused or ended one closes it
//!   ([`unsay`]). Closed, never deleted: what was asked stays in history
//!   until the user forgets it.
//! - **The settings kept before this version** are written once, by the
//!   upkeep ([`migrate`], guarded by [`SETTING`]).

use std::sync::Arc;

use gyrus::{Batch, Op};
use juggler_core::storage::Storage;
use juggler_core::storage::memory::world::WorldReader;
use serde_json::Value;

use super::gate::{Candidate, Named, Provenance, What, Words, Written};
use super::pack::Sort;
use crate::state::AppState;

/// The app setting that says the settings kept before 0.5.10 are written.
pub const SETTING: &str = "world.settings_v2";

/// The most memories of one sort about the user read to close a setting's
/// older ones.
const READ: usize = 500;

/// A setting the user saved: which module keeps it, its record's key, the
/// version said now, and when.
#[derive(Clone, Copy, Debug)]
pub struct Saved<'a> {
    /// The module that keeps it (`watches`, `feed`, `reports`).
    pub module: &'a str,
    /// Its record's key (`watch:w-1`, `feed:switch:…`).
    pub record: &'a str,
    /// This version (a version number, or when it was saved).
    pub version: i64,
    /// When, epoch ms.
    pub at_ms: i64,
}

impl Saved<'_> {
    /// The provenance its memory carries.
    fn provenance(&self) -> Provenance {
        Provenance::Setting {
            module: self.module.to_owned(),
            id: format!("{}@{}", self.record, self.version),
        }
    }

    /// What every version's evidence id starts with.
    fn prefix(&self) -> String {
        format!("{}:{}@", self.module, self.record)
    }
}

/// A State about the user: `predicate` holding `words`.
#[must_use]
pub fn state(predicate: &str, words: &str, saved: &Saved<'_>) -> Candidate {
    Candidate {
        what: What::State {
            predicate: predicate.to_owned(),
            subject: Named::key(super::link::USER_KEY),
            object: None,
            value: Some(Words::trusted(words)),
        },
        at_ms: saved.at_ms,
        provenance: saved.provenance(),
    }
}

/// A Note, Commitment or Procedure of the user's: `form` with `fields`.
#[must_use]
pub fn form(form: &str, fields: &[(&str, &str)], saved: &Saved<'_>) -> Candidate {
    Candidate {
        what: What::Form {
            form: form.to_owned(),
            subject: Named::key(super::link::USER_KEY),
            fields: fields
                .iter()
                .map(|(name, words)| ((*name).to_owned(), Words::trusted(words)))
                .collect(),
        },
        at_ms: saved.at_ms,
        provenance: saved.provenance(),
    }
}

/// The key a write landed on, when it landed.
fn landed(written: &Written) -> Option<&str> {
    match written {
        Written::Added(key)
        | Written::Counted(key)
        | Written::Superseded(key)
        | Written::Known(key) => Some(key),
        Written::Waiting | Written::Refused(_) => None,
    }
}

/// The node kind a candidate's memory is.
fn sort_of(candidate: &Candidate) -> Sort {
    match &candidate.what {
        What::State { .. } => Sort::State,
        What::Form { form, .. } => super::pack::form(form).map_or(Sort::Note, |f| f.sort),
        What::Event { .. } => Sort::Event,
    }
}

/// Closes the current memories of `sort` about the user that an earlier
/// version of `saved` wrote, all but `except`.
fn closes(
    reader: &WorldReader<'_>,
    sort: Sort,
    saved: &Saved<'_>,
    except: Option<&str>,
) -> Vec<Op> {
    let Some(kind) = sort.node_kind() else {
        return Vec::new();
    };
    let prefix = saved.prefix();
    reader
        .linked_to(super::link::USER_KEY, INVOLVES, kind, READ)
        .unwrap_or_default()
        .into_iter()
        .filter(|row| row.valid_to.is_none() && Some(row.key.as_str()) != except)
        .filter(|row| {
            row.props
                .get("evidence")
                .and_then(Value::as_array)
                .is_some_and(|list| {
                    list.iter().any(|e| {
                        e.get("id")
                            .and_then(Value::as_str)
                            .is_some_and(|id| id.starts_with(&prefix))
                    })
                })
        })
        .map(|row| Op::Close {
            key: row.key,
            at: saved.at_ms,
        })
        .collect()
}

/// The link from a memory to the user it is about.
const INVOLVES: &str = "involves";

/// Writes `candidate`, what the user's setting `saved` says now, and closes
/// what its older versions said in other words; what the write did (`None`
/// when the index isn't ready: the next upkeep's [`migrate`] can't catch
/// it up, so the caller's record stays the source until then).
pub fn say(
    state: &Arc<AppState>,
    storage: &Storage,
    candidate: &Candidate,
    saved: &Saved<'_>,
) -> Option<Written> {
    let snap = state.world.ready(state, storage)?;
    let identity = super::identity::Identity::load(storage);
    let zone = crate::features::schedule::zone::local();
    let (mut batch, written) = super::memories::batch_for(
        &snap,
        storage.world(),
        &identity,
        &zone,
        std::slice::from_ref(candidate),
    );
    drop(snap);
    let written = written.into_iter().next()?;
    let key = landed(&written).map(str::to_owned);
    if key.is_some() {
        batch.ops.extend(closes(
            &storage.world(),
            sort_of(candidate),
            saved,
            key.as_deref(),
        ));
    }
    write(state, storage, &batch, saved.at_ms);
    Some(written)
}

/// Closes every current memory of `sort` the setting `saved` wrote (it was
/// removed, paused or ended); how many.
pub fn unsay(state: &Arc<AppState>, storage: &Storage, sort: Sort, saved: &Saved<'_>) -> usize {
    if state.world.ready(state, storage).is_none() {
        return 0;
    }
    let mut batch = Batch::new();
    batch.ops = closes(&storage.world(), sort, saved, None);
    let n = batch.ops.len();
    write(state, storage, &batch, saved.at_ms);
    n
}

fn write(state: &Arc<AppState>, storage: &Storage, batch: &Batch, now_ms: i64) {
    if !batch.is_empty() {
        let _ = state.world.write_counted(state, storage, batch, now_ms);
    }
}

/// What the one-time pass wrote.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Migrated {
    /// It ran in this pass.
    pub ran: bool,
    /// Watches written as Commitments.
    pub watches: usize,
    /// Feed leans, report preferences, and the user's name and language
    /// written as States.
    pub prefs: usize,
}

/// The settings kept before 0.5.10 (every watch still asked for, every
/// feed lean and report preference), written once as their memories;
/// guarded by [`SETTING`], set only when the index was ready for it.
pub fn migrate(state: &Arc<AppState>) -> Migrated {
    let Ok(storage) = state.storage.lock() else {
        return Migrated::default();
    };
    let done = storage
        .app_settings()
        .get(SETTING)
        .ok()
        .flatten()
        .is_some_and(|v| v == "1");
    if done || !storage.world().installed() || state.world.ready(state, &storage).is_none() {
        return Migrated::default();
    }
    let out = Migrated {
        ran: true,
        watches: crate::features::watches::memory::all(state, &storage),
        prefs: crate::features::feed::commands::prefs::memory_all(state, &storage)
            + crate::features::reports::prefs::memory_all(state, &storage)
            + crate::features::bot::memory::told_states_all(state, &storage),
    };
    let _ = storage.app_settings().set(SETTING, "1");
    out
}

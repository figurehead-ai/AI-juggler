//! Usage opens on its last answer. Each summary the screens read is kept
//! on disk, by what it asks (its scope, split and range's shape, never its
//! exact edges: the clock moves those), and the screen shows it at once
//! while the fresh one is read, then swaps it in. A start, a window
//! reload or another day reads it back in a millisecond, never under the
//! storage lock: a screen never waits on a long hold to show figures.
//!
//! The maintainer opened Usage (30 days) and waited over 15 s: the limits
//! no Account holds were read without an index, under the storage lock,
//! and every read on the page waited behind them. The index is the fix
//! (`juggler_core::storage::usage::HITS_DERIVED`); this is why no later
//! long hold can blank the page again.
//!
//! A cache, not a record (ADR-0023): "Usage summaries" in Settings,
//! cleared or turned off there; nothing is kept or read while the cache is
//! off. An entry of another format, or for another question, is dropped.

use std::path::PathBuf;
use std::sync::Arc;

use super::{UsageHistoryInfo, UsageQueryInput};
use crate::features::cache::{self, About, LocalCache, Trim, folder::FolderCache, stamp};
use crate::state::AppState;

/// The folder under AI Juggler's data folder.
pub const DIR: &str = "usage-summaries";
/// The cache's id.
pub const CACHE: &str = "usage-summaries";
/// The entries' format: another is not read.
pub const FORMAT: u32 = 1;
/// Their files' extension.
const EXTENSION: &str = "usk";
/// At most this big (400 buckets of 8 series, 200 projects, 50 sessions:
/// well under a megabyte).
const MAX_BYTES: u64 = 4 * 1024 * 1024;
/// The most kept: each scope's ranges and splits (Usage, its accounts'
/// and projects' pages), the least recently used going first.
const MAX_ENTRIES: usize = 64;

const HOUR_MS: i64 = 3_600_000;
const DAY_MS: i64 = 24 * HOUR_MS;

/// "Usage summaries", for the cache's registry.
#[must_use]
pub fn local_cache(state: &Arc<AppState>) -> Arc<dyn LocalCache> {
    Arc::new(FolderCache::new(
        About {
            id: CACHE,
            name: "Usage summaries",
            speeds_up: "Usage shows its last figures the moment it opens, and refreshes them in the background.",
            slower: "Usage waits for its figures to be read again before it shows any.",
            trim: Trim::Partly,
            own_switch: None,
            max_entries: Some(MAX_ENTRIES),
            shaped_by: &[],
        },
        state.data_dir.join(DIR),
        EXTENSION,
        &[],
        cache::with_state(state, |_| (FORMAT, 0)),
    ))
}

/// What a summary answers, its range by shape: the bucket's length and
/// the range's span in whole days (the same "30 days by day" an hour or a
/// day later; a 23- or 25-hour day is a day). The edges themselves move
/// with the clock, so they're not part of it.
#[must_use]
pub fn question(input: &UsageQueryInput) -> String {
    let edges = &input.edges_ms;
    let first = edges.first().copied().unwrap_or_default();
    let last = edges.last().copied().unwrap_or_default();
    let step = edges.get(1).map_or(0, |second| second - first);
    let step = if step >= 20 * HOUR_MS {
        format!("{}d", (step + DAY_MS / 2) / DAY_MS)
    } else {
        format!("{}h", (step + HOUR_MS / 2) / HOUR_MS)
    };
    let mut profiles = input.profiles.clone();
    if let Some(profiles) = profiles.as_mut() {
        profiles.sort();
    }
    serde_json::json!({
        "split": input.group_by,
        "profile": input.profile,
        "profiles": profiles,
        "project": input.project,
        "top": input.top,
        "step": step,
        "days": (last - first) / DAY_MS,
    })
    .to_string()
}

/// A question's print: its file's name, and (with a second print) the
/// entry's source, so another question's entry is never read as its own.
/// Prints, not the words: a head's source is read back unescaped.
fn print_of(question: &str) -> (String, String) {
    let name = format!("{:016x}", stamp::settings_print(&[question]));
    let source = format!("{name}{:016x}", stamp::settings_print(&[CACHE, question]));
    (name, source)
}

fn path_of(state: &AppState, name: &str) -> PathBuf {
    state.data_dir.join(DIR).join(format!("{name}.{EXTENSION}"))
}

fn stamp_of(source: &str) -> stamp::Stamp<'_> {
    stamp::Stamp {
        cache: CACHE,
        format: FORMAT,
        settings: 0,
        source,
    }
}

/// The last summary read for `input`'s question, as it was then (its
/// `read_ms` says when), from disk: no storage lock, no file of any tool.
/// `None` when none is kept, the cache is off, or the entry can't be read.
#[must_use]
pub fn last(state: &AppState, input: &UsageQueryInput) -> Option<UsageHistoryInfo> {
    let (name, source) = print_of(&question(input));
    let bytes = stamp::read(
        &state.cache.gate(),
        &path_of(state, &name),
        &stamp_of(&source),
        MAX_BYTES,
    )?;
    serde_json::from_slice(&bytes).ok()
}

/// Keeps `info`, the summary just read for `input`, as its question's
/// last. Nothing while the cache is off or the disk is nearly full; a
/// failed write only means the next open reads afresh.
pub fn keep(state: &AppState, input: &UsageQueryInput, info: &UsageHistoryInfo) {
    // A summary read while the first read of the history runs is only
    // part of it: never shown as the last figures.
    if info.reading.is_some() {
        return;
    }
    let Ok(payload) = serde_json::to_vec(info) else {
        return;
    };
    let (name, source) = print_of(&question(input));
    if let Err(error) = stamp::write(
        &state.cache.gate(),
        &path_of(state, &name),
        &stamp_of(&source),
        &payload,
    ) {
        tracing::debug!("usage summaries: not kept ({error})");
    }
}

//! AJ-E3713 R6a (0.5.2 G8): a post's diff stat: what the turn behind a
//! session's item changed, read from the session's own transcript
//! through its adapter ([`juggler_adapters::turn_changes`]: its edit and
//! write calls, never git in the user's projects).
//!
//! Only a tool whose adapter reads its transcripts' work
//! (`reports_activity`: Claude Code, Codex) or its store's turns
//! (`STORED_TURNS`, AJ-E3705 Part C: `ZCode`, `OpenCode`) is read; another
//! tool's posts carry no stat. A read is kept by the file's stamp, so a page read again
//! reads only what changed, and a page spends at most `PAGE_BUDGET` (250 ms) on
//! files it hasn't read (each read is at most 8 MB back from a file's
//! end, most a 256 KB window).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};

use juggler_adapters::turn_changes::{SLACK_MS, TurnChanges, turn_changes};
use juggler_core::model::{HarnessId, SessionId};

use super::dto::{FeedChangesInfo, FeedItemInfo};
use super::turn_reads::Seen;
use crate::state::AppState;

/// The kinds told as a turn's end: a session's or another app's
/// conversation's.
pub const TURN_KINDS: &[&str] = &[
    "finished", "ended", "stopped", "failed", "crashed", "worked",
];

/// The most reads kept.
const KEPT_MAX: usize = 512;

/// The most time a page spends reading transcripts it hasn't read
/// before (instant-and-paged): past it, the rest of the page's posts go
/// without a stat until a later read finds them kept or reads them.
const PAGE_BUDGET: std::time::Duration = std::time::Duration::from_millis(250);

/// A read, by its file and turn: the file's stamp when read, the file as
/// it was then when the read is settled (see [`read`]), and what it said.
type Kept = HashMap<(PathBuf, i64), (String, Option<Seen>, Option<FeedChangesInfo>)>;

static KEPT: LazyLock<Mutex<Kept>> = LazyLock::new(|| Mutex::new(HashMap::new()));

thread_local! {
    /// Transcripts this thread read for a diff stat (AJ-E805 R3: the
    /// tests hold a page to the files that changed under its turns).
    static READS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// How many transcripts this thread has read for a diff stat so far.
#[must_use]
pub fn reads() -> u64 {
    READS.with(std::cell::Cell::get)
}

/// Gives each turn's item of `items` its diff stat, when its tool's
/// transcript says one. Takes the storage lock for a moment (the
/// sessions' transcripts), so the caller holds none; a file that can't be
/// read is passed.
pub fn attach(state: &Arc<AppState>, items: &mut [FeedItemInfo]) {
    let wanted: Vec<usize> = items
        .iter()
        .enumerate()
        .filter(|(_, item)| TURN_KINDS.contains(&item.kind.as_str()) && read_here(state, item))
        .map(|(at, _)| at)
        .collect();
    if wanted.is_empty() {
        return;
    }
    let sessions = session_transcripts(state, wanted.iter().map(|at| &items[*at]));
    let started = std::time::Instant::now();
    for at in wanted {
        let item = &mut items[at];
        if let Some(path) = path_of(state, item, &sessions) {
            let ended = item.kind != "worked";
            item.facts.changes = read(&path, item.at_ms, ended, started.elapsed() < PAGE_BUDGET);
        }
    }
}

/// Whether the item's tool's transcripts are read for their work.
fn read_here(state: &AppState, item: &FeedItemInfo) -> bool {
    item.author.provider.as_deref().is_some_and(|provider| {
        state
            .registry
            .get(&HarnessId::new(provider))
            .is_some_and(|adapter| {
                adapter.reports_activity()
                    || adapter
                        .capabilities()
                        .contains(juggler_adapter::Capabilities::STORED_TURNS)
            })
    })
}

/// The sessions' linked transcripts, by session id (one storage read).
pub(super) fn session_transcripts<'a>(
    state: &Arc<AppState>,
    items: impl Iterator<Item = &'a FeedItemInfo>,
) -> HashMap<String, PathBuf> {
    let ids: Vec<SessionId> = items
        .filter_map(|item| item.target.session_id.as_deref())
        .map(SessionId::new)
        .collect();
    if ids.is_empty() {
        return HashMap::new();
    }
    let Ok(storage) = state.storage.lock() else {
        return HashMap::new();
    };
    storage
        .sessions()
        .get_many(&ids)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|record| {
            let path = record.transcript_ref?.path;
            Some((record.id.as_str().to_owned(), path))
        })
        .collect()
}

/// The transcript an item's turn is in: another app's conversation's
/// file (the index's), or the session's linked transcript.
pub(super) fn path_of(
    state: &AppState,
    item: &FeedItemInfo,
    sessions: &HashMap<String, PathBuf>,
) -> Option<PathBuf> {
    let target = &item.target;
    target
        .account_id
        .as_deref()
        .zip(target.conversation_id.as_deref())
        .and_then(|(account, id)| state.conversations.path_of(account, id))
        .or_else(|| sessions.get(target.session_id.as_deref()?).cloned())
}

/// What the turn that ended by `until` changed, read again only when the
/// file changed since; `fresh`: the file may be read (else only what was
/// kept is said).
///
/// AJ-E805 R3: a turn that `ended` counts only the lines written by
/// `until` and a moment after ([`SLACK_MS`]), so once the file was written
/// past that, lines appended later can't change it: the read is settled
/// and stands while the file only grows (the same file, no shorter:
/// [`Seen`]). A working session's file grows at every step, and each page
/// read its finished turns' stats again, up to 8 MB back from its end each.
fn read(path: &Path, until: i64, ended: bool, fresh: bool) -> Option<FeedChangesInfo> {
    let stamp = juggler_adapters::last_turns::stamp(path).ok()?;
    let key = (path.to_path_buf(), until);
    if let Ok(kept) = KEPT.lock()
        && let Some((was, seen, said)) = kept.get(&key)
        && (*was == stamp
            || seen.is_some_and(|seen| Seen::of(path).is_some_and(|now| seen.still(&now))))
    {
        return said.clone();
    }
    if !fresh {
        return None;
    }
    // Settled when the file was written past the turn's slack.
    let settled = ended
        && stamp
            .split(':')
            .nth(1)
            .and_then(|nanos| nanos.parse::<i128>().ok())
            .is_some_and(|nanos| nanos / 1_000_000 > i128::from(until + SLACK_MS));
    let seen = settled.then(|| Seen::of(path)).flatten();
    READS.with(|reads| reads.replace(reads.get() + 1));
    let said = turn_changes(path, Some(until))
        .ok()
        .flatten()
        .map(|changes| info_of(path, changes));
    if let Ok(mut kept) = KEPT.lock() {
        if kept.len() >= KEPT_MAX {
            kept.clear();
        }
        kept.insert(key, (stamp, seen, said.clone()));
    }
    said
}

/// A turn's changes as the window shows them, keyed by FNV-1a of its
/// file's path and its start (the path itself never leaves).
#[must_use]
pub fn info_of(path: &Path, changes: TurnChanges) -> FeedChangesInfo {
    let count = |n: u64| u32::try_from(n).unwrap_or(u32::MAX);
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in path.as_os_str().as_encoded_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    FeedChangesInfo {
        turn: format!("{hash:016x}:{}", changes.start),
        files: changes.files,
        names: changes.names,
        added: changes.lines.map(|lines| count(lines.added)),
        removed: changes.lines.map(|lines| count(lines.removed)),
    }
}

#[cfg(test)]
#[path = "changes_tests.rs"]
mod tests;

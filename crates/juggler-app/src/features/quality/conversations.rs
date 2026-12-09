//! 0.5.7 (D-176): an Account's quality counts every session on it, in
//! every app, not only the runs AI Juggler launched (the maintainer's
//! ruling: no "started by AI Juggler" distinction). A session in the
//! user's own Desktop or CLI app is its conversation in the index: its
//! errors, turns and context at the end are read from its file the same
//! way ([`super::transcript::scan_file`]), once per change of the file,
//! a batch at a time; the rest count as pending until read.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use juggler_core::model::EndQuality;

use crate::error::AppResult;
use crate::state::AppState;

/// A conversation still written to this recently hasn't ended.
const QUIET_MS: i64 = 5 * 60_000;
/// At most this many files read per look (the rest: pending).
const READ_BATCH: usize = 20;

/// A file's figures, for its size and modification time.
type Figures = (u64, Option<SystemTime>, EndQuality);

static READ: Mutex<Option<HashMap<PathBuf, Figures>>> = Mutex::new(None);

/// One session's figures at its end, or `None` while not yet read.
pub(super) struct Ended {
    pub(super) at_end: Option<EndQuality>,
}

/// The sessions on `folders` that ended in `[since, now)`, in every app,
/// except those an AI Juggler session runs (`owned`: those are counted
/// by their session's record).
///
/// # Errors
///
/// A poisoned lock.
pub(super) fn ended_on(
    state: &Arc<AppState>,
    folders: &HashSet<&str>,
    owned: &HashSet<String>,
    since: i64,
    now: i64,
) -> AppResult<Vec<Ended>> {
    let mut files: Vec<(i64, PathBuf)> = state
        .conversations
        .all_where(|c| {
            folders.contains(c.account_id.as_str())
                && !owned.contains(&c.summary.id)
                && c.summary
                    .last_ms
                    .is_some_and(|at| at >= since && at < now - QUIET_MS)
        })?
        .into_iter()
        .map(|c| (c.summary.last_ms.unwrap_or(0), c.path))
        .collect();
    // The newest first: their figures matter most.
    files.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    let mut budget = READ_BATCH;
    Ok(files
        .into_iter()
        .map(|(_, path)| Ended {
            at_end: figures(&path, now, &mut budget),
        })
        .collect())
}

/// `path`'s figures: kept ones while the file is unchanged, else read
/// (while the batch lasts).
fn figures(path: &Path, now: i64, budget: &mut usize) -> Option<EndQuality> {
    let meta = std::fs::metadata(path).ok()?;
    let (len, modified) = (meta.len(), meta.modified().ok());
    if let Some((was_len, was_modified, quality)) =
        READ.lock().ok()?.as_ref().and_then(|read| read.get(path))
        && *was_len == len
        && *was_modified == modified
    {
        return Some(*quality);
    }
    if *budget == 0 {
        return None;
    }
    *budget -= 1;
    let scan = super::transcript::scan_file(Some(path), now);
    let quality = EndQuality {
        errors: scan.errors,
        turns: scan.turns,
        context_used: scan.context_used,
        context_window: scan.context_window,
    };
    READ.lock()
        .ok()?
        .get_or_insert_with(HashMap::new)
        .insert(path.to_path_buf(), (len, modified, quality));
    Some(quality)
}

//! AJ-E3704 G7 (`docs/design/feed-journal-gaps.md`): what a session left
//! when it ended, kept on its `ended:` lifecycle row
//! (`instance_lifecycle.facts`, V58).
//!
//! - **One entry point.** Every ending is recorded through [`record`]
//!   (which calls `SessionsRepo::record_ending`); a test fails any
//!   `record_lifecycle(…, ending_event(…))` left elsewhere.
//! - **Files left** (`dirty_files`): changed plus untracked from the
//!   folder's cached git status (at most 30 s old), as the rail's
//!   `git_dirty_count` counts. The ending never waits on git: with no
//!   cached status the fact stays unset (never 0). The folder rule is
//!   `os_prompts::may_read`, as for every git read.
//! - **Files edited** (`edited_files`): set once, afterwards, off the
//!   caller's thread ([`count_edits_later`]): the files the session's
//!   turns changed, from its own transcript through the adapters'
//!   reader, for a tool whose transcripts are read for their work (the
//!   feed's gate). Another tool's ending keeps it unset.

use std::sync::Arc;

use juggler_core::model::{Ending, SessionId};
use juggler_core::storage::Storage;
use serde::{Deserialize, Serialize};

use crate::state::AppState;

/// The fact [`count_edits_later`] sets once.
pub const EDITED: &str = "edited_files";

/// An ending's facts, read and written through this one struct. Keys it
/// doesn't know are kept, so a later fact needs no migration.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndFacts {
    /// Files not committed when it ended (changed plus untracked).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dirty_files: Option<u32>,
    /// Files its turns changed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edited_files: Option<u32>,
    /// Facts a later build wrote.
    #[serde(flatten)]
    pub rest: serde_json::Map<String, serde_json::Value>,
}

impl EndFacts {
    /// The facts as kept (`None` or unreadable: none).
    #[must_use]
    pub fn read(raw: Option<&str>) -> Self {
        raw.and_then(|raw| serde_json::from_str(raw).ok())
            .unwrap_or_default()
    }

    /// As stored: `None` when nothing is known, so the column stays `NULL`.
    #[must_use]
    pub fn stored(&self) -> Option<String> {
        if *self == Self::default() {
            return None;
        }
        serde_json::to_string(self).ok()
    }
}

/// An ending as recorded: its row, for the edited count set later.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recorded {
    /// The `instance_lifecycle` row.
    pub rowid: i64,
    /// The session.
    pub session: SessionId,
    /// When it was recorded, epoch ms.
    pub at_ms: i64,
}

/// The files `cwd` has not committed, from the cached git status only
/// (never waiting on git); `None` when no status is cached or the folder
/// may not be read.
#[must_use]
pub fn dirty_now(cwd: &std::path::Path) -> Option<u32> {
    if !crate::os_prompts::may_read(cwd) {
        return None;
    }
    crate::worktree::cached_status(cwd)
        .map(|status| u32::try_from(status.changed + status.untracked).unwrap_or(u32::MAX))
}

/// Records `id`'s ending (`how`, its `detail`) with the facts known now.
/// The caller holds the storage lock; nothing here runs git or reads a
/// transcript. `None` when the session isn't stored or the write fails.
pub fn record(
    storage: &Storage,
    id: &SessionId,
    how: Ending,
    detail: Option<&str>,
) -> Option<Recorded> {
    let cwd = storage.sessions().get(id).ok()?.cwd;
    let facts = EndFacts {
        dirty_files: dirty_now(&cwd),
        ..EndFacts::default()
    };
    record_with(storage, id, how, detail, &facts)
}

/// [`record`] with the facts given (a test's, or a caller's that read
/// them already).
pub fn record_with(
    storage: &Storage,
    id: &SessionId,
    how: Ending,
    detail: Option<&str>,
    facts: &EndFacts,
) -> Option<Recorded> {
    let event = juggler_core::model::ending_event(how, detail);
    let (rowid, at_ms) = storage
        .sessions()
        .record_ending(id, &event, facts.stored().as_deref())
        .ok()?;
    Some(Recorded {
        rowid,
        session: id.clone(),
        at_ms,
    })
}

/// Sets the ending's edited count once, off the caller's thread: the
/// files the session's turns changed, from its transcript, when its tool's
/// transcripts are read for their work. Call it after the storage lock
/// is let go.
pub fn count_edits_later(state: &Arc<AppState>, recorded: Recorded) {
    let state = Arc::clone(state);
    let spawned = std::thread::Builder::new()
        .name("ending-edits".to_owned())
        .spawn(move || {
            let _ = count_edits(&state, &recorded);
            // AJ-E3706: the folder's commits, when its commands weren't read.
            let _ = crate::features::feed::shipped::commits_at_end(
                &state,
                &recorded.session,
                recorded.at_ms,
            );
        });
    drop(spawned);
}

/// [`count_edits_later`] for `session`'s newest ending (a site that
/// recorded it under a lock it can't hand the row out of).
pub fn count_edits_later_for(state: &Arc<AppState>, session: &SessionId) {
    let newest = state
        .storage
        .lock()
        .ok()
        .and_then(|storage| storage.sessions().last_ending(session).ok().flatten());
    if let Some((rowid, at_ms)) = newest {
        count_edits_later(
            state,
            Recorded {
                rowid,
                session: session.clone(),
                at_ms,
            },
        );
    }
}

/// [`count_edits_later`]'s read, on the calling thread (a test's). `true`
/// when the count was set.
pub fn count_edits(state: &AppState, recorded: &Recorded) -> bool {
    let Some((path, since, tool)) = transcript_of(state, &recorded.session) else {
        return false;
    };
    if !reads_turns(state, &tool) || !crate::os_prompts::may_read(&path) {
        return false;
    }
    let Ok(Some(files)) =
        juggler_adapters::turn_changes::session_files_changed(&path, since, Some(recorded.at_ms))
    else {
        return false;
    };
    let Ok(storage) = state.storage.lock() else {
        return false;
    };
    storage
        .sessions()
        .set_end_fact(recorded.rowid, EDITED, i64::from(files))
        .unwrap_or(false)
}

/// The session's transcript, when it started, and its tool.
fn transcript_of(state: &AppState, id: &SessionId) -> Option<(std::path::PathBuf, i64, String)> {
    let storage = state.storage.lock().ok()?;
    let record = storage.sessions().get(id).ok()?;
    let path = record.transcript_ref?.path;
    let profile = storage.profiles().get(&record.profile).ok()?;
    let tool = storage
        .accounts()
        .get(&profile.account)
        .ok()?
        .harness
        .as_str()
        .to_owned();
    Some((path, record.started_at.millis(), tool))
}

/// The feed's gate (`feed::changes`): the tool's adapter reads its
/// transcripts' work.
fn reads_turns(state: &AppState, tool: &str) -> bool {
    state
        .registry
        .get(&juggler_core::model::HarnessId::new(tool))
        .is_some_and(|adapter| adapter.reports_activity())
}

#[cfg(test)]
#[path = "ended_tests.rs"]
mod tests;

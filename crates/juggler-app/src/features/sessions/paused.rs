//! 0.5.5 J25: a session paused at a usage limit, from facts already
//! known: never "Ended" while its work stopped mid-task and can go on.
//!
//! - **AI Juggler's own session**: its stored limit mark (`limit_hit`
//!   while its tool is open at the limit, `quota_exit` when it ended
//!   there, `limit_reset` once the limit reset: [`super::limits`]).
//! - **A conversation another app runs** (the Claude app's Code tab, a
//!   terminal the user opened): the tool's own record of the limit its
//!   last turn stopped at, with nothing answered since, read from its
//!   transcript's tail by its adapter ([`juggler_adapter::ToolQuota::limit_hit`],
//!   the reader J18's turn stops share). Kept in memory by the file's size
//!   and time, read again only when it changed.
//!
//! A pause whose record names no reset takes its Account's runway's, where
//! the runway read that window used up at the stop
//! ([`runway_reset`], the one rule the feed's stops use too). Nothing is
//! guessed: no reading, no reset.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};
use std::time::SystemTime;

use juggler_adapter::Capabilities;
use juggler_adapter::live::LimitHit;
use juggler_core::model::{HarnessId, InstanceRecord, SessionStatus};
use juggler_core::quota::{WEEK_MS, WindowKind};
use juggler_core::storage::Storage;

use crate::state::AppState;

/// A session paused at a usage limit: when its account ran out, the
/// window, and when it resets (epoch ms), each when known.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct PausedInfo {
    /// When its account ran out, epoch ms, when known.
    #[ts(type = "number | null")]
    pub at_ms: Option<i64>,
    /// The window that ran out: `five_hour`, `weekly` or `monthly`; none
    /// when nothing names it.
    #[ts(optional = nullable)]
    pub window: Option<String>,
    /// When it resets, epoch ms, when known (past: it can go on now).
    #[ts(type = "number | null")]
    pub resets_at_ms: Option<i64>,
}

impl PausedInfo {
    /// From the tool's own record of the stop.
    #[must_use]
    pub fn of_hit(hit: &LimitHit) -> Self {
        Self {
            at_ms: Some(hit.at_ms),
            window: hit.window.map(|window| window.as_str().to_owned()),
            resets_at_ms: hit.resets_at_ms,
        }
    }
}

/// The marks [`super::limits`] gives a session at its limit.
const LIMIT_RULES: [&str; 3] = [
    super::limits::RULE,
    super::limits::EXIT_RULE,
    super::limits::RESET_RULE,
];

/// Whether AI Juggler's own session is paused at its limit: marked at it
/// (open, ended there, or its limit reset since), not carried on.
#[must_use]
pub fn is_paused(record: &InstanceRecord) -> bool {
    paused_mark(
        record.status,
        record.attention.as_ref().map(|reason| reason.rule.as_str()),
    )
}

/// [`is_paused`] from a status and its mark's rule.
#[must_use]
pub fn paused_mark(status: SessionStatus, rule: Option<&str>) -> bool {
    status == SessionStatus::QuotaBlocked && rule.is_some_and(|rule| LIMIT_RULES.contains(&rule))
}

/// AI Juggler's own session's pause, from its limit mark (its window from
/// the mark's words), its reset from its Account's runway; `None` when it
/// isn't paused.
#[must_use]
pub fn of_record(storage: &Storage, record: &InstanceRecord) -> Option<PausedInfo> {
    if !is_paused(record) {
        return None;
    }
    let reason = record.attention.as_ref()?;
    let window = reason
        .inputs
        .iter()
        .find_map(|words| window_of_words(words));
    let mut pause = PausedInfo {
        // `limit_reset` is stamped with when the limit reset, not when
        // the account ran out.
        at_ms: (reason.rule != super::limits::RESET_RULE).then_some(reason.since_ms),
        window: window.map(str::to_owned),
        resets_at_ms: (reason.rule == super::limits::RESET_RULE).then_some(reason.since_ms),
    };
    if pause.resets_at_ms.is_none()
        && let Ok(recipe) = storage.profiles().get(&record.profile)
    {
        with_runway(storage, recipe.account.as_str(), &mut pause);
    }
    Some(pause)
}

/// The window a limit mark's words name ([`super::limits`]'s words).
fn window_of_words(words: &str) -> Option<&'static str> {
    match words {
        "5-hour limit" => Some("five_hour"),
        "weekly limit" => Some("weekly"),
        "monthly limit" => Some("monthly"),
        _ => None,
    }
}

/// The reset of the window `account`'s runway read used up at `stopped_ms`
/// (its newest reading at or before the stop, within the week, resetting
/// after it; the later of the two windows when the stop names neither),
/// with that window. `None` when the runway has no such reading.
#[must_use]
pub fn runway_reset(
    storage: &Storage,
    account: &str,
    window: Option<&str>,
    stopped_ms: i64,
) -> Option<(WindowKind, i64)> {
    const SLACK_MS: i64 = 60_000;
    let kinds: &[WindowKind] = match window {
        None => &[WindowKind::FiveHour, WindowKind::Weekly { anchor_ms: None }],
        Some("five_hour") => &[WindowKind::FiveHour],
        Some("weekly") => &[WindowKind::Weekly { anchor_ms: None }],
        Some(_) => &[],
    };
    kinds
        .iter()
        .filter_map(|kind| {
            let samples = storage
                .usage()
                .sourced_samples_since(account, *kind, stopped_ms - WEEK_MS)
                .ok()?;
            let (sample, _) = samples
                .into_iter()
                .filter(|(sample, _)| sample.ts <= stopped_ms + SLACK_MS)
                .max_by_key(|(sample, _)| sample.ts)?;
            let reset = sample.resets_at.filter(|reset| *reset > stopped_ms)?;
            (sample.used_pct >= 99.5).then_some((*kind, reset))
        })
        .max_by_key(|(_, reset)| *reset)
}

/// Fills a pause's reset (and its window) from `account`'s runway when
/// its record names none ([`runway_reset`]).
pub fn with_runway(storage: &Storage, account: &str, pause: &mut PausedInfo) {
    if pause.resets_at_ms.is_some() {
        return;
    }
    let Some(at) = pause.at_ms else { return };
    if let Some((kind, reset)) = runway_reset(storage, account, pause.window.as_deref(), at) {
        pause.window = Some(kind.as_str().to_owned());
        pause.resets_at_ms = Some(reset);
    }
}

/// A transcript's limit stop as last read: its size, its time, the stop.
type Seen = (u64, Option<SystemTime>, Option<LimitHit>);

/// The transcripts' stops as last read, by file (memory only).
static SEEN: LazyLock<Mutex<HashMap<PathBuf, Seen>>> = LazyLock::new(Mutex::default);

/// The most files kept. Past it the ones with no stop go first: a stop
/// is what an unreadable transcript keeps ([`attach`]).
const SEEN_MAX: usize = 512;

/// The limit stop `tool`'s transcript at `path` ends on (the tool's own
/// record, nothing answered since), read again only when the file
/// changed; `None` for a tool whose adapter reads no limit stops.
#[must_use]
pub fn transcript_stop(state: &AppState, tool: &str, path: &Path) -> Option<LimitHit> {
    let adapter = state.registry.get(&HarnessId::new(tool))?;
    if !adapter.capabilities().contains(Capabilities::LIMIT_HITS) {
        return None;
    }
    let meta = std::fs::metadata(path).ok()?;
    let (len, modified) = (meta.len(), meta.modified().ok());
    if let Ok(seen) = SEEN.lock()
        && let Some((seen_len, seen_modified, hit)) = seen.get(path)
        && *seen_len == len
        && *seen_modified == modified
    {
        return *hit;
    }
    let hit = adapter.session_limit_hit(path).unwrap_or_else(|| {
        crate::features::conversations::asks::tail(path).and_then(|text| adapter.limit_hit(&text))
    });
    if let Ok(mut seen) = SEEN.lock() {
        if seen.len() >= SEEN_MAX {
            seen.retain(|_, (_, _, hit)| hit.is_some());
        }
        if seen.len() >= SEEN_MAX {
            seen.clear();
        }
        seen.insert(path.to_path_buf(), (len, modified, hit));
    }
    hit
}

/// A conversation's pause: its transcript's limit stop, its reset from
/// `account`'s runway when the record names none.
#[must_use]
pub fn conversation_pause(
    state: &AppState,
    tool: &str,
    account: &str,
    path: &Path,
) -> Option<PausedInfo> {
    let hit = transcript_stop(state, tool, path)?;
    Some(paused_at(state, account, &hit))
}

/// The pause a stop says, its reset from `account`'s runway when the
/// record names none.
fn paused_at(state: &AppState, account: &str, hit: &LimitHit) -> PausedInfo {
    let mut pause = PausedInfo::of_hit(hit);
    if pause.resets_at_ms.is_none()
        && let Ok(storage) = state.storage.lock()
    {
        with_runway(&storage, account, &mut pause);
    }
    pause
}

/// The stop a transcript ended on when it was last read, if it was.
fn last_stop(path: &Path) -> Option<LimitHit> {
    SEEN.lock().ok()?.get(path).and_then(|(_, _, hit)| *hit)
}

/// A row's pause. An open session's transcript that can't be read (no
/// access, or gone while it's open) keeps the stop it was last read
/// with, so its need stands rather than reading as not paused; one not
/// written yet was never read, so it has none. Closed, it needs nothing
/// either way.
fn pause_of(
    state: &AppState,
    row: &crate::features::conversations::dto::ConversationInfo,
    path: &Path,
) -> Option<PausedInfo> {
    let hit = match std::fs::File::open(path) {
        Ok(_) => transcript_stop(state, &row.tool, path),
        Err(_) if row.live => last_stop(path),
        Err(_) => None,
    }?;
    Some(paused_at(state, &row.account_id, &hit))
}

/// The working set's rows that stopped at a limit, each said as paused
/// (the rail, a conversation's page): not one at work or asking, not AI
/// Juggler's own (its session's row says its limit), and only of a tool
/// whose adapter reads limit stops. One pass over the index finds their
/// files; a file is read again only when it changed. Each row's need is
/// stamped again with its pause in (`sessions::need`), as of `now_ms`.
/// An open one whose transcript can't be read keeps its last known pause
/// ([`pause_of`]), so only its own need stands as it was.
pub fn attach(
    state: &AppState,
    rows: &mut [crate::features::conversations::dto::ConversationInfo],
    now_ms: i64,
) {
    attach_pauses(state, rows);
    super::need::stamp_conversations(state, rows, now_ms);
}

/// [`attach`]'s pauses.
fn attach_pauses(
    state: &AppState,
    rows: &mut [crate::features::conversations::dto::ConversationInfo],
) {
    let mut reads: HashMap<String, bool> = HashMap::new();
    let mut reads_stops = |tool: &str| {
        *reads.entry(tool.to_owned()).or_insert_with(|| {
            state
                .registry
                .get(&HarnessId::new(tool))
                .is_some_and(|adapter| adapter.capabilities().contains(Capabilities::LIMIT_HITS))
        })
    };
    let wanted: std::collections::HashSet<(String, String)> = rows
        .iter()
        .filter(|row| {
            row.session_id.is_none()
                && !matches!(row.state.as_deref(), Some("working" | "asks_you"))
                && reads_stops(&row.tool)
        })
        .map(|row| (row.account_id.clone(), row.id.clone()))
        .collect();
    if wanted.is_empty() {
        return;
    }
    let paths = state.conversations.paths_of(&wanted);
    for row in rows.iter_mut() {
        if let Some(path) = paths.get(&(row.account_id.clone(), row.id.clone())) {
            row.paused = pause_of(state, row, path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_limit_marks_words_name_their_window() {
        assert_eq!(window_of_words("weekly limit"), Some("weekly"));
        assert_eq!(window_of_words("5-hour limit"), Some("five_hour"));
        assert_eq!(window_of_words("usage limit"), None);
    }

    #[test]
    fn only_a_limit_mark_is_a_pause() {
        use super::super::limits::{EXIT_RULE, RESET_RULE, RULE};
        let blocked = SessionStatus::QuotaBlocked;
        for rule in [RULE, EXIT_RULE, RESET_RULE] {
            assert!(paused_mark(blocked, Some(rule)));
        }
        assert!(!paused_mark(blocked, Some("stuck_no_output")));
        assert!(!paused_mark(blocked, None));
        assert!(!paused_mark(SessionStatus::Finished, Some(EXIT_RULE)));
    }
}

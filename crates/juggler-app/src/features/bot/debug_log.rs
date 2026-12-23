//! 0.5.11: **Bot's debug log.** Settings › Advanced › Bot debug log, off
//! by default. On, each Bot turn is written down step by step: what the
//! model was given (the whole request, its sections, the context lines and
//! why each came in, what was left out), the tools offered and called with
//! their results, every draft, every check's verdict, and what was finally
//! shown and by which path, with the time each step took.
//!
//! - **Its own file**, `logs/bot-debug.jsonl` in the data folder: JSON
//!   lines, one object per step, each carrying its turn's id. A turn is
//!   written whole when it ends. Past [`MAX_BYTES`] the oldest turns are
//!   dropped whole until the file is back under [`KEEP_BYTES`] (the newest
//!   turn always stays).
//! - **It never leaves this Mac.** Nothing reads it but Settings (its size,
//!   Clear, Show in Finder). Report a bug and Export diagnostics read an
//!   allowlist of logs that doesn't name it (a test holds both to that),
//!   backups read an allowlist of their own, and its commands are `Write`
//!   (never on the read-only test bridge).
//! - **No sign-in material.** Every string is passed through the same key
//!   detectors the error log uses (`crate::error_log::without_keys`)
//!   before it is written; nothing reads the environment, headers,
//!   cookies or the keychain to begin with. The file is the owner's alone.
//! - **It changes no answer.** It only watches: it reads no clock the
//!   turn reads (a test's pinned clock moves on each reading, so it uses
//!   the system's own), writes nothing the turn reads, and every hook takes
//!   a closure that runs only while a turn is being recorded. A test runs
//!   the same persona turn with the log off and on and compares every
//!   request the engine got, byte for byte.
//! - **Per thread.** A turn runs on one thread (the loop, its tools and
//!   sub-agents); the turn being recorded is that thread's, so two turns at
//!   once never mix.

use std::cell::RefCell;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use juggler_core::storage::Storage;
use serde::Serialize;
use serde_json::Value;

use crate::error::AppResult;

/// The log, inside the data folder.
pub const RELATIVE: &str = "logs/bot-debug.jsonl";
/// On: `"1"`; anything else (or absent) is off.
pub const SETTING_KEY: &str = "bot.debug_log";
/// Past this, the oldest turns go.
pub const MAX_BYTES: u64 = 20 * 1024 * 1024;
/// What a trim brings the file back to, so it isn't trimmed every turn.
pub const KEEP_BYTES: u64 = MAX_BYTES / 4 * 3;

/// Writers take turns (a turn's lines go in together; a trim rewrites).
static WRITE: Mutex<()> = Mutex::new(());
/// Turn ids made by this process.
static TURNS: AtomicU64 = AtomicU64::new(1);

thread_local! {
    static TURN: RefCell<Option<Turn>> = const { RefCell::new(None) };
}

/// The turn this thread is recording.
struct Turn {
    id: String,
    path: PathBuf,
    /// Trimmed past [`MAX_BYTES`] (the app's file); a test run's own file
    /// keeps every turn.
    capped: bool,
    started: Instant,
    last: Instant,
    seq: u32,
    lines: Vec<String>,
}

/// One step as written.
#[derive(Serialize)]
struct Line<'a> {
    /// The turn's id.
    turn: &'a str,
    /// The step's place in the turn, from 1.
    seq: u32,
    /// What it is (`turn`, `context`, `sections`, `request`, `draft`,
    /// `tool_result`, `check`, `step`, `final`, …).
    kind: &'a str,
    /// When, epoch ms (the system clock).
    at_ms: i64,
    /// Since the turn began, ms.
    t_ms: u64,
    /// Since the step before it, ms.
    gap_ms: u64,
    /// Its fields.
    data: Value,
}

/// The log as Settings shows it.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotDebugLogInfo {
    /// On now.
    pub on: bool,
    /// The file's size.
    #[ts(type = "number")]
    pub bytes: u64,
    /// Turns in it.
    #[ts(type = "number")]
    pub turns: u64,
}

/// The log's path in `data_dir`.
#[must_use]
pub fn path(data_dir: &Path) -> PathBuf {
    data_dir.join(RELATIVE)
}

/// Whether it is on (read each turn, so the switch counts from the next
/// question).
#[must_use]
pub fn enabled(storage: &Storage) -> bool {
    storage
        .app_settings()
        .get(SETTING_KEY)
        .ok()
        .flatten()
        .is_some_and(|v| v == "1")
}

/// Turns it on or off. Off keeps the file until it is cleared.
///
/// # Errors
///
/// Storage errors.
pub fn set(storage: &Storage, on: bool) -> AppResult<()> {
    storage
        .app_settings()
        .set(SETTING_KEY, if on { "1" } else { "0" })?;
    Ok(())
}

/// A turn's first line holds this.
const TURN_KIND: &[u8] = b"\"kind\":\"turn\"";

/// The log now.
#[must_use]
pub fn info(data_dir: &Path, on: bool) -> BotDebugLogInfo {
    let text = std::fs::read(path(data_dir)).unwrap_or_default();
    let turns = text
        .split(|b| *b == b'\n')
        .filter(|line| line.windows(TURN_KIND.len()).any(|w| w == TURN_KIND))
        .count() as u64;
    BotDebugLogInfo {
        on,
        bytes: text.len() as u64,
        turns,
    }
}

/// Removes the file.
///
/// # Errors
///
/// When it can't be removed.
pub fn clear(data_dir: &Path) -> std::io::Result<()> {
    let _guard = WRITE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    match std::fs::remove_file(path(data_dir)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// A turn being recorded: written whole when dropped.
#[must_use = "the turn is written when this is dropped"]
pub struct Recording {
    _private: (),
}

impl Drop for Recording {
    fn drop(&mut self) {
        if let Some(turn) = TURN.with(|t| t.borrow_mut().take()) {
            let _ = write_turn(&turn.path, &turn.lines, turn.capped);
            #[cfg(test)]
            run_file::written(turn.id);
        }
    }
}

/// A test run's own file for this thread ([`run_file`]); the app has none.
#[cfg(test)]
fn own_file() -> Option<PathBuf> {
    run_file::path()
}

/// A test run's own file for this thread; the app has none.
#[cfg(not(test))]
const fn own_file() -> Option<PathBuf> {
    None
}

/// Starts recording a turn into `data_dir`'s log when `on`, its first line
/// `head()`; `None` when off, or when this thread already records one.
pub fn begin(data_dir: &Path, on: bool, head: impl FnOnce() -> Value) -> Option<Recording> {
    let run_file = own_file();
    if !(on || run_file.is_some()) || recording() {
        return None;
    }
    let now = Instant::now();
    let id = format!("bt-{}-{}", wall_ms(), TURNS.fetch_add(1, Ordering::Relaxed));
    let capped = run_file.is_none();
    TURN.with(|t| {
        *t.borrow_mut() = Some(Turn {
            id,
            capped,
            path: run_file.unwrap_or_else(|| path(data_dir)),
            started: now,
            last: now,
            seq: 0,
            lines: Vec::new(),
        });
    });
    note("turn", head);
    #[cfg(test)]
    if let Some(case) = run_file::case() {
        note("case", || serde_json::json!({ "case": case }));
    }
    Some(Recording { _private: () })
}

/// Test runs (the persona harness, `AIJ_BANK_DEBUG_LOG`): every turn on
/// any fixture goes to the run's own file, never an app's, with no size
/// cap (a full bank run must keep every turn), each tagged with the case
/// asking it. Never in a shipped build.
#[cfg(test)]
pub mod run_file {
    use std::cell::RefCell;
    use std::path::PathBuf;

    // Per thread, as the turn itself is: a run's file never catches
    // another test's turns.
    thread_local! {
        static TO: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
        static CASE: RefCell<Option<String>> = const { RefCell::new(None) };
        static LAST: RefCell<Option<String>> = const { RefCell::new(None) };
    }

    /// Every turn this thread asks from now to this file (`None`: back to
    /// the app's switch).
    pub fn set(path: Option<PathBuf>) {
        TO.with(|t| *t.borrow_mut() = path);
    }

    pub(super) fn path() -> Option<PathBuf> {
        TO.with(|t| t.borrow().clone())
    }

    /// The case the next turns are asked for.
    pub fn set_case(case: Option<String>) {
        CASE.with(|c| *c.borrow_mut() = case);
    }

    pub(super) fn case() -> Option<String> {
        CASE.with(|c| c.borrow().clone())
    }

    pub(super) fn written(id: String) {
        LAST.with(|l| *l.borrow_mut() = Some(id));
    }

    /// The id of the turn this thread wrote last.
    #[must_use]
    pub fn last_turn() -> Option<String> {
        LAST.with(|l| l.borrow().clone())
    }
}

/// [`begin`], on when the app's setting is.
pub fn begin_for(
    state: &crate::state::AppState,
    head: impl FnOnce() -> Value,
) -> Option<Recording> {
    let on = state.storage.lock().is_ok_and(|storage| enabled(&storage));
    begin(&state.data_dir, on, head)
}

/// Whether this thread is recording a turn.
#[must_use]
pub fn recording() -> bool {
    TURN.with(|t| t.borrow().is_some())
}

/// One step of the turn being recorded: `data()` runs only then.
pub fn note(kind: &str, data: impl FnOnce() -> Value) {
    if !recording() {
        return;
    }
    let mut data = data();
    redact(&mut data);
    TURN.with(|t| {
        let mut t = t.borrow_mut();
        let Some(turn) = t.as_mut() else { return };
        let now = Instant::now();
        turn.seq = turn.seq.saturating_add(1);
        let line = Line {
            turn: &turn.id,
            seq: turn.seq,
            kind,
            at_ms: wall_ms(),
            t_ms: ms_between(turn.started, now),
            gap_ms: ms_between(turn.last, now),
            data,
        };
        turn.last = now;
        if let Ok(text) = serde_json::to_string(&line) {
            turn.lines.push(text);
        }
    });
}

fn ms_between(from: Instant, to: Instant) -> u64 {
    u64::try_from(to.saturating_duration_since(from).as_millis()).unwrap_or(u64::MAX)
}

/// The system's clock, never the app's (a test's pinned clock moves on
/// every reading: reading it here would change the turn).
fn wall_ms() -> i64 {
    let since = std::time::UNIX_EPOCH.elapsed().unwrap_or_default();
    i64::try_from(since.as_millis()).unwrap_or(i64::MAX)
}

/// Every string in `value` with its keys and passwords replaced.
fn redact(value: &mut Value) {
    match value {
        Value::String(text) => {
            if !text.is_empty() {
                *text = crate::error_log::without_keys(text);
            }
        }
        Value::Array(items) => items.iter_mut().for_each(redact),
        Value::Object(map) => map.values_mut().for_each(redact),
        _ => {}
    }
}

/// Appends a turn's lines, then drops the oldest turns past the cap.
fn write_turn(path: &Path, lines: &[String], capped: bool) -> std::io::Result<()> {
    if lines.is_empty() {
        return Ok(());
    }
    let _guard = WRITE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    {
        let mut file = juggler_platform::private_fs::append_private(path)?;
        let mut text = lines.join("\n");
        text.push('\n');
        file.write_all(text.as_bytes())?;
    }
    if capped && std::fs::metadata(path).is_ok_and(|m| m.len() > MAX_BYTES) {
        trim(path, KEEP_BYTES)?;
    }
    Ok(())
}

/// The turn id a line starts with (lines are written `{"turn":"…",`).
fn turn_of(line: &str) -> &str {
    line.strip_prefix("{\"turn\":\"")
        .and_then(|rest| rest.split('"').next())
        .unwrap_or("")
}

/// Keeps the newest whole turns that fit in `keep` bytes (the newest one
/// always).
fn trim(path: &Path, keep: u64) -> std::io::Result<()> {
    let text = std::fs::read_to_string(path)?;
    // Where each turn starts, in order (a turn's lines are written
    // together, so they follow each other).
    let mut starts: Vec<(&str, usize)> = Vec::new();
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let id = turn_of(line);
        if starts.last().is_none_or(|(last, _)| *last != id) {
            starts.push((id, at));
        }
        at += line.len();
    }
    let mut from = text.len();
    for (i, (_, start)) in starts.iter().enumerate().rev() {
        let size = (text.len() - start) as u64;
        if size > keep && i + 1 != starts.len() {
            break;
        }
        from = *start;
    }
    juggler_platform::private_fs::write_private(path, &text.as_bytes()[from..])
}

/// A turn's first line: the build, the engine, and what the question
/// brings (the screen, the chips, the thread with each exchange's age, the
/// ledger, the memories its words matched).
#[must_use]
pub(super) fn head(
    status: &crate::features::ai::run::AiEngineStatusInfo,
    goal: &super::agent::Goal,
    ask: &super::run_turn::Ask<'_>,
    turns: &[juggler_core::storage::memory::Turn],
) -> Value {
    let now = ask.world.now_ms;
    // The thread's exchanges as the goal carries them, each with its age
    // (the same turns `talked::thread` picks: kept, newest few, oldest
    // first).
    let mut ages: Vec<i64> = turns
        .iter()
        .filter(|t| !t.redacted)
        .take(super::talked::RECENT)
        .map(|t| now.saturating_sub(t.at_ms) / 1000)
        .collect();
    ages.reverse();
    let thread: Vec<Value> = goal
        .thread
        .recent
        .iter()
        .enumerate()
        .map(|(i, (asked, said))| {
            // An exchange sent with no answer of Bot's says why, so a
            // reader never takes it for Bot not seeing its replies: the
            // sitting rule's reason when it left the answer out.
            let left_out = goal.thread.left_out.get(i).cloned().flatten().or_else(|| {
                said.trim()
                    .is_empty()
                    .then(|| "Bot's answer left out: none was kept for that question".to_owned())
            });
            serde_json::json!({
                "asked": asked,
                "said": said,
                "said_left_out": left_out,
                "age_s": ages.get(i),
            })
        })
        .collect();
    serde_json::json!({
        "app_version": crate::features::app::dto::version(),
        "prompt_version": super::agent::prompt::AGENT_PROMPT_VERSION,
        "engine": status.engine,
        "engine_version": status.version,
        "model_id": status.model_id,
        "model_name": status.model_name,
        "window_tokens": status.context_tokens,
        "on_this_computer": status.on_this_computer(),
        "now_ms": now,
        "question": ask.question,
        "asked": ask.asked,
        "lang": goal.lang,
        "screen": ask.here,
        "here_lines": goal.here,
        "chips": goal.chips,
        "setup": ask.setup,
        "thread": thread,
        "thread_records": thread_records(&goal.thread),
        "ledger": goal.conversation,
        "memories_matched": ask.meta.used,
        "memories_linked": ask.linked,
    })
}

/// The records of the thread, each saying where it was talked about
/// (0.5.11): the current sitting (they seed the smart context), an older
/// sitting or the same question asked again (named in the conversation
/// part only), or one of a small kind's others.
fn thread_records(thread: &super::talked::Thread) -> Vec<Value> {
    [
        ("current sitting", &thread.talked),
        ("older sitting or same question", &thread.earlier),
        ("others of its kind", &thread.others),
    ]
    .into_iter()
    .flat_map(|(from, rows)| {
        rows.iter().map(move |r| {
            serde_json::json!({ "kind": r.kind, "id": r.id, "title": r.title, "from": from })
        })
    })
    .collect()
}

/// The path a turn's shown answer took: `answer` (the first draft
/// passed), `send_back` (a redraft after a send-back passed),
/// `passing_sentences`, `own_draft`, `setup_words`, `last_resort` (the
/// records found, or held of the user, under one lead line), `bare_line` (the line that Bot
/// couldn't answer), or the run's outcome (`failed`, `stopped`, …).
#[must_use]
pub(super) fn shown_path(end: &super::agent::RunEnd) -> String {
    use super::agent::{Outcome, StepKind};
    let answers: Vec<&str> = end
        .steps
        .iter()
        .filter(|s| s.kind == Some(StepKind::Answer))
        .map(|s| s.outcome.as_str())
        .collect();
    match &end.outcome {
        Outcome::Answered(_) => match answers.last().copied() {
            Some("answer") if answers.len() > 1 => "send_back",
            Some("answer") | None => "answer",
            Some("answer_passing") => "passing_sentences",
            Some("answer_draft") => "own_draft",
            Some("answer_setup") => "setup_words",
            Some("answer_found" | "answer_known") => "last_resort",
            Some("answer_none") => "bare_line",
            Some(other) => other,
        }
        .to_owned(),
        Outcome::Unchecked(_) | Outcome::Budget(_) => {
            if end.refs.rows().any(|row| !row.title.trim().is_empty()) {
                "last_resort".to_owned()
            } else {
                "bare_line".to_owned()
            }
        }
        other => other.code().to_owned(),
    }
}

/// Starts recording a question's turn when the setting is on, its head
/// read from what the turn was asked with ([`head`]).
pub(super) fn begin_turn(
    state: &crate::state::AppState,
    status: &crate::features::ai::run::AiEngineStatusInfo,
    goal: &super::agent::Goal,
    ask: &super::run_turn::Ask<'_>,
    turns: &[juggler_core::storage::memory::Turn],
) -> Option<Recording> {
    begin_for(state, || head(status, goal, ask, turns))
}

/// The turn's last line ([`end_of`]), while one is recorded.
pub(super) fn ended(
    end: &super::agent::RunEnd,
    shown: Option<&super::run_turn::Shown>,
    path: Option<&str>,
) {
    note("final", || end_of(end, shown, path));
}

/// A turn's last line: how it ended, by which path, and what was shown.
#[must_use]
pub(super) fn end_of(
    end: &super::agent::RunEnd,
    shown: Option<&super::run_turn::Shown>,
    path: Option<&str>,
) -> Value {
    let (text, rows, outcome) = shown.map_or((None, Vec::new(), None), |shown| {
        let text = shown
            .written
            .as_ref()
            .map(|w| {
                w.parts
                    .iter()
                    .map(|p| p.text.as_str())
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .or_else(|| shown.general.as_ref().map(|g| g.text.clone()));
        let rows: Vec<Value> = shown
            .rows
            .iter()
            .map(|r| serde_json::json!({ "kind": r.kind, "id": r.id, "title": r.title }))
            .collect();
        (text, rows, Some(shown.outcome))
    });
    serde_json::json!({
        "outcome": end.outcome.code(),
        "path": path.map_or_else(|| shown_path(end), str::to_owned),
        "shown_outcome": outcome,
        "shown_text": text,
        "shown_rows": rows,
        "model_name": end.model_name,
        "records_checked": end.records_checked,
        "used": end.used,
        "queried": end.queried_kinds.iter().map(|q| format!("{q:?}")).collect::<Vec<_>>(),
    })
}

/// Bot debug log now.
///
/// # Errors
///
/// None (a command that borrows the state answers with a `Result`).
#[tauri::command]
pub async fn bot_debug_log_get(
    state: tauri::State<'_, std::sync::Arc<crate::state::AppState>>,
) -> AppResult<BotDebugLogInfo> {
    Ok(info_of(&state))
}

fn info_of(state: &crate::state::AppState) -> BotDebugLogInfo {
    let on = state.storage.lock().is_ok_and(|storage| enabled(&storage));
    info(&state.data_dir, on)
}

/// Turns Bot debug log on or off.
///
/// # Errors
///
/// Storage errors.
#[tauri::command]
pub async fn bot_debug_log_set(
    state: tauri::State<'_, std::sync::Arc<crate::state::AppState>>,
    on: bool,
) -> AppResult<BotDebugLogInfo> {
    {
        let storage = state
            .storage
            .lock()
            .map_err(|_| crate::error::AppError::StatePoisoned)?;
        set(&storage, on)?;
    }
    Ok(info_of(&state))
}

/// Clears Bot debug log.
///
/// # Errors
///
/// When the file can't be removed.
#[tauri::command]
pub async fn bot_debug_log_clear(
    state: tauri::State<'_, std::sync::Arc<crate::state::AppState>>,
) -> AppResult<BotDebugLogInfo> {
    clear(&state.data_dir).map_err(|e| crate::error::AppError::Io {
        context: "bot debug log",
        message: e.to_string(),
    })?;
    Ok(info_of(&state))
}

/// Shows Bot debug log's file in Finder.
///
/// # Errors
///
/// When there is no file yet, or Finder can't be asked.
#[tauri::command]
pub async fn bot_debug_log_reveal(
    state: tauri::State<'_, std::sync::Arc<crate::state::AppState>>,
) -> AppResult<()> {
    let target = path(&state.data_dir);
    if !target.exists() {
        return Err(crate::error::AppError::Validation {
            subject: "bot debug log",
            message: "empty".to_owned(),
        });
    }
    juggler_adapter::apps::open(juggler_adapter::apps::Opening::Reveal(&target)).map_err(|error| {
        crate::error::AppError::Io {
            context: "reveal in Finder",
            message: error.to_string(),
        }
    })
}

#[cfg(test)]
#[path = "debug_log_tests.rs"]
mod tests;

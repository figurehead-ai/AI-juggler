//! AJ-E2310 — a driven session comes back after AI Juggler restarts or
//! crashes (the 0.1 "always on" rule).
//!
//! A driven session's process is AI Juggler's child on its pipes, so it
//! ends with AI Juggler. While it runs, one small mark per session is kept
//! in AI Juggler's own store ([`KEY`]): the tool's conversation id and
//! whether a turn runs. It holds no message text, and goes when the
//! session ends, is stopped, released or handed over.
//!
//! At the next start ([`after_restart`]), each marked session still live
//! on this Mac:
//! - **between turns** is resumed at once under the same id, in the same
//!   runtime (the tool resumes its own conversation; no turn is sent). That
//!   is coming back as it was (ADR-0003 point 5), never new work. One whose
//!   tool hasn't written its conversation yet (no turn so far: Claude Code
//!   writes it at the first) has nothing to resume, so it starts again,
//!   fresh, in the same runtime and under the same id (F-rc3f-3: resumed,
//!   such a session failed, and so did the terminal it was handed to).
//!   Before a resume, its tool's adapter says whether the conversation is
//!   on disk: one that isn't (deleted, or never written under a mark kept
//!   before 0.4.6) starts again too (AJ-E2311 item 6);
//! - **mid-turn** starts nothing: it says its turn was cut off, needs the
//!   user, and [`resume_impl`] (their click on Resume) resumes it, sending
//!   nothing either.
//!
//! A resume that can't drive starts the tool's terminal on the same
//! conversation with the reason, as every launch does; one that can't
//! start at all ends with the reason.

use std::collections::BTreeMap;
use std::sync::Arc;

use juggler_adapter::runtime::Runtime;
use juggler_core::model::{AttentionReason, SessionId, SessionStatus, Timestamp};
use juggler_core::storage::Storage;

use crate::error::{AppError, AppResult};
use crate::state::AppState;

/// The store's key for the marks (one JSON object, by session id).
pub const KEY: &str = "runtime.live";
/// The attention rule of a session whose turn was cut off.
pub const CUT_OFF_RULE: &str = "turn_cut_off";
/// What a cut-off session says.
pub const CUT_OFF_WORDS: &str = "Its turn was cut off when AI Juggler stopped";

/// What AI Juggler keeps of a running driven session: enough to resume
/// it, nothing it said.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Mark {
    /// The tool's own conversation id.
    pub native_id: String,
    /// A turn runs (or waits on an answer).
    pub in_turn: bool,
    /// The tool has written the conversation: it was resumed, or a turn
    /// began in it. Until then there is nothing to resume (Claude Code
    /// writes a conversation at its first turn), and a restart starts it
    /// again under the same id (F-rc3f-3). A mark from before has none,
    /// and resumes as it did.
    #[serde(default = "written_before")]
    pub written: bool,
}

/// A mark from before [`Mark::written`]: resumed, as it was then.
const fn written_before() -> bool {
    true
}

/// How a cut-off session's runtime is named until it is resumed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CutOff {
    /// How it runs, in words.
    pub label: &'static str,
    /// A Beta runtime.
    pub beta: bool,
}

/// Every mark.
#[must_use]
pub fn marks(storage: &Storage) -> BTreeMap<String, Mark> {
    storage
        .app_settings()
        .get(KEY)
        .ok()
        .flatten()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// Sets `session`'s mark, or removes it (`None`); writes only a change.
pub fn note(storage: &Storage, session: &SessionId, mark: Option<Mark>) {
    let mut all = marks(storage);
    let changed = match mark {
        Some(mark) => all.insert(session.to_string(), mark.clone()) != Some(mark),
        None => all.remove(session.as_str()).is_some(),
    };
    if !changed {
        return;
    }
    let text = if all.is_empty() {
        String::new()
    } else {
        serde_json::to_string(&all).unwrap_or_default()
    };
    let _ = storage.app_settings().set(KEY, &text);
}

/// The mark a driver's state calls for: its conversation, whether a turn
/// runs and whether the tool has written the conversation yet, or none
/// once it ended (or before the tool named it).
#[must_use]
pub fn mark_of(native_id: Option<&str>, in_turn: bool, written: bool, ended: bool) -> Option<Mark> {
    if ended {
        return None;
    }
    native_id.map(|native_id| Mark {
        native_id: native_id.to_owned(),
        in_turn,
        written,
    })
}

/// The driver's state changed: its mark follows.
pub(super) fn follow(state: &Arc<AppState>, session: &SessionId, mark: Option<Mark>) {
    if let Ok(storage) = state.storage.lock() {
        note(&storage, session, mark);
    }
}

/// Whether `session` was live on this Mac when AI Juggler stopped (the
/// start-up pass leaves its stored state to [`after_restart`]).
#[must_use]
pub fn is_marked(storage: &Storage, session: &SessionId) -> bool {
    marks(storage).contains_key(session.as_str())
}

/// Once the app is up: each marked session comes back, or says its turn
/// was cut off. Resumes run on their own threads (start-up never waits on
/// a tool).
pub fn after_restart(state: &Arc<AppState>) {
    let (pending, records) = {
        let Ok(storage) = state.storage.lock() else {
            return;
        };
        let pending = marks(&storage);
        let records: BTreeMap<String, _> = pending
            .keys()
            .filter_map(|id| {
                let record = storage.sessions().get(&SessionId::new(id.as_str())).ok()?;
                Some((id.clone(), record))
            })
            .collect();
        (pending, records)
    };
    let machine = crate::commands::local_machine_id(state);
    for (id, mark) in pending {
        let session = SessionId::new(id.as_str());
        let live = records.get(&id).filter(|record| {
            record.machine == machine
                && !crate::features::sessions::read_model::is_terminal(record.status)
        });
        if live.is_none() {
            follow(state, &session, None);
            continue;
        }
        if mark.in_turn {
            cut_off(state, &session);
        } else {
            let state = Arc::clone(state);
            let _ = std::thread::Builder::new()
                .name(format!("pickup-{id}"))
                .spawn(move || {
                    let _ = come_back(
                        &state,
                        &session,
                        &mark,
                        "came back after AI Juggler restarted",
                    );
                });
        }
    }
}

/// A run that restores nothing (a test run: `AIJ_NO_RESTORE=1`, as the
/// walk scripts and RC launches set it): each marked session the start
/// left `starting` for [`after_restart`] ends instead, and says why, so no
/// session whose process is gone reads as working (the rc27 pool pass: a
/// driven Codex session showed "Working" with no process after a quit and
/// reopen, and New session's worktree question counted it).
pub fn not_brought_back(state: &Arc<AppState>) {
    let pending: Vec<(SessionId, bool)> = {
        let Ok(storage) = state.storage.lock() else {
            return;
        };
        marks(&storage)
            .into_keys()
            .map(|id| {
                let session = SessionId::new(id.as_str());
                let live = storage.sessions().get(&session).is_ok_and(|record| {
                    !crate::features::sessions::read_model::is_terminal(record.status)
                });
                (session, live)
            })
            .collect()
    };
    for (session, live) in pending {
        if live {
            end(state, &session, NOT_BROUGHT_BACK);
        } else {
            follow(state, &session, None);
        }
    }
}

/// Why a test run's reopen ended a driven session: its ending's detail.
pub const NOT_BROUGHT_BACK: &str = "a test run brings nothing back";

/// The session's turn was cut off: it needs the user, and says why.
fn cut_off(state: &Arc<AppState>, session: &SessionId) {
    let how = super::commands::owner(state, session.as_str())
        .ok()
        .and_then(|(_, _, account)| state.registry.get(&account.harness))
        .and_then(|adapter| {
            adapter.driven().map(|driven| CutOff {
                label: driven.label(),
                beta: driven.maturity() == juggler_adapter::runtime::Maturity::Beta,
            })
        });
    let Some(how) = how else {
        // Its tool can't be driven any more: it ends, and says why.
        end(
            state,
            session,
            "its turn was cut off when AI Juggler stopped, and its tool can't be resumed here",
        );
        return;
    };
    state.runtime.note_cut_off(session, how);
    if let Ok(storage) = state.storage.lock()
        && let Ok(mut record) = storage.sessions().get(session)
    {
        record.status = SessionStatus::WaitingUser;
        record.attention = Some(AttentionReason {
            rule: CUT_OFF_RULE.to_owned(),
            inputs: vec![CUT_OFF_WORDS.to_owned()],
            since_ms: Timestamp::now().millis(),
        });
        let _ = storage.sessions().update(&record);
        let _ = storage.sessions().record_lifecycle(
            session,
            "AI Juggler stopped during its turn: Resume continues it",
        );
    }
    state.runtime.notify(session.as_str(), true);
}

/// Ends `session` with `why` in its history, and forgets its mark. Its
/// ending says it ended with AI Juggler, and why (the rc29 walk: a bare
/// "Ended" after a reopen).
pub(crate) fn end(state: &Arc<AppState>, session: &SessionId, why: &str) {
    state.runtime.clear_cut_off(session.as_str());
    if let Ok(storage) = state.storage.lock() {
        note(&storage, session, None);
        if let Ok(mut record) = storage.sessions().get(session) {
            record.status = SessionStatus::Stopped;
            record.attention = None;
            record.last_activity = Some(Timestamp::now());
            let _ = storage.sessions().update(&record);
        }
        let _ = storage.sessions().record_lifecycle(session, why);
        let _ = crate::features::sessions::ended::record(
            &storage,
            session,
            juggler_core::model::Ending::WithApp,
            Some(why),
        );
    }
    crate::features::sessions::ended::count_edits_later_for(state, session);
    state.runtime.notify(session.as_str(), true);
}

/// Brings `session` back under its own id, in its runtime (the terminal,
/// with the reason, when it can't be driven): its conversation resumed,
/// or, when its tool never wrote it, started again fresh under the same
/// id. Returns the session that holds the conversation now: the same one,
/// or a new one when a driven start failed after its process ran (that id
/// is spent).
fn come_back(
    state: &Arc<AppState>,
    session: &SessionId,
    mark: &Mark,
    how: &str,
) -> AppResult<SessionId> {
    let native_id = mark.native_id.as_str();
    // AJ-E2311 item 6: a conversation its mark calls written may have
    // nothing to resume (its file deleted since, or, from a mark kept
    // before `written` was, never written): it starts again too.
    let mut found = Found::Written;
    let started = (|| {
        let (record, profile, account) = super::commands::owner(state, session.as_str())?;
        if mark.written {
            found = found_on_disk(state, &account, record.transcript_ref.as_ref(), native_id);
        }
        let written = mark.written && found == Found::Written;
        // `kept`: its terminal, if it runs there, keeps the conversation id.
        let (terminal, resume, fresh_id, kept) = if written {
            let terminal = crate::features::sessions::spawn::planned_terminal(
                crate::features::launch::resume_gate::adapter_of(state, &account)?.as_ref(),
                &record.cwd,
                crate::features::launch::resume_gate::resume_spec(
                    state,
                    &account,
                    &profile,
                    &record.cwd,
                    native_id,
                ),
            )?;
            (terminal, Some(native_id.to_owned()), None, true)
        } else {
            let (terminal, kept) =
                fresh_start(state, session, &account, &profile, &record.cwd, native_id)?;
            (terminal, None, Some(native_id.to_owned()), kept)
        };
        // The one path: its own row is starting again before its process
        // does (intent before spawn), then the runtime.
        let started = crate::features::sessions::spawn::start_session(
            state,
            &crate::features::sessions::spawn::NewSession {
                id: session,
                account: &account,
                profile: &profile.id,
                project: record.project.clone(),
                cwd: record.cwd.clone(),
                conversation: kept.then(|| juggler_core::model::ConversationId::new(native_id)),
                transcript_ref: record.transcript_ref.clone().filter(|_| written),
                origin: "resume",
                // Its own row: its name stays (a terminal that takes over
                // under a new id carries it: `runtime::launch::spent`).
                continues: None,
            },
            crate::features::sessions::spawn::Runs::Planned {
                profile: &profile,
                resume,
                fresh_id,
                requested: Some(Runtime::Driven),
                terminal,
                history: None,
            },
        )?;
        if started.session != *session {
            super::commands::record_continuation(state, &record, &started.session)?;
        }
        let new_conversation = (!kept)
            .then(|| crate::features::launch::resume_gate::new_conversation_words(state, &account));
        Ok::<_, AppError>((started, new_conversation))
    })();
    let (started, new_conversation) = match started {
        Ok(started) => started,
        Err(error) => {
            let why = format!("couldn't come back: {}", error.wire().user_message);
            end(state, session, &why);
            return Err(error);
        }
    };
    state.runtime.clear_cut_off(session.as_str());
    if let Ok(storage) = state.storage.lock() {
        if started.session != *session {
            // Its conversation went on under a new id: the old one is done.
            note(&storage, session, None);
        }
        let words = match (mark.written && found == Found::Written, started.runtime) {
            (false, _) if found == Found::Gone => {
                format!("{how}: its conversation's file was gone, so it started again")
            }
            (true, Runtime::Driven) => format!("{how}: its conversation resumed"),
            (true, Runtime::Terminal) => format!("{how}: its conversation resumed in its terminal"),
            (false, Runtime::Driven) => format!("{how}: it started again, as it had no turn yet"),
            (false, Runtime::Terminal) => match &new_conversation {
                None => format!("{how}: it started again in its terminal, as it had no turn yet"),
                Some(words) => format!("{how}: it started again in its terminal, in {words}"),
            },
        };
        let _ = storage
            .sessions()
            .record_lifecycle(&started.session, &words);
    }
    state.runtime.notify(session.as_str(), true);
    Ok(started.session)
}

/// What a conversation its mark calls written has on disk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Found {
    /// There to resume (or it can't be told: resumed, as before).
    Written,
    /// Its file, once recorded, is gone (deleted since).
    Gone,
    /// Its tool never wrote it, and AI Juggler never recorded a file: a
    /// session with no turn yet whose mark was kept before
    /// [`Mark::written`] was (AJ-E2311 6(b): quit under 0.4.5 or older).
    NeverWritten,
}

/// Whether `native_id`'s conversation is there to resume: the file the
/// session recorded, when it's there; else its tool's adapter says, from
/// where the tool keeps it (`conversation_written`); where it can't tell,
/// a recorded file that's missing is gone, and an unrecorded one is
/// resumed as before.
fn found_on_disk(
    state: &Arc<AppState>,
    account: &juggler_core::model::Account,
    transcript: Option<&juggler_core::model::TranscriptRef>,
    native_id: &str,
) -> Found {
    // The file it recorded is there: nothing to ask.
    if transcript.is_some_and(|transcript| transcript.path.exists()) {
        return Found::Written;
    }
    let written = state
        .registry
        .get(&account.harness)
        .and_then(|adapter| adapter.conversation_written(&account.state_dir, native_id));
    match (written, transcript.is_some()) {
        (Some(true), _) | (None, false) => Found::Written,
        (Some(false) | None, true) => Found::Gone,
        (Some(false), false) => Found::NeverWritten,
    }
}

/// The terminal launch for `session` starting `native_id` again fresh (its
/// tool never wrote it): under the same id where the tool takes the
/// caller's. Its row forgets the id until the tool names it at its start
/// (the same id, for a tool that takes the caller's).
///
/// A tool with no terminal (AJ-E1605 R3): why it has none, in place of the
/// launch (its driven start still takes the id), the id not kept.
fn fresh_start(
    state: &Arc<AppState>,
    session: &SessionId,
    account: &juggler_core::model::Account,
    profile: &juggler_core::model::Profile,
    cwd: &std::path::Path,
    native_id: &str,
) -> AppResult<(crate::features::sessions::spawn::Terminal, bool)> {
    let (launch, kept) =
        crate::features::launch::resume_gate::fresh_spec(state, account, profile, cwd, native_id)
            .map_or_else(
                |error| (Err(error), false),
                |fresh| (Ok(fresh.spec), fresh.kept),
            );
    let terminal = crate::features::sessions::spawn::planned_terminal(
        crate::features::launch::resume_gate::adapter_of(state, account)?.as_ref(),
        cwd,
        launch,
    )?;
    let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
    let mut record = storage.sessions().get(session)?;
    record.conversation = None;
    record.transcript_ref = None;
    storage.sessions().update(&record)?;
    Ok((terminal, kept))
}

/// The user's Resume on a session whose turn was cut off: its
/// conversation is resumed, and nothing is sent.
///
/// # Errors
///
/// [`AppError::Refused`] for a session whose turn wasn't cut off; the
/// launch's own errors.
pub fn resume_impl(
    state: &Arc<AppState>,
    session: &str,
) -> AppResult<super::commands::HandoverInfo> {
    if !state.runtime.is_cut_off(session) {
        return Err(AppError::Refused(
            "only a session whose turn was cut off can be resumed here".into(),
        ));
    }
    let id = SessionId::new(session);
    let mark = {
        let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
        marks(&storage)
            .get(session)
            .cloned()
            .ok_or_else(|| AppError::Refused("its conversation isn't known".into()))?
    };
    let now = come_back(state, &id, &mark, "resumed after its turn was cut off")?;
    Ok(super::commands::HandoverInfo {
        session_id: now.to_string(),
    })
}

/// The user's End on a session whose turn was cut off: it ends, and its
/// conversation stays in the tool's history.
///
/// # Errors
///
/// [`AppError::Refused`] for a session whose turn wasn't cut off.
pub fn end_impl(state: &Arc<AppState>, session: &str) -> AppResult<()> {
    if !state.runtime.is_cut_off(session) {
        return Err(AppError::Refused(
            "only a session whose turn was cut off can be ended here".into(),
        ));
    }
    end(
        state,
        &SessionId::new(session),
        "ended after its turn was cut off",
    );
    Ok(())
}

/// Resumes a session whose turn was cut off (the user's click).
///
/// # Errors
///
/// As [`resume_impl`].
#[tauri::command]
pub async fn runtime_resume(
    state: tauri::State<'_, Arc<AppState>>,
    session_id: String,
) -> AppResult<super::commands::HandoverInfo> {
    crate::ipc::blocking(state.inner(), "the resume", move |state| {
        resume_impl(state, &session_id)
    })
    .await
}

/// Ends a session whose turn was cut off (the user's click).
///
/// # Errors
///
/// As [`end_impl`].
#[tauri::command]
pub async fn runtime_end(
    state: tauri::State<'_, Arc<AppState>>,
    session_id: String,
) -> AppResult<()> {
    crate::ipc::blocking(state.inner(), "ending it", move |state| {
        end_impl(state, &session_id)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mark_holds_the_conversation_and_the_turn_and_nothing_said() {
        let dir = tempfile::tempdir().unwrap();
        let storage = Storage::open(&dir.path().join("s.sqlite")).unwrap();
        let session = SessionId::new("sess-1");
        assert!(marks(&storage).is_empty());
        note(
            &storage,
            &session,
            mark_of(Some("thread-1"), false, false, false),
        );
        note(
            &storage,
            &SessionId::new("sess-2"),
            mark_of(Some("thread-2"), true, true, false),
        );
        let text = storage.app_settings().get(KEY).unwrap().unwrap();
        assert_eq!(
            text,
            r#"{"sess-1":{"native_id":"thread-1","in_turn":false,"written":false},"sess-2":{"native_id":"thread-2","in_turn":true,"written":true}}"#
        );
        // Ended, or not named yet: no mark.
        assert_eq!(mark_of(Some("thread-1"), true, true, true), None);
        assert_eq!(mark_of(None, true, true, false), None);
        note(&storage, &session, None);
        note(&storage, &SessionId::new("sess-2"), None);
        assert_eq!(
            storage.app_settings().get(KEY).unwrap(),
            None,
            "the key goes with the last"
        );
    }

    #[test]
    fn a_mark_from_before_written_was_kept_resumes_as_it_did() {
        let dir = tempfile::tempdir().unwrap();
        let storage = Storage::open(&dir.path().join("s.sqlite")).unwrap();
        storage
            .app_settings()
            .set(
                KEY,
                r#"{"sess-1":{"native_id":"thread-1","in_turn":false}}"#,
            )
            .unwrap();
        assert!(marks(&storage)["sess-1"].written);
    }
}

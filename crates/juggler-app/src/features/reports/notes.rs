//! The progress note (docs/design/bot-briefings.md §6, §12; D-196): before
//! a report, Bot asks each agent that worked in the window for a short
//! note, only when the agent is idle, behind the user's setting (on by
//! default: the standing consent for this one fixed question).
//!
//! 1. **Pick** ([`decide`]): sessions with a turn in the window (the
//!    report's records), idle now, nothing asked of the user, the user not
//!    in it in the last [`TYPED_LATELY_MS`], its account not near its limit,
//!    not asked in the last [`ASKED_EVERY_MS`]; at most [`ASK_MAX`], in the
//!    report's rank (needs-you projects first). Every session is weighed
//!    the same way: by its App kind and what its route can technically do.
//! 2. **Skip with a reason** ([`Skip`]), in plain words; the ones that
//!    matter are listed under the report.
//! 3. **Ask** the one fixed question ([`note_turns::question`]) through
//!    the session's own route, decided in the adapters' terms: a CLI
//!    app's reply route (`reply::note_route`, `reply::send_note`: driven
//!    or typed at its prompt), or a desktop app's connector (its inbox's
//!    wake, `agent_bridge::desktop`, answered with the `progress_note`
//!    tool or a message to the user). An App kind with neither is said so.
//! 4. **Wait** up to [`WAIT`] for all of them at once; a late answer is
//!    kept for the next report ([`note_turns::LATE_MAX_MS`]).
//! 5. **Store** each answer as data: guarded (an order in it is taken
//!    out), its secrets masked, at most [`NOTE_LINES_MAX`] lines, quoted
//!    by the report as the agent's words. Bot memory v2 (§10a, 0.5.10):
//!    that the agent reported its progress is an Event (`progress_note`,
//!    its session and project, keyed through the identity step, counted
//!    and dated, the note's id its evidence); the words themselves are
//!    another agent's, so they are never a memory's words and never
//!    indexed as trusted ([`event_of`]).
//! 6. **Never fed back** ([`note_turns`]): the turn is marked, and every
//!    activity reader skips it.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use juggler_core::model::SessionId;
use juggler_core::storage::memory::SecretScan as _;
use serde::{Deserialize, Serialize};

use super::model::Seed;
use super::note_turns::{self, NoteTurn};
use crate::features::ai::tools::Row;
use crate::features::bot::dto::BotState;
use crate::features::conversations::places::HostRegistry;
use crate::state::AppState;

/// The setting: "Ask each agent for a progress note" (on unless `off`).
pub const SETTING_KEY: &str = "report_progress_notes";

/// The most agents asked for one report.
pub const ASK_MAX: usize = 6;

/// A session asked this recently isn't asked again.
pub const ASKED_EVERY_MS: i64 = 3 * 3_600_000;

/// A session the user was in this recently isn't interrupted.
pub const TYPED_LATELY_MS: i64 = 5 * 60_000;

/// The longest a report waits for its notes (all of them at once).
pub const WAIT: Duration = Duration::from_secs(90);

/// The most lines a note keeps.
pub const NOTE_LINES_MAX: usize = 3;

/// The most characters a note keeps.
pub const NOTE_CHARS_MAX: usize = 600;

/// How often the report looks for answers while it waits.
const LOOK_EVERY: Duration = Duration::from_millis(500);

/// How often a session's transcript is read for its answer.
const READ_EVERY: Duration = Duration::from_secs(2);

/// Whether the user leaves "Ask each agent for a progress note" on (the
/// default).
#[must_use]
pub fn enabled(storage: &juggler_core::storage::Storage) -> bool {
    storage
        .app_settings()
        .get(SETTING_KEY)
        .ok()
        .flatten()
        .is_none_or(|raw| raw != "off")
}

/// How a note is asked: the session's own route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    /// A driven session's next turn.
    Driven,
    /// Typed at its terminal's idle prompt.
    Typed,
    /// A desktop app's connector: its inbox's wake.
    Connector,
}

impl Route {
    /// Its word, as the note's mark keeps it.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Driven => "driven",
            Self::Typed => "typed",
            Self::Connector => "connector",
        }
    }
}

/// Why a session wasn't asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Skip {
    /// It's working: never interrupted.
    Busy,
    /// It asks the user something: its state is the news, and our
    /// question must never land as the user's answer.
    AsksYou,
    /// The user was in it in the last few minutes.
    TypedLately,
    /// Its account is near its limit.
    NearLimit,
    /// It isn't open (it ended, failed or is stopped).
    NotOpen,
    /// Asked in the last [`ASKED_EVERY_MS`].
    AskedLately,
    /// Past the report's [`ASK_MAX`].
    OverCap,
    /// Its App kind has no route for the question (the App's name).
    NoRoute(String),
    /// A terminal AI Juggler can't type into.
    NoTerminal,
    /// Its Claude app profile has no AI Juggler connector yet.
    NoConnector,
    /// The question couldn't go (its route refused it just then).
    Failed,
}

impl Skip {
    /// Its plain words, as the report says them.
    #[must_use]
    pub fn words(&self) -> String {
        match self {
            Self::Busy => "busy, not interrupted".to_owned(),
            Self::AsksYou => "it's asking you something".to_owned(),
            Self::TypedLately => "you were in it a few minutes ago".to_owned(),
            Self::NearLimit => "its account is near its limit".to_owned(),
            Self::NotOpen => "it isn't open".to_owned(),
            Self::AskedLately => "asked less than 3 hours ago".to_owned(),
            Self::OverCap => format!("Bot asks at most {ASK_MAX} agents a report"),
            Self::NoRoute(app) => {
                format!("I can't ask {app}'s agents yet; this uses their turns and tasks")
            }
            Self::NoTerminal => {
                "I can't type into its terminal; this uses its turns and tasks".to_owned()
            }
            Self::NoConnector => "I can't ask this profile's agents until AI Juggler is added to it (Pools \u{203a} Add); this uses their turns and tasks".to_owned(),
            Self::Failed => "the question couldn't go just then".to_owned(),
        }
    }

    /// Whether the report lists it: the honest words about what can't be
    /// asked, or why not now when that's the account's room. The routine
    /// ones (busy, asking you, asked lately) aren't news.
    #[must_use]
    pub const fn listed(&self) -> bool {
        matches!(
            self,
            Self::NearLimit | Self::NoRoute(_) | Self::NoTerminal | Self::NoConnector
        )
    }
}

/// One session's note under its report, as it's stored with its group
/// and drawn: "Asked shop-api's agent at 7:58 PM".
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(
    export,
    rename = "ReportNote",
    export_to = "../../../ui/src/types/generated/"
)]
pub struct NoteLine {
    /// The session.
    pub session_id: String,
    /// `answered`, `late` (asked; its answer comes in the next report),
    /// `worked` (its agent started working instead of answering) or
    /// `skipped`.
    pub outcome: String,
    /// When it was asked, epoch ms (none for a skip).
    #[serde(default)]
    #[ts(optional = nullable, type = "number | null")]
    pub at_ms: Option<i64>,
    /// A skip's reason, in code's words.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub why: Option<String>,
}

/// One session's note for a report: its line, its project and the
/// answer (guarded, masked), for the briefing's facts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    /// Under the report.
    pub line: NoteLine,
    /// Its session's project, by id.
    pub project: Option<String>,
    /// What the agent said, as data.
    pub answer: Option<String>,
}

/// What [`decide`] weighs for one session.
#[derive(Clone, Debug)]
pub struct Facts<'a> {
    /// The session's record.
    pub row: &'a Row,
    /// Its route, or why it has none.
    pub route: Result<Route, Skip>,
    /// The user was in it in the last [`TYPED_LATELY_MS`].
    pub typed_lately: bool,
    /// Its account is near its limit.
    pub near_limit: bool,
    /// When it was last asked.
    pub last_asked: Option<i64>,
}

/// Whether to ask the session now, and how; else why not.
///
/// # Errors
///
/// Why it isn't asked.
pub fn decide(facts: &Facts<'_>, now_ms: i64) -> Result<Route, Skip> {
    if facts
        .last_asked
        .is_some_and(|at| now_ms - at < ASKED_EVERY_MS)
    {
        return Err(Skip::AskedLately);
    }
    match facts.row.state {
        // Between turns: idle, or its last turn finished (its route says
        // whether it's still open).
        None | Some(BotState::Idle | BotState::Finished) => {}
        Some(BotState::Working) => return Err(Skip::Busy),
        Some(BotState::AsksYou) => return Err(Skip::AsksYou),
        Some(BotState::Limit) => return Err(Skip::NearLimit),
        Some(_) => return Err(Skip::NotOpen),
    }
    if facts.near_limit {
        return Err(Skip::NearLimit);
    }
    if facts.typed_lately {
        return Err(Skip::TypedLately);
    }
    facts.route.clone()
}

/// The routes, the asks and the reads of the app (a test's fakes
/// instead).
pub trait Asker: Sync {
    /// `row`'s route now, or why it has none.
    ///
    /// # Errors
    ///
    /// Why it has none.
    fn route(&self, state: &Arc<AppState>, row: &Row) -> Result<Route, Skip>;

    /// The user was in `row` since `since_ms`.
    fn typed_since(&self, state: &Arc<AppState>, row: &Row, since_ms: i64) -> bool;

    /// Asks `turn`'s session the question, its time `since` filled, on
    /// `route` (its answer, when it comes, through [`received`]).
    ///
    /// # Errors
    ///
    /// Why it couldn't go.
    fn ask(
        &self,
        state: &Arc<AppState>,
        turn: &NoteTurn,
        route: Route,
        since: &str,
    ) -> Result<(), String>;
}

/// The app's routes.
pub struct Live;

impl Asker for Live {
    fn route(&self, state: &Arc<AppState>, row: &Row) -> Result<Route, Skip> {
        // A Dev-identity build (AI Juggler Dev, debug or release-mode: walks
        // and hand checks on the real HOME, beside the installed Nightly)
        // asks only the lab's Apps, and none without a list (fail-closed);
        // the shipped editions' builds have no such code. The one gate: a
        // note is marked and sent only on the route this returns.
        #[cfg(aij_dev_identity)]
        if !dev_lab::allows(row.app_id.as_deref()) {
            return Err(Skip::Failed);
        }
        if row.desktop {
            return desktop_route(state, row);
        }
        match crate::features::reply::note_route(state, &SessionId::new(row.id.as_str())) {
            Ok(Some("driven")) => Ok(Route::Driven),
            Ok(Some(_)) => Ok(Route::Typed),
            // No route: the same for every session of its App kind, by what
            // its route can do (an ended session was already skipped by its
            // state in `decide`), never by how the session came to be.
            Ok(None) => Err(Skip::NoTerminal),
            Err("asks") => Err(Skip::AsksYou),
            Err(_) => Err(Skip::Busy),
        }
    }

    fn typed_since(&self, state: &Arc<AppState>, row: &Row, since_ms: i64) -> bool {
        let boxed = state.messages.typing.lock().is_ok_and(|map| {
            map.get(row.id.as_str())
                .is_some_and(|at| at.elapsed() < Duration::from_millis(TYPED_LATELY_MS as u64))
        });
        boxed
            || transcript_of(state, &row.id)
                .and_then(|(path, _)| last_request_ms(&path))
                .is_some_and(|at| at >= since_ms)
    }

    fn ask(
        &self,
        state: &Arc<AppState>,
        turn: &NoteTurn,
        route: Route,
        since: &str,
    ) -> Result<(), String> {
        match route {
            Route::Driven | Route::Typed => {
                crate::features::reply::send_note(state, &turn.session, since)?;
            }
            // The connector takes it at its next wait (its wake).
            Route::Connector => {}
        }
        if let Some((path, _)) = transcript_of(state, &turn.session) {
            let (state, id) = (Arc::clone(state), turn.id.clone());
            let _ = std::thread::Builder::new()
                .name("report-note".to_owned())
                .spawn(move || watch(&state, &id, &path));
        }
        Ok(())
    }
}

/// Dev-identity builds only (fail-closed; `build_support/dev_identity.rs`):
/// the Apps a progress note may go to, named in `AIJ_NOTE_LAB_APPS` (App
/// ids, comma-separated). With no list, AI Juggler Dev asks no session, so
/// a Dev walk on the real HOME never puts the question into the user's own
/// sessions (nor asks them twice beside the installed Nightly); the lab
/// names the Dev lab CLI App and aij-test. Nightly, Beta and Stable
/// builds compile none of this (the runtime guardrails test holds it).
#[cfg(aij_dev_identity)]
pub(crate) mod dev_lab {
    /// The list's environment variable.
    pub(crate) const VAR: &str = "AIJ_NOTE_LAB_APPS";

    /// Whether `app` is on `list` (a missing or empty list holds none).
    #[must_use]
    pub(crate) fn allows_in(list: Option<&str>, app: Option<&str>) -> bool {
        let (Some(list), Some(app)) = (list, app) else {
            return false;
        };
        list.split(',')
            .map(str::trim)
            .any(|one| !one.is_empty() && one == app)
    }

    /// Whether this debug build may ask a session of `app`.
    #[must_use]
    pub(crate) fn allows(app: Option<&str>) -> bool {
        allows_in(std::env::var(VAR).ok().as_deref(), app)
    }
}

/// A desktop app's route (§12): its App's connector, when its kind can
/// wake a session and the connector is added; else the honest reason.
fn desktop_route(state: &Arc<AppState>, row: &Row) -> Result<Route, Skip> {
    let app = row.app_id.as_deref().unwrap_or_default();
    let status = crate::features::connector::status_impl(state, app).ok();
    let name = app_name(state, row);
    match status {
        Some(status)
            if status.can_wake && matches!(status.state.as_str(), "current" | "outdated") =>
        {
            Ok(Route::Connector)
        }
        Some(status) if status.can_wake => Err(Skip::NoConnector),
        _ => Err(Skip::NoRoute(name)),
    }
}

/// The App's name as its host app shows it ("the Codex app"), else its
/// tool's.
fn app_name(state: &Arc<AppState>, row: &Row) -> String {
    let app = row
        .app_id
        .as_deref()
        .and_then(|id| state.storage.lock().ok()?.apps().get(id).ok().flatten());
    let host = app.as_ref().and_then(|app| {
        HostRegistry::host_name(&state.registry, &app.tool, app.host_app_id.as_deref())
    });
    match host {
        Some(name) => format!("the {name} app"),
        None => row
            .provider
            .as_deref()
            .and_then(|tool| {
                state
                    .registry
                    .get(&juggler_core::model::HarnessId::new(tool))
            })
            .map_or_else(
                || "this app".to_owned(),
                |adapter| format!("the {} app", adapter.spec().display_name),
            ),
    }
}

/// A session's transcript and its conversation's id: a session in the
/// user's own apps by its key's conversation, any other by its record.
fn transcript_of(state: &Arc<AppState>, id: &str) -> Option<(PathBuf, Option<String>)> {
    if let Some(row) = crate::features::sessions::seen::outside_of(state, [id])
        .into_values()
        .next()
    {
        let found = state
            .conversations
            .conversation_of(&row.account_id, &row.id)?;
        return Some((found.path, Some(row.id)));
    }
    let storage = state.storage.lock().ok()?;
    let record = storage.sessions().get(&SessionId::new(id)).ok()?;
    let path = record.transcript_ref.clone()?.path;
    Some((path, record.conversation.map(|c| c.as_str().to_owned())))
}

/// The newest request in the transcript at `path` that isn't a note's.
fn last_request_ms(path: &std::path::Path) -> Option<i64> {
    let turns = read_turns(path, 8)?;
    turns
        .iter()
        .rev()
        .filter(|t| matches!(t.speaker.as_str(), "you" | "user"))
        .find(|t| {
            let words = crate::features::conversations::last_messages::words_of(t);
            !words.trim().is_empty() && !note_turns::is_note_request(&words)
        })
        .and_then(|t| t.at_ms)
}

fn read_turns(
    path: &std::path::Path,
    max: usize,
) -> Option<Vec<crate::features::conversations::feed::dto::TurnInfo>> {
    use crate::features::conversations::last_messages;
    let page = last_messages::read(
        Some(path),
        &last_messages::Ask {
            max: Some(max),
            ..last_messages::Ask::default()
        },
    );
    (page.state == "shown").then_some(page.turns)
}

/// What a transcript holds for a note asked at `asked_ms`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// The agent's last words after the question.
    pub text: String,
    /// It ran work in that turn (anything but its `progress_note`).
    pub worked: bool,
    /// Another request came after it: the turn is over.
    pub closed: bool,
}

/// The answer to the note asked at `asked_ms` in `turns`, once the agent
/// said something after it.
#[must_use]
pub fn answer_in(
    turns: &[crate::features::conversations::feed::dto::TurnInfo],
    asked_ms: i64,
) -> Option<Found> {
    use crate::features::conversations::last_messages::words_of;
    let asked = |t: &crate::features::conversations::feed::dto::TurnInfo| {
        matches!(t.speaker.as_str(), "you" | "user") && !words_of(t).trim().is_empty()
    };
    let start = turns.iter().rposition(|t| {
        asked(t)
            && note_turns::is_note_request(&words_of(t))
            && t.at_ms
                .is_none_or(|at| at >= asked_ms - note_turns::SLACK_MS)
    })?;
    let next = turns[start + 1..]
        .iter()
        .position(asked)
        .map(|n| start + 1 + n);
    let agent = &turns[start + 1..next.unwrap_or(turns.len())];
    let text = agent
        .iter()
        .rev()
        .filter(|t| t.speaker == "assistant")
        .find_map(|t| {
            t.blocks
                .iter()
                .rev()
                .find(|b| b.kind == "text" && !b.text.trim().is_empty())
                .map(|b| b.text.trim().to_owned())
        })?;
    let worked = agent
        .iter()
        .flat_map(|t| &t.blocks)
        .any(|b| b.kind == "steps" && b.steps.iter().any(|step| !step.contains("progress_note")));
    Some(Found {
        text,
        worked,
        closed: next.is_some(),
    })
}

/// Reads the session's transcript for the answer to note `id` until it
/// comes, its session is idle again, or [`note_turns::LATE_MAX_MS`]
/// passes (a late answer is kept for the next report).
fn watch(state: &Arc<AppState>, id: &str, path: &std::path::Path) {
    let until =
        Instant::now() + Duration::from_millis(u64::try_from(note_turns::LATE_MAX_MS).unwrap_or(0));
    while Instant::now() < until {
        // poll: a transcript we don't own grows when its agent answers;
        // read every 2 s, bounded by LATE_MAX_MS (10 minutes), once a note.
        std::thread::sleep(READ_EVERY);
        let Some(turn) = state.notes.get(id) else {
            return;
        };
        if turn.answered_ms.is_some() {
            return;
        }
        let Some(found) = read_turns(path, 12).and_then(|t| answer_in(&t, turn.asked_ms)) else {
            continue;
        };
        let idle = found.closed
            || crate::features::messages::delivery::idle(
                state,
                &SessionId::new(turn.session.as_str()),
            )
            || turn.route == Route::Connector.word();
        if idle {
            received_from(
                state,
                &turn.session,
                &found.text,
                found.worked,
                crate::commands::now_millis(),
            );
            return;
        }
    }
}

/// An agent's note as it's kept: guarded (an order in it is taken out),
/// its secrets masked, at most [`NOTE_LINES_MAX`] lines and
/// [`NOTE_CHARS_MAX`] characters.
#[must_use]
pub fn clean(text: &str) -> String {
    let guarded = crate::features::bot::guard::guard(text).cleaned;
    let masked = crate::features::ai::memory::RedactionSecrets.mask(&guarded);
    let lines: Vec<&str> = masked
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .take(NOTE_LINES_MAX)
        .collect();
    lines.join("\n").chars().take(NOTE_CHARS_MAX).collect()
}

/// A session's answer to its open note, from its connector's
/// `progress_note` (or its message to the user): kept when a note was
/// asked of `caller` (its session id, source key or `desktop:` id) and is
/// still open; `false` when none was.
pub fn received(state: &Arc<AppState>, caller: &str, text: &str) -> bool {
    received_from(state, caller, text, false, crate::commands::now_millis())
}

/// [`received`] at `now_ms` (AJ-E3870's night-away lab: an agent that
/// answers its note at the report's own time).
pub fn received_at(state: &Arc<AppState>, caller: &str, text: &str, now_ms: i64) -> bool {
    received_from(state, caller, text, false, now_ms)
}

fn received_from(state: &Arc<AppState>, caller: &str, text: &str, worked: bool, now: i64) -> bool {
    let answer = clean(text);
    if answer.is_empty() {
        return false;
    }
    let Some(turn) = state.notes.answered(caller, now, Some(answer), worked) else {
        return false;
    };
    remembered(state, &turn);
    if let Ok(storage) = state.storage.lock() {
        state.notes.save(&storage);
    }
    true
}

/// The event a note records: its agent reported its progress, about its
/// session (and its project), at the answer's time, the note's id its
/// evidence. No words: the agent's are never a memory's (the write path
/// refuses them), and the report quotes them from the note itself.
#[must_use]
pub fn event_of(turn: &NoteTurn) -> Option<crate::features::ai::world::gate::Candidate> {
    use crate::features::ai::world::gate::{Candidate, Provenance, What};
    turn.answer.as_ref()?;
    let event = crate::features::ai::world::pack::event(PROGRESS_NOTE)?;
    let mut roles = Vec::new();
    for role in event.roles {
        // Its session is the subject; its other role is the session's
        // project.
        let id = if role.name == event.subject_role {
            Some(turn.session.as_str())
        } else {
            turn.project.as_deref()
        };
        if let Some(id) = id.filter(|i| !i.trim().is_empty()) {
            roles.push((role.name.to_owned(), id.to_owned()));
        }
    }
    Some(Candidate {
        what: What::Event {
            kind: event.name.to_owned(),
            roles,
            qualities: Vec::new(),
            fields: Vec::new(),
        },
        at_ms: turn.answered_ms.unwrap_or(turn.asked_ms),
        provenance: Provenance::Module {
            name: NOTE_SOURCE.to_owned(),
            id: format!("note:{}", turn.id),
        },
    })
}

/// The registry's event for an agent's progress note.
const PROGRESS_NOTE: &str = "progress_note";
/// The module the registry names as its source.
const NOTE_SOURCE: &str = "reports";

/// The note's event, through the write path (its session and project
/// keyed by the identity step); nothing when the world isn't ready or
/// doesn't hold the session yet.
fn remembered(state: &Arc<AppState>, turn: &NoteTurn) {
    let Some(candidate) = event_of(turn) else {
        return;
    };
    if let Ok(storage) = state.storage.lock() {
        let written = crate::features::ai::world::memories::write(
            state,
            &storage,
            std::slice::from_ref(&candidate),
            candidate.at_ms,
        );
        if written
            .iter()
            .any(|w| matches!(w, crate::features::ai::world::gate::Written::Refused(_)))
        {
            tracing::warn!(target: "juggler::reports", "an agent's note wasn't counted");
        }
    }
}

/// "7:58 PM" in `zone`.
fn clock_words(ms: i64, zone: &jiff::tz::TimeZone) -> String {
    crate::features::schedule::trigger::local(ms, zone).map_or_else(String::new, |at| {
        let hour = at.hour();
        let half = if hour < 12 { "AM" } else { "PM" };
        let h = match hour % 12 {
            0 => 12,
            h => h,
        };
        format!("{h}:{:02} {half}", at.minute())
    })
}

/// The notes for the report `seed` (§6): asked of the sessions picked,
/// waited for up to [`WAIT`], with the skips the report lists and any
/// answer that came since the window began (a late one from before).
/// None while the setting is off.
pub fn gather(state: &Arc<AppState>, seed: &Seed, now_ms: i64) -> Vec<Note> {
    gather_with(
        state,
        seed,
        now_ms,
        &Live,
        WAIT,
        &crate::features::schedule::zone::local(),
    )
}

/// AJ-E3878 (0.5.10, the maintainer: "3 sessions still working; their
/// notes come in the next report"): the window's sessions not asked for
/// their note because they were working, with the setting on. Each is
/// asked in a later report, once idle with a turn in its window
/// ([`decide`]: a working session is never interrupted); none when the
/// setting is off.
#[must_use]
pub fn asked_next(state: &crate::state::AppState, seed: &Seed) -> u32 {
    let on = state.storage.lock().is_ok_and(|storage| enabled(&storage));
    if !on {
        return 0;
    }
    let busy = seed
        .groups()
        .iter()
        .flat_map(|group| group.records.iter())
        .filter_map(|id| seed.rows.iter().find(|r| r.id == *id))
        .filter(|row| row.state == Some(BotState::Working))
        .count();
    u32::try_from(busy).unwrap_or(u32::MAX)
}

/// [`gather`] with its routes, its wait and its zone given (tests).
pub fn gather_with(
    state: &Arc<AppState>,
    seed: &Seed,
    now_ms: i64,
    asker: &dyn Asker,
    wait: Duration,
    zone: &jiff::tz::TimeZone,
) -> Vec<Note> {
    let on = state.storage.lock().is_ok_and(|storage| {
        state.notes.load(&storage);
        enabled(&storage)
    });
    if !on {
        return Vec::new();
    }
    let near = near_limit_accounts(state);
    let since = clock_words(seed.due.start_ms, zone);
    let mut notes = Vec::new();
    let mut sent: Vec<(String, Option<String>)> = Vec::new();
    for group in seed.groups() {
        for id in &group.records {
            let Some(row) = seed.rows.iter().find(|r| r.id == *id) else {
                continue;
            };
            let project = row.project_id.clone();
            let account = seed.folders.get(id);
            let facts = Facts {
                row,
                route: asker.route(state, row),
                typed_lately: asker.typed_since(state, row, now_ms - TYPED_LATELY_MS),
                near_limit: account.is_some_and(|a| near.iter().any(|n| n == a)),
                last_asked: state.notes.last_asked(id),
            };
            let decided = decide(&facts, now_ms).and_then(|route| {
                if sent.len() >= ASK_MAX {
                    Err(Skip::OverCap)
                } else {
                    Ok(route)
                }
            });
            match decided {
                Ok(route) => {
                    let turn = NoteTurn {
                        id: format!("n-{now_ms}-{}", sent.len()),
                        session: id.clone(),
                        conversation: transcript_of(state, id).and_then(|(_, c)| c),
                        route: route.word().to_owned(),
                        asked_ms: now_ms,
                        answered_ms: None,
                        project: project.clone(),
                        answer: None,
                        worked: false,
                        woken: false,
                        since: since.clone(),
                    };
                    // Marked before it goes: what the session does from
                    // now on is the note's.
                    state.notes.mark(turn.clone());
                    match asker.ask(state, &turn, route, &since) {
                        Ok(()) => {
                            tracing::info!(target: "juggler::reports", route = route.word(), "a progress note was sent");
                            sent.push((turn.id, project));
                        }
                        Err(error) => {
                            state.notes.drop_mark(&turn.id);
                            tracing::info!(target: "juggler::reports", %error, "a progress note couldn't be sent");
                            notes.push(skipped(id, project, &Skip::Failed));
                        }
                    }
                }
                Err(skip) => {
                    // An answer that came since the window began (a late
                    // one, sent before) is this report's.
                    if let Some(earlier) = state
                        .notes
                        .answers_since(id, seed.due.start_ms)
                        .into_iter()
                        .next()
                    {
                        notes.push(note_of(&earlier));
                    } else if skip.listed() {
                        notes.push(skipped(id, project, &skip));
                    }
                }
            }
        }
    }
    if let Ok(storage) = state.storage.lock() {
        state.notes.save(&storage);
    }
    let until = Instant::now() + wait;
    while Instant::now() < until
        && sent
            .iter()
            .any(|(id, _)| state.notes.get(id).is_some_and(|t| t.answered_ms.is_none()))
    {
        // poll: the sent agents' answers (each one's transcript reader
        // or its connector's call records them), every half second,
        // bounded by WAIT (90 s), once a report.
        std::thread::sleep(LOOK_EVERY);
    }
    for (id, project) in sent {
        let Some(turn) = state.notes.get(&id) else {
            continue;
        };
        let mut note = note_of(&turn);
        note.project = note.project.or(project);
        notes.push(note);
    }
    notes
}

fn skipped(id: &str, project: Option<String>, skip: &Skip) -> Note {
    Note {
        line: NoteLine {
            session_id: id.to_owned(),
            outcome: "skipped".to_owned(),
            at_ms: None,
            why: Some(skip.words()),
        },
        project,
        answer: None,
    }
}

fn note_of(turn: &NoteTurn) -> Note {
    let outcome = match (&turn.answer, turn.worked) {
        (Some(_), true) => "worked",
        (Some(_), false) => "answered",
        (None, _) => "late",
    };
    Note {
        line: NoteLine {
            session_id: turn.session.clone(),
            outcome: outcome.to_owned(),
            at_ms: Some(turn.asked_ms),
            why: None,
        },
        project: turn.project.clone(),
        answer: turn.answer.clone(),
    }
}

/// The accounts near their limit now (a window at
/// [`crate::features::bot::usage::NEAR`]% or more), by their folders.
fn near_limit_accounts(state: &Arc<AppState>) -> Vec<String> {
    let Ok(world) = crate::features::bot::world::gather(state) else {
        return Vec::new();
    };
    let near = crate::features::bot::usage::NEAR;
    world
        .accounts
        .iter()
        .filter(|row| {
            row.used_percent.is_some_and(|p| p >= near)
                || row.windows.iter().any(|w| w.used_percent >= near)
        })
        .flat_map(|row| row.folders.iter().cloned())
        .collect()
}

#[cfg(test)]
#[path = "notes_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "note_readers_tests.rs"]
mod readers;

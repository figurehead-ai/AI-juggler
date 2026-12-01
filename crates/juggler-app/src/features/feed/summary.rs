//! AJ-E3831 (D-154): a finished turn's AI summary in the feed, what the
//! turn came to against what was asked ([`super::line`]), written by the
//! model the router serves the feed job on. On by default wherever an
//! engine runs it (D-157; v14's re-measure, 2026-11-27: preferred in 69 %
//! of blind pairs, about 1 line in 5 with something wrong, now a target
//! each release's accuracy round moves, not a gate); the user switches it
//! off in Settings › AI › Models, and then nothing here runs.
//!
//! The agent's own words (the plain excerpt, [`super::line::plain`]) come
//! with every answer, so the post shows them one tap away, and in place
//! of the line when every draft was refused. "This is wrong" records the
//! line on this Mac only ([`crate::features::review::commands`]).
//!
//! The turn is the review's: the same gates (Last messages on, an App
//! whose turn ends AI Juggler sees) and the same transcript.
//!
//! **A missed wait is not an answer** (ADR-0041 §6, amended): the line is
//! written on a thread of its own ([`Kept::get_or_write`]); when the
//! post's wait ([`LINES_WAIT`]) ends first, the answer says `waiting`,
//! the request stays in its lane and finishes, and its line reaches the
//! window as `feed://line` ([`crate::events::AppEvent::FeedLine`]). Only
//! a kept line or a refusal is kept; a timeout never is.

use std::sync::{Arc, LazyLock};
use std::time::{Duration, Instant};

use serde::Serialize;

use super::line::{self, Options};
use crate::error::AppResult;
use crate::features::ai::{
    dto::AiJob,
    engine::Stop,
    kept::{Got, Kept, NoAnswer},
    models::Job,
    run::LiveJob,
    service,
};
use crate::features::conversations::last_messages;
use crate::features::review::commands::{LINES_WAIT, record_wrong};
use crate::features::review::dto::ReviewAsk;
use crate::features::review::read::{locate, sees_turn_ends};
use crate::state::AppState;

/// AJ-E805 R3: each finished turn's view, read once while its transcript
/// only grows (`super::turn_reads`): a post asking again, or its line
/// already written, reads nothing again.
static VIEWS: LazyLock<super::turn_reads::ByEnd<Option<line::TurnView>>> =
    LazyLock::new(super::turn_reads::TurnReads::default);

/// How many times a feed summary read a transcript (AJ-E805 R3's count).
#[must_use]
pub fn transcript_reads() -> u64 {
    VIEWS.reads()
}

/// Answers kept (a turn's line is written once).
const KEPT_MAX: usize = 128;

/// How long a feed line may wait in its lane once asked: a backlog past
/// ten minutes leaves as ADR-0033 §7's skip (the next ask writes again).
pub const LINE_DEADLINE: Duration = Duration::from_secs(600);

/// Who hears a line that landed after its post stopped waiting: the
/// window (`feed://line`), or nothing in tests.
pub type Tell = Arc<dyn Fn(FeedLineInfo) + Send + Sync>;

/// A turn's summary for its feed post.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct FeedLineInfo {
    /// `shown` (a line), `plain` (every draft refused or no engine: the
    /// agent's words only), `waiting` (the agent's words now; the line is
    /// still being written and arrives as `feed://line`), or why there is
    /// neither: `off` (Last messages off, or the job not served), `none`,
    /// `unseen`, `unreadable`.
    pub state: String,
    /// The turn's key ("This is wrong" names it).
    pub turn: String,
    /// The model's line.
    pub line: Option<String>,
    /// The agent's own words (the plain excerpt), always when read.
    pub excerpt: Option<String>,
    /// The model that wrote the line.
    pub model: Option<String>,
}

impl FeedLineInfo {
    fn without(state: &str) -> Self {
        Self {
            state: state.to_owned(),
            ..Self::default()
        }
    }
}

/// What the model wrote for a turn, by its key: the line and the model's
/// name, or `None` when every draft was refused.
static KEPT: LazyLock<Kept<String, Option<(String, String)>>> =
    LazyLock::new(|| Kept::new(KEPT_MAX));

fn key_of(path: &std::path::Path, ask: &ReviewAsk, reply: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in path
        .as_os_str()
        .as_encoded_bytes()
        .iter()
        .chain(reply.as_bytes())
    {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}:t{}", ask.until_ms.unwrap_or(0))
}

/// The summary of the turn `ask` names: the agent's words at once, the
/// model's line when the router serves the feed job (its flag, a `beta`
/// verdict and its Beta on, an engine ready); a refused line leaves the
/// agent's words alone (`plain`). A line not written within
/// [`LINES_WAIT`] answers `waiting` and goes to `tell` when it lands.
#[must_use]
pub fn feed_line_impl(state: &Arc<AppState>, ask: &ReviewAsk, tell: Tell) -> FeedLineInfo {
    let asked = Instant::now();
    if !last_messages::enabled(state) {
        return FeedLineInfo::without("off");
    }
    let Some((path, tool, desktop)) = locate(state, ask) else {
        return FeedLineInfo::without("none");
    };
    if !sees_turn_ends(state, &tool, desktop) {
        return FeedLineInfo::without("unseen");
    }
    let view = VIEWS.get(
        &path,
        &(ask.until_ms, ask.ended.clone()),
        ask.until_ms.is_some(),
        || line::read_at(&path, ask.until_ms, ask.ended.as_deref(), None),
        Option::is_some,
    );
    let Some(view) = view else {
        return FeedLineInfo::without("unreadable");
    };
    let turn = key_of(&path, ask, view.reply());
    let info = FeedLineInfo {
        state: "plain".to_owned(),
        turn: turn.clone(),
        excerpt: line::plain(&view),
        ..FeedLineInfo::default()
    };
    let service = service::shared();
    let Ok(routed) = service::route_on(service, state, Job::Feed) else {
        return FeedLineInfo {
            state: "off".to_owned(),
            ..info
        };
    };
    // The prompt each engine was measured with (harness v14): the
    // built-in model's, or a downloaded model's with its JSON tail.
    let options = if routed.engine.is_some_and(|engine| !engine.downloads()) {
        Options::APPLE
    } else {
        Options::LOCAL
    };
    let (owned, base) = (Arc::clone(state), info.clone());
    let wait = LINES_WAIT.saturating_sub(asked.elapsed());
    let got = KEPT.get_or_write(
        turn,
        wait,
        "feed-line",
        move || write_line(&owned, &view, options, routed.name),
        move |out| tell(answered(base, out.ok().flatten())),
    );
    match got {
        Got::Kept(done) => answered(info, done),
        Got::Failed => info,
        Got::Later => FeedLineInfo {
            state: "waiting".to_owned(),
            ..info
        },
    }
}

/// The line for `view`, on its own thread: a line and its model, or
/// none when every draft was refused (both kept); [`NoAnswer`] when the
/// writing failed or ran out of time (never kept).
fn write_line(
    state: &Arc<AppState>,
    view: &line::TurnView,
    options: Options,
    model: String,
) -> Result<Option<(String, String)>, NoAnswer> {
    let live = LiveJob {
        service: service::shared(),
        state,
        job: AiJob::Feed,
    };
    let stop = Stop::at(Instant::now() + LINE_DEADLINE);
    let (shown, attempts) = line::line(&live, view, options, &stop);
    for (n, attempt) in attempts.iter().enumerate() {
        tracing::info!(
            target: "feed",
            attempt = n,
            verdict = attempt.refused.as_deref().unwrap_or("kept"),
            "feed summary"
        );
    }
    refused_or_shown(shown, &attempts).map(|shown| shown.map(|line| (line, model)))
}

/// What [`line::line`] came to, as the cache sees it: a line, or every
/// draft refused (an answer: kept); [`NoAnswer`] when it stopped before
/// (a failure or a timeout: never kept).
fn refused_or_shown(
    shown: Option<String>,
    attempts: &[line::Attempt],
) -> Result<Option<String>, NoAnswer> {
    let all_refused = attempts.len() > usize::try_from(line::RETRIES).unwrap_or(usize::MAX)
        && attempts.iter().all(|attempt| attempt.refused.is_some());
    match shown {
        Some(line) => Ok(Some(line)),
        None if all_refused => Ok(None),
        None => Err(NoAnswer),
    }
}

/// `info` with the model's answer: `shown` with the line, or as it was
/// (the agent's words, `plain`).
fn answered(info: FeedLineInfo, done: Option<(String, String)>) -> FeedLineInfo {
    match done {
        Some((line, model)) => FeedLineInfo {
            state: "shown".to_owned(),
            line: Some(line),
            model: Some(model),
            ..info
        },
        None => info,
    }
}

/// The summary (see [`feed_line_impl`]).
///
/// # Errors
///
/// None of its own; a task that can't finish.
#[tauri::command]
pub async fn feed_line(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<AppState>>,
    ask: ReviewAsk,
) -> AppResult<FeedLineInfo> {
    use crate::events::{AppEvent, EmitEvent};
    // Nothing waits on it: the post shows first, the line after; a line
    // written after the wait comes as `feed://line`.
    let tell: Tell = Arc::new(move |info| app.emit_event(AppEvent::FeedLine, info));
    crate::ipc::blocking_with(
        state.inner(),
        "feed summary",
        crate::ipc::Wait::Job(LINES_WAIT),
        move |state| Ok(feed_line_impl(state, &ask, tell)),
    )
    .await
}

/// "This is wrong" about a feed summary, or its Undo: kept on this Mac
/// only, in the AI log.
///
/// # Errors
///
/// Storage failures.
#[tauri::command]
pub async fn feed_line_wrong(
    state: tauri::State<'_, Arc<AppState>>,
    turn: String,
    line: String,
    wrong: Option<bool>,
) -> AppResult<()> {
    crate::ipc::blocking(state.inner(), "feed summary", move |state| {
        record_wrong(state, "feed_line", &turn, &line, wrong.unwrap_or(true))
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attempt(refused: Option<&str>) -> line::Attempt {
        line::Attempt {
            draft: "d".to_owned(),
            refused: refused.map(str::to_owned),
        }
    }

    /// Only a line or a refusal is an answer; a writing cut short (a
    /// timeout, a failure) is none and is never kept.
    #[test]
    fn a_timeout_is_never_kept_as_none() {
        let refused = vec![attempt(Some("no")); usize::try_from(line::RETRIES).unwrap() + 1];
        assert_eq!(
            refused_or_shown(Some("l".into()), &[attempt(None)]),
            Ok(Some("l".into()))
        );
        assert_eq!(refused_or_shown(None, &refused), Ok(None));
        // Stopped after one refused draft (the wait or the deadline ran
        // out, or the engine failed): not an answer.
        assert_eq!(refused_or_shown(None, &refused[..1]), Err(NoAnswer));
        assert_eq!(refused_or_shown(None, &[]), Err(NoAnswer));
    }

    #[test]
    fn a_landed_line_is_shown_and_a_refusal_keeps_the_words() {
        let base = FeedLineInfo {
            state: "plain".to_owned(),
            turn: "t".to_owned(),
            excerpt: Some("words".to_owned()),
            ..FeedLineInfo::default()
        };
        let shown = answered(base.clone(), Some(("line".into(), "model".into())));
        assert_eq!(
            (
                shown.state.as_str(),
                shown.line.as_deref(),
                shown.turn.as_str()
            ),
            ("shown", Some("line"), "t")
        );
        assert_eq!(answered(base.clone(), None), base);
    }
}

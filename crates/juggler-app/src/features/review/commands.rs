//! The turn review over IPC (AJ-E3820): the code-only review at once,
//! the model's lines after it when the router serves the review (on by
//! default where an engine runs, D-157; never blocking the page), and
//! "This is wrong" about them.
//!
//! **A missed wait is not an answer** (ADR-0041 §6, amended): the lines
//! are written on a thread of their own ([`Kept::get_or_write`]); when
//! the window's wait ([`LINES_WAIT`]) ends first, the review comes back
//! with `lines_coming`, the pieces stay in their lane and finish, and the
//! review with its lines reaches the window as `review://lines`
//! ([`crate::events::AppEvent::ReviewLines`]). Only written lines or a
//! refusal are kept; a timeout never is.

use std::sync::{Arc, LazyLock};
use std::time::{Duration, Instant};

use juggler_core::storage::memory::{Actor, NewEvent, NewSidecar, Stream};

use super::dto::{ReviewAsk, TurnReviewInfo};
use super::lines::{Attempt, NO_TIME, Written, write};
use super::read::{Read, locate, read, read_at, sees_turn_ends};
use crate::error::{AppError, AppResult};
use crate::features::ai::dto::AiJob;
use crate::features::ai::engine::Stop;
use crate::features::ai::kept::{Got, Kept, NoAnswer};
use crate::features::ai::models::Job;
use crate::features::ai::run::LiveJob;
use crate::features::ai::service;
use crate::features::conversations::last_messages;
use crate::features::feed::turn_reads::{ByEnd, TurnReads};
use crate::state::AppState;

/// The most time the model's lines take, from the ask to the lines,
/// every attempt included (0.5.2 G28): the router's line budget, ADR-0033
/// §7's "≤ 6 s cold" for a line on Apple's model (warm, ≤ 3 s p95), well
/// inside ADR-0034 §4.3's 15 s a job. The code-only review is on screen
/// first and a cue says lines are coming, so nothing waits on them; a
/// regeneration is asked for only when it can end in time
/// ([`super::lines::write`]). Measured on Apple's model (the real-model
/// test's fixture turns, 2026-11-26): one draft 1.7–2.3 s warm, 3.1 s
/// with the engine's start.
pub const LINES_WAIT: Duration = Duration::from_secs(6);
/// Model results kept (a turn's lines are written once).
const KEPT_MAX: usize = 128;
/// How long a review's pieces may wait in their lane once asked: past
/// ten minutes they leave (the next ask writes again).
pub const REVIEW_DEADLINE: Duration = Duration::from_secs(600);

/// Who hears lines that landed after the window stopped waiting: the
/// window (`review://lines`), or nothing in tests.
pub type Tell = Arc<dyn Fn(TurnReviewInfo) + Send + Sync>;
/// How long a "This is wrong" keeps the lines it was about.
const WRONG_KEPT_MS: i64 = 30 * 86_400_000;

/// What the model wrote for a turn, by the turn and its reply: the lines
/// and the model's name, or `None` when every draft was refused.
type Lines = Kept<(String, u64), Option<(Written, String)>>;

static KEPT: LazyLock<Lines> = LazyLock::new(|| Kept::new(KEPT_MAX));

fn hash(text: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

/// AJ-E805 R3: each finished turn's reading, kept while its transcript
/// only grows (`feed::turn_reads`): a post's review asked again reads
/// nothing again.
static READS: LazyLock<ByEnd<Read>> = LazyLock::new(TurnReads::default);

/// The turn `ask` names, read once while its transcript only grows (the
/// gates checked each time, as [`read`] checks them).
fn read_kept(state: &Arc<AppState>, ask: &ReviewAsk) -> Read {
    if !last_messages::enabled(state) {
        return read(state, ask);
    }
    let Some((path, tool, desktop)) = locate(state, ask) else {
        return read(state, ask);
    };
    if !sees_turn_ends(state, &tool, desktop) {
        return read(state, ask);
    }
    READS.get(
        &path,
        &(ask.until_ms, ask.ended.clone()),
        ask.until_ms.is_some(),
        || read_at(&path, ask),
        |read| read.review.state == "shown",
    )
}

/// How many times a review read a transcript (AJ-E805 R3's count).
#[must_use]
pub fn transcript_reads() -> u64 {
    READS.reads()
}

/// The code-only review of the turn `ask` names (R1; under 100 ms).
#[must_use]
pub fn review_turn_impl(state: &Arc<AppState>, ask: &ReviewAsk) -> TurnReviewInfo {
    read_kept(state, ask).review
}

/// The review with the model's lines (R2), when the router serves the
/// review job (its flag, a `beta` or `ships` verdict, the user's switch
/// on, D-157, an engine ready); otherwise, or when every draft is refused, the
/// code-only review unchanged. Lines not written within [`LINES_WAIT`]
/// come back as `lines_coming` and go to `tell` when they land.
#[must_use]
pub fn review_turn_ai_impl(state: &Arc<AppState>, ask: &ReviewAsk, tell: Tell) -> TurnReviewInfo {
    let asked = Instant::now();
    let read = read_kept(state, ask);
    let review = read.review.clone();
    if review.state != "shown" || read.reply.is_empty() {
        return review;
    }
    let key = (review.turn.clone(), hash(&read.reply));
    if let Some(done) = KEPT.get(&key) {
        return with_lines(review, done, &read.reply);
    }
    let service = service::shared();
    let Ok(routed) = service::route_on(service, state, Job::Review) else {
        return review;
    };
    let owned = Arc::clone(state);
    let reply = read.reply.clone();
    let (base, late_reply) = (review.clone(), reply.clone());
    let wait = LINES_WAIT.saturating_sub(asked.elapsed());
    let got = KEPT.get_or_write(
        key,
        wait,
        "review-lines",
        move || write_lines(&owned, &read, routed.name),
        move |out| tell(with_lines(base, out.ok().flatten(), &late_reply)),
    );
    match got {
        Got::Kept(done) => with_lines(review, done, &reply),
        Got::Failed => review,
        Got::Later => TurnReviewInfo {
            lines_coming: Some(true),
            ..review
        },
    }
}
/// The lines for `read`, on their own thread: written lines and their
/// model, or none when every draft was refused (both kept); [`NoAnswer`]
/// when the writing failed or ran out of time (never kept).
fn write_lines(
    state: &Arc<AppState>,
    read: &Read,
    model: String,
) -> Result<Option<(Written, String)>, NoAnswer> {
    let live = LiveJob {
        service: service::shared(),
        state,
        job: AiJob::Review,
    };
    let stop = Stop::at(Instant::now() + REVIEW_DEADLINE);
    let (written, attempts) = write(
        &live,
        &read.review,
        &read.reply,
        &read.removed,
        read.failed,
        &stop,
    );
    for (n, attempt) in attempts.iter().enumerate() {
        tracing::info!(
            target: "review",
            attempt = n,
            took_ms = u64::try_from(attempt.took.as_millis()).unwrap_or(u64::MAX),
            verdict = attempt.refused.as_deref().unwrap_or("kept"),
            "turn review lines"
        );
    }
    match written {
        Some(written) => Ok(Some((written, model))),
        None if !cut_short(&attempts) => Ok(None),
        None => Err(NoAnswer),
    }
}

/// The writing stopped before an answer: the engine failed, the stop
/// came, or no time was left for another draft (not a refusal: never
/// kept, the next ask writes again).
fn cut_short(attempts: &[Attempt]) -> bool {
    attempts.iter().any(|attempt| {
        attempt
            .refused
            .as_deref()
            .is_some_and(|why| why == NO_TIME || why.starts_with("engine: "))
    })
}

/// `review` with the model's lines applied, or as it was.
fn with_lines(
    mut review: TurnReviewInfo,
    done: Option<(Written, String)>,
    reply: &str,
) -> TurnReviewInfo {
    if let Some((written, model)) = done {
        written.apply(&mut review, &model, reply);
    }
    review
}

/// "This is wrong" about a turn review's model lines, or its Undo:
/// kept on this Mac only, in the AI log (ADR-0036 §1.8), the lines in a
/// sidecar for the next harness round.
///
/// # Errors
///
/// Storage failures.
pub fn review_wrong_impl(
    state: &Arc<AppState>,
    turn: &str,
    lines: &str,
    wrong: bool,
) -> AppResult<()> {
    record_wrong(state, "turn_review", turn, lines, wrong)
}

/// "This is wrong" (or its Undo) about a model's lines on a turn, whose
/// they are by `kind` (`turn_review`, `feed_line`, `digest_line`): the AI log on this
/// Mac only, the lines in a sidecar for the next harness round (D-157:
/// [`super::wrong_cases`] reads them back as that round's cases).
///
/// # Errors
///
/// Storage failures.
pub(crate) fn record_wrong(
    state: &Arc<AppState>,
    kind: &'static str,
    turn: &str,
    lines: &str,
    wrong: bool,
) -> AppResult<()> {
    let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
    let now = state.notifier.clock().now;
    let what = if wrong { "wrong" } else { "wrong_undone" };
    let mut event = NewEvent::new(now, Stream::Feedback, what, Actor::User);
    event.subject = Some((kind, turn.to_owned()));
    let sidecar = NewSidecar {
        body: lines,
        untrusted: true,
        expires_ms: now + WRONG_KEPT_MS,
    };
    storage
        .ai_log()
        .append(
            &event,
            (wrong && !lines.is_empty()).then_some((
                &sidecar,
                &crate::features::ai::memory::RedactionSecrets
                    as &dyn juggler_core::storage::memory::SecretScan,
            )),
        )
        .map_err(|err| AppError::Io {
            context: "turn review",
            message: err.to_string(),
        })?;
    Ok(())
}

/// The code-only review (see [`review_turn_impl`]).
///
/// # Errors
///
/// None of its own; a task that can't finish.
#[tauri::command]
pub async fn review_turn(
    state: tauri::State<'_, Arc<AppState>>,
    ask: ReviewAsk,
) -> AppResult<TurnReviewInfo> {
    crate::ipc::blocking(state.inner(), "turn review", move |state| {
        Ok(review_turn_impl(state, &ask))
    })
    .await
}

/// The review with the model's lines (see [`review_turn_ai_impl`]).
///
/// # Errors
///
/// None of its own; a task that can't finish.
#[tauri::command]
pub async fn review_turn_ai(
    app: tauri::AppHandle,
    state: tauri::State<'_, Arc<AppState>>,
    ask: ReviewAsk,
) -> AppResult<TurnReviewInfo> {
    use crate::events::{AppEvent, EmitEvent};
    // Nothing waits on it: the code-only review shows first, with a cue;
    // lines written after the wait come as `review://lines`.
    let tell: Tell = Arc::new(move |review| app.emit_event(AppEvent::ReviewLines, review));
    crate::ipc::blocking_with(
        state.inner(),
        "turn review lines",
        crate::ipc::Wait::Job(LINES_WAIT),
        move |state| Ok(review_turn_ai_impl(state, &ask, tell)),
    )
    .await
}

/// "This is wrong" (see [`review_wrong_impl`]).
///
/// # Errors
///
/// As [`review_wrong_impl`].
#[tauri::command]
pub async fn review_wrong(
    state: tauri::State<'_, Arc<AppState>>,
    turn: String,
    lines: String,
    wrong: Option<bool>,
) -> AppResult<()> {
    crate::ipc::blocking(state.inner(), "turn review", move |state| {
        review_wrong_impl(state, &turn, &lines, wrong.unwrap_or(true))
    })
    .await
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::{Attempt, NO_TIME, cut_short};

    fn attempt(refused: Option<&str>) -> Attempt {
        Attempt {
            draft: String::new(),
            refused: refused.map(str::to_owned),
            took: Duration::ZERO,
        }
    }

    /// Every draft refused is an answer (kept: the code-only review
    /// stands); a writing the engine, the stop or the clock cut short is
    /// none, never kept as one.
    #[test]
    fn a_timeout_is_never_kept_as_a_refusal() {
        assert!(!cut_short(&[
            attempt(Some("echo")),
            attempt(Some("shape: cut at the token limit"))
        ]));
        assert!(cut_short(&[attempt(Some("echo")), attempt(Some(NO_TIME))]));
        assert!(cut_short(&[attempt(Some("engine: TimedOut"))]));
        assert!(!cut_short(&[attempt(None)]));
    }
}

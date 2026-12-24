//! The digest at run time: the report's trigger state (ADR-0042 §2) fed by
//! the observation bus and the report's times of day, its next due time
//! published to the one scheduler as a transient `At` (ADR-0039 §11.4,
//! AJ-E2027: no clock of its own), and a digest made when that fires: the
//! rollup over the window's facts, stored, told to the views (Home's feed
//! reads it), and its calm news handed to the notification path as one
//! notification.
//!
//! Where reports are written (ADR-0042 §3), the window's report is
//! written through Bot's agent loop ([`crate::features::reports::runtime`]);
//! otherwise the rollup writes every line, and the log says why.
//!
//! Lock order: the digest's own lock is taken alone, or before the
//! machine's; never with the store's, and let go before the scheduler is
//! told.

use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

use juggler_core::storage::Storage;
use juggler_core::storage::memory::KindWriter;

use super::rollup::{AgentFacts, DigestAuthorInfo, Window, notice_words, rollup};
use super::scheduler::{Due, Heard, Scheduler};
use super::store::{self, Why};
use super::turn_facts;
use crate::features::notifications::batch::Item;
use crate::features::notifications::engine::{Kind, Target};
use crate::features::observe::bell::Bell;
use crate::features::observe::{Observation, Observed, SessionState};
use crate::state::AppState;

/// The app setting that turns the digest off (`false`); on otherwise
/// (ADR-0036 §1.8's "the rollup has no flag; it is the feature", with
/// AJ-E3712 R7's switch in Settings).
pub const ON_KEY: &str = "digest.on";
/// Observations kept per agent between two digests (the oldest go first).
const EVENTS_KEPT: usize = 64;
/// 0.5.10: the app setting the window's observations are kept in between
/// two runs, so a restart (an update) loses at most the last tick's.
pub const WINDOW_KEY: &str = "digest.window";

/// The digest is on (the user's switch; on unless turned off).
#[must_use]
pub fn enabled(storage: &Storage) -> bool {
    storage.app_settings().get(ON_KEY).ok().flatten().as_deref() != Some("false")
}

/// The digest's transient schedule on the one scheduler.
pub const TRANSIENT: &str = "digest";

#[derive(Default)]
struct Inner {
    scheduler: Scheduler,
    window: BTreeMap<String, Vec<(i64, Observed)>>,
    made: u64,
    /// The window's start was read from the reports kept (once a run).
    resumed: bool,
    /// The window changed since it was last kept ([`keep`]).
    dirty: bool,
}

type Shared = Bell<Inner>;

/// The digest's run-time state, held by the app's state.
#[derive(Default)]
pub struct Digests {
    shared: Arc<Shared>,
    writer: OnceLock<Option<KindWriter>>,
}

impl std::fmt::Debug for Digests {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Digests").finish_non_exhaustive()
    }
}

impl Digests {
    /// The digest's writer, taken from the state's writers on first use.
    pub fn writer(&self, state: &AppState) -> Option<&KindWriter> {
        self.writer
            .get_or_init(|| state.memory_writers.take_digest())
            .as_ref()
    }

    /// 0.5.10: what this run held in memory (the scheduler, the window
    /// the bus heard) dropped, as the next run starts without it; the
    /// writer stays. The night-away lab's replay restarts the app with it
    /// in one test process, where a second state gets no writers.
    pub fn forget(&self) {
        if let Ok(mut inner) = self.shared.lock() {
            *inner = Inner::default();
        }
    }

    /// Digests made since the app started.
    #[must_use]
    pub fn made(&self) -> u64 {
        self.shared.lock().map_or(0, |inner| inner.made)
    }

    /// The agents heard since the last report.
    #[must_use]
    pub fn changed(&self) -> usize {
        self.shared
            .lock()
            .map_or(0, |inner| inner.scheduler.changed())
    }

    /// When the next digest is due, if one is.
    #[must_use]
    pub fn due_at(&self) -> Option<i64> {
        let now = crate::commands::now_millis();
        let day = super::clock::day_start(now, &crate::features::schedule::zone::local());
        self.shared
            .lock()
            .ok()
            .and_then(|inner| inner.scheduler.due_at(day))
            .map(|(at, _)| at)
    }
}

/// What an observation is to the report's triggers (ADR-0042 §2.1):
/// work failed (a failure, an Account out, an error ending, a crash) is
/// Important; work paused (stuck, at its limit) is Important once nothing
/// Important was told for a while ([`Heard::Stuck`]); a need (an agent asks, a task blocked) is
/// Important after 10 minutes unanswered; a finished turn, a session done
/// and a task closed are progress; anything else is a change.
const fn heard_as(event: &Observed) -> Heard {
    use crate::features::observe::{EndKind, TaskState, TurnOutcome};
    match event {
        Observed::StateEntered {
            state: SessionState::Stuck | SessionState::LimitHit,
        } => Heard::Stuck,
        Observed::StateEntered {
            state: SessionState::Failed,
        }
        | Observed::Ended {
            how: EndKind::Error,
        }
        | Observed::Restarted => Heard::Stopped,
        Observed::StateEntered {
            state: SessionState::AsksYou,
        }
        | Observed::AskOpened
        | Observed::TaskMoved {
            to: TaskState::Blocked,
        } => Heard::Need { cared: false },
        Observed::AskResolved => Heard::Answered,
        Observed::TurnEnded {
            outcome: TurnOutcome::Completed,
        } => Heard::Progress(super::scheduler::POINTS_TURN),
        Observed::Ended {
            how: EndKind::Clean,
        } => Heard::Progress(super::scheduler::POINTS_SESSION),
        Observed::TaskMoved {
            to: TaskState::Done,
        } => Heard::Progress(super::scheduler::POINTS_TASK),
        _ => Heard::Change,
    }
}

/// What the bus just fanned out (resolved): each session's observation
/// marks its agent changed and is kept for the window. What was replayed
/// from the journals on start is the watches' alone.
pub fn heard(state: &Arc<AppState>, observations: &[Observation]) {
    resume(state, crate::commands::now_millis());
    let mut any = false;
    if let Ok(mut inner) = state.digests.shared.lock() {
        for obs in observations.iter().filter(|obs| !obs.replayed) {
            // D-175: every session, those in the user's own apps too (a
            // report is across their accounts; the feed's conversation
            // items stay as they are).
            let Some(session) = obs.subject.session.as_deref() else {
                continue;
            };
            // 0.5.16: background work starting or stopping is a watch's to
            // hear (`idle_for`); a report tells the turns around it.
            if matches!(obs.event, Observed::BackgroundWork { .. }) {
                continue;
            }
            inner
                .scheduler
                .heard(session, heard_as(&obs.event), obs.at_ms);
            let events = inner.window.entry(session.to_owned()).or_default();
            if events.len() >= EVENTS_KEPT {
                events.remove(0);
            }
            events.push((obs.at_ms, obs.event.clone()));
            any = true;
        }
        inner.dirty |= any;
    }
    if any {
        publish(state);
    }
}

/// ADR-0042 §2.1: progress heard outside the bus (a linked pull request
/// read as merged, 5 points) about `subject` (a task's or a pull
/// request's key), then the next due time published.
pub fn progressed(state: &AppState, subject: &str, points: u32) {
    let now = crate::commands::now_millis();
    if let Ok(mut inner) = state.digests.shared.lock() {
        inner.scheduler.heard(subject, Heard::Progress(points), now);
    }
    publish(state);
}

/// AI Juggler came to the front or left it: the due time read again.
pub fn presence_changed(state: &Arc<AppState>) {
    publish(state);
}

/// D-175: the user came back to the Mac at `now` after two hours or more
/// away ([`crate::features::notifications::presence`]): with something
/// new, one report covers the whole window, at once.
pub fn returned(state: &AppState, now: i64) {
    if let Ok(mut inner) = state.digests.shared.lock() {
        inner.scheduler.back(now);
    }
    publish(state);
}

/// 0.5.10 (found on the maintainer's install: no report for 10 hours
/// after updating to 0.5.9): AI Juggler started, or restarted for an
/// update. The window resumes at once (`resume`), never only when the
/// bus first hears something, and its next due time is published. Called
/// on the app's 30 s tick; after the first call it only looks at a flag.
pub fn started(state: &Arc<AppState>) {
    started_at(state, crate::commands::now_millis());
}

/// [`started`] at `now` (a test's or the night-away replay's clock).
pub fn started_at(state: &Arc<AppState>, now: i64) {
    if resume(state, now) {
        publish(state);
    }
    keep(state);
}

/// 0.5.10: the window's observations kept on disk when they changed (the
/// app's 30 s tick), so the next run resumes with what this one heard:
/// what made a report due (a failure, a need, progress) and the facts it
/// tells, never only that something changed.
pub fn keep(state: &Arc<AppState>) {
    let kept: Option<Vec<(String, i64, Observed)>> =
        state.digests.shared.lock().ok().and_then(|mut inner| {
            std::mem::replace(&mut inner.dirty, false).then(|| {
                inner
                    .window
                    .iter()
                    .flat_map(|(session, events)| {
                        events
                            .iter()
                            .map(move |(at, event)| (session.clone(), *at, event.clone()))
                    })
                    .collect()
            })
        });
    let Some(kept) = kept else {
        return;
    };
    let Ok(json) = serde_json::to_string(&kept) else {
        return;
    };
    if let Ok(storage) = state.storage.lock()
        && let Err(error) = storage.app_settings().set(WINDOW_KEY, &json)
    {
        tracing::warn!("reports: the window wasn't kept: {error}");
    }
}

/// 0.5.7 (found on Dev): once a run, where the next window starts, read
/// from the reports kept: the last one the user saw
/// ([`juggler_core::storage::memory::BotReportsRepo::shown_until`]), so
/// a restart, or a refused report before an absence, never shrinks the
/// next report to the time since AI Juggler started. The sessions active
/// since then, in AI Juggler and in the user's own apps alike (D-175),
/// are carried as changed: what the bus heard before the restart is gone
/// with it, and each is read again for the window's facts.
///
/// 0.5.10: a change alone fires no report, and a return heard before the
/// restart was lost with it. So when the last report the user saw is
/// [`AWAY_MS`] old or more and sessions were active since, one catch-up
/// report is due at once, as on a return (still never while the user is
/// away, nor inside quiet hours: [`Scheduler::due_at`] holds it).
/// `true` when this call resumed (the first of the run).
///
/// [`AWAY_MS`]: crate::features::notifications::AWAY_MS
fn resume(state: &Arc<AppState>, now: i64) -> bool {
    // Taken before reading, so a read that hears the bus never comes
    // back in here.
    let first = state
        .digests
        .shared
        .lock()
        .is_ok_and(|mut inner| !std::mem::replace(&mut inner.resumed, true));
    if !first {
        return false;
    }
    let (start, kept) = state
        .storage
        .lock()
        .ok()
        .map(|storage| {
            let start = storage.bot_reports().shown_until().ok().flatten();
            let kept: Vec<(String, i64, Observed)> = storage
                .app_settings()
                .get(WINDOW_KEY)
                .ok()
                .flatten()
                .and_then(|json| serde_json::from_str(&json).ok())
                .unwrap_or_default();
            (start, kept)
        })
        .unwrap_or_default();
    // What the last run heard since the last report seen.
    let kept: Vec<_> = kept
        .into_iter()
        .filter(|(_, at, _)| start.is_none_or(|start| *at >= start) && *at <= now)
        .collect();
    let active = start
        .map(|start| active_since(state, start, now))
        .unwrap_or_default();
    let catch_up = !(active.is_empty() && kept.is_empty())
        && start.is_some_and(|start| now - start >= crate::features::notifications::AWAY_MS);
    if let Ok(mut inner) = state.digests.shared.lock() {
        inner.scheduler.resume_from(start);
        for (session, at, event) in kept {
            inner.scheduler.heard(&session, heard_as(&event), at);
            let events = inner.window.entry(session).or_default();
            if events.len() >= EVENTS_KEPT {
                events.remove(0);
            }
            events.push((at, event));
        }
        for (session, at, now_in) in active {
            inner.scheduler.heard(&session, Heard::Change, at);
            // 0.5.10: what the bus heard is gone with the restart; where
            // the session stands now is kept for the window's facts (its
            // turns are read again from its transcript when it is told).
            let events = inner.window.entry(session).or_default();
            if let Some(event) = now_in
                && events.is_empty()
            {
                events.push((at, event));
            }
        }
        if catch_up {
            inner.scheduler.back(now);
        }
    }
    if catch_up {
        tracing::info!(
            "reports: started with the last report seen {} min ago and sessions active since; one report at once",
            (now - start.unwrap_or(now)) / 60_000
        );
    }
    true
}

/// The sessions with activity since `start`, by the key the bus hears
/// them by, each with its last activity and where it stands now, as what
/// the bus would have told of it last.
fn active_since(
    state: &Arc<AppState>,
    start: i64,
    now: i64,
) -> Vec<(String, i64, Option<Observed>)> {
    let own = crate::features::conversations::titled_snapshot(state)
        .into_iter()
        .filter_map(|row| {
            let at = row.last_activity_ms.filter(|at| *at >= start)?;
            Some((row.id, at, own_state(&row.status)))
        });
    let outside = crate::features::sessions::seen::outside(state, now)
        .into_iter()
        .filter_map(|row| {
            let at = row.last_activity_ms.filter(|at| *at >= start)?;
            Some((
                crate::features::sessions::seen::key_of(&row),
                at,
                Some(outside_state(row.state.as_deref())),
            ))
        });
    // D-196: a progress note's turn is never the activity that seeds a
    // report.
    own.chain(outside)
        .map(|(key, at, now_in)| (key, at.min(now), now_in))
        .filter(|(key, at, _)| !state.notes.covers(key, *at))
        .collect()
}

/// A session of AI Juggler's own, by its status word.
fn own_state(status: &str) -> Option<Observed> {
    use crate::features::observe::EndKind;
    let state = match status {
        "starting" | "running" => SessionState::Working,
        "waiting_user" => SessionState::AsksYou,
        "stuck" => SessionState::Stuck,
        "quota_blocked" => SessionState::LimitHit,
        "finished" => SessionState::Finished,
        "failed" => SessionState::Failed,
        "stopped" | "handed_over" => {
            return Some(Observed::Ended {
                how: EndKind::Stopped,
            });
        }
        _ => return None,
    };
    Some(Observed::StateEntered { state })
}

/// A session in the user's own apps, by its state word (`None`: it isn't
/// open). One that closed is told as ended, never as finished on its own:
/// AI Juggler can't read how it ended.
fn outside_state(word: Option<&str>) -> Observed {
    use crate::features::observe::EndKind;
    let state = match word {
        Some("asks_you") => SessionState::AsksYou,
        Some("done_review") => SessionState::Finished,
        Some("idle" | "working_background") => SessionState::Idle,
        Some("working") => SessionState::Working,
        _ => {
            return Observed::Ended {
                how: EndKind::Unknown,
            };
        }
    };
    Observed::StateEntered { state }
}

/// The next report's due time now (away and quiet hours read fresh),
/// told to the one scheduler; none with nothing due or while the user is
/// away.
pub fn publish(state: &AppState) {
    let now = crate::commands::now_millis();
    let clock = super::clock::Clock::now(state, now);
    let due = state.digests.shared.lock().ok().and_then(|mut inner| {
        inner.scheduler.set_away(state.notifier.away(now), now);
        inner.scheduler.set_quiet(clock.quiet_until);
        inner.scheduler.set_prefs(clock.prefs);
        inner.scheduler.due_at(clock.day_start_ms)
    });
    state
        .schedules
        .set_transient(TRANSIENT, due.map(|(at, _)| at));
}

/// A report time of day came (its `Calendar` row ran, ADR-0042 §2.4): a
/// report is due at once when something is new and the last one is more
/// than 45 minutes old.
pub fn slot_now(state: &Arc<AppState>) {
    slot_at(state, crate::commands::now_millis());
}

/// [`slot_now`] at `now` (a test's clock).
pub fn slot_at(state: &Arc<AppState>, now: i64) {
    slot_on(state, now, None);
}

/// [`slot_at`] with the report run's runner given ([`due_now_on`]).
pub fn slot_on(
    state: &Arc<AppState>,
    now: i64,
    runner: Option<&crate::features::reports::runtime::Runner<'_>>,
) {
    // 0.5.10: resumed first, so a time of day that comes before anything
    // is heard after a restart sees the window's changes, never an empty
    // one (it was dropped).
    resume(state, now);
    if let Ok(mut inner) = state.digests.shared.lock() {
        inner.scheduler.slot(now);
    }
    due_now_on(state, now, runner);
}

/// The battery is critical: on battery and low, or in Low Power Mode on
/// battery (ADR-0036 §1.6: no digest, AI or rollup; what changed waits).
pub(crate) fn battery_critical(state: &AppState) -> bool {
    state
        .machine
        .lock()
        .ok()
        .and_then(|watch| watch.sampler.snapshot().power)
        .is_some_and(|power| power.on_battery && (power.battery_low || power.low_power_mode))
}

type Taken = (Due, BTreeMap<String, Vec<(i64, Observed)>>);

/// The scheduler fired the digest's time: the digest due by now is made
/// (a critical battery defers it five minutes, what changed kept), then
/// the next due time is published.
pub fn due_now(state: &Arc<AppState>) {
    due_now_at(state, crate::commands::now_millis());
}

/// [`due_now`] at `now` (a test's clock).
pub fn due_now_at(state: &Arc<AppState>, now: i64) {
    due_now_on(state, now, None);
}

/// [`due_now_at`] with the report run's [`Runner`] given: AJ-E3870's
/// night-away lab replays a night through these same writers on its own
/// clock ([`crate::features::reports::runtime::report_on`]); `None` is the
/// app's own.
///
/// [`Runner`]: crate::features::reports::runtime::Runner
pub fn due_now_on(
    state: &Arc<AppState>,
    now: i64,
    runner: Option<&crate::features::reports::runtime::Runner<'_>>,
) {
    resume(state, now);
    let clock = super::clock::Clock::now(state, now);
    let taken: Option<Taken> = state.digests.shared.lock().ok().and_then(|mut inner| {
        inner.scheduler.set_away(state.notifier.away(now), now);
        inner.scheduler.set_quiet(clock.quiet_until);
        inner.scheduler.set_prefs(clock.prefs);
        if inner
            .scheduler
            .due_at(clock.day_start_ms)
            .is_none_or(|(at, _)| at > now)
        {
            return None;
        }
        if battery_critical(state) {
            inner.scheduler.defer(now);
            return None;
        }
        let due = inner.scheduler.take(now, clock.day_start_ms)?;
        // 0.5.10: every agent the report is due for is gathered, what the
        // bus kept of it or not (after a restart nothing was kept): its
        // row and transcript are read for its facts.
        let events = due
            .agents
            .iter()
            .map(|agent| {
                (
                    agent.clone(),
                    inner.window.remove(agent).unwrap_or_default(),
                )
            })
            .collect();
        inner.dirty = true;
        Some((due, events))
    });
    if let Some((due, events)) = taken {
        let kept = events.clone();
        let posted = state
            .digests
            .writer(state)
            .is_some_and(|writer| make_on(state, writer, &due, events, runner, now));
        if let Ok(mut inner) = state.digests.shared.lock() {
            if posted {
                inner.made += 1;
            } else if inner.scheduler.window_start() == Some(due.start_ms) {
                // Refused: what the bus heard waits for the next report.
                for (agent, mut events) in kept {
                    let window = inner.window.entry(agent).or_default();
                    events.append(window);
                    let over = events.len().saturating_sub(EVENTS_KEPT);
                    events.drain(..over);
                    *window = events;
                }
                inner.dirty = true;
            }
        }
    }
    publish(state);
}

/// The report taken for `due` was refused or failed: the user never saw
/// it, so the next report covers its window again
/// ([`Scheduler::unshown`]).
pub fn unshown(state: &AppState, due: &Due) {
    if let Ok(mut inner) = state.digests.shared.lock() {
        inner.scheduler.unshown(due);
    }
}

/// The report taken at `end_ms` posted nothing, as nothing was new: it
/// doesn't count against the daily cap.
pub fn nothing_new(state: &Arc<AppState>, end_ms: i64) {
    if let Ok(mut inner) = state.digests.shared.lock() {
        inner.scheduler.nothing_new(end_ms);
    }
}

/// Why the rollup writes this digest alone: the AI digest's flag, else
/// its verdict (D-149). Asking the router starts no engine.
fn why_rollup() -> Why {
    if crate::features::flags::is_on(&crate::features::ai::jobs::DIGEST_ON) {
        Why::Verdict
    } else {
        Why::FlagOff
    }
}

/// The facts of the agents that changed in `window`, and how many open
/// agents didn't: what the bus heard, the session rows, and each one's
/// turns that ended in the window ([`turn_facts`], behind the feed's
/// gates: Last messages on, its App's turn ends declared).
pub fn gather(
    state: &Arc<AppState>,
    events: BTreeMap<String, Vec<(i64, Observed)>>,
    window: Window,
) -> (Vec<AgentFacts>, u32) {
    gather_at(state, events, window, crate::commands::now_millis())
}

/// [`gather`] at `now`.
fn gather_at(
    state: &Arc<AppState>,
    events: BTreeMap<String, Vec<(i64, Observed)>>,
    window: Window,
    now: i64,
) -> (Vec<AgentFacts>, u32) {
    let rows = crate::features::conversations::titled_snapshot(state);
    let transcripts = transcripts_of(state, events.keys());
    let budget = crate::features::feed::turns::Budget::of(turn_facts::READ_BUDGET);
    let outside = super::outside::rows_of(state, &events);
    let quiet = rows
        .iter()
        .filter(|row| {
            matches!(
                row.status.as_str(),
                "starting" | "running" | "waiting_user" | "stuck"
            ) && !events.contains_key(&row.id)
        })
        .count()
        + super::outside::quiet(state, &events);
    let agents = events
        .into_iter()
        .filter_map(|(session, events)| {
            // D-175: a session in the user's own apps, by its source key.
            if let Some(row) = outside.get(&session) {
                return Some(super::outside::facts(
                    state, row, session, events, window, &budget,
                ));
            }
            let row = rows.iter().find(|row| row.id == session);
            // 0.5.10: an agent carried with nothing heard (after a
            // restart) is read only when it is a session: a task's or a
            // pull request's key isn't one, quiet or not.
            if events.is_empty() && row.is_none() {
                return None;
            }
            Some(AgentFacts {
                // 0.5.2 G21: as the rail names it (its title, never its
                // folder with a counter: "web (1)").
                name: row.map_or_else(
                    || "A session".to_owned(),
                    |row| crate::features::notifications::needs::session_name(row, now),
                ),
                author: DigestAuthorInfo {
                    provider: row.map(|row| row.provider.clone()),
                    folder: row.and_then(|row| row.account_id.clone()),
                    folder_label: row
                        .map(|row| row.account_label.clone())
                        .filter(|label| !label.is_empty()),
                    desktop: row.is_some_and(|row| row.kind == "desktop"),
                },
                files: row
                    .and_then(|row| row.git_dirty_count)
                    .and_then(|n| u32::try_from(n).ok()),
                turns: row
                    .zip(transcripts.get(&session))
                    .filter(|(row, _)| {
                        crate::features::review::read::sees_turn_ends(
                            state,
                            &row.provider,
                            row.kind == "desktop",
                        )
                    })
                    .map_or_else(Vec::new, |(row, path)| {
                        let at_work = matches!(row.status.as_str(), "starting" | "running");
                        turn_facts::read(path, window, at_work, &budget)
                    }),
                session,
                events,
            })
        })
        .collect();
    (agents, u32::try_from(quiet).unwrap_or(u32::MAX))
}

/// The linked transcripts of `sessions`, by session id, while Last
/// messages is on (one storage read); none while it is off, so nothing of
/// the agents' words is read.
fn transcripts_of<'a>(
    state: &Arc<AppState>,
    sessions: impl Iterator<Item = &'a String>,
) -> std::collections::HashMap<String, std::path::PathBuf> {
    if !crate::features::conversations::last_messages::enabled(state) {
        return std::collections::HashMap::new();
    }
    let ids: Vec<juggler_core::model::SessionId> = sessions
        .map(|id| juggler_core::model::SessionId::new(id.as_str()))
        .collect();
    if ids.is_empty() {
        return std::collections::HashMap::new();
    }
    let Ok(storage) = state.storage.lock() else {
        return std::collections::HashMap::new();
    };
    storage
        .sessions()
        .get_many(&ids)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|record| Some((record.id.as_str().to_owned(), record.transcript_ref?.path)))
        .collect()
}

/// Makes one digest: the rollup, stored; the views told; its calm news
/// handed to the notification path. `true` when one was written.
pub fn make(
    state: &Arc<AppState>,
    due: &Due,
    events: BTreeMap<String, Vec<(i64, Observed)>>,
) -> bool {
    let Some(writer) = state.digests.writer(state) else {
        return false;
    };
    make_with(state, writer, due, events)
}

/// [`make`] with the store's writer given (a test's own).
pub fn make_with(
    state: &Arc<AppState>,
    writer: &KindWriter,
    due: &Due,
    events: BTreeMap<String, Vec<(i64, Observed)>>,
) -> bool {
    make_on(
        state,
        writer,
        due,
        events,
        None,
        crate::commands::now_millis(),
    )
}

/// [`make_with`] at `now`, with the report run's runner given (the
/// app's own with `None`).
fn make_on(
    state: &Arc<AppState>,
    writer: &KindWriter,
    due: &Due,
    events: BTreeMap<String, Vec<(i64, Observed)>>,
    runner: Option<&crate::features::reports::runtime::Runner<'_>>,
    now: i64,
) -> bool {
    let on = state.storage.lock().is_ok_and(|storage| enabled(&storage));
    if !on {
        return false;
    }
    let window = Window {
        start_ms: due.start_ms,
        end_ms: due.end_ms,
    };
    let (agents, quiet) = gather_at(state, events, window, now);
    let digest = rollup(window, &agents, quiet);
    if digest.lines.is_empty() {
        // Nothing to tell: it doesn't count against the day's reports.
        nothing_new(state, due.end_ms);
        return false;
    }
    // ADR-0042 §3: where reports are written (an engine routed for them
    // and Bot's agent loop on), the window's report is Bot's, written and
    // checked through the loop; its rollup is its facts and needs lines.
    if let Some(runner) = runner {
        return crate::features::reports::runtime::report_on(state, writer, due, digest, runner);
    }
    if crate::features::reports::runtime::writes(state) {
        return crate::features::reports::runtime::report(state, writer, due, digest);
    }
    // §3.1: otherwise (no engine routes the report job: none set up, the
    // user's switch off, or the model's verdict `not_yet`) the rollup is
    // posted under All as AI Juggler's summary, never labelled Bot or AI.
    // No compiled default or flag turns Bot's loop off (D-144, D-175).
    let why = why_rollup();
    let stored = state.storage.lock().is_ok_and(|storage| {
        store::remember(
            &storage,
            writer,
            &crate::features::ai::memory::RedactionSecrets,
            &digest,
            why,
            now,
        )
        .inspect_err(|error| tracing::warn!("the digest wasn't kept: {error}"))
        .is_ok()
    });
    if !stored {
        return false;
    }
    // The views follow: Home's feed reads its first page again.
    crate::features::notifications::changed(state);
    if let Some((title, body)) = notice_words(&digest) {
        crate::features::notifications::hand_over(
            state,
            vec![Item {
                name: title.clone(),
                title,
                body,
                ..Item::new(
                    format!("digest:{}", digest.end_ms),
                    Kind::Digest,
                    Target::Feed,
                    1,
                )
            }],
        );
    }
    true
}

#[cfg(test)]
#[path = "runtime_tests.rs"]
mod tests;

/// Whether the digest carries the finishes now (ADR-0036 §1.7): it is on
/// and the user isn't away (while away no digest is written, so each
/// finish is told through the batch as before).
#[must_use]
pub fn carries_finishes(state: &AppState, storage: &Storage) -> bool {
    enabled(storage) && !state.notifier.away(crate::commands::now_millis())
}

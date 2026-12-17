//! The report's trigger state (ADR-0042 §2, built on the digest's
//! scheduler, ADR-0036 §1.6): event-driven, pure, on the caller's clock.
//! It keeps a **window** from the end of the last report to now, and a
//! report is due at **whichever comes first**:
//!
//! - **Important** (§2.1): work stopped (a failure, an error ending, a
//!   crash, stuck), an Account out, or a need left unanswered for 10
//!   minutes (at once when it is about something the user cares about);
//!   settled 60 s so a burst is one report.
//! - **Scheduled**: a time of day (by default 9:00 AM, 1:00 PM and 6:00 PM,
//!   the `Calendar` rows on the one scheduler) with something new in the
//!   window; a slot within 45 minutes after a report folds into it.
//! - **Progress**: accumulated work reaches 10 points (a finished turn 1, a
//!   task closed 3, a session done 3, a pull request merged 5), settled 3
//!   minutes with no new progress, at most 15 after crossing.
//!
//! **Gaps, cap and hours** (§2.2, §2.3): at least 20 minutes between two
//! reports (an Important one may come 5 minutes after the last, but only
//! for something new: 0.5.7, after an Important report, a session that
//! got stuck or an agent told in the last 40 minutes waits out
//! [`IMPORTANT_HOLD_MS`]; only a new failure or ask comes sooner); at most
//! 12 a day, past which only Important ones are written; nothing while the
//! user is away (one report on return covers the window) or inside quiet
//! or outside active hours (the first report after them covers the night).
//! A trigger heard while a report is being written widens the next window.
//!
//! The digest's 15 to 30 minute cadence is gone with this (§3): there is
//! never a second clock.

use std::collections::BTreeMap;

/// An Important event's report waits this long, so a burst is one.
pub const NOTABLE_DELAY_MS: i64 = 60_000;
/// Never two reports closer than this (an Important one may come after
/// [`IMPORTANT_GAP_MS`]).
pub const MIN_GAP_MS: i64 = 20 * 60_000;
/// The least gap before an Important report.
pub const IMPORTANT_GAP_MS: i64 = 5 * 60_000;
/// After an Important report, what isn't new (a session that got stuck
/// or hit its limit, an agent that report told) waits this long before
/// the next Important one (0.5.7, found on Dev: four reports in 15
/// minutes over sessions going stuck and working again).
pub const IMPORTANT_HOLD_MS: i64 = 40 * 60_000;
/// A need left unanswered this long is Important.
pub const NEED_WAIT_MS: i64 = 10 * 60_000;
/// Progress settles this long with no new progress.
pub const PROGRESS_SETTLE_MS: i64 = 3 * 60_000;
/// Progress waits at most this long after crossing its threshold.
pub const PROGRESS_MAX_WAIT_MS: i64 = 15 * 60_000;
/// A scheduled time this soon after a report folds into it.
pub const SLOT_FOLD_MS: i64 = 45 * 60_000;
/// A window longer than this is reported as counts, then its newest day.
pub const LONG_WINDOW_MS: i64 = 36 * 3_600_000;
/// The first window reaches back at least this far.
pub const FIRST_WINDOW_MS: i64 = 30 * 60_000;
/// The progress points that make a report due (§2.1).
pub const PROGRESS_POINTS: u32 = 10;
/// A finished turn's points.
pub const POINTS_TURN: u32 = 1;
/// A task closed.
pub const POINTS_TASK: u32 = 3;
/// A session done.
pub const POINTS_SESSION: u32 = 3;
/// A linked pull request read as merged.
pub const POINTS_MERGED: u32 = 5;
/// The most reports a day (§2.2).
pub const DAILY_CAP: u32 = 12;

/// Room the cap keeps for the day's later time-of-day reports: progress
/// stops this many short of it, so a busy day still gets its afternoon and
/// evening report (ADR-0042 §2.2, amended 2026-12-03).
pub const SLOTS_KEPT: u32 = 2;
/// A day.
const DAY_MS: i64 = 24 * 3_600_000;

/// What made a report due.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Trigger {
    /// Something important.
    Important,
    /// A time of day.
    Scheduled,
    /// Enough progress.
    Progress,
    /// The user came back.
    Returned,
}

impl Trigger {
    /// Its word in storage (`bot_reports.trigger`).
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Important => "important",
            Self::Scheduled => "scheduled",
            Self::Progress => "progress",
            Self::Returned => "returned",
        }
    }

    /// Its lane (ADR-0042 §3): 3 for an Important report or the one on
    /// return, 4 otherwise.
    #[must_use]
    pub const fn lane(self) -> crate::features::ai::broker::Lane {
        match self {
            Self::Important | Self::Returned => crate::features::ai::broker::Lane::Attention,
            Self::Scheduled | Self::Progress => crate::features::ai::broker::Lane::Background,
        }
    }
}

/// What an observation is to the trigger state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heard {
    /// A change, no trigger of its own.
    Change,
    /// Work failed (a failure, an error ending, a crash) or an Account
    /// out: Important.
    Stopped,
    /// Work paused (stuck, at its limit): Important, but never sooner
    /// than [`IMPORTANT_HOLD_MS`] after the last Important report.
    Stuck,
    /// A need opened (L2): Important after [`NEED_WAIT_MS`] unanswered,
    /// at once when `cared` (a stated or observed focus).
    Need {
        /// The user cares about its subject.
        cared: bool,
    },
    /// The agent's need was answered.
    Answered,
    /// Progress points.
    Progress(u32),
}

/// Which triggers run, and their numbers (report preferences, §6.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Prefs {
    /// Important reports.
    pub important: bool,
    /// Reports at the times of day.
    pub scheduled: bool,
    /// Reports when progress accumulates.
    pub progress: bool,
    /// The points that make progress due.
    pub progress_points: u32,
    /// The most reports a day.
    pub daily_cap: u32,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            important: true,
            scheduled: true,
            progress: true,
            progress_points: PROGRESS_POINTS,
            daily_cap: DAILY_CAP,
        }
    }
}

/// A report to write now: its window, what fired it and what changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Due {
    /// The window's start, epoch ms.
    pub start_ms: i64,
    /// Its end (now).
    pub end_ms: i64,
    /// The agents that changed, by session id, in order.
    pub agents: Vec<String>,
    /// What fired it.
    pub trigger: Trigger,
    /// The agents whose Important event fired it.
    pub important: Vec<String>,
    /// Longer than [`LONG_WINDOW_MS`]: counts per project, then the newest
    /// day in full.
    pub long: bool,
}

/// The trigger state.
#[derive(Clone, Debug, Default)]
pub struct Scheduler {
    prefs: Prefs,
    last_end_ms: Option<i64>,
    changed: BTreeMap<String, i64>,
    first_change_ms: Option<i64>,
    important_ms: Option<i64>,
    held_ms: Option<i64>,
    important: Vec<String>,
    last_important_ms: Option<i64>,
    told: BTreeMap<String, i64>,
    needs: BTreeMap<String, i64>,
    points: u32,
    crossed_ms: Option<i64>,
    last_progress_ms: Option<i64>,
    slot_ms: Option<i64>,
    away: bool,
    returned_ms: Option<i64>,
    quiet_until: Option<i64>,
    not_before_ms: Option<i64>,
    made: Vec<i64>,
}

impl Scheduler {
    /// A state with `prefs`.
    #[must_use]
    pub fn new(prefs: Prefs) -> Self {
        Self {
            prefs,
            ..Self::default()
        }
    }

    /// The report preferences changed.
    pub const fn set_prefs(&mut self, prefs: Prefs) {
        self.prefs = prefs;
    }

    /// Where the window starts after a restart (the last report's end).
    pub fn resume_from(&mut self, last_end_ms: Option<i64>) {
        if self.last_end_ms.is_none() {
            self.last_end_ms = last_end_ms;
        }
    }

    /// Something happened to `agent` at `now_ms`.
    pub fn heard(&mut self, agent: &str, what: Heard, now_ms: i64) {
        self.changed.insert(agent.to_owned(), now_ms);
        self.first_change_ms.get_or_insert(now_ms);
        match what {
            Heard::Change => {}
            Heard::Stopped | Heard::Need { cared: true } => {
                self.mark_important(agent, now_ms, true);
            }
            Heard::Stuck => self.mark_important(agent, now_ms, false),
            Heard::Need { cared: false } => {
                self.needs.entry(agent.to_owned()).or_insert(now_ms);
            }
            Heard::Answered => {
                self.needs.remove(agent);
            }
            Heard::Progress(points) => {
                self.points = self.points.saturating_add(points);
                self.last_progress_ms = Some(now_ms);
                if self.crossed_ms.is_none() && self.points >= self.prefs.progress_points.max(1) {
                    self.crossed_ms = Some(now_ms);
                }
            }
        }
    }

    /// `agent` told in an Important report within [`IMPORTANT_HOLD_MS`].
    fn told_lately(&self, agent: &str, now_ms: i64) -> bool {
        self.told
            .get(agent)
            .is_some_and(|at| now_ms - at < IMPORTANT_HOLD_MS)
    }

    /// When an Important report that isn't new may come.
    fn hold_until(&self) -> i64 {
        self.last_important_ms
            .map_or(i64::MIN, |at| at + IMPORTANT_HOLD_MS)
    }

    fn mark_important(&mut self, agent: &str, now_ms: i64, new_kind: bool) {
        if new_kind && !self.told_lately(agent, now_ms) {
            self.important_ms.get_or_insert(now_ms);
        } else {
            self.held_ms.get_or_insert(now_ms);
        }
        if !self.important.iter().any(|a| a == agent) {
            self.important.push(agent.to_owned());
        }
    }

    /// A time of day came (a `Calendar` row fired). It makes a report due
    /// at once when something is new and the last report is more than 45
    /// minutes old; otherwise it folds (nothing).
    pub fn slot(&mut self, now_ms: i64) {
        if self.changed.is_empty() {
            return;
        }
        if self
            .last_end_ms
            .is_some_and(|end| now_ms - end < SLOT_FOLD_MS)
        {
            return;
        }
        self.slot_ms.get_or_insert(now_ms);
    }

    /// The user went away (nothing is written for no one), or came back
    /// (one report covers the whole window, at once).
    pub fn set_away(&mut self, away: bool, now_ms: i64) {
        if self.away && !away {
            self.back(now_ms);
        }
        self.away = away;
    }

    /// The user came back after an absence (D-175: input at the Mac after
    /// two hours without, seen even when no look fell inside the absence:
    /// a Mac asleep runs nothing): one report covers the whole window.
    pub const fn back(&mut self, now_ms: i64) {
        self.returned_ms = Some(now_ms);
        self.away = false;
    }

    /// Inside quiet hours or outside active hours until `until` (none:
    /// outside them).
    pub const fn set_quiet(&mut self, until: Option<i64>) {
        self.quiet_until = until;
    }

    /// Reports made since `day_start_ms` (the local day's start).
    fn made_today(&self, day_start_ms: i64) -> u32 {
        u32::try_from(self.made.iter().filter(|at| **at >= day_start_ms).count())
            .unwrap_or(u32::MAX)
    }

    /// When the next report is due and what fires it; `None` with nothing
    /// changed, nothing fired, or while the user is away. `day_start_ms` is
    /// the local day's start (the cap).
    #[must_use]
    pub fn due_at(&self, day_start_ms: i64) -> Option<(i64, Trigger)> {
        if self.away || self.changed.is_empty() {
            return None;
        }
        let made = self.made_today(day_start_ms);
        let capped = made >= self.prefs.daily_cap;
        let progress_capped = made + SLOTS_KEPT >= self.prefs.daily_cap;
        let gap = |least: i64| self.last_end_ms.map_or(i64::MIN, |end| end + least);
        let mut due: Option<(i64, Trigger)> = None;
        let mut offer = |at: i64, trigger: Trigger| {
            if due.is_none_or(|(best, _)| at < best) {
                due = Some((at, trigger));
            }
        };
        if let Some(back) = self.returned_ms {
            offer(back.max(gap(IMPORTANT_GAP_MS)), Trigger::Returned);
        }
        if self.prefs.important {
            let hold = self.hold_until();
            let needs = self.needs.iter().map(|(agent, opened)| {
                let at = opened + NEED_WAIT_MS;
                if self.told_lately(agent, at) {
                    at.max(hold)
                } else {
                    at
                }
            });
            let stopped = self.important_ms.map(|at| at + NOTABLE_DELAY_MS);
            let paused = self.held_ms.map(|at| (at + NOTABLE_DELAY_MS).max(hold));
            if let Some(at) = needs.chain(stopped).chain(paused).min() {
                offer(at.max(gap(IMPORTANT_GAP_MS)), Trigger::Important);
            }
        }
        if !capped {
            if self.prefs.scheduled
                && let Some(slot) = self.slot_ms
            {
                offer(slot.max(gap(MIN_GAP_MS)), Trigger::Scheduled);
            }
            if self.prefs.progress
                && !progress_capped
                && let (Some(crossed), Some(last)) = (self.crossed_ms, self.last_progress_ms)
            {
                let settled = (last + PROGRESS_SETTLE_MS).min(crossed + PROGRESS_MAX_WAIT_MS);
                offer(settled.max(gap(MIN_GAP_MS)), Trigger::Progress);
            }
        }
        let (mut at, mut trigger) = due?;
        // 0.5.10: what was held while the user was away (a stop, a need)
        // goes in the one report on their return: it covers the whole
        // absence, so it is the return's report.
        if self
            .returned_ms
            .is_some_and(|back| at <= back.max(gap(IMPORTANT_GAP_MS)))
        {
            trigger = Trigger::Returned;
        }
        if let Some(not_before) = self.not_before_ms {
            at = at.max(not_before);
        }
        if let Some(until) = self.quiet_until {
            at = at.max(until);
        }
        Some((at, trigger))
    }

    /// The report due by `now_ms`, if one is: its window runs from the
    /// previous report's end (the first reaches back at least 30 minutes
    /// and to its first change). What is heard from here goes to the next.
    pub fn take(&mut self, now_ms: i64, day_start_ms: i64) -> Option<Due> {
        let (at, trigger) = self.due_at(day_start_ms)?;
        if now_ms < at {
            return None;
        }
        let start_ms = self.last_end_ms.unwrap_or_else(|| {
            let first = self.first_change_ms.unwrap_or(now_ms);
            first.min(now_ms - FIRST_WINDOW_MS)
        });
        let agents = std::mem::take(&mut self.changed).into_keys().collect();
        let important = std::mem::take(&mut self.important);
        if trigger == Trigger::Important {
            self.last_important_ms = Some(now_ms);
        }
        self.told.retain(|_, at| now_ms - *at < IMPORTANT_HOLD_MS);
        for agent in important.iter().chain(self.needs.keys()) {
            self.told.insert(agent.clone(), now_ms);
        }
        self.first_change_ms = None;
        self.important_ms = None;
        self.held_ms = None;
        self.needs.clear();
        self.points = 0;
        self.crossed_ms = None;
        self.last_progress_ms = None;
        self.slot_ms = None;
        self.returned_ms = None;
        self.not_before_ms = None;
        self.last_end_ms = Some(now_ms);
        self.made.retain(|made| now_ms - made < DAY_MS);
        self.made.push(now_ms);
        Some(Due {
            start_ms,
            end_ms: now_ms,
            agents,
            trigger,
            important,
            long: now_ms - start_ms > LONG_WINDOW_MS,
        })
    }

    /// The report taken at `end_ms` found nothing new and posted nothing
    /// (ADR-0042 §2.1, amended): it doesn't count against the daily cap.
    /// Its window stays closed: what was in it was already told.
    pub fn nothing_new(&mut self, end_ms: i64) {
        if let Some(at) = self.made.iter().rposition(|made| *made == end_ms) {
            self.made.remove(at);
        }
    }

    /// The report taken for `due` was refused (or failed): the user never
    /// saw it, so the next window starts where `due` started again, its
    /// agents carried as changed (no trigger fires for them: they wait
    /// for the next report's own) and it doesn't count against the daily
    /// cap.
    pub fn unshown(&mut self, due: &Due) {
        if self.last_end_ms != Some(due.end_ms) {
            return;
        }
        self.last_end_ms = Some(due.start_ms);
        // It told nothing: what it held may come as new again.
        self.told.retain(|_, at| *at != due.end_ms);
        if due.trigger == Trigger::Important && self.last_important_ms == Some(due.end_ms) {
            self.last_important_ms = None;
        }
        for agent in &due.agents {
            self.changed.entry(agent.clone()).or_insert(due.end_ms);
        }
        for agent in &due.important {
            if !self.important.contains(agent) {
                self.important.push(agent.clone());
            }
        }
        self.first_change_ms = Some(
            self.first_change_ms
                .map_or(due.start_ms, |first| first.min(due.start_ms)),
        );
        self.nothing_new(due.end_ms);
    }

    /// Where the next report's window starts, once one was taken or the
    /// state resumed.
    #[must_use]
    pub const fn window_start(&self) -> Option<i64> {
        self.last_end_ms
    }

    /// No report now (the battery is critical): what changed is kept and
    /// the next try waits five minutes.
    pub const fn defer(&mut self, now_ms: i64) {
        self.not_before_ms = Some(now_ms + IMPORTANT_GAP_MS);
    }

    /// The agents changed since the last report.
    #[must_use]
    pub fn changed(&self) -> usize {
        self.changed.len()
    }

    /// The progress points heard since the last report.
    #[must_use]
    pub const fn points(&self) -> u32 {
        self.points
    }
}

#[cfg(test)]
#[path = "scheduler_tests.rs"]
mod tests;

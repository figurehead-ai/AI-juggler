//! AJ-E1026: the update checks while AI Juggler runs — at launch, about
//! every 6 hours and once after a wake, never piling up, never with the
//! setting off, quiet on a failure. Re-exported from [`super`]; the rules
//! are in its module doc.

use std::sync::Arc;

use super::{
    AnnouncedInfo, UpdateFeed, UpdateStatusInfo, check_on_launch, clear_error, configured, emit,
    feed, first_channel, update_status_impl,
};
use crate::state::AppState;

/// The first check, this long after launch (no wait on launch).
pub const LAUNCH_DELAY_MS: i64 = 5_000;
/// While running, the feed is asked about this often …
pub const TURN_MS: i64 = 6 * 60 * 60 * 1000;
/// … give or take up to this much, so many installs don't ask at once.
pub const JITTER_MS: i64 = 30 * 60 * 1000;
/// No automatic check this soon after a check that got an answer (a wake
/// right after a check, or after Check now, doesn't ask again).
pub const MIN_GAP_MS: i64 = 60 * 60 * 1000;
/// After a wake, this long for the network to come back: keep alive's
/// quiet after waking.
pub const WAKE_QUIET_MS: i64 = crate::features::places::keep::SETTLE_MS;
/// The longest sleep between two looks at the clocks, so a wake is seen
/// within a minute of it.
pub const TICK_MS: i64 = 60_000;

/// When the automatic checks fall: pure, with the clocks passed in, so
/// it is tested without waiting.
///
/// - The first turn is [`LAUNCH_DELAY_MS`] after it's made; each check
///   (answered or failed) sets the next turn [`TURN_MS`] ± [`JITTER_MS`]
///   on, so a failure retries at the next turn, never in a loop.
/// - A wake ([`ClockChange::Ahead`](juggler_platform::clock::ClockChange),
///   the D-52 seam) asks once, [`WAKE_QUIET_MS`] after it is seen.
/// - At most one check in flight; none within [`MIN_GAP_MS`] of the last
///   answer (that answer stands, and the next turn counts from it).
/// - With the setting off nothing is asked; what is due waits, so turning
///   it back on asks at the next look.
#[derive(Debug)]
pub struct CheckSchedule {
    jump: juggler_platform::clock::JumpCheck,
    turn_at_ms: i64,
    wake_at_ms: Option<i64>,
    in_flight: bool,
    seed: u64,
}

impl CheckSchedule {
    /// A schedule starting at the wall time `now_ms` and the monotonic
    /// `mono`; `seed` draws each turn's jitter.
    #[must_use]
    pub fn new(now_ms: i64, mono: std::time::Instant, seed: u64) -> Self {
        Self {
            jump: juggler_platform::clock::JumpCheck::new(now_ms, mono),
            turn_at_ms: now_ms.saturating_add(LAUNCH_DELAY_MS),
            wake_at_ms: None,
            in_flight: false,
            // xorshift never leaves zero
            seed: seed.max(1),
        }
    }

    /// When the next regular turn falls, epoch ms.
    #[must_use]
    pub fn turn_at_ms(&self) -> i64 {
        self.turn_at_ms
    }

    /// When a check for a wake falls, if one is waiting.
    #[must_use]
    pub fn wake_at_ms(&self) -> Option<i64> {
        self.wake_at_ms
    }

    /// A jitter in `-JITTER_MS..=JITTER_MS` (xorshift64).
    fn jitter(&mut self) -> i64 {
        let mut x = self.seed;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.seed = x;
        let span = (2 * JITTER_MS + 1).unsigned_abs();
        i64::try_from(x % span).unwrap_or(JITTER_MS) - JITTER_MS
    }

    fn next_turn(&mut self, from_ms: i64) -> i64 {
        let jitter = self.jitter();
        from_ms.saturating_add(TURN_MS + jitter)
    }

    /// The clocks at this look: whether to ask the feed now. `enabled`
    /// (the setting) is read only when something is due; `last_answer_ms`
    /// is when any check, Check now included, last got an answer. A `true`
    /// starts a check: call [`Self::done`] when it ends.
    pub fn due(
        &mut self,
        now_ms: i64,
        mono: std::time::Instant,
        enabled: &dyn Fn() -> bool,
        last_answer_ms: Option<i64>,
    ) -> bool {
        use juggler_platform::clock::ClockChange;
        match self.jump.check(now_ms, mono) {
            // A wake: one ask after the quiet minute, a turn that fell
            // due while asleep included.
            Some(ClockChange::Ahead) => {
                let quiet = now_ms.saturating_add(WAKE_QUIET_MS);
                self.wake_at_ms = Some(quiet);
                self.turn_at_ms = self.turn_at_ms.max(quiet);
            }
            // Set back: a turn planned on the old clock may be far off now.
            Some(ClockChange::Back) => {
                self.turn_at_ms = self
                    .turn_at_ms
                    .min(now_ms.saturating_add(TURN_MS + JITTER_MS));
            }
            None => {}
        }
        if self.in_flight {
            return false;
        }
        let turn = now_ms >= self.turn_at_ms;
        let wake = self.wake_at_ms.is_some_and(|at| now_ms >= at);
        if !(turn || wake) || !enabled() {
            return false;
        }
        self.wake_at_ms = None;
        let recent =
            last_answer_ms.filter(|at| (0..MIN_GAP_MS).contains(&now_ms.saturating_sub(*at)));
        if let Some(answered) = recent {
            if turn {
                self.turn_at_ms = self.next_turn(answered);
            }
            return false;
        }
        self.in_flight = true;
        true
    }

    /// The check [`Self::due`] started ended at `now_ms`, answered or not:
    /// the next turn is about [`TURN_MS`] on.
    pub fn done(&mut self, now_ms: i64) {
        self.in_flight = false;
        self.turn_at_ms = self.next_turn(now_ms);
    }

    /// How long to sleep before the next look: until the next check is
    /// due, at most [`TICK_MS`] (a wake is seen within a minute), at least
    /// a second.
    #[must_use]
    pub fn wait_ms(&self, now_ms: i64) -> i64 {
        let next = self
            .wake_at_ms
            .map_or(self.turn_at_ms, |at| at.min(self.turn_at_ms));
        next.saturating_sub(now_ms).clamp(1_000, TICK_MS)
    }
}

/// What an automatic check did.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Asked {
    /// No request: a build without the updater, the setting off, nothing
    /// due, another check asking, or an update being installed (or
    /// installed, waiting for a restart).
    No,
    /// The feed answered.
    Answered,
    /// The feed couldn't be reached or read: kept quiet; the next turn
    /// tries again.
    Failed,
}

/// States an automatic check never disturbs.
const INSTALLING: [&str; 3] = ["backing_up", "downloading", "installed"];

/// Core: one automatic check at `now_ms` — quiet. A new version is shown
/// as available (the calm notice tells of it once); a version already
/// shown is left as it is (not announced again); a failure changes
/// nothing shown. Never downloads or installs.
pub fn running_check_at(state: &Arc<AppState>, feed: &dyn UpdateFeed, now_ms: i64) -> Asked {
    let status = state.updates.update(|_| {});
    if !status.configured || INSTALLING.contains(&status.state.as_str()) || !check_on_launch(state)
    {
        return Asked::No;
    }
    let Some(asking) = state.updates.asking_alone() else {
        return Asked::No;
    };
    first_channel(state, feed);
    let result = feed.check();
    drop(asking);
    let Ok(found) = result else {
        return Asked::Failed;
    };
    state.updates.note_answer(now_ms);
    state
        .updates
        .update(|status| take_answer(status, found, now_ms));
    Asked::Answered
}

/// An automatic check's answer, into the status.
fn take_answer(status: &mut UpdateStatusInfo, found: Option<AnnouncedInfo>, now_ms: i64) {
    // An install began meanwhile: it isn't disturbed.
    if INSTALLING.contains(&status.state.as_str()) {
        return;
    }
    status.checked_at_ms = Some(now_ms);
    match found {
        // Already shown (or its install failed, with Try again): as it is.
        Some(announced)
            if status
                .available
                .as_ref()
                .is_some_and(|shown| shown.version == announced.version) => {}
        Some(announced) => {
            crate::usage_stats::count(
                "update.flow",
                &[("step", "prompt_shown"), ("reason", "none")],
            );
            status.set_state("available");
            status.available = Some(announced);
            status.progress = None;
            clear_error(status);
        }
        None => {
            status.set_state("up_to_date");
            status.available = None;
            clear_error(status);
        }
    }
}

/// Core: one look at the clocks — asks the feed when a turn or a wake is
/// due and the setting is on ([`CheckSchedule`]), quietly
/// ([`running_check_at`]).
pub fn tick(
    state: &Arc<AppState>,
    feed: &dyn UpdateFeed,
    schedule: &mut CheckSchedule,
    now_ms: i64,
    mono: std::time::Instant,
) -> Asked {
    let configured = state.updates.update(|_| {}).configured;
    let enabled = || configured && check_on_launch(state);
    if !schedule.due(now_ms, mono, &enabled, state.updates.last_answer_ms()) {
        return Asked::No;
    }
    let asked = running_check_at(state, feed, now_ms);
    schedule.done(now_ms);
    asked
}

/// Starts the automatic checks in the background (no wait on launch):
/// 5 s after launch, about every 6 hours, and a minute after a wake, each
/// only while the setting is on ([`CheckSchedule`], [`tick`]). A build
/// without the updater starts nothing.
pub fn spawn_checks(app: tauri::AppHandle, state: Arc<AppState>) {
    if !configured() {
        return;
    }
    let mut seed = [0u8; 8];
    let seed = if getrandom::fill(&mut seed).is_ok() {
        u64::from_le_bytes(seed)
    } else {
        crate::commands::now_millis().unsigned_abs()
    };
    let _ = std::thread::Builder::new()
        .name("update-checks".into())
        .spawn(move || {
            let _ = juggler_platform::thread::lowest_priority();
            let now = crate::commands::now_millis;
            let mut schedule = CheckSchedule::new(now(), std::time::Instant::now(), seed);
            loop {
                let asked = tick(
                    &state,
                    feed(&app),
                    &mut schedule,
                    now(),
                    std::time::Instant::now(),
                );
                if asked == Asked::Answered {
                    emit(&app, &update_status_impl(&state));
                }
                let wait = schedule.wait_ms(now()).unsigned_abs();
                std::thread::sleep(std::time::Duration::from_millis(wait));
            }
        });
}

#[cfg(test)]
mod schedule_tests {
    use super::{
        CheckSchedule, JITTER_MS, LAUNCH_DELAY_MS, MIN_GAP_MS, TICK_MS, TURN_MS, WAKE_QUIET_MS,
    };
    use std::time::{Duration, Instant};

    const START: i64 = 1_800_000_000_000;

    /// Both clocks, `ms` on (no sleep between).
    struct Clocks {
        start: Instant,
        wall: i64,
        mono: Instant,
    }

    impl Clocks {
        fn new() -> Self {
            let start = Instant::now();
            Self {
                start,
                wall: START,
                mono: start,
            }
        }
        fn run(&mut self, ms: i64) {
            self.wall += ms;
            self.mono += Duration::from_millis(ms.unsigned_abs());
        }
        fn sleep(&mut self, ms: i64) {
            self.wall += ms;
        }
        fn due(&self, schedule: &mut CheckSchedule, on: bool, last: Option<i64>) -> bool {
            schedule.due(self.wall, self.mono, &|| on, last)
        }
    }

    fn schedule(clocks: &Clocks) -> CheckSchedule {
        CheckSchedule::new(clocks.wall, clocks.start, 42)
    }

    #[test]
    fn every_turn_falls_about_six_hours_on_with_bounded_jitter() {
        let clocks = Clocks::new();
        let mut schedule = schedule(&clocks);
        let mut seen = std::collections::HashSet::new();
        for _ in 0..500 {
            schedule.done(START);
            let gap = schedule.turn_at_ms() - START;
            assert!(
                (TURN_MS - JITTER_MS..=TURN_MS + JITTER_MS).contains(&gap),
                "{gap}"
            );
            seen.insert(gap);
        }
        assert!(seen.len() > 100, "the jitter varies: {}", seen.len());
        // A zero seed still varies (xorshift never leaves zero otherwise).
        let mut zero = CheckSchedule::new(START, clocks.start, 0);
        zero.done(START);
        let first = zero.turn_at_ms();
        zero.done(START);
        assert_ne!(first, zero.turn_at_ms());
    }

    #[test]
    fn the_first_check_is_after_the_launch_delay_and_one_at_a_time() {
        let mut clocks = Clocks::new();
        let mut schedule = schedule(&clocks);
        assert!(!clocks.due(&mut schedule, true, None));
        clocks.run(LAUNCH_DELAY_MS);
        assert!(clocks.due(&mut schedule, true, None));
        // In flight: nothing more, however long it takes.
        clocks.run(TURN_MS * 2);
        assert!(!clocks.due(&mut schedule, true, None));
        schedule.done(clocks.wall);
        assert!(!clocks.due(&mut schedule, true, None));
        assert_eq!(schedule.wait_ms(clocks.wall), TICK_MS);
    }

    /// A schedule past its launch check, which asked and was answered.
    fn launched() -> (Clocks, CheckSchedule) {
        let mut clocks = Clocks::new();
        let mut schedule = schedule(&clocks);
        clocks.run(LAUNCH_DELAY_MS);
        assert!(clocks.due(&mut schedule, true, None));
        schedule.done(clocks.wall);
        (clocks, schedule)
    }

    #[test]
    fn a_wake_asks_once_a_minute_later_unless_an_answer_is_recent() {
        let (mut clocks, mut schedule) = launched();
        let answered = clocks.wall;
        // Asleep 20 minutes, right after the check: no second ask.
        clocks.run(TICK_MS);
        clocks.sleep(20 * 60_000);
        assert!(!clocks.due(&mut schedule, true, Some(answered)));
        clocks.run(WAKE_QUIET_MS);
        assert!(!clocks.due(&mut schedule, true, Some(answered)));
        assert_eq!(schedule.wake_at_ms(), None, "dropped, not kept for later");
        // Asleep three hours: asks once, a minute after waking.
        clocks.sleep(3 * 60 * 60_000);
        clocks.run(TICK_MS);
        let woke = clocks.wall;
        assert!(!clocks.due(&mut schedule, true, Some(answered)));
        assert_eq!(schedule.wake_at_ms(), Some(woke + WAKE_QUIET_MS));
        assert_eq!(schedule.wait_ms(woke), WAKE_QUIET_MS);
        clocks.run(WAKE_QUIET_MS - 1);
        assert!(!clocks.due(&mut schedule, true, Some(answered)));
        clocks.run(1);
        assert!(clocks.due(&mut schedule, true, Some(answered)));
        schedule.done(clocks.wall);
        clocks.run(TICK_MS);
        assert!(!clocks.due(&mut schedule, true, Some(answered)));
    }

    #[test]
    fn a_turn_within_the_hour_of_an_answer_counts_from_it() {
        let mut clocks = Clocks::new();
        let mut schedule = schedule(&clocks);
        clocks.run(LAUNCH_DELAY_MS);
        let manual = clocks.wall - 1_000;
        assert!(!clocks.due(&mut schedule, true, Some(manual)));
        let next = schedule.turn_at_ms() - manual;
        assert!((TURN_MS - JITTER_MS..=TURN_MS + JITTER_MS).contains(&next));
        // An hour on, an answer no longer holds a due turn back.
        let mut fresh = schedule_at(&clocks);
        clocks.run(LAUNCH_DELAY_MS);
        assert!(clocks.due(&mut fresh, true, Some(clocks.wall - MIN_GAP_MS)));
    }

    fn schedule_at(clocks: &Clocks) -> CheckSchedule {
        CheckSchedule::new(clocks.wall, clocks.mono, 7)
    }

    #[test]
    fn off_asks_nothing_and_what_was_due_waits_for_on() {
        let mut clocks = Clocks::new();
        let mut schedule = schedule(&clocks);
        for _ in 0..(2 * TURN_MS / TICK_MS) {
            clocks.run(TICK_MS);
            assert!(!clocks.due(&mut schedule, false, None));
        }
        clocks.sleep(TURN_MS);
        clocks.run(TICK_MS);
        assert!(!clocks.due(&mut schedule, false, None));
        clocks.run(WAKE_QUIET_MS);
        assert!(!clocks.due(&mut schedule, false, None));
        // Turned on: one check at the next look, not one per missed turn.
        assert!(clocks.due(&mut schedule, true, None));
        schedule.done(clocks.wall);
        clocks.run(TICK_MS);
        assert!(!clocks.due(&mut schedule, true, None));
    }

    #[test]
    fn a_clock_set_back_keeps_the_next_turn_within_reach() {
        let (mut clocks, mut schedule) = launched();
        // Set back two days: the turn planned on the old clock would be
        // two days and six hours off.
        clocks.wall -= 2 * 24 * 60 * 60_000;
        clocks.run(TICK_MS);
        assert!(!clocks.due(&mut schedule, true, None));
        assert!(schedule.turn_at_ms() - clocks.wall <= TURN_MS + JITTER_MS);
    }
}

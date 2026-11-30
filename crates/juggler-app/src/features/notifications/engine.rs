//! AJ-E1510: which system notifications are due, as plain data. The
//! engine sees each session's state as it changes and This Mac's room;
//! the caller says what the user allows now (the kinds turned on, quiet
//! hours, accounts left out, AI Juggler in front). Nothing here talks to
//! the system.

use std::collections::HashMap;

/// What a notification is about.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Kind {
    /// A session waits for the user.
    Waiting,
    /// A session looks stuck.
    Stuck,
    /// A session hit its usage limit.
    Limit,
    /// A session finished on its own.
    Finished,
    /// This Mac is getting tight or under pressure.
    MacTight,
    /// AJ-E2405: a session ended and left processes running.
    LeftBehind,
    /// AJ-E2501: an account is almost out of room.
    Quota,
    /// AJ-E2501: a session crashed and was started again.
    Crashed,
    /// AJ-E2501: an account has room again (its window reset).
    Reset,
    /// AJ-E3817: a watch the user set fired (ADR-0036 §2.5). Never a
    /// state the engine tracks: its alerts come straight to the batch.
    Watch,
    /// AJ-E3712: the agent digest was made (ADR-0036 §1.7). As `Watch`.
    Digest,
    /// AJ-E3615 (D-117): a session stopped with an error (level 3), told
    /// under the crash switch once [`FAILED_HOLD_MS`] shows AI Juggler
    /// isn't starting it again (a restart is told as [`Kind::Crashed`]).
    Failed,
}

/// AJ-E3615: how long a failure waits before it is news: a crash AI
/// Juggler restarts (its decision comes right after the failure, its
/// start after a 2 s backoff) is told once, as the restart.
pub const FAILED_HOLD_MS: i64 = 10_000;

impl Kind {
    /// The kind a session status enters, if any (`SessionStatus::as_str`).
    #[must_use]
    pub fn of_status(status: &str) -> Option<Self> {
        match status {
            "waiting_user" => Some(Self::Waiting),
            "stuck" => Some(Self::Stuck),
            "quota_blocked" => Some(Self::Limit),
            "finished" => Some(Self::Finished),
            "failed" => Some(Self::Failed),
            _ => None,
        }
    }

    /// Every kind, for [`Kind::of_need`].
    pub const ALL: [Self; 12] = [
        Self::Waiting,
        Self::Stuck,
        Self::Limit,
        Self::Finished,
        Self::MacTight,
        Self::LeftBehind,
        Self::Quota,
        Self::Crashed,
        Self::Reset,
        Self::Watch,
        Self::Digest,
        Self::Failed,
    ];

    /// The notification model's kind for this one (Mute this kind; the
    /// attention table's kind, `centre::attention_level`).
    #[must_use]
    pub const fn model(self) -> &'static str {
        match self {
            Self::Waiting => "asks",
            Self::Stuck => "stuck",
            Self::Limit => "limit",
            Self::Finished => "finished",
            Self::MacTight => "room",
            Self::LeftBehind => "leftovers",
            Self::Quota => "quota",
            Self::Crashed => "restarted",
            Self::Reset => "reset",
            Self::Watch => "watch",
            Self::Digest => "digest",
            Self::Failed => "failed",
        }
    }

    /// AJ-E3615: something that happened and asks nothing of the user,
    /// told as a note; the other kinds are needs, levelled by the
    /// attention table (`centre::attention_level`).
    #[must_use]
    pub const fn happened(self) -> bool {
        matches!(
            self,
            Self::Finished
                | Self::LeftBehind
                | Self::Crashed
                | Self::Reset
                | Self::Watch
                | Self::Digest
        )
    }

    /// AJ-E3615: the notification kind a need of the model's `kind` is
    /// told as, if any (its switch in Settings › Notifications): the
    /// inverse of [`Kind::model`], so the two never drift.
    #[must_use]
    pub fn of_need(kind: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|one| one.model() == kind)
    }

    /// How soon the same kind may come again for the same thing after it
    /// was shown and left: a session flickering between working and
    /// waiting asks once, and This Mac's room as often as its own alerts.
    const fn rearm_ms(self) -> i64 {
        match self {
            Self::MacTight | Self::Quota => 30 * 60_000,
            _ => 5 * 60_000,
        }
    }
}

/// What a click opens.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub enum Target {
    /// A session, by id.
    Session(String),
    /// The This Mac page.
    ThisMac,
    /// AJ-E2501: an account, by id.
    Account(String),
    /// AJ-E3817: the notification centre (a watch on a pool, a project or
    /// every session: its notice there opens the thing).
    Centre,
    /// AJ-E3712: Home's feed, at the newest digest.
    Feed,
}

/// One notification due now.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Due {
    /// What it says.
    pub kind: Kind,
    /// What a click opens.
    pub target: Target,
    /// Quiet hours held it: it comes with everything else they held, as
    /// one notification (ADR-0036 §1.7).
    pub held: bool,
}

/// What the user allows at this moment.
pub struct Gate<'a> {
    /// The kinds turned on in Settings › Notifications.
    pub allowed: &'a dyn Fn(Kind) -> bool,
    /// Inside the quiet hours (an unknown hour counts as quiet, as the
    /// digest does).
    pub quiet: bool,
    /// AI Juggler's window is in front: the user sees it there.
    pub in_front: bool,
    /// The session's account is left out of the digest and notifications.
    pub muted: &'a dyn Fn(&Target) -> bool,
    /// AJ-E2904: a wait is told once it has lasted this long (0: at once).
    pub wait_after_ms: i64,
}

#[derive(Default)]
struct Track {
    /// The kind the target is in now (`None`: nothing to tell).
    now: Option<Kind>,
    /// Not yet shown for the current state (held through quiet hours).
    pending: bool,
    /// Quiet hours held the current state.
    held: bool,
    /// When it entered the current state.
    since_ms: i64,
    /// When each kind was last shown.
    shown_ms: HashMap<Kind, i64>,
}

/// Every target's state and what has been shown.
#[derive(Default)]
pub struct Engine {
    tracks: HashMap<Target, Track>,
}

impl Engine {
    /// The target's state now: `Some(kind)` for a state worth telling,
    /// `None` for any other. Each entry into a state can be told once.
    pub fn observe(&mut self, target: Target, kind: Option<Kind>, now_ms: i64) {
        let track = self.tracks.entry(target).or_default();
        if track.now == kind {
            return;
        }
        track.now = kind;
        track.since_ms = now_ms;
        track.held = false;
        track.pending = kind.is_some_and(|kind| {
            track
                .shown_ms
                .get(&kind)
                .is_none_or(|at| now_ms - at >= kind.rearm_ms())
        });
    }

    /// The notifications to show now. A state the user doesn't want told
    /// (its kind off, its account left out, AI Juggler in front) is
    /// dropped; quiet hours hold it until they end, if it still holds.
    pub fn due(&mut self, gate: &Gate<'_>, now_ms: i64) -> Vec<Due> {
        let mut due = Vec::new();
        for (target, track) in &mut self.tracks {
            let Some(kind) = track.now.filter(|_| track.pending) else {
                continue;
            };
            // AJ-E2904: a short wait isn't news yet (Needs you shows it).
            if kind == Kind::Waiting && now_ms - track.since_ms < gate.wait_after_ms {
                continue;
            }
            // AJ-E3615: a failure waits a moment: a restart takes its place.
            if kind == Kind::Failed && now_ms - track.since_ms < FAILED_HOLD_MS {
                continue;
            }
            if !(gate.allowed)(kind) || gate.in_front || (gate.muted)(target) {
                track.pending = false;
                continue;
            }
            if gate.quiet {
                track.held = true;
                continue;
            }
            track.pending = false;
            track.shown_ms.insert(kind, now_ms);
            due.push(Due {
                kind,
                target: target.clone(),
                held: std::mem::take(&mut track.held),
            });
        }
        // Gone quiet long enough that nothing would hold it back: forgotten.
        self.tracks.retain(|_, track| {
            track.now.is_some()
                || track
                    .shown_ms
                    .iter()
                    .any(|(kind, at)| now_ms - at < kind.rearm_ms())
        });
        due.sort_by(|a, b| a.target.cmp(&b.target));
        due
    }

    /// Whether anything waits to be shown (quiet hours, or not yet asked).
    #[must_use]
    pub fn pending(&self) -> bool {
        self.tracks.values().any(|track| track.pending)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: i64 = 60_000;

    fn open(_: Kind) -> bool {
        true
    }
    fn nobody(_: &Target) -> bool {
        false
    }
    fn gate() -> Gate<'static> {
        Gate {
            allowed: &open,
            quiet: false,
            in_front: false,
            muted: &nobody,
            wait_after_ms: 0,
        }
    }

    #[test]
    fn a_wait_is_told_once_it_has_lasted_the_users_threshold() {
        let mut engine = Engine::default();
        let five = Gate {
            wait_after_ms: 5 * MIN,
            ..gate()
        };
        engine.observe(s("a"), Some(Kind::Waiting), 0);
        assert!(engine.due(&five, 4 * MIN).is_empty(), "under five minutes");
        assert!(engine.pending(), "still to tell");
        assert_eq!(engine.due(&five, 5 * MIN).len(), 1, "once it has lasted");
        assert!(
            engine.due(&five, 9 * MIN).is_empty(),
            "once per waiting spell"
        );
        // A short wait that ends first is never told.
        engine.observe(s("b"), Some(Kind::Waiting), 10 * MIN);
        engine.observe(s("b"), None, 12 * MIN);
        assert!(engine.due(&five, 20 * MIN).is_empty());
        // Other kinds come at once.
        engine.observe(s("c"), Some(Kind::Stuck), 20 * MIN);
        assert_eq!(engine.due(&five, 20 * MIN).len(), 1);
    }
    fn s(id: &str) -> Target {
        Target::Session(id.into())
    }

    #[test]
    fn each_state_is_told_once() {
        let mut engine = Engine::default();
        engine.observe(s("a"), Some(Kind::Waiting), 0);
        assert_eq!(engine.due(&gate(), 0).len(), 1);
        // Still waiting: nothing more.
        engine.observe(s("a"), Some(Kind::Waiting), MIN);
        assert!(engine.due(&gate(), MIN).is_empty());
        // A different state is its own news.
        engine.observe(s("a"), Some(Kind::Finished), 2 * MIN);
        assert_eq!(
            engine.due(&gate(), 2 * MIN),
            vec![Due {
                kind: Kind::Finished,
                target: s("a"),
                held: false,
            }]
        );
    }

    #[test]
    fn a_session_flickering_back_to_waiting_asks_once_in_five_minutes() {
        let mut engine = Engine::default();
        engine.observe(s("a"), Some(Kind::Waiting), 0);
        assert_eq!(engine.due(&gate(), 0).len(), 1);
        engine.observe(s("a"), None, MIN);
        engine.observe(s("a"), Some(Kind::Waiting), 2 * MIN);
        assert!(engine.due(&gate(), 2 * MIN).is_empty());
        engine.observe(s("a"), None, 3 * MIN);
        engine.observe(s("a"), Some(Kind::Waiting), 6 * MIN);
        assert_eq!(engine.due(&gate(), 6 * MIN).len(), 1);
    }

    #[test]
    fn quiet_hours_hold_it_and_it_comes_after_if_it_still_holds() {
        let mut engine = Engine::default();
        let quiet = Gate {
            quiet: true,
            ..gate()
        };
        engine.observe(s("a"), Some(Kind::Waiting), 0);
        engine.observe(s("b"), Some(Kind::Stuck), 0);
        assert!(engine.due(&quiet, 0).is_empty());
        assert!(engine.due(&quiet, MIN).is_empty());
        // b got going again during the night: only a is still news.
        engine.observe(s("b"), None, 2 * MIN);
        assert_eq!(
            engine.due(&gate(), 3 * MIN),
            vec![Due {
                kind: Kind::Waiting,
                target: s("a"),
                held: true,
            }],
            "released, marked held (it comes with the rest as one)"
        );
        assert!(engine.due(&gate(), 4 * MIN).is_empty());
    }

    #[test]
    fn a_kind_turned_off_an_account_left_out_or_the_app_in_front_drops_it() {
        let mut engine = Engine::default();
        let no_finished = |kind: Kind| kind != Kind::Finished;
        let off = Gate {
            allowed: &no_finished,
            ..gate()
        };
        engine.observe(s("a"), Some(Kind::Finished), 0);
        assert!(engine.due(&off, 0).is_empty());
        // Turned on later: that finish isn't told late.
        assert!(engine.due(&gate(), MIN).is_empty());

        let left_out = |target: &Target| *target == s("b");
        let muted = Gate {
            muted: &left_out,
            ..gate()
        };
        engine.observe(s("b"), Some(Kind::Waiting), 0);
        engine.observe(s("c"), Some(Kind::Waiting), 0);
        assert_eq!(
            engine.due(&muted, 0),
            vec![Due {
                kind: Kind::Waiting,
                target: s("c"),
                held: false,
            }]
        );

        let front = Gate {
            in_front: true,
            ..gate()
        };
        engine.observe(s("d"), Some(Kind::Limit), 0);
        assert!(engine.due(&front, 0).is_empty());
        assert!(engine.due(&gate(), MIN).is_empty());
    }

    #[test]
    fn this_mac_is_told_again_only_after_half_an_hour() {
        let mut engine = Engine::default();
        engine.observe(Target::ThisMac, Some(Kind::MacTight), 0);
        assert_eq!(engine.due(&gate(), 0).len(), 1);
        engine.observe(Target::ThisMac, None, 5 * MIN);
        engine.observe(Target::ThisMac, Some(Kind::MacTight), 10 * MIN);
        assert!(engine.due(&gate(), 10 * MIN).is_empty());
        engine.observe(Target::ThisMac, None, 20 * MIN);
        engine.observe(Target::ThisMac, Some(Kind::MacTight), 31 * MIN);
        assert_eq!(engine.due(&gate(), 31 * MIN).len(), 1);
    }

    /// AJ-E3615: a failure is held a moment; one AI Juggler restarts in
    /// that moment (the engine told it's over) is never told as one.
    #[test]
    fn a_failure_waits_a_moment_and_a_restart_in_it_takes_its_place() {
        let mut engine = Engine::default();
        engine.observe(s("a"), Some(Kind::Failed), 0);
        assert!(engine.due(&gate(), 0).is_empty(), "held at first");
        assert!(engine.pending(), "still to tell");
        assert!(engine.due(&gate(), FAILED_HOLD_MS - 1).is_empty());
        assert_eq!(engine.due(&gate(), FAILED_HOLD_MS).len(), 1, "then told");
        // Restarted inside the moment: never told.
        engine.observe(s("b"), Some(Kind::Failed), 0);
        engine.observe(s("b"), None, 2_000);
        assert!(engine.due(&gate(), 2 * FAILED_HOLD_MS).is_empty());
        assert!(!engine.pending());
    }

    #[test]
    fn every_kind_is_its_models_kind_and_back() {
        for kind in Kind::ALL {
            assert_eq!(Kind::of_need(kind.model()), Some(kind), "{kind:?}");
        }
        assert_eq!(Kind::of_need("signin"), None, "no switch tells a sign-in");
    }

    #[test]
    fn only_the_five_session_states_are_news() {
        for (status, kind) in [
            ("waiting_user", Some(Kind::Waiting)),
            ("stuck", Some(Kind::Stuck)),
            ("quota_blocked", Some(Kind::Limit)),
            ("finished", Some(Kind::Finished)),
            ("failed", Some(Kind::Failed)),
            ("running", None),
            ("stopped", None),
            ("handed_over", None),
        ] {
            assert_eq!(Kind::of_status(status), kind, "{status}");
        }
    }
}

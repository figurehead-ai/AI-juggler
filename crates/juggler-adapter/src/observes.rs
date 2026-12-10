//! ADR-0036 §2.2 (D-127, D-128): what AI Juggler can observe of a tool's
//! sessions, so a watch condition an App can't report is never offered for
//! it. Each adapter's [`crate::ToolSpec::observes`] declares its set, per
//! kind of App (a command-line session AI Juggler runs sees far more than a
//! desktop app's window); [`ToolObserves::backed_by`] is what its
//! [`Capabilities`] can back, and the adapters' conformance test holds
//! every declaration inside it. A tool may declare less (narrowed for a
//! version that misbehaves, D-128), never more.

use crate::Capabilities;
use crate::spec::ToolKind;

/// The kinds of observation a session's events can carry (ADR-0036
/// §2.3's bus). A watch condition names the ones it can be met from.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Observes(u32);

bitflags::bitflags! {
    impl Observes: u32 {
        /// A turn's exact end and its outcome (the tool's protocol or its
        /// state reports); for a desktop app whose conversations are
        /// transcripts the adapter reads ([`Capabilities::APP_TRANSCRIPTS`]),
        /// each turn's end as its transcript records it, read after the
        /// fact (AJ-E3705); for a tool that keeps its conversations in a
        /// store whose turns the adapter reads
        /// ([`Capabilities::STORED_TURNS`]), each turn's end as the store
        /// records it (AJ-E3705 Part C).
        const TURN_ENDS = 1 << 0;
        /// A question or an approval the session asks, and its answer.
        const ASKS = 1 << 1;
        /// The session's state: working, finished, failed, stuck.
        const STATES = 1 << 2;
        /// Sessions starting and ending.
        const LIFECYCLE = 1 << 3;
        /// A session reaching a usage limit.
        const LIMIT_HITS = 1 << 4;
        /// The account's room: its share left, and its resets.
        const RUNWAY = 1 << 5;
        /// Processes a session left running when it ended.
        const PROCESSES = 1 << 6;
        /// A crashed session or app started again by keep alive.
        const RESTARTS = 1 << 7;
        /// AI Juggler's own: a pool's messages.
        const POOL_MESSAGES = 1 << 8;
        /// AI Juggler's own: a task moving between states.
        const TASK_EVENTS = 1 << 9;
        /// AI Juggler's own, once the git journal exists (AJ-E3706): a
        /// commit landing in a project.
        const COMMITS = 1 << 10;
    }
}

impl Observes {
    /// What AI Juggler observes itself, whatever the tool: its own pools'
    /// messages and its tasks' moves. No adapter declares these. The git
    /// journal (AJ-E3706) adds [`Self::COMMITS`] here when it lands; until
    /// then no condition on commits is offered (D-127).
    pub const AI_JUGGLER_OWN: Self = Self::POOL_MESSAGES.union(Self::TASK_EVENTS);

    /// What AI Juggler sees of any command-line session it runs, whatever
    /// the tool: its state from the terminal (working, waiting on a
    /// prompt, stuck, finished or failed on exit), its start and end, the
    /// processes it leaves, and keep alive's restarts.
    pub const TERMINAL: Self = Self::STATES
        .union(Self::ASKS)
        .union(Self::LIFECYCLE)
        .union(Self::PROCESSES)
        .union(Self::RESTARTS);

    /// A command-line session whose own stream also says each turn's end
    /// and a usage limit reached.
    pub const TERMINAL_TURNS: Self = Self::TERMINAL
        .union(Self::TURN_ENDS)
        .union(Self::LIMIT_HITS);

    /// A command-line session whose tool reports a usage limit reached and
    /// the account's room, though not each turn's end.
    pub const TERMINAL_LIMITS: Self = Self::TERMINAL.union(Self::LIMIT_HITS).union(Self::RUNWAY);

    /// 0.5.2 G45: what AI Juggler sees of a conversation-index session (one
    /// in a terminal of the user's, or in a desktop app), from
    /// the conversation index's live look ([`ToolObserves::seen_by`]): its
    /// state (working, idle, asking), so a turn's end (working, then idle),
    /// its process starting and ending, and the processes it leaves running
    /// once it closed (its sightings). Never a restart: keep alive restarts
    /// an App, not one of its sessions.
    pub const SEEN: Self = Self::STATES
        .union(Self::ASKS)
        .union(Self::TURN_ENDS)
        .union(Self::LIFECYCLE)
        .union(Self::PROCESSES);
}

/// A tool's declared observations, per kind of App.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ToolObserves {
    /// Its command-line sessions.
    pub cli: Observes,
    /// Its desktop app's sessions.
    pub desktop: Observes,
}

impl ToolObserves {
    /// Nothing claimed.
    pub const NONE: Self = Self {
        cli: Observes::empty(),
        desktop: Observes::empty(),
    };

    /// Its command-line sessions observe `cli`; its desktop app nothing.
    #[must_use]
    pub const fn cli(cli: Observes) -> Self {
        Self {
            cli,
            desktop: Observes::empty(),
        }
    }

    /// Its desktop app's sessions observe `desktop`; its command line
    /// nothing.
    #[must_use]
    pub const fn desktop(desktop: Observes) -> Self {
        Self {
            cli: Observes::empty(),
            desktop,
        }
    }

    /// The set for an App of `kind`.
    #[must_use]
    pub const fn for_kind(&self, kind: ToolKind) -> Observes {
        match kind {
            ToolKind::Cli => self.cli,
            ToolKind::Desktop => self.desktop,
        }
    }

    /// The most a tool with these capabilities and kinds can declare:
    ///
    /// - a command-line session: [`Observes::TERMINAL`]; turn ends with
    ///   the tool's protocol or state reports, or a store whose turns the
    ///   adapter reads ([`Capabilities::STORED_TURNS`], AJ-E3705 Part C); limit hits with a
    ///   limit reader, a quota feed or the protocol (its rate-limit
    ///   errors); the account's room with a quota feed, reported windows
    ///   or plan caps;
    /// - a desktop app's session: keep alive's restarts, and the
    ///   account's room as above; each turn's end when its conversations
    ///   are transcripts the adapter reads
    ///   ([`Capabilities::APP_TRANSCRIPTS`], AJ-E3705). Its live states
    ///   (working, asking) are the conversation index's look, not a
    ///   declaration here.
    #[must_use]
    pub fn backed_by(caps: Capabilities, kinds: &[ToolKind]) -> Self {
        let exact = caps.intersects(Capabilities::PROTOCOL_SERVER | Capabilities::STATE_REPORTS);
        let limits = caps.intersects(
            Capabilities::LIMIT_HITS
                | Capabilities::USAGE_QUOTA_FEED
                | Capabilities::PROTOCOL_SERVER,
        );
        let runway = caps.intersects(
            Capabilities::USAGE_QUOTA_FEED
                | Capabilities::LIMIT_WINDOWS_REPORTED
                | Capabilities::LIMITS_FROM_PLAN_CAPS,
        );
        let mut room = Observes::empty();
        room.set(Observes::RUNWAY, runway);
        // AJ-E3705 Part C: a store whose turns the adapter reads holds
        // each turn's end, whichever kind of App wrote it.
        let stored = caps.contains(Capabilities::STORED_TURNS);
        let mut cli = Observes::TERMINAL | room;
        cli.set(Observes::TURN_ENDS, exact || stored);
        cli.set(Observes::LIMIT_HITS, limits);
        let mut desktop =
            if kinds.contains(&ToolKind::Desktop) || caps.contains(Capabilities::DESKTOP_APP) {
                Observes::RESTARTS | room
            } else {
                Observes::empty()
            };
        desktop.set(
            Observes::TURN_ENDS,
            caps.contains(Capabilities::APP_TRANSCRIPTS) || (stored && !desktop.is_empty()),
        );
        // A desktop app's session whose transcript the adapter reads a
        // limit stop from (the tool's own record of it).
        desktop.set(
            Observes::LIMIT_HITS,
            caps.contains(Capabilities::LIMIT_HITS) && !desktop.is_empty(),
        );
        Self {
            cli: if kinds.contains(&ToolKind::Cli) {
                cli
            } else {
                Observes::empty()
            },
            desktop,
        }
    }

    /// 0.5.2 G45: what a tool's conversation-index sessions report,
    /// desktop or command line alike ([`Observes::SEEN`]): only a tool
    /// whose records say which process holds a session open
    /// ([`Capabilities::SESSION_PROCESS_RECORDED`]) is seen open, and so
    /// in a state, at all; for any other, nothing. A turn that ends at a
    /// usage limit is told where the adapter reads the tool's own record
    /// of the stop ([`Capabilities::LIMIT_HITS`]).
    #[must_use]
    pub const fn seen_by(caps: Capabilities) -> Observes {
        if !caps.contains(Capabilities::SESSION_PROCESS_RECORDED) {
            return Observes::empty();
        }
        if caps.contains(Capabilities::LIMIT_HITS) {
            Observes::SEEN.union(Observes::LIMIT_HITS)
        } else {
            Observes::SEEN
        }
    }

    /// Every kind's set lies inside `other`'s.
    #[must_use]
    pub fn within(&self, other: &Self) -> bool {
        other.cli.contains(self.cli) && other.desktop.contains(self.desktop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_terminal_tool_with_no_protocol_has_no_exact_turn_ends() {
        let plain = ToolObserves::backed_by(Capabilities::RESUME, &[ToolKind::Cli]);
        assert_eq!(plain.cli, Observes::TERMINAL);
        assert!(plain.desktop.is_empty());
        let driven = ToolObserves::backed_by(Capabilities::PROTOCOL_SERVER, &[ToolKind::Cli]);
        assert!(
            driven
                .cli
                .contains(Observes::TURN_ENDS | Observes::LIMIT_HITS)
        );
        assert!(!driven.cli.contains(Observes::RUNWAY));
    }

    #[test]
    fn a_desktop_app_sees_restarts_and_its_accounts_room_only() {
        let app = ToolObserves::backed_by(
            Capabilities::DESKTOP_APP | Capabilities::USAGE_QUOTA_FEED,
            &[ToolKind::Desktop],
        );
        assert_eq!(app.desktop, Observes::RESTARTS | Observes::RUNWAY);
        assert!(app.cli.is_empty());
    }

    #[test]
    fn a_desktop_app_sees_turn_ends_only_when_its_conversations_are_transcripts_read() {
        let app = ToolObserves::backed_by(
            Capabilities::DESKTOP_APP | Capabilities::APP_TRANSCRIPTS,
            &[ToolKind::Desktop],
        );
        assert_eq!(app.desktop, Observes::RESTARTS | Observes::TURN_ENDS);
        // A tool with no desktop kind of its own whose app writes the same
        // transcripts (the Codex app's rollouts): its turn ends only.
        let rollouts = ToolObserves::backed_by(Capabilities::APP_TRANSCRIPTS, &[ToolKind::Cli]);
        assert_eq!(rollouts.desktop, Observes::TURN_ENDS);
        let plain = ToolObserves::backed_by(Capabilities::DESKTOP_APP, &[ToolKind::Desktop]);
        assert!(!plain.desktop.contains(Observes::TURN_ENDS));
    }

    #[test]
    fn a_store_whose_turns_are_read_backs_turn_ends_for_its_kinds_only() {
        let store = ToolObserves::backed_by(Capabilities::STORED_TURNS, &[ToolKind::Cli]);
        assert!(store.cli.contains(Observes::TURN_ENDS));
        assert!(!store.cli.contains(Observes::LIMIT_HITS));
        assert!(store.desktop.is_empty(), "no desktop kind: nothing there");
        let app = ToolObserves::backed_by(
            Capabilities::STORED_TURNS | Capabilities::DESKTOP_APP,
            &[ToolKind::Desktop],
        );
        assert!(app.desktop.contains(Observes::TURN_ENDS));
        let plain = ToolObserves::backed_by(Capabilities::RESUME, &[ToolKind::Cli]);
        assert!(!plain.cli.contains(Observes::TURN_ENDS));
    }

    #[test]
    fn a_session_in_the_users_own_app_is_seen_only_where_its_process_is_recorded() {
        let seen = ToolObserves::seen_by(Capabilities::SESSION_PROCESS_RECORDED);
        assert!(seen.contains(
            Observes::STATES | Observes::TURN_ENDS | Observes::LIFECYCLE | Observes::PROCESSES
        ));
        assert!(!seen.intersects(Observes::RESTARTS | Observes::LIMIT_HITS));
        // Its limit stops where the adapter reads them.
        let limits = ToolObserves::seen_by(
            Capabilities::SESSION_PROCESS_RECORDED | Capabilities::LIMIT_HITS,
        );
        assert!(limits.contains(Observes::LIMIT_HITS | Observes::PROCESSES));
        assert!(ToolObserves::seen_by(Capabilities::RESUME).is_empty());
        assert!(ToolObserves::seen_by(Capabilities::LIMIT_HITS).is_empty());
    }

    #[test]
    fn a_desktop_app_backs_limit_hits_only_with_a_limit_reader() {
        let app = ToolObserves::backed_by(
            Capabilities::DESKTOP_APP | Capabilities::LIMIT_HITS,
            &[ToolKind::Desktop],
        );
        assert!(app.desktop.contains(Observes::LIMIT_HITS));
        let cli_only = ToolObserves::backed_by(Capabilities::LIMIT_HITS, &[ToolKind::Cli]);
        assert!(!cli_only.desktop.contains(Observes::LIMIT_HITS));
    }

    #[test]
    fn no_tool_declares_what_ai_juggler_observes_itself() {
        let all = ToolObserves::backed_by(Capabilities::all(), &[ToolKind::Cli, ToolKind::Desktop]);
        assert!(
            !all.cli
                .intersects(Observes::AI_JUGGLER_OWN | Observes::COMMITS)
        );
        assert!(
            !all.desktop
                .intersects(Observes::AI_JUGGLER_OWN | Observes::COMMITS)
        );
    }
}

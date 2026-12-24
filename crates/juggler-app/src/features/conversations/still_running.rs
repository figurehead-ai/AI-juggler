//! 0.5.16: what a session started that still runs in the background, and
//! the one decision of its state from that (the maintainer: a session read
//! Idle on the rail while its own watcher was still running).
//!
//! **The evidence** is the live processes under the session's own process
//! ([`read`]), over the process table the app already reads (no loop of its
//! own, ADR-0033 §7). A process counts only when the session's tool says it
//! is a command its agent ran ([`juggler_adapter::ToolLive::runs_command`]),
//! so an MCP server, a hook, a status call (they can live for half an hour)
//! and the tool's other helpers never do. The tools' transcripts write down
//! what started, but not that it ended when the tool itself is gone, and
//! the start scrolls out of the tail that is read; a live process says both.
//! So a dead process, or a record nobody closed, is never work.
//!
//! Its own subagents are the exception ([`add_subagents`]): they run inside
//! the tool's process, so no process says them. They are the ones the
//! rail's count has running (`subagents::count`), from the tool's records
//! of a session that is open. The sessions it started aren't its own work:
//! each has a state of its own.
//!
//! **What isn't work:**
//! - keeping the Mac awake (`caffeinate`) alone: nothing;
//! - a server (a dev server, a database, a file watcher's daemon, or
//!   anything answering on a port picked for it): it runs until it's
//!   stopped, so it never says the session isn't done;
//! - a command on for more than [`LEFT_ON_AFTER`], or a subagent that did
//!   nothing for that long: whatever it is, days of "working" would be
//!   wrong (a subagent whose end was never recorded would say so for ever).
//!   All are said beside Idle ("server running"), never hidden.
//!
//! **The decision** ([`decide`]): asks you, then a turn running, then done
//! and not looked at (what still runs is said beside it), then
//! [`State::Background`], then idle. A session whose turn nobody
//! knows reads the same ([`LiveEntry::word`]), and no turn is told ended. Rows, Needs you, search, the Floor, Processes, watches,
//! reports, Bot and keep-awake read the state and the words made here.

use std::collections::{HashMap, HashSet};

use juggler_adapter::HarnessAdapter;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::live::Live;
use super::procs::{Proc, Table};
use super::scan::{LiveEntry, State};
use crate::features::processes::roles::{program_name, stands};
use crate::state::AppState;

/// How long a command counts as work. A night's build or test run is
/// done by then; what still runs was left on. A subagent's is counted from
/// its last activity ([`left_on`]).
pub const LEFT_ON_AFTER: std::time::Duration = std::time::Duration::from_hours(12);

/// The state word of a session at work in the background.
pub const WORD: &str = "working_background";

/// What still runs of what a session started.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct StillRunning {
    /// Commands at work.
    pub commands: u32,
    /// Servers.
    pub servers: u32,
    /// Commands on for more than [`LEFT_ON_AFTER`].
    pub left_on: u32,
    /// Its own subagents at work (never the sessions it started: each of
    /// those has a state of its own).
    pub subagents: u32,
    /// Subagents its records never saw end, and that did nothing for
    /// [`LEFT_ON_AFTER`].
    pub subagents_left: u32,
}

/// What still runs of what a session started, in the words every surface
/// shows: the UI words nothing itself.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct StillRunningInfo {
    /// Something of it is at work: the session works in the background
    /// whenever no turn runs. `false`: only what was left on (a server).
    pub at_work: bool,
    /// Its own subagents at work.
    pub subagents: u32,
    /// Commands at work.
    pub commands: u32,
    /// Servers, and commands and subagents on for so long that they read
    /// as left on.
    pub servers: u32,
    /// A few words, beside a state on a narrow row ("1 running", "server
    /// on"); `null`: nothing to say there (only the note and the hint do).
    pub short: Option<String>,
    /// Beside a state ("1 command still running", "server running").
    pub note: String,
    /// The whole of it, for a tooltip ("It finished its reply, and 1
    /// command it started is still running.").
    pub hint: String,
}

fn counted(count: u32, one: &str, many: &str) -> String {
    if count == 1 {
        format!("1 {one}")
    } else {
        format!("{count} {many}")
    }
}

/// "3 subagents and 1 command", and how many that is.
fn both(subagents: u32, commands: u32) -> (String, u32) {
    let said: Vec<String> = [
        (subagents > 0).then(|| counted(subagents, "subagent", "subagents")),
        (commands > 0).then(|| counted(commands, "command", "commands")),
    ]
    .into_iter()
    .flatten()
    .collect();
    (said.join(" and "), subagents + commands)
}

impl StillRunning {
    /// Whether something of it is at work.
    #[must_use]
    pub const fn at_work(self) -> bool {
        self.commands + self.subagents > 0
    }

    /// Both, for a session open in two places.
    #[must_use]
    pub const fn and(self, other: Self) -> Self {
        Self {
            commands: self.commands + other.commands,
            servers: self.servers + other.servers,
            left_on: self.left_on + other.left_on,
            subagents: self.subagents + other.subagents,
            subagents_left: self.subagents_left + other.subagents_left,
        }
    }

    /// Its words; `None` when nothing still runs. What was left on is said
    /// after what works and what serves, and never on a narrow row: it is
    /// no reason to look.
    #[must_use]
    pub fn info(self) -> Option<StillRunningInfo> {
        let mut notes: Vec<String> = Vec::new();
        let mut hint = vec!["It finished its reply.".to_owned()];
        let mut short = None;
        if self.at_work() {
            let (what, count) = both(self.subagents, self.commands);
            let are = if count == 1 { "is" } else { "are" };
            short = Some(format!("{count} running"));
            notes.push(format!("{what} still running"));
            hint = vec![format!(
                "It finished its reply, and {what} it started {are} still running."
            )];
        } else if self.servers == 1 {
            short = Some("server on".to_owned());
            notes.push("server running".to_owned());
            hint.push("A server it started is still running.".to_owned());
        } else if self.servers > 0 {
            short = Some(format!("{} servers on", self.servers));
            notes.push(format!("{} servers running", self.servers));
            hint.push(format!(
                "{} servers it started are still running.",
                self.servers
            ));
        }
        let (left, count) = both(self.subagents_left, self.left_on);
        if count > 0 {
            notes.push(format!("{left} left running"));
        }
        for (count, one, many, said) in [
            (
                self.subagents_left,
                "subagent",
                "subagents",
                "shown no activity",
            ),
            (self.left_on, "command", "commands", "been running"),
        ] {
            if count > 0 {
                let what = counted(count, one, many);
                let has = if count == 1 { "has" } else { "have" };
                hint.push(format!(
                    "{what} it started {has} {said} for more than 12 hours."
                ));
            }
        }
        (!notes.is_empty()).then(|| StillRunningInfo {
            at_work: self.at_work(),
            subagents: self.subagents,
            commands: self.commands,
            servers: self.servers + self.left_on + self.subagents_left,
            short,
            note: notes.join(", "),
            hint: hint.join(" "),
        })
    }
}

/// Whether a subagent its tool's records have running was left on: nothing
/// it did in the last [`LEFT_ON_AFTER`] (`seen_ms`, when it was last seen
/// at work: its last activity, else its start). It is no work anywhere: the
/// session's state, the count beside its icon, and the tree of who works
/// for it all ask this. One with neither time on record is what its
/// records say it is.
#[must_use]
pub fn left_on(seen_ms: Option<i64>, now_ms: i64) -> bool {
    seen_ms
        .and_then(|seen| u64::try_from(now_ms.saturating_sub(seen)).ok())
        .is_some_and(|quiet| u128::from(quiet) > LEFT_ON_AFTER.as_millis())
}

/// The program a process runs, by its executable or its first argument.
fn program(process: &Proc) -> &str {
    process
        .exe
        .as_deref()
        .and_then(std::path::Path::file_name)
        .and_then(std::ffi::OsStr::to_str)
        .or_else(|| process.args.first().map(|first| program_name(first)))
        .unwrap_or_default()
        .trim_start_matches('-')
}

/// A shell: what wraps a command, never the command itself.
fn is_shell(process: &Proc) -> bool {
    matches!(
        program(process),
        "sh" | "bash" | "zsh" | "fish" | "dash" | "sandbox-exec"
    )
}

/// What one command turned out to be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// Only keeps the Mac awake.
    Nothing,
    Server,
    LeftOn,
    Work,
}

/// Whether everything under `at` (itself included) is a server's: each of
/// its last processes is a server, or was started by one. A test run that
/// starts a server of its own has other work beside it.
fn all_served<T: std::hash::BuildHasher>(
    table: &Table,
    children: &HashMap<u32, Vec<u32>>,
    listening: &HashSet<u32, T>,
    at: u32,
    depth: u8,
) -> bool {
    let Some(process) = table.get(&at) else {
        return false;
    };
    if !is_shell(process) && (listening.contains(&at) || stands(program(process), &process.args)) {
        return true;
    }
    match children.get(&at) {
        Some(below) if !below.is_empty() && depth < 32 => below
            .iter()
            .all(|child| all_served(table, children, listening, *child, depth + 1)),
        _ => false,
    }
}

/// `at` and everything under it, at most 512 processes.
fn tree(children: &HashMap<u32, Vec<u32>>, at: u32) -> Vec<u32> {
    let mut out = vec![at];
    let mut next = 0;
    while next < out.len() && out.len() < 512 {
        if let Some(below) = children.get(&out[next]) {
            for child in below {
                if !out.contains(child) {
                    out.push(*child);
                }
            }
        }
        next += 1;
    }
    out
}

fn kind_of<T: std::hash::BuildHasher>(
    table: &Table,
    children: &HashMap<u32, Vec<u32>>,
    listening: &HashSet<u32, T>,
    at: u32,
    now_secs: i64,
) -> Kind {
    let mut ran = tree(children, at)
        .into_iter()
        .filter_map(|pid| table.get(&pid))
        .filter(|process| !is_shell(process))
        .peekable();
    if ran.peek().is_some() && ran.all(|process| program(process) == "caffeinate") {
        return Kind::Nothing;
    }
    if all_served(table, children, listening, at, 0) {
        return Kind::Server;
    }
    let left_on = table
        .get(&at)
        .and_then(|process| process.start)
        .is_some_and(|start| {
            u64::try_from(now_secs.saturating_sub(start))
                .is_ok_and(|age| age > LEFT_ON_AFTER.as_secs())
        });
    if left_on { Kind::LeftOn } else { Kind::Work }
}

/// What still runs of what the session on process `root` started, in
/// `table` (its processes, at least those under `root`). `listening`: the
/// processes answering on a port picked for them. A tool's launcher and the
/// tool it runs are one session, so a command under either is its own; a
/// process in `others` is another session's, and so is all under it.
#[must_use]
pub fn read<S: std::hash::BuildHasher, T: std::hash::BuildHasher>(
    table: &Table,
    root: u32,
    adapter: &dyn HarnessAdapter,
    others: &HashSet<u32, S>,
    listening: &HashSet<u32, T>,
    now_secs: i64,
) -> StillRunning {
    let mut children: HashMap<u32, Vec<u32>> = HashMap::new();
    for process in table.values() {
        if let Some(parent) = process.ppid.filter(|parent| *parent != process.pid) {
            children.entry(parent).or_default().push(process.pid);
        }
    }
    let mut out = StillRunning::default();
    let mut hosts = vec![root];
    let mut at = 0;
    while at < hosts.len() && hosts.len() < 16 {
        for child in children.get(&hosts[at]).into_iter().flatten() {
            let Some(process) = table.get(child) else {
                continue;
            };
            let exe = process.exe.as_deref();
            if adapter.runs_command(exe, &process.args) {
                match kind_of(table, &children, listening, *child, now_secs) {
                    Kind::Nothing => {}
                    Kind::Server => out.servers += 1,
                    Kind::LeftOn => out.left_on += 1,
                    Kind::Work => out.commands += 1,
                }
            } else if !others.contains(child)
                && !hosts.contains(child)
                && adapter.session_process(exe, &process.args).is_some()
            {
                hosts.push(*child);
            }
        }
        at += 1;
    }
    out
}

/// Adds to each session between turns its own subagents that still run, as
/// the rail's count last read them (`subagents::count`: `seen`, when each
/// was last seen at work): a tool's subagents run inside its own process,
/// so the process table never shows them. The count leaves out the ones
/// [`left_on`] too: a row's icon and its state say one thing.
pub fn add_subagents<S: std::hash::BuildHasher, T: std::hash::BuildHasher>(
    live: &mut HashMap<Live, LiveEntry, S>,
    seen: &HashMap<Live, std::sync::Arc<[Option<i64>]>, T>,
    now_ms: i64,
) {
    for (key, running) in seen {
        let Some(entry) = live.get_mut(key) else {
            continue;
        };
        for seen in running.iter() {
            if left_on(*seen, now_ms) {
                entry.still.subagents_left += 1;
            } else {
                entry.still.subagents += 1;
            }
        }
    }
}

/// The last word on each session of a look: its own subagents added
/// ([`add_subagents`]), then its state decided ([`decide`]).
pub fn settle<S: std::hash::BuildHasher>(state: &AppState, live: &mut HashMap<Live, LiveEntry, S>) {
    let seen = crate::features::subagents::count::running_seen(state);
    add_subagents(live, &seen, crate::commands::now_millis());
    decide(live);
}

/// The one decision: a session between turns, with something it started
/// still at work, works in the background. Asking, a turn running, and
/// "done, review it" stay (what still runs is said beside the last one);
/// a turn nobody knows stays unknown ([`LiveEntry::word`] says the rest).
/// After the tails' word on each (`asks::apply`).
pub fn decide<S: std::hash::BuildHasher>(live: &mut HashMap<Live, LiveEntry, S>) {
    for entry in live.values_mut() {
        if entry.state == Some(State::Working) {
            entry.still = StillRunning::default();
        } else if entry.state == Some(State::Idle) && entry.still.at_work() {
            entry.state = Some(State::Background);
        }
    }
}

/// What still runs of what the session on `account`'s conversation `id`
/// started, by the last look.
#[must_use]
pub fn of(state: &AppState, account: &str, tool: &str, id: &str) -> StillRunning {
    state
        .conversations
        .live_entry(account, tool, id)
        .map(|entry| entry.still)
        .unwrap_or_default()
}

/// The state word of a session with a record of its own: what its tool
/// reports (`reported`), and in the background once that is idle while
/// `still` is at work: the same decision as [`decide`]'s.
#[must_use]
pub fn word_of(reported: Option<String>, still: StillRunning) -> Option<String> {
    if reported.as_deref() == Some("idle") && still.at_work() {
        Some(WORD.to_owned())
    } else {
        reported
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::bot::dto::BotState;
    use crate::features::conversations::ConversationIndex;

    fn still(commands: u32, servers: u32, left_on: u32) -> StillRunning {
        StillRunning {
            commands,
            servers,
            left_on,
            ..StillRunning::default()
        }
    }

    /// What `still` says: at work or not, short, beside a state, whole.
    fn says(still: StillRunning, at_work: bool, short: &str, note: &str, hint: &str) {
        let info = still.info().unwrap();
        let said = info.short.as_deref().unwrap_or_default();
        assert_eq!(
            (info.at_work, said, &*info.note, &*info.hint),
            (at_work, short, note, hint)
        );
    }

    #[test]
    fn what_still_runs_is_said_in_plain_words() {
        assert_eq!(StillRunning::default().info(), None);
        says(
            still(1, 0, 0),
            true,
            "1 running",
            "1 command still running",
            "It finished its reply, and 1 command it started is still running.",
        );
        says(
            still(2, 1, 0),
            true,
            "2 running",
            "2 commands still running",
            "It finished its reply, and 2 commands it started are still running.",
        );
        says(
            still(0, 1, 1),
            false,
            "server on",
            "server running, 1 command left running",
            "It finished its reply. A server it started is still running. 1 command it started has been running for more than 12 hours.",
        );
        says(
            still(0, 0, 1),
            false,
            "",
            "1 command left running",
            "It finished its reply. 1 command it started has been running for more than 12 hours.",
        );
    }

    #[test]
    fn its_subagents_are_said_with_its_commands() {
        let with = |subagents, commands, subagents_left| StillRunning {
            subagents,
            subagents_left,
            ..still(commands, 0, 0)
        };
        says(
            with(3, 0, 1),
            true,
            "3 running",
            "3 subagents still running, 1 subagent left running",
            "It finished its reply, and 3 subagents it started are still running. 1 subagent it started has shown no activity for more than 12 hours.",
        );
        says(
            with(3, 1, 0),
            true,
            "4 running",
            "3 subagents and 1 command still running",
            "It finished its reply, and 3 subagents and 1 command it started are still running.",
        );
        says(
            with(1, 0, 0),
            true,
            "1 running",
            "1 subagent still running",
            "It finished its reply, and 1 subagent it started is still running.",
        );
        says(
            with(0, 0, 1),
            false,
            "",
            "1 subagent left running",
            "It finished its reply. 1 subagent it started has shown no activity for more than 12 hours.",
        );
    }

    /// The maintainer's case: the reply ended, 3 of its subagents still ran
    /// (inside the tool's own process, so no process says them) and the
    /// rail read Idle with "3" beside it.
    #[test]
    fn a_session_whose_subagents_still_run_works_in_the_background() {
        const HOUR: i64 = 60 * 60 * 1000;
        let dir = tempfile::tempdir().unwrap();
        let (state, _, now) = crate::test_support::with_own_session(dir.path(), 5_000);
        let session: Live = (
            "acct-work".into(),
            juggler_adapters::CLAUDE_CODE_ID.into(),
            "c-1".into(),
        );
        // The count's last pass, then a live look; as each tick does.
        let look = |said: State, seen: &[Option<i64>], commands: u32| {
            crate::features::subagents::count::publish_seen_for_test(&state, session.clone(), seen);
            crate::test_support::own_session_is(&state, "acct-work", said);
            let mut model = state.conversations.live_model();
            model.entries[0].still = still(commands, 0, 0);
            ConversationIndex::look_for_test(&state, model).unwrap();
            let row = crate::features::sessions::seen::outside_open(&state).remove(0);
            let note = row.still_running.as_ref().map(|still| still.note.clone());
            (row.state.clone().unwrap(), note, row.at_work())
        };
        let said = |word: &str, note: Option<&str>, at_work| {
            (word.to_owned(), note.map(str::to_owned), at_work)
        };
        let three = [Some(now - 5_000), Some(now - 4_000), Some(now - HOUR)];
        assert_eq!(
            look(State::Idle, &three, 0),
            said(WORD, Some("3 subagents still running"), true)
        );
        assert_eq!(
            look(State::Idle, &three, 1),
            said(WORD, Some("3 subagents and 1 command still running"), true)
        );
        // Asking comes first; done and not looked at says them beside it.
        assert_eq!(look(State::AsksYou, &three, 0).0, "asks_you");
        assert_eq!(
            look(State::DoneReview, &three, 0),
            said("done_review", Some("3 subagents still running"), true)
        );
        // A turn running says it all.
        assert_eq!(look(State::Working, &three, 0), said("working", None, true));
        // The last one ended: idle, by the next look alone.
        look(State::Idle, &three[..1], 0);
        assert_eq!(look(State::Idle, &[], 0), said("idle", None, false));
        // One whose end was never recorded doesn't hold it for ever; one
        // with no time on record is what its records say it is.
        assert_eq!(
            look(State::Idle, &[Some(now - 13 * HOUR)], 0),
            said("idle", Some("1 subagent left running"), false)
        );
        assert_eq!(
            look(State::Idle, &[None], 0),
            said(WORD, Some("1 subagent still running"), true)
        );
    }

    /// A session with a record of its own, by what its tool reports.
    #[test]
    fn a_reported_idle_reads_the_background_too() {
        let word = |reported: Option<&str>, commands| {
            word_of(reported.map(str::to_owned), still(commands, 1, 0))
        };
        assert_eq!(word(Some("idle"), 1).as_deref(), Some(WORD));
        assert_eq!(word(Some("idle"), 0).as_deref(), Some("idle"));
        assert_eq!(word(Some("asks_you"), 1).as_deref(), Some("asks_you"));
        assert_eq!(word(Some("working"), 1).as_deref(), Some("working"));
        assert_eq!(word(None, 1), None);
    }

    /// One decision, read by the row, the counts, keep-awake, the lost
    /// window's restart and Bot.
    #[test]
    fn every_reader_takes_the_one_decision() {
        let dir = tempfile::tempdir().unwrap();
        let (state, _, _) = crate::test_support::with_own_session(dir.path(), 5_000);
        let look = |now: State, still: StillRunning| {
            crate::test_support::own_session_is(&state, "acct-work", now);
            let mut model = state.conversations.live_model();
            model.entries[0].still = still;
            ConversationIndex::look_for_test(&state, model).unwrap();
            crate::features::sessions::seen::outside_open(&state).remove(0)
        };
        let bot = |row: &crate::features::conversations::dto::ConversationInfo| {
            crate::features::bot::world::outside_row(row, &HashMap::new(), 6_000, &mut Vec::new())
                .state
        };
        let awake = || crate::features::app::awake::counts(&state);

        let row = look(State::Idle, still(1, 0, 0));
        assert_eq!(row.state.as_deref(), Some(WORD));
        assert!(row.still_running.as_ref().unwrap().at_work && row.at_work());
        assert_eq!(bot(&row), Some(BotState::Working));
        assert_eq!(awake(), (1, 1));

        // Done stays the word; what still runs is beside it, and counts.
        let row = look(State::DoneReview, still(1, 0, 0));
        assert_eq!(row.state.as_deref(), Some("done_review"));
        assert!(row.at_work());
        assert_eq!(awake(), (1, 1));

        let row = look(State::AsksYou, still(1, 0, 0));
        assert_eq!(row.state.as_deref(), Some("asks_you"));
        assert_eq!(bot(&row), Some(BotState::AsksYou));

        // A server left on is said, and is no work.
        let row = look(State::Idle, still(0, 1, 0));
        assert_eq!(row.state.as_deref(), Some("idle"));
        assert_eq!(row.still_running.as_ref().unwrap().note, "server running");
        assert_eq!(bot(&row), Some(BotState::Idle));
        assert_eq!(awake(), (0, 1));
    }
}

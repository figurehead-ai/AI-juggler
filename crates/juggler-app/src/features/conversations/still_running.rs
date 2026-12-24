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
//! **What isn't work:**
//! - keeping the Mac awake (`caffeinate`) alone: nothing;
//! - a server (a dev server, a database, a file watcher's daemon, or
//!   anything answering on a port picked for it): it runs until it's
//!   stopped, so it never says the session isn't done;
//! - a command on for more than [`LEFT_ON_AFTER`]: whatever it is, days of
//!   "working" would be wrong. Both are said beside Idle ("server
//!   running"), never hidden.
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
/// done by then; what still runs was left on.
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
}

/// What still runs of what a session started, in the words every surface
/// shows: the UI words nothing itself.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct StillRunningInfo {
    /// Something of it is at work: the session works in the background
    /// whenever no turn runs. `false`: only what was left on (a server).
    pub at_work: bool,
    /// Commands at work.
    pub commands: u32,
    /// Servers, and commands on for so long that they read as left on.
    pub servers: u32,
    /// A few words, beside a state on a narrow row ("1 running", "server on").
    pub short: String,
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

impl StillRunning {
    /// Whether something of it is at work.
    #[must_use]
    pub const fn at_work(self) -> bool {
        self.commands > 0
    }

    /// Both, for a session open in two places.
    #[must_use]
    pub const fn and(self, other: Self) -> Self {
        Self {
            commands: self.commands + other.commands,
            servers: self.servers + other.servers,
            left_on: self.left_on + other.left_on,
        }
    }

    /// Its words; `None` when nothing still runs.
    #[must_use]
    pub fn info(self) -> Option<StillRunningInfo> {
        let left = self.servers + self.left_on;
        let (short, note, hint) = if self.at_work() {
            let commands = counted(self.commands, "command", "commands");
            let are = if self.commands == 1 { "is" } else { "are" };
            (
                format!("{} running", self.commands),
                format!("{commands} still running"),
                format!("It finished its reply, and {commands} it started {are} still running."),
            )
        } else if self.servers > 0 {
            let one = self.servers == 1;
            (
                if one {
                    "server on".to_owned()
                } else {
                    format!("{} servers on", self.servers)
                },
                if one {
                    "server running".to_owned()
                } else {
                    format!("{} servers running", self.servers)
                },
                if one {
                    "It finished its reply. A server it started is still running.".to_owned()
                } else {
                    format!(
                        "It finished its reply. {} servers it started are still running.",
                        self.servers
                    )
                },
            )
        } else if self.left_on > 0 {
            let commands = counted(self.left_on, "command", "commands");
            let has = if self.left_on == 1 { "has" } else { "have" };
            (
                format!("{} left on", self.left_on),
                format!("{commands} left running"),
                format!(
                    "It finished its reply. {commands} it started {has} been running for more than 12 hours."
                ),
            )
        } else {
            return None;
        };
        Some(StillRunningInfo {
            at_work: self.at_work(),
            commands: self.commands,
            servers: left,
            short,
            note,
            hint,
        })
    }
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

/// The one decision: a session between turns, with something it started
/// still at work, works in the background. Asking, a turn running, and
/// "done, review it" stay (what still runs is said beside the last one);
/// a turn nobody knows stays unknown ([`LiveEntry::word`] says the rest). After the tails' word on each
/// ([`super::asks::apply`]).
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
        }
    }

    #[test]
    fn what_still_runs_is_said_in_plain_words() {
        let words = |still: StillRunning| {
            let info = still.info().unwrap();
            (info.at_work, info.short, info.note, info.hint)
        };
        let of = |at_work: bool, short: &str, note: &str, hint: &str| {
            (at_work, short.into(), note.into(), hint.into())
        };
        assert_eq!(StillRunning::default().info(), None);
        assert_eq!(
            words(still(1, 0, 0)),
            of(
                true,
                "1 running",
                "1 command still running",
                "It finished its reply, and 1 command it started is still running."
            )
        );
        assert_eq!(
            words(still(2, 1, 0)),
            of(
                true,
                "2 running",
                "2 commands still running",
                "It finished its reply, and 2 commands it started are still running."
            )
        );
        assert_eq!(
            words(still(0, 1, 1)),
            of(
                false,
                "server on",
                "server running",
                "It finished its reply. A server it started is still running."
            )
        );
        assert_eq!(
            words(still(0, 0, 1)),
            of(
                false,
                "1 left on",
                "1 command left running",
                "It finished its reply. 1 command it started has been running for more than 12 hours."
            )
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

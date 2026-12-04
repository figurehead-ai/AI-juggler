//! What each record did in a report's window (ADR-0042 §1, amended
//! 2026-12-03 after the first fleet reports read as lists of states):
//! **outcomes, not states.** Code reads them from the window's facts (the
//! digest's rollup lines: turns ended, tests passed or failed and their
//! counts, files changed, a task closed or blocked, a crash restarted, a
//! need opened), and sorts each record into one of three:
//!
//! - **news**: it finished, failed, asked, hit its limit, got stuck,
//!   closed or blocked a task, had tests fail, a pull request merged, or
//!   restarted after a crash, in this window. Only news reaches the
//!   writer, one sentence a record at most.
//! - **still working**: it only went on working (turns, no outcome).
//!   Never a sentence each: one code-written rollup line ("3 sessions
//!   still working").
//! - a need opened before this window is no news: its code-written needs
//!   line leads the report, and nothing about it is written again.
//!
//! Nothing new, no report (§2.1, amended).

use std::fmt::Write as _;

use crate::features::ai::tools::Row;
use crate::features::digest::rollup::DigestLineInfo;
use crate::features::observe::TaskState;

/// One record's outcome in the window.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    /// The record's id (a session's).
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its project's name, when it has one.
    pub project: Option<String>,
    /// `finished`, `failed`, `asks`, `limit`, `stuck`, `stopped`, `idle`
    /// or `working`: its state at the window's end.
    pub state: String,
    /// Its need opened in this window (a need from before is no news).
    pub need_new: bool,
    /// Turns ended in the window.
    pub turns: Option<u32>,
    /// Tests passed, when its turns ran them.
    pub passed: Option<u32>,
    /// Tests failed.
    pub failed: Option<u32>,
    /// Files changed.
    pub files: Option<u32>,
    /// A task it moved: closed, blocked or in review.
    pub task: Option<TaskState>,
    /// It restarted after a crash.
    pub restarted: bool,
    /// A linked pull request was read as merged.
    pub merged: bool,
    /// Its App's name (the Account it runs on, as the user named it).
    pub account: Option<String>,
    /// Its Account's room left, percent, when it crossed low.
    pub runway_left: Option<u8>,
}

impl Outcome {
    /// From the rollup's line for a record (its project's and App's names
    /// from the record's row).
    #[must_use]
    pub fn of(line: &DigestLineInfo, row: Option<&Row>) -> Self {
        Self {
            id: line.session_id.clone(),
            name: line.name.clone(),
            project: row.and_then(|r| r.project.clone()),
            account: row.and_then(|r| r.app_label.clone()),
            runway_left: line.runway_left,
            state: line.state.clone(),
            need_new: line.level >= 2 && line.notable,
            turns: line.turns.filter(|n| *n > 0),
            passed: line.passed.filter(|n| *n > 0),
            failed: line.failed.filter(|n| *n > 0),
            files: line.files.filter(|n| *n > 0),
            task: line.task,
            restarted: line.restarted,
            merged: false,
        }
    }

    /// A sentence may cite it: news, a need, or its Account running low.
    #[must_use]
    pub fn citable(&self) -> bool {
        self.is_news() || self.is_need() || self.runway_left.is_some()
    }

    /// It needs the user now.
    #[must_use]
    pub fn is_need(&self) -> bool {
        matches!(self.state.as_str(), "failed" | "asks" | "limit" | "stuck")
    }

    /// Something happened to it in this window worth a sentence.
    #[must_use]
    pub fn is_news(&self) -> bool {
        (self.is_need() && self.need_new)
            || matches!(self.state.as_str(), "finished" | "stopped")
            || self.task.is_some()
            || self.failed.is_some()
            || self.merged
            || self.restarted
    }

    /// It only went on working.
    #[must_use]
    pub fn still_working(&self) -> bool {
        !self.citable()
    }

    /// Its line for the writer: "1. " and its [`Self::sentence`].
    #[must_use]
    pub fn line(&self, n: usize) -> String {
        let said = self.sentence().or_else(|| {
            let what = match self.state.as_str() {
                "limit" => "is at its usage limit",
                _ if self.runway_left.is_some() => "runs on an Account low on room",
                _ => return None,
            };
            Some(format!("{} {what}.", self.named()))
        });
        format!("{n}. {}", said.unwrap_or_else(|| self.named()))
    }

    /// "“Fix the login redirect” in “web-app”".
    #[must_use]
    pub fn named(&self) -> String {
        let place = self
            .project
            .as_deref()
            .map(|p| format!(" in \u{201c}{p}\u{201d}"))
            .unwrap_or_default();
        format!("\u{201c}{}\u{201d}{place}", self.name)
    }

    /// What it did in the window as one plain sentence, true of it by
    /// construction: "“Port the settings parser” in “api” finished and
    /// closed a task, with all 148 tests passing, changing 2 files." Its
    /// outcomes only: "is working" and turn counts are never news, and a
    /// need told before isn't said again. None without an outcome.
    #[must_use]
    pub fn sentence(&self) -> Option<String> {
        Some(format!("{} {}.", self.named(), self.clause(true)?))
    }

    /// What it did, after its name: "closed a task, with all 148 tests
    /// passing, changing 2 files" (the files only with `files`).
    #[must_use]
    pub fn clause(&self, files: bool) -> Option<String> {
        let told = self.is_need() && !self.need_new;
        let mut did: Vec<&str> = Vec::new();
        if !told {
            match self.state.as_str() {
                "finished" => did.push("finished"),
                "stopped" => did.push("stopped"),
                "failed" => did.push("stopped with an error"),
                "asks" => did.push("is waiting on you with a question"),
                "limit" => did.push("reached its usage limit"),
                "stuck" => did.push("looks stuck"),
                _ => {}
            }
        }
        match self.task {
            Some(TaskState::Done) => did.push("closed a task"),
            Some(TaskState::Blocked) => did.push("has a blocked task"),
            Some(TaskState::InReview) => did.push("has a task in review"),
            None => {}
        }
        if self.merged {
            did.push("had its pull request merged");
        }
        if self.restarted {
            did.push("restarted after a crash");
        }
        let failing = self.failed.map(|f| match self.passed {
            Some(p) => format!("{f} of {} tests failing", p + f),
            None => format!("{f} tests failing"),
        });
        if did.is_empty() {
            // Failing tests alone are its news.
            return Some(format!("ran its tests, with {}", failing?));
        }
        let mut out = join(&did);
        match (failing, self.passed) {
            (Some(failing), _) => {
                let _ = write!(out, ", with {failing}");
            }
            (None, Some(p)) => {
                let _ = write!(out, ", with all {p} tests passing");
            }
            (None, None) => {}
        }
        match self.files.filter(|_| files) {
            Some(1) => out.push_str(", changing 1 file"),
            Some(n) => {
                let _ = write!(out, ", changing {n} files");
            }
            None => {}
        }
        Some(out)
    }

    /// The numbers its line holds (a sentence may say them).
    #[must_use]
    pub fn numbers(&self) -> Vec<usize> {
        let total = self.passed.zip(self.failed).map(|(p, f)| p + f);
        [self.turns, self.passed, self.failed, self.files, total]
            .into_iter()
            .flatten()
            .filter_map(|n| usize::try_from(n).ok())
            .collect()
    }

    /// Whether its facts hold what a claim word says (§5.2, amended: a
    /// sentence's outcome words must be its cited records').
    #[must_use]
    pub fn holds(&self, claim: Claim) -> bool {
        match claim {
            Claim::Finished => {
                matches!(self.state.as_str(), "finished" | "stopped")
                    || self.task == Some(TaskState::Done)
            }
            Claim::Failed => self.state == "failed" || self.failed.is_some(),
            Claim::Passed => self.passed.is_some(),
            Claim::Asks => self.state == "asks",
            Claim::Limit => self.state == "limit",
            Claim::Stuck => self.state == "stuck",
            Claim::Closed => self.task == Some(TaskState::Done),
            Claim::Blocked => self.task == Some(TaskState::Blocked),
            Claim::Review => self.task == Some(TaskState::InReview),
            Claim::Restarted => self.restarted,
            Claim::Merged => self.merged,
            Claim::Stopped => matches!(self.state.as_str(), "stopped" | "failed"),
            Claim::Low => self.runway_left.is_some(),
        }
    }
}

/// An outcome a sentence can claim, by the words that say it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Claim {
    /// Finished, completed, done.
    Finished,
    /// Failed, failing, an error.
    Failed,
    /// Passed, passing.
    Passed,
    /// Asks, waiting on you, a question.
    Asks,
    /// Its limit.
    Limit,
    /// Stuck.
    Stuck,
    /// A task closed.
    Closed,
    /// Blocked.
    Blocked,
    /// In review.
    Review,
    /// Restarted, crashed.
    Restarted,
    /// Merged.
    Merged,
    /// Stopped, with or without an error.
    Stopped,
    /// Its Account runs low.
    Low,
}

/// The counts a report's opening may state of `outcomes`, in its
/// order: finished, closed a task, had failing tests, had a pull request
/// merged, restarted after a crash. The check allows exactly these.
#[must_use]
pub fn tallies(outcomes: &[&Outcome]) -> [usize; 5] {
    let count = |f: &dyn Fn(&Outcome) -> bool| outcomes.iter().filter(|o| f(o)).count();
    [
        count(&|o| matches!(o.state.as_str(), "finished" | "stopped")),
        count(&|o| o.task == Some(TaskState::Done)),
        count(&|o| o.failed.is_some()),
        count(&|o| o.merged),
        count(&|o| o.restarted),
    ]
}

/// "a and b", "a, b and c".
#[must_use]
pub fn join(parts: &[&str]) -> String {
    let Some((last, rest)) = parts.split_last() else {
        return String::new();
    };
    if rest.is_empty() {
        (*last).to_owned()
    } else {
        format!("{} and {last}", rest.join(", "))
    }
}

/// Each claim's words (whole words, lower case).
const WORDS: [(&str, Claim); 24] = [
    ("finished", Claim::Finished),
    ("completed", Claim::Finished),
    ("done", Claim::Finished),
    ("failed", Claim::Failed),
    ("failing", Claim::Failed),
    ("error", Claim::Failed),
    ("passed", Claim::Passed),
    ("passing", Claim::Passed),
    ("asks", Claim::Asks),
    ("waiting", Claim::Asks),
    ("question", Claim::Asks),
    ("limit", Claim::Limit),
    ("stuck", Claim::Stuck),
    ("closed", Claim::Closed),
    ("blocked", Claim::Blocked),
    ("review", Claim::Review),
    ("restarted", Claim::Restarted),
    ("crashed", Claim::Restarted),
    ("crash", Claim::Restarted),
    ("merged", Claim::Merged),
    ("stopped", Claim::Stopped),
    ("low", Claim::Low),
    ("passes", Claim::Passed),
    ("fails", Claim::Failed),
];

/// The claims a sentence makes.
#[must_use]
pub fn claims(text: &str) -> Vec<Claim> {
    let lower = text.to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let mut out = Vec::new();
    for (word, claim) in WORDS {
        if words.contains(&word) && !out.contains(&claim) {
            out.push(claim);
        }
    }
    out
}

/// The quoted names a sentence uses (“…”).
#[must_use]
pub fn quoted(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find('\u{201c}') {
        let after = &rest[open + '\u{201c}'.len_utf8()..];
        let Some(close) = after.find('\u{201d}') else {
            break;
        };
        out.push(after[..close].to_owned());
        rest = &after[close + '\u{201d}'.len_utf8()..];
    }
    out
}

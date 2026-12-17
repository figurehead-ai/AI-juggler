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
//!
//! What a record's line says (amended 2026-12-04, after a day of reports
//! read as one formula): its tests and files only where they are the news
//! (a finish, a merge, failing tests), never on a routine closed task, a
//! restart or a need; and a session that needs the user now is said in
//! that state beside whatever else it did ("closed a task and is now
//! stopped with an error"), never as progress alone.

use crate::features::ai::tools::Row;
use crate::features::digest::rollup::DigestLineInfo;
use crate::features::observe::TaskState;

/// One record's outcome in the window.
#[allow(
    clippy::struct_excessive_bools,
    reason = "each flag is a separate fact of the window, read on its own"
)]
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
    /// AJ-E3878: its agent answered this report's progress note (§6): the
    /// note is the agent's own account of the window, evidence a briefing
    /// may cite (as theirs, never as an order).
    pub noted: bool,
    /// AJ-E3878: its turns' summary as the digest holds it (the feed
    /// line picked from the agent's checked words, else its last words):
    /// agent-written, data.
    pub last_words: Option<String>,
    /// Row 57 (the coordinator's audit): its need in its agent's own
    /// words, as the digest's line quotes it: its question (`asks`) or
    /// its failure (`failure`). Agent-written, data; what a waiting
    /// record's sentence says it asks.
    pub asked: Option<String>,
    /// Bot memory v2 (§10a, 0.5.10): what Bot remembers of the window
    /// about this record, its project or its Account (the window's
    /// events, each new or a repeat by its pattern), counted by code
    /// ([`super::remembered`]).
    pub remembered: Vec<super::remembered::Remembered>,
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
            noted: false,
            last_words: line.picked.clone().or_else(|| {
                (line.quote_kind.as_deref() == Some("last"))
                    .then(|| line.quote.clone())
                    .flatten()
            }),
            asked: matches!(line.quote_kind.as_deref(), Some("asks" | "failure"))
                .then(|| line.quote.clone())
                .flatten(),
            remembered: Vec::new(),
        }
    }

    /// AJ-E3878: it worked in the window (turns ended) or its agent
    /// answered a progress note: what moves a project that has no other
    /// news, and the evidence its briefing cites.
    #[must_use]
    pub const fn moved(&self) -> bool {
        self.turns.is_some() || self.noted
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

    /// "“Fix the login redirect” in “web-app”".
    #[must_use]
    pub fn named(&self) -> String {
        let place = self
            .project
            .as_deref()
            .map(|p| format!(" in {}", quote(p)))
            .unwrap_or_default();
        format!("{}{place}", quote(&self.name))
    }

    /// Its need, said as its state now: alone ("stopped with an error"),
    /// or after what else it did ("is now stopped with an error"). A
    /// session that needs the user is never told as progress without it
    /// (the 2026-12-04 rework: "closed a task" alone, for a failed
    /// session, read as all well).
    pub(super) fn need_words(&self, after: bool) -> Option<&'static str> {
        Some(match (self.state.as_str(), after) {
            ("failed", false) => "stopped with an error",
            ("failed", true) => "is now stopped with an error",
            // 0.5.7: never "with a question": the model went on to quote
            // one it was never given ("… with a question —.").
            ("asks", false) => "is waiting on your answer",
            ("asks", true) => "is now waiting on your answer",
            ("limit", false) => "reached its usage limit",
            ("limit", true) => "is now at its usage limit",
            ("stuck", false) => "looks stuck",
            ("stuck", true) => "now looks stuck",
            _ => return None,
        })
    }

    /// What it did in the window, without its results: "finished",
    /// "closed a task and is now waiting on your answer". A need told
    /// before is said again only beside other news (as its state now,
    /// never as new). None without an outcome.
    #[must_use]
    pub fn did(&self) -> Option<String> {
        let mut did: Vec<&str> = Vec::new();
        match self.state.as_str() {
            "finished" => did.push("finished"),
            "stopped" => did.push("stopped"),
            _ => {}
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
        if self.failed.is_some() && did.is_empty() && !self.is_need() {
            // Failing tests alone are its news.
            did.push("has failing tests");
        }
        let told = self.is_need() && !self.need_new;
        if let Some(words) = self.need_words(!did.is_empty())
            && (!did.is_empty() || !told)
        {
            did.push(words);
        }
        (!did.is_empty()).then(|| join(&did))
    }

    /// It landed its work: finished, stopped by itself, or merged, and
    /// doesn't need the user. Only then are its passing tests and its
    /// files the news; a routine closed task, a restart or a need is told
    /// without them.
    fn landed(&self) -> bool {
        !self.is_need() && (matches!(self.state.as_str(), "finished" | "stopped") || self.merged)
    }

    /// Its tests, where they are the news: failing ones always ("3 of 151
    /// tests failing"), passing ones when it landed ("all 148 tests
    /// passing").
    fn tests(&self) -> Option<String> {
        match (self.failed, self.passed) {
            (Some(f), Some(p)) => Some(format!("{f} of {} tests failing", p + f)),
            (Some(f), None) => Some(format!("{f} tests failing")),
            (None, Some(p)) if self.landed() => Some(format!("all {p} tests passing")),
            _ => None,
        }
    }

    /// Its files changed, when it landed.
    fn files_changed(&self) -> Option<u32> {
        self.files.filter(|_| self.landed())
    }

    /// Its results, where they are the news: "with all 148 tests passing
    /// and 12 files changed", "with 3 of 151 tests failing".
    fn results(&self) -> Option<String> {
        self.results_in(false)
    }

    /// Its results, the files first when `files_first` ("with 12 files
    /// changed and all 148 tests passing"): one more shape, so finishes
    /// don't all end alike.
    fn results_in(&self, files_first: bool) -> Option<String> {
        let files = self.files_changed().map(|n| match n {
            1 => "1 file changed".to_owned(),
            n => format!("{n} files changed"),
        });
        match (self.tests(), files) {
            (Some(t), Some(f)) if files_first => Some(format!("with {f} and {t}")),
            (Some(t), Some(f)) => Some(format!("with {t} and {f}")),
            (Some(t), None) => Some(format!("with {t}")),
            (None, Some(f)) => Some(format!("with {f}")),
            (None, None) => None,
        }
    }

    /// What it did, after its name, with its results where they matter:
    /// "finished, with all 148 tests passing and 12 files changed",
    /// "closed a task and is now stopped with an error".
    #[must_use]
    pub fn clause(&self) -> Option<String> {
        let did = self.did()?;
        Some(match self.results() {
            Some(results) => format!("{did}, {results}"),
            None => did,
        })
    }

    /// What it did as one plain sentence, true of it by construction (the
    /// line a model's sentence falls back to), and the words it begins
    /// with, which the model's sentence begins with too: `lead` turns them
    /// through a day so a day's sentences don't all start alike. "“Docs
    /// search” finished in “docs”, with ...", "In “docs”, “Docs search”
    /// finished, with ...", "With all 40 tests passing and 2 files
    /// changed, “Docs search” finished in “docs”.", "For “docs”, “Weekly
    /// notes” closed a task." None without an outcome.
    #[must_use]
    pub fn led(&self, lead: Lead) -> Option<(String, String)> {
        let did = self.did()?;
        let clause = self.clause()?;
        let name = quote(&self.name);
        let Some(p) = self.project.as_deref().map(quote) else {
            return Some((format!("{name} {clause}."), name));
        };
        let place = |word: &str| {
            (
                format!("{word} {p}, {name} {clause}."),
                format!("{word} {p},"),
            )
        };
        Some(match (lead, self.results()) {
            (Lead::Project, _) => place("In"),
            (Lead::On, _) => place("On"),
            (Lead::Result, Some(_)) if self.tests().is_some() => {
                // "All 64 tests passed and 10 files changed as “X” finished
                // in “p”."
                let tests = self.tests().unwrap_or_default();
                let (w, rest) = tests.split_at(1);
                let begin = format!(
                    "{}{}",
                    w.to_uppercase(),
                    rest.trim_end_matches(" passing")
                        .trim_end_matches(" failing")
                );
                let how = if self.failed.is_some() {
                    "were failing"
                } else {
                    "passed"
                };
                let files = self
                    .files_changed()
                    .map(|n| format!(" and {n} {} changed", if n == 1 { "file" } else { "files" }))
                    .unwrap_or_default();
                (
                    format!("{begin} {how}{files} as {name} {did} in {p}."),
                    begin,
                )
            }
            (Lead::Result, None) => place("For"),
            (Lead::ResultAt, None) => place("At"),
            (Lead::Session | Lead::ResultAt, results) if !did.contains(" and ") => {
                let results = results.map(|r| format!(", {r}")).unwrap_or_default();
                (format!("{name} {did} in {p}{results}."), name)
            }
            _ => {
                let results = self
                    .results_in(true)
                    .map(|r| format!(", {r}"))
                    .unwrap_or_default();
                (
                    format!("{name} in {p} {did}{results}."),
                    format!("{name} in {p}"),
                )
            }
        })
    }

    /// 0.5.9 (the report-day gate: Rosa's German report fell back to
    /// these lines in English): its line for a German reader, true of it
    /// by construction as [`Self::led`]'s, its names as written in German
    /// quotation marks. None without an outcome.
    #[must_use]
    pub fn line_de(&self) -> Option<String> {
        let mut did: Vec<String> = Vec::new();
        match self.state.as_str() {
            "finished" => did.push("ist fertig".into()),
            "stopped" => did.push("hat angehalten".into()),
            _ => {}
        }
        match self.task {
            Some(TaskState::Done) => did.push("hat eine Aufgabe erledigt".into()),
            Some(TaskState::Blocked) => did.push("hat eine blockierte Aufgabe".into()),
            Some(TaskState::InReview) => did.push("hat eine Aufgabe in Pr\u{fc}fung".into()),
            None => {}
        }
        if self.merged {
            did.push("hat einen gemergten Pull Request".into());
        }
        if self.restarted {
            did.push("wurde nach einem Absturz neu gestartet".into());
        }
        if self.failed.is_some() && did.is_empty() && !self.is_need() {
            did.push("hat fehlschlagende Tests".into());
        }
        let told = self.is_need() && !self.need_new;
        let need = match self.state.as_str() {
            "failed" => Some("ist mit einem Fehler angehalten"),
            "asks" => Some("wartet auf deine Antwort"),
            "limit" => Some("hat sein Nutzungslimit erreicht"),
            "stuck" => Some("scheint festzustecken"),
            _ => None,
        };
        if let Some(words) = need
            && (!did.is_empty() || !told)
        {
            did.push(words.into());
        }
        if did.is_empty() {
            return None;
        }
        let tests = match (self.failed, self.passed) {
            (Some(f), Some(p)) => Some(format!("{f} von {} fehlschlagenden Tests", p + f)),
            (Some(f), None) => Some(format!("{f} fehlschlagenden Tests")),
            (None, Some(p)) if self.landed() => Some(format!("allen {p} bestandenen Tests")),
            _ => None,
        };
        let files = self.files_changed().map(|n| match n {
            1 => "1 ge\u{e4}nderten Datei".to_owned(),
            n => format!("{n} ge\u{e4}nderten Dateien"),
        });
        let results = match (tests, files) {
            (Some(t), Some(f)) => format!(", mit {t} und {f}"),
            (Some(r), None) | (None, Some(r)) => format!(", mit {r}"),
            (None, None) => String::new(),
        };
        let joined = match did.split_last() {
            Some((last, rest)) if !rest.is_empty() => format!("{} und {last}", rest.join(", ")),
            _ => did.join(""),
        };
        let name = quote_de(&self.name);
        Some(match self.project.as_deref() {
            Some(p) => format!("{name} in {} {joined}{results}.", quote_de(p)),
            None => format!("{name} {joined}{results}."),
        })
    }

    /// Its line's facts for the model, after the words to begin with
    /// (without the project when they hold it: told twice, the model said
    /// it twice, "For “api”, “Cart endpoints” closed a task in “api”").
    #[must_use]
    pub fn led_facts(&self, begin: String) -> Facts {
        let named = self
            .project
            .as_deref()
            .is_some_and(|p| begin.contains(&quote(p)));
        // "“X” in “p”" ends with its files first.
        let files_first = begin.starts_with(&quote(&self.name)) && named;
        let mut facts: Facts = vec![("begin with", begin.into())];
        let mut own: Facts = self
            .facts()
            .into_iter()
            .filter(|(k, _)| !(named && *k == "project"))
            .collect();
        if files_first
            && let (Some(t), Some(f)) = (
                own.iter().position(|(k, _)| *k == "tests"),
                own.iter().position(|(k, _)| *k == "files changed"),
            )
        {
            own.swap(t, f);
        }
        facts.extend(own);
        facts
    }

    /// Its facts for the model: names in quotation marks, its outcome in
    /// plain words, its results only where they matter. Never its state
    /// alone, its turns or "is working".
    #[must_use]
    pub fn facts(&self) -> Facts {
        let mut out: Facts = vec![("session", quote(&self.name).into())];
        if let Some(p) = &self.project {
            out.push(("project", quote(p).into()));
        }
        if let Some(did) = self.did() {
            out.push(("outcome", did.into()));
        }
        if let Some(tests) = self.tests() {
            out.push(("tests", tests.into()));
        }
        if let Some(files) = self.files_changed() {
            out.push(("files changed", files.into()));
        }
        for fact in &self.remembered {
            out.push(("Bot remembers (counted)", fact.line.clone().into()));
        }
        out
    }

    /// The numbers its line holds (a sentence may say them).
    #[must_use]
    pub fn numbers(&self) -> Vec<usize> {
        let total = self.passed.zip(self.failed).map(|(p, f)| p + f);
        [self.turns, self.passed, self.failed, self.files, total]
            .into_iter()
            .flatten()
            .filter_map(|n| usize::try_from(n).ok())
            .chain(
                self.remembered
                    .iter()
                    .flat_map(|r| r.numbers.iter().copied()),
            )
            .collect()
    }

    /// Row 57 (the coordinator's audit): the numbers its need's own words
    /// hold ([`Self::asked`]: "returns 403" in the question it asks): a
    /// sentence telling what it waits on may say them. Only a need's: a
    /// record's last words or a project's note never make a figure
    /// allowed (rows 59 and 61: an unmeasured "80% done").
    #[must_use]
    pub fn asked_numbers(&self) -> Vec<usize> {
        if !self.is_need() {
            return Vec::new();
        }
        self.asked
            .as_deref()
            .unwrap_or_default()
            .split(|c: char| !c.is_ascii_digit())
            .filter_map(|digits| digits.parse::<usize>().ok())
            .collect()
    }

    /// Whether its facts hold what a claim word says (§5.2, amended: a
    /// sentence's outcome words must be its cited records').
    #[must_use]
    pub fn holds(&self, claim: Claim) -> bool {
        match claim {
            // "Finished" is the session's own state, never a task it closed.
            Claim::Finished => matches!(self.state.as_str(), "finished" | "stopped"),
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
            Claim::Needs => self.is_need(),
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
    /// It needs the user (or the report's needs lines hold one).
    Needs,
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
const WORDS: [(&str, Claim); 26] = [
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
    ("need", Claim::Needs),
    ("needs", Claim::Needs),
];

/// The claims a sentence makes.
#[must_use]
pub fn claims(text: &str) -> Vec<Claim> {
    let words = crate::features::review::lines::plain_words(text);
    let mut out = Vec::new();
    for (word, claim) in WORDS {
        if words.iter().any(|w| w == word) && !out.contains(&claim) {
            out.push(claim);
        }
    }
    out
}

/// The quoted names a sentence uses: English “…”, German „…“ and
/// «…» (AJ-E3878: a German briefing quotes its names the German way).
#[must_use]
pub fn quoted(text: &str) -> Vec<String> {
    split_quotes(text).1
}

/// The closing mark of a quotation that `c` opens.
const fn closer(c: char) -> Option<char> {
    match c {
        '\u{201c}' => Some('\u{201d}'),
        '\u{201e}' => Some('\u{201c}'),
        '\u{ab}' => Some('\u{bb}'),
        _ => None,
    }
}

/// `text` split into its words outside quotation marks (each quotation
/// a space), the names it quotes in order, and whether a quotation is
/// left open at its end (it runs to the end, a name too).
#[must_use]
pub fn split_quotes(text: &str) -> (String, Vec<String>, bool) {
    let mut plain = String::new();
    let mut names = Vec::new();
    let mut open: Option<(char, String)> = None;
    for c in text.chars() {
        match &mut open {
            None => match closer(c) {
                Some(close) => open = Some((close, String::new())),
                None => plain.push(c),
            },
            Some((close, name)) if c == *close => {
                names.push(std::mem::take(name));
                open = None;
                plain.push(' ');
            }
            Some((_, name)) => name.push(c),
        }
    }
    let unclosed = open.is_some();
    if let Some((_, name)) = open {
        names.push(name);
        plain.push(' ');
    }
    (plain, names, unclosed)
}

/// The claims that name a need's state now (`failed`: an error or a
/// stop); none for a state that isn't a need.
#[must_use]
pub fn state_claims(state: &str) -> &'static [Claim] {
    match state {
        "failed" => &[Claim::Failed, Claim::Stopped],
        "asks" => &[Claim::Asks],
        "limit" => &[Claim::Limit],
        "stuck" => &[Claim::Stuck],
        _ => &[],
    }
}

/// A sentence names `state` when the state is a need (§5.2, amended
/// 2026-12-04: a session that needs the user is never told as progress
/// without it).
#[must_use]
pub fn names_state(text: &str, state: &str) -> bool {
    let wanted = state_claims(state);
    wanted.is_empty() || claims(text).iter().any(|c| wanted.contains(c))
}

/// A line's facts for the model, in order: `(field, value)`.
pub type Facts = Vec<(&'static str, serde_json::Value)>;

/// `name` in German quotation marks: „name“.
#[must_use]
pub fn quote_de(name: &str) -> String {
    format!("\u{201e}{name}\u{201c}")
}

/// `name` in quotation marks: “name”.
#[must_use]
pub fn quote(name: &str) -> String {
    format!("\u{201c}{name}\u{201d}")
}

/// Facts as one JSON object, its fields in their order.
#[must_use]
pub fn render(facts: &Facts) -> String {
    let fields: Vec<String> = facts
        .iter()
        .map(|(k, v)| format!("{}: {v}", serde_json::Value::from(*k)))
        .collect();
    format!("{{{}}}", fields.join(", "))
}

/// What a sentence starts with, turned through a day (2026-12-04: Apple's
/// model started 11 of a day's 19 sentences with "In “…”,", then, told
/// only "start with the session's name", 7 of 19 with "“…” closed a
/// task"). Code picks the first words; the model writes the rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lead {
    /// "“X” closed a task in “p”".
    Session,
    /// "“X” in “p” closed a task".
    SessionPlace,
    /// "In “p”, “X” closed a task".
    Project,
    /// "On “p”, “X” closed a task".
    On,
    /// "With all 40 tests passing, …", or "For “p”, …".
    Result,
    /// "“X” finished in “p”, with …", or "At “p”, …".
    ResultAt,
}

impl Lead {
    /// The lead of a record's line in the report at `minute`: spread
    /// evenly over a day (a hash of both, so neither the report's time nor
    /// the record's place fixes it).
    #[must_use]
    pub fn of(minute: i64, id: &str) -> Self {
        // FNV-1a.
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for byte in minute.to_le_bytes().iter().chain(id.as_bytes()) {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
        match hash % 6 {
            0 => Self::Session,
            1 => Self::SessionPlace,
            2 => Self::Project,
            3 => Self::On,
            4 => Self::Result,
            _ => Self::ResultAt,
        }
    }
}

/// A sentence's words with its names and numbers taken out (each one
/// placeholder), so "“Docs search” finished, with all 40 tests passing"
/// and "“Release checks” finished, with all 64 tests passing" are one
/// clause.
#[must_use]
pub fn skeleton(text: &str) -> Vec<String> {
    const NUMBERS: [&str; 10] = [
        "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
    ];
    let mut plain = String::new();
    for (n, part) in text.split(['\u{201c}', '\u{201d}']).enumerate() {
        plain.push_str(if n % 2 == 0 { part } else { " _ " });
    }
    plain
        .to_lowercase()
        .split(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '_'))
        .filter(|w| !w.is_empty())
        .map(|w| {
            if w.chars().all(|c| c.is_ascii_digit()) || NUMBERS.contains(&w) {
                "_".to_owned()
            } else {
                w.to_owned()
            }
        })
        .collect()
}

/// A sentence's opener: its first two words, names and numbers taken out
/// ("in _", "over in", "_ closed").
#[must_use]
pub fn opener(text: &str) -> String {
    skeleton(text)
        .into_iter()
        .take(2)
        .collect::<Vec<_>>()
        .join(" ")
}

/// The leads, in order.
const LEADS: [Lead; 6] = [
    Lead::Session,
    Lead::SessionPlace,
    Lead::Project,
    Lead::On,
    Lead::Result,
    Lead::ResultAt,
];

/// `outcome`'s line led by the opener the day has used least so far
/// (`used`: the openers of today's posted sentences and of this report's
/// lines before it), ties turned by [`Lead::of`]; its opener is added to
/// `used`. (2026-12-04: a lead picked by a hash alone still gave one
/// opener a third of a day's sentences.)
#[must_use]
pub fn pick(outcome: &Outcome, used: &mut Vec<String>, minute: i64) -> Option<(String, String)> {
    let start = LEADS
        .iter()
        .position(|l| *l == Lead::of(minute, &outcome.id))
        .unwrap_or(0);
    let mut best: Option<(usize, String, String)> = None;
    for k in 0..LEADS.len() {
        let lead = LEADS[(start + k) % LEADS.len()];
        let (text, begin) = outcome.led(lead)?;
        let count = used.iter().filter(|u| **u == opener(&text)).count();
        if best.as_ref().is_none_or(|(c, ..)| count < *c) {
            best = Some((count, text, begin));
        }
    }
    let (_, text, begin) = best?;
    used.push(opener(&text));
    Some((text, begin))
}

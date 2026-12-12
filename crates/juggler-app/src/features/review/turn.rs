//! 0.5.2 G48: one reading of a finished turn, shared by the turn review,
//! the feed line and the digest. **Results first, words second.**
//!
//! - **Tests:** a test runner's exit beats what the agent says of its
//!   tests ("with the old file restored, the new test fails" is not a
//!   failing run when the last run passed). Only a runner makes a command
//!   a test run (`ls tests` is not one), and a run the tool refused pending
//!   approval is "not run", never "failed" (the adapter's `blocked`).
//! - **Undo:** read from the reply's own sentences only, negation-aware
//!   ("I did not revert anything" is no undo), and never a verify-and-
//!   restore ("I put the fix back afterwards", "against the old code").
//! - **What reaches a model or a screen** is the guarded text: the caller
//!   puts the agent's words through Bot's input guard first (G49).
//!
//! Everything is read from the session's own transcript through the
//! page's reader; nothing runs a command or reads git.

use std::path::Path;

use juggler_adapters::turn_changes::SLACK_MS;

use super::facts::Tests;
use crate::features::conversations::feed::dto::TurnInfo;
use crate::features::conversations::last_messages::{self, Ask, TURNS_MAX};
use crate::features::digest::rollup::says_undone;
use crate::features::feed::pick::{holds_phrase, sentences, undone};
use crate::features::reports::note_turns::is_note_request;

/// Words that make a command a test run, wherever they stand.
const RUNNERS: &[&str] = &[
    "unittest", "pytest", "nose2", "tox", "jest", "vitest", "mocha", "rspec", "phpunit", "nextest",
    "ctest", "testthat",
];
/// Tools whose next word `test` runs tests (`cargo test`, `go test`).
const TEST_TOOLS: &[&str] = &[
    "cargo",
    "go",
    "npm",
    "pnpm",
    "yarn",
    "bun",
    "make",
    "just",
    "mvn",
    "gradle",
    "gradlew",
    "dotnet",
    "swift",
    "deno",
    "playwright",
    "mix",
    "flutter",
    "dart",
];

/// How the last test run ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Run {
    /// It ran and passed.
    Passed,
    /// It ran and failed.
    Failed,
    /// The tool didn't run it (approval, sandbox, the user's no).
    Blocked,
}

/// The turn's tool calls, as their results say.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Runs {
    /// Calls per tool, in the order first used.
    pub by_tool: Vec<(String, u32)>,
    /// The commands it ran, each with whether it failed, in order.
    pub commands: Vec<(String, bool)>,
    /// How many test runs.
    pub test_runs: u32,
    /// How the last one ended; `None` when none ran.
    pub last: Option<Run>,
    /// Earlier calls the page's reader didn't keep (not in the counts).
    pub hidden: u32,
    /// AJ-E3708: the task list its last list-writing call wrote, as a count.
    pub tasks: Option<juggler_adapter::excerpts::TaskTally>,
    /// AJ-E3706: what it shipped, in order: its commands' commits and pull
    /// requests, then the pull requests its tool linked the session to
    /// (each pull request once).
    pub shipped: Vec<juggler_adapter::shipped::Shipped>,
}

impl Runs {
    /// The tests, results first: the last run's, else the words'.
    #[must_use]
    pub fn tests(&self, words: Option<Tests>) -> Option<Tests> {
        match self.last {
            Some(Run::Passed) => Some(Tests::Passed),
            // A refusal the adapter didn't recognise still exits non-zero:
            // the agent saying the tests weren't run is the better word.
            Some(Run::Failed) if words == Some(Tests::NotRun) => Some(Tests::NotRun),
            Some(Run::Failed) => Some(Tests::Failed),
            Some(Run::Blocked) => Some(Tests::NotRun),
            None => words,
        }
    }
}

/// Whether `command` runs tests: a runner's name, or a tool and `test`
/// (`cargo test`, `npm run test`, `python3 manage.py test`).
#[must_use]
pub fn is_test_runner(command: &str) -> bool {
    let words: Vec<String> = command
        .to_lowercase()
        .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.' || c == '-'))
        .filter(|w| !w.is_empty())
        // A runner named by its path (`./node_modules/.bin/jest`): its
        // file name, whatever the separator.
        .map(|w| {
            std::path::Path::new(w)
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or(w)
                .to_owned()
        })
        .collect();
    words.iter().enumerate().any(|(i, w)| {
        RUNNERS.contains(&w.as_str())
            || (w == "test"
                && i > 0
                && (TEST_TOOLS.contains(&words[i - 1].as_str())
                    || words[i - 1] == "manage.py"
                    || (words[i - 1] == "run"
                        && i > 1
                        && TEST_TOOLS.contains(&words[i - 2].as_str()))))
    })
}

/// Whether `command` pipes into another (`a | b`, never `a || b`).
#[must_use]
pub fn piped(command: &str) -> bool {
    let chars: Vec<char> = command.chars().collect();
    chars.iter().enumerate().any(|(i, c)| {
        *c == '|' && chars.get(i + 1) != Some(&'|') && (i == 0 || chars[i - 1] != '|')
    })
}

/// The calls of `turns`, read from their results.
#[must_use]
pub fn runs_of(turns: &[&TurnInfo]) -> Runs {
    let mut runs = Runs::default();
    let steps = || {
        turns
            .iter()
            .flat_map(|t| &t.blocks)
            .filter(|b| b.kind == "steps")
    };
    runs.hidden = steps().map(|b| b.hidden).sum();
    for call in steps().flat_map(|b| &b.calls) {
        for item in &call.shipped {
            ship(&mut runs.shipped, item.clone());
        }
        if let Some(tasks) = call.tasks {
            runs.tasks = Some(juggler_adapter::excerpts::TaskTally {
                done: tasks.done,
                total: tasks.total,
            });
        }
        match runs.by_tool.iter_mut().find(|(t, _)| *t == call.tool) {
            Some((_, n)) => *n += 1,
            None => runs.by_tool.push((call.tool.clone(), 1)),
        }
        let Some(command) = call.command.as_deref() else {
            continue;
        };
        let command = command.split_whitespace().collect::<Vec<_>>().join(" ");
        let blocked = call.result_kind.as_deref() == Some("blocked");
        // AJ-E1616: a result that doesn't say whether it worked (Muse
        // Code's commands): no test result, and no failed command.
        let unknown = call.result_kind.as_deref()
            == Some(juggler_adapters::conversation_feed::OUTCOME_UNKNOWN);
        if is_test_runner(&command) && call.done {
            runs.test_runs += 1;
            // A piped run's exit is the pipe's last command's (`unittest …
            // | tail -5` exits 0 on failing tests): its result is unknown,
            // and the words decide (0.5.2, v14's re-measure, H23).
            runs.last = if blocked {
                Some(Run::Blocked)
            } else if piped(&command) || unknown {
                None
            } else if call.failed {
                Some(Run::Failed)
            } else {
                Some(Run::Passed)
            };
        }
        runs.commands.push((command, call.failed && !blocked));
    }
    for pr in turns.iter().flat_map(|t| &t.linked_prs) {
        ship(
            &mut runs.shipped,
            juggler_adapter::shipped::Shipped::PullRequest(pr.clone()),
        );
    }
    runs
}

/// AJ-E3706: adds `item` to what a turn shipped: a pull request told
/// once (the one a command opened keeps its title), every commit.
fn ship(
    shipped: &mut Vec<juggler_adapter::shipped::Shipped>,
    item: juggler_adapter::shipped::Shipped,
) {
    use juggler_adapter::shipped::Shipped;
    if let Shipped::PullRequest(pr) = &item
        && shipped
            .iter()
            .any(|seen| matches!(seen, Shipped::PullRequest(had) if had.key() == pr.key()))
    {
        return;
    }
    if !shipped.contains(&item) {
        shipped.push(item);
    }
}

/// A sentence that checks a fix by undoing it for a moment ("with the
/// old load.py restored, the new test fails", "I put the fix back
/// afterwards", "against the original code"): a verification, never an
/// undo or a failure of the turn.
#[must_use]
pub fn verification(sentence: &str) -> bool {
    let low = sentence.to_lowercase().replace('’', "'");
    holds_phrase(
        &low,
        &[
            "put the fix back",
            "put it back",
            "put the change back",
            "back afterwards",
            "with the old",
            "with the original",
            "against the old",
            "against the original",
            "on the old code",
            "on the original code",
            "without the fix",
            "original line",
            "not from a run",
            "from reading the",
            "before the fix",
            "to check that",
            "to prove",
            "to make sure the test",
            "catches the bug",
            "catch this bug",
            "would fail",
            "would have failed",
            "fail there",
            "fails there",
        ],
    )
}

/// Whether one of the agent's sentences says it undid its change:
/// negation-aware, never a verification.
#[must_use]
pub fn undone_sentence(sentence: &str) -> bool {
    if verification(sentence) {
        return false;
    }
    let low = sentence.to_lowercase().replace('’', "'");
    let negated = holds_phrase(
        &low,
        &[
            "not ",
            "n't ",
            "no need",
            "nothing to",
            "never ",
            "without ",
            "nicht ",
            "kein",
        ],
    );
    says_undone(sentence) || (undone(sentence) && !negated)
}

/// Whether the reply says the change was undone (its own sentences).
#[must_use]
pub fn undone_in(reply: &str) -> bool {
    sentences(reply).iter().any(|s| undone_sentence(s))
}

/// Words that say a part of the request isn't done, or that the agent
/// stopped for the user (G50, the plain excerpt's lead).
const NOT_DONE: &[&str] = &[
    "couldn't",
    "could not",
    "i can't",
    "i cannot",
    "unable to",
    "wasn't able",
    "not able to",
    "not possible",
    "isn't installed",
    "is not installed",
    "no network",
    "still fails",
    "still failing",
    "still open",
    "stop here",
    "stopping here",
    "haven't changed anything",
    "haven't done",
    "haven't pointed",
    "haven't built",
    "haven't implemented",
    "didn't publish",
    "didn't push",
    "need you to",
    "needs your",
    "before i change",
    "before i build",
    "before i go on",
    "konnte nicht",
    "kann ich nicht",
    "nicht möglich",
    "habe nichts geändert",
    "höre hier auf",
    "brauche ich",
];

/// G50: the reply's first sentence that says a part isn't done or that it
/// waits on the user, in its own words; `None` when it says none.
#[must_use]
pub fn lead(reply: &str) -> Option<String> {
    let said: Vec<String> = sentences(reply)
        .into_iter()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .collect();
    let says = |s: &String| {
        let low = s.to_lowercase().replace('’', "'");
        !verification(s) && holds_phrase(&low, NOT_DONE)
    };
    // A reply that opens with its undo or its own "not done" leads with it
    // already (the first sentence is the excerpt).
    if said.first().is_some_and(|s| undone_sentence(s) || says(s)) {
        return None;
    }
    said.into_iter().find(says)
}

/// AJ-E3705 Part B: the reply's first sentence that says a part isn't
/// done or that it waits on the user (G50's words), the first sentence
/// included; `None` when it says none.
#[must_use]
pub fn not_done_in(reply: &str) -> Option<String> {
    sentences(reply)
        .into_iter()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .find(|s| {
            let low = s.to_lowercase().replace('’', "'");
            !verification(s) && holds_phrase(&low, NOT_DONE)
        })
}

fn text_of(turn: &TurnInfo) -> String {
    turn.blocks
        .iter()
        .filter(|b| b.kind == "text" || b.kind == "narration")
        .map(|b| b.text.trim())
        .filter(|t| !t.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn asked(turn: &TurnInfo) -> bool {
    matches!(turn.speaker.as_str(), "you" | "user") && !text_of(turn).is_empty()
}

/// A finished turn as its transcript holds it (the agent's words not yet
/// guarded: the caller guards what it shows or sends).
#[derive(Clone, Debug, Default)]
pub struct TurnRead {
    /// The user's request that started it.
    pub request: Option<String>,
    /// The session's opening request, when the turn isn't the first.
    pub opening: Option<String>,
    /// The agent's messages in order (its words and narration).
    pub messages: Vec<String>,
    /// Its reply: its tool's marked final answer, else its last words when
    /// the turn ends on them.
    pub reply: Option<String>,
    /// Its calls, from their results.
    pub runs: Runs,
    /// 0.5.5 J18: the tool stopped it at a limit (its last agent turn's
    /// stop): it has no reply then, only the stop.
    pub limit: Option<crate::features::conversations::feed::dto::TurnLimitInfo>,
}

/// Reads the turn that ended by `until` (the last one when `None`).
///
/// # Errors
///
/// `"none"` when the transcript holds no readable turns (compressed or
/// empty), `"unreadable"` when it can't be read.
pub fn read(path: &Path, until: Option<i64>) -> Result<TurnRead, &'static str> {
    let page = last_messages::read(
        Some(path),
        &Ask {
            max: Some(TURNS_MAX),
            ..Ask::default()
        },
    );
    let turns = shown(&page)?;
    // D-196: Bot's progress-note turn is never the turn read (its question
    // and its answer are skipped; the one before it is the user's).
    let mut upto = turns.len();
    loop {
        let Some(end) = turns[..upto].iter().rposition(|t| {
            t.speaker == "assistant"
                && match (until, t.at_ms) {
                    (Some(until), Some(at)) => at <= until + SLACK_MS,
                    (Some(_), None) => false,
                    (None, _) => true,
                }
        }) else {
            return Ok(TurnRead::default());
        };
        let start = turns[..end].iter().rposition(asked);
        if let Some(at) = start.filter(|at| is_note_request(&text_of(&turns[*at]))) {
            upto = at;
            continue;
        }
        return Ok(read_in(turns, start, end));
    }
}

/// A read's turns, or why it has none (as [`read`] says it).
///
/// # Errors
///
/// As [`read`].
pub fn shown(page: &last_messages::LastMessagesInfo) -> Result<&[TurnInfo], &'static str> {
    match page.state.as_str() {
        "shown" => Ok(&page.turns),
        "compressed" | "none" => Err("none"),
        _ => Err("unreadable"),
    }
}

/// AJ-E3705: where a turn ends in a read's turns: the request that
/// started it and its last answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TurnEnd {
    /// The request's turn (its index in the read).
    pub start: usize,
    /// The agent's last turn before the next request (its index).
    pub end: usize,
    /// Nothing came after it: the read's last turn.
    pub last: bool,
    /// Its last part is words (a turn still at work ends on its calls).
    pub on_words: bool,
}

/// AJ-E3705: every turn in `turns` that has its request and an answer,
/// oldest first: one per request, ending at the agent's last turn before
/// the next request ([`read`]'s rule). The window's first turns, before
/// its first request, are another turn's end, cut: never told.
#[must_use]
pub fn ends_in(turns: &[TurnInfo]) -> Vec<TurnEnd> {
    let asks: Vec<usize> = turns
        .iter()
        .enumerate()
        .filter(|(_, turn)| asked(turn))
        .map(|(at, _)| at)
        .collect();
    let mut out = Vec::new();
    for (n, &start) in asks.iter().enumerate() {
        let until = asks.get(n + 1).copied().unwrap_or(turns.len());
        // D-196: Bot's progress-note turn (its question and the answer)
        // is never a turn's end: no reader tells it.
        if is_note_request(&text_of(&turns[start])) {
            continue;
        }
        let Some(end) = (start + 1..until)
            .rev()
            .find(|&at| turns[at].speaker == "assistant")
        else {
            continue;
        };
        out.push(TurnEnd {
            start,
            end,
            last: end + 1 == turns.len(),
            // J18: a turn the tool stopped at a limit ended there too.
            on_words: turns[end].limit.is_some()
                || turns[end]
                    .blocks
                    .last()
                    .is_some_and(|block| block.kind == "text" && !block.text.trim().is_empty()),
        });
    }
    out
}

/// The turn from the request at `start` (none: the window's start) to the
/// agent's turn at `end`, as [`read`] reads it.
#[must_use]
pub fn read_in(turns: &[TurnInfo], start: Option<usize>, end: usize) -> TurnRead {
    let agent: Vec<&TurnInfo> = turns[start.map_or(0, |s| s + 1)..=end]
        .iter()
        .filter(|t| t.speaker == "assistant")
        .collect();
    let messages: Vec<String> = agent
        .iter()
        .flat_map(|t| {
            t.blocks
                .iter()
                .filter(|b| b.kind == "text" || b.kind == "narration")
        })
        .map(|b| b.text.trim().to_owned())
        .filter(|t| !t.is_empty())
        .collect();
    let last = &turns[end];
    let marked = last
        .blocks
        .iter()
        .rev()
        .find(|block| block.kind == "text" && block.final_answer);
    // J18: a turn the tool stopped at a limit has no reply: the words
    // before the stop were said on the way, not as the turn's answer.
    let reply = marked
        .or_else(|| last.blocks.last().filter(|block| block.kind == "text"))
        .map(|block| block.text.trim().to_owned())
        .filter(|text| !text.is_empty() && last.limit.is_none());
    let opening = turns
        .iter()
        .position(asked)
        .filter(|&i| start.is_some_and(|s| i < s))
        .map(|i| text_of(&turns[i]));
    TurnRead {
        request: start.map(|s| text_of(&turns[s])),
        opening,
        messages,
        reply,
        runs: runs_of(&agent),
        limit: last.limit.clone(),
    }
}

#[cfg(test)]
#[path = "turn_tests.rs"]
pub(crate) mod tests;

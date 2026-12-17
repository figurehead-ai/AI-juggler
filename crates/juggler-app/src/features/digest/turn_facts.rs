//! AJ-E3712: each agent's turns that ended in a digest's window, as the
//! rollup takes them ([`Turn`]): read from the session's own transcript
//! through the feed's one turn reading (AJ-E3705's facts, AJ-E3708's
//! excerpt and part 2's text rules), never a reading of its own.
//!
//! **Gates**, the feed's: only while Last messages is on (the agent's
//! words are read) and only for an App whose adapter declares its turn
//! ends (`review::read::sees_turn_ends`). Off, a line says nothing of
//! turns, tests or the agent's words, as before.
//!
//! **Facts only.** The tests are the runner's result (`passed`, `failed`,
//! `not_run`), never a count the words alone say; a caveat only from the
//! agent's own sentence saying a part isn't done, or its task list's count
//! (some ticked, not all); the outcome only of the transcript's last turn
//! once it ended (another request after a turn says nothing of how it
//! ended). The words are A's excerpt; the rollup guards them again.

use std::path::Path;
use std::time::Duration;

use super::rollup::{Caveat, Tests, Turn, Window};
use crate::features::feed::dto::FeedTurnInfo;
use crate::features::feed::turns::{self, Budget, TurnEnd};
use crate::features::observe::TurnOutcome;

/// The time one digest spends reading transcripts it hasn't read
/// (ADR-0036's budget: the engine's latency plus 500 ms of assembly).
#[cfg(not(test))]
pub const READ_BUDGET: Duration = Duration::from_millis(500);
/// The unit tests' reads get a minute, as the feed's tests give theirs: a
/// loaded machine spent 500 ms before the first transcript and the digest
/// tests read no turn (0.5.10's full preflight). No test asserts that the
/// budget runs out.
#[cfg(test)]
pub const READ_BUDGET: Duration = Duration::from_secs(60);

/// One turn's facts as the rollup's [`Turn`]; `ended`: it is the
/// transcript's last turn and it ended (its outcome is then known).
#[must_use]
pub fn turn_of(at_ms: i64, ended: bool, facts: &FeedTurnInfo) -> Turn {
    let words = facts
        .excerpt
        .clone()
        .or_else(|| facts.said.clone())
        .filter(|words| !words.trim().is_empty());
    let partial = facts
        .tasks
        .is_some_and(|tasks| tasks.done > 0 && tasks.done < tasks.total);
    let caveat = if facts.not_done.is_some() {
        Some(Caveat::NotDone)
    } else if partial {
        Some(Caveat::Partial)
    } else {
        None
    };
    Turn {
        at_ms,
        outcome: ended.then_some(TurnOutcome::Completed),
        tests: Tests::of_key(facts.tests.as_deref()),
        caveat,
        failure: facts
            .excerpt_failed
            .clone()
            .or_else(|| facts.excerpt.clone()),
        question: facts.question.clone(),
        undone: facts.undone,
        words,
    }
}

/// The turns of `ends` that ended within `window`, oldest first;
/// `at_work`: the session works now (its last turn isn't over until it
/// ends on its words and the session stops working).
#[must_use]
pub fn in_window(
    path: &Path,
    ends: &[TurnEnd],
    window: Window,
    at_work: bool,
    facts_of: impl Fn(&Path, &TurnEnd) -> Option<FeedTurnInfo>,
) -> Vec<Turn> {
    ends.iter()
        .filter(|end| end.at_ms > window.start_ms && end.at_ms <= window.end_ms)
        .filter(|end| end.ended(at_work))
        .filter_map(|end| {
            let facts = facts_of(path, end)?;
            Some(turn_of(end.at_ms, end.last, &facts))
        })
        .collect()
}

/// The turns of the transcript at `path` that ended within `window`,
/// read within `budget` (none when it can't be read or the budget is
/// spent: the line then says nothing of turns).
#[must_use]
pub fn read(path: &Path, window: Window, at_work: bool, budget: &Budget) -> Vec<Turn> {
    turns::ends_of(path, budget).map_or_else(Vec::new, |ends| {
        in_window(path, &ends, window, at_work, turns::facts_at)
    })
}

#[cfg(test)]
#[path = "turn_facts_tests.rs"]
mod tests;

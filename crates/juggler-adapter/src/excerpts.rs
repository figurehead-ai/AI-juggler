//! AJ-E3708 (D-120 option A, 0.5.4): where a feed item's excerpt comes
//! from, as each adapter declares it. The excerpt is the agent's own
//! words for what it did or asks, at no model cost and fully local; this
//! module says which of a tool's own records give them, so nothing above
//! the adapters asks which tool a session is.
//!
//! **Sources** ([`ExcerptSources`]), each read only where the tool writes
//! it and only while Last messages is on:
//! - [`ExcerptSources::TURN_END_HOOK`]: the tool's own turn-end hook hands
//!   its hooks the agent's closing words (Claude Code's `Stop`
//!   `last_assistant_message`). Only in sessions AI Juggler started with
//!   its state reports ([`crate::Capabilities::STATE_REPORTS`]): the hook
//!   names where the words are in its input ([`HOOK_WORDS_ARG`]), and the
//!   report program sends them only when the app asks for them.
//! - [`ExcerptSources::HISTORY`]: each turn's words read after the fact
//!   from the tool's own local history (a transcript, a rollout, a store),
//!   the reader the feed's turn posts already use
//!   ([`crate::Capabilities::APP_TRANSCRIPTS`],
//!   [`crate::Capabilities::STORED_TURNS`], or the session transcript
//!   reader).
//! - [`ExcerptSources::TASK_LIST`]: a task list or plan the agent writes
//!   ("3 of 7 tasks done"): read from its calls in the turn
//!   ([`crate::ToolTranscripts::task_tally`]) or from the tool's own list
//!   beside its sessions ([`crate::ToolTranscripts::task_list`]).
//!
//! - [`ExcerptSources::SHIPPED`] (AJ-E3706): what the agent shipped, a
//!   commit it made or a pull request it opened ([`crate::shipped`]),
//!   read from its own commands and their output in its history (and,
//!   for Claude Code, its own `pr-link` lines), through the one shared
//!   parser ([`crate::ToolTranscripts::shipped`]). Its claim needs its
//!   history read too.
//!
//! Other git facts (files changed, tests run, a change undone) are no
//! tool's: they come from the turn's own calls and the repository,
//! through the readers every post uses, never from here.

use serde::{Deserialize, Serialize};

/// The argument a hook command takes before the JSON pointer to the
/// agent's closing words in the tool's hook input
/// (`juggler-agent hook Stop --words /last_assistant_message`). The
/// adapter writes it in the hook it adds; the report program knows no
/// tool's field names.
pub const HOOK_WORDS_ARG: &str = "--words";

/// The most characters of an agent's closing words one report carries
/// (the excerpt is cut from their opening; the rest is never needed).
pub const HOOK_WORDS_MAX: usize = 4_000;

bitflags::bitflags! {
    /// Which of a tool's own records give its feed items their excerpt.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
    pub struct ExcerptSources: u8 {
        /// The tool's turn-end hook carries the agent's closing words.
        const TURN_END_HOOK = 1 << 0;
        /// Each turn's words are read from the tool's own local history.
        const HISTORY = 1 << 1;
        /// The agent's task list or plan is read ("3 of 7 tasks done").
        const TASK_LIST = 1 << 2;
        /// AJ-E3706: the commits and pull requests it made are read from
        /// its own commands' output (and its own pull request records).
        const SHIPPED = 1 << 3;
    }
}

/// A task list's count: how many of its items are done.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskTally {
    /// Items marked done.
    pub done: u32,
    /// Every item.
    pub total: u32,
}

impl TaskTally {
    /// The count of `statuses`, each done when `is_done` says; `None` for
    /// an empty list (a list with nothing in it says nothing).
    #[must_use]
    pub fn of<'a>(
        statuses: impl IntoIterator<Item = &'a str>,
        is_done: impl Fn(&str) -> bool,
    ) -> Option<Self> {
        let mut tally = Self::default();
        for status in statuses {
            tally.total = tally.total.saturating_add(1);
            if is_done(status) {
                tally.done = tally.done.saturating_add(1);
            }
        }
        (tally.total > 0).then_some(tally)
    }
}

/// One bounded piece of the agent's closing words from a hook's input:
/// control characters other than line breaks as spaces, at most
/// [`HOOK_WORDS_MAX`] characters (their opening), trimmed; `None` when
/// nothing is left.
#[must_use]
pub fn bounded_words(text: &str) -> Option<String> {
    let words: String = text
        .chars()
        .map(|c| if c.is_control() && c != '\n' { ' ' } else { c })
        .take(HOOK_WORDS_MAX)
        .collect();
    let words = words.trim();
    (!words.is_empty()).then(|| words.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tally_counts_done_items_and_an_empty_list_says_nothing() {
        let done = |s: &str| s == "completed";
        assert_eq!(
            TaskTally::of(["completed", "pending", "in_progress", "completed"], done),
            Some(TaskTally { done: 2, total: 4 })
        );
        assert_eq!(TaskTally::of([], done), None);
    }

    #[test]
    fn closing_words_are_bounded_and_keep_their_lines() {
        assert_eq!(
            bounded_words("  \u{0}Fixed it.\nAll pass.\t "),
            Some("Fixed it.\nAll pass.".to_owned())
        );
        assert_eq!(bounded_words(" \u{7} "), None);
        let long = "a".repeat(HOOK_WORDS_MAX + 10);
        assert_eq!(
            bounded_words(&long).map(|w| w.chars().count()),
            Some(HOOK_WORDS_MAX)
        );
    }
}

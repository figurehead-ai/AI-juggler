//! AJ-E3705 Part C (0.5.3): a conversation's turns as a tool keeps them in
//! a store (one database for every session: `OpenCode`'s, `ZCode`'s), not
//! as a transcript file, read after the fact for the feed's posts, the
//! turn review and the AI summary.
//!
//! **The seam.** A transcript file is read by the one turn builder
//! (`juggler_adapters::conversation_feed::TurnLog`). A store has no lines
//! to build from, so its adapter reads the rows itself and gives the
//! turns in this shape: who spoke, the words, each tool call with its
//! inputs, whether it failed and the lines an edit changed. The adapters'
//! crate turns them into the same turns a transcript gives
//! (`conversation_feed::stored_feed_turns`), so every reader above it (the
//! feed's turn ends, the review, the summary, the diff stat) reads one
//! shape and knows no tool. An adapter declares it with
//! [`crate::Capabilities::STORED_TURNS`] and answers
//! [`crate::ToolTranscripts::stored_turns`]; it declares it only for the
//! record shapes it really reads, and refuses any other whole.
//!
//! **Read-only and bounded.** A store is opened read-only (its write-ahead
//! log joined while the tool runs, the file `immutable` while it doesn't),
//! never written and never locked against the tool. A read is the newest
//! [`STORED_MESSAGES_MAX`] messages of one session at most, or every one
//! from a turn's key on (a conversation that grew), with only the fields
//! a turn needs pulled from each row (never a tool's whole output).

use std::path::Path;

use crate::subagents::LinesChanged;

/// The most messages one read takes (the newest).
pub const STORED_MESSAGES_MAX: usize = 600;

/// The most characters of one text kept (its end), as the turn builder's.
pub const STORED_TEXT_CHARS: usize = 16_000;

/// The most characters of a call's input kept (a command, a path).
pub const STORED_INPUT_CHARS: usize = 2_000;

/// Which of a session's messages a read takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StoredWindow {
    /// The newest [`STORED_MESSAGES_MAX`].
    #[default]
    Last,
    /// Every one from the turn keyed so on (a conversation that grew), at
    /// most [`STORED_MESSAGES_MAX`].
    From(u64),
    /// The newest [`STORED_MESSAGES_MAX`] before the turn keyed so
    /// (earlier turns, for a page).
    Before(u64),
}

/// What a session's rows are now: a read is kept while this is the same.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StoreStamp {
    /// How many messages it has.
    pub messages: u64,
    /// When the session last changed, epoch ms (the engine moves it with
    /// every message and part it writes).
    pub changed_ms: i64,
    /// Its newest part's row: a part added moves it even where the time
    /// doesn't.
    pub parts: u64,
}

impl StoreStamp {
    /// As a transcript's stamp is written (`<len>:<changed>`), its message
    /// count standing for the length, so a reader that sees a file grow
    /// sees a session grow alike.
    #[must_use]
    pub fn text(&self) -> String {
        format!("{}:{}.{}", self.messages, self.changed_ms, self.parts)
    }
}

/// Who spoke.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoredSpeaker {
    /// The person.
    You,
    /// The tool's model.
    Assistant,
}

/// One tool call, as the store recorded it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StoredCall {
    /// The tool's name as the store gives it.
    pub tool: String,
    /// What it did in a few words (`ran "pnpm test"`, `Edit a.ts`).
    pub line: String,
    /// Its input's `description` (its own few words), when stored.
    pub description: Option<String>,
    /// Its input's `command` (a shell call's), when stored.
    pub command: Option<String>,
    /// Its input's file (`file_path`, or `OpenCode`'s `filePath`).
    pub file_path: Option<String>,
    /// Its input's folder (`path`), when stored.
    pub path: Option<String>,
    /// Its input's search (`pattern`), when stored.
    pub pattern: Option<String>,
    /// Its input's web search (`query`), when stored.
    pub query: Option<String>,
    /// Its input's subagent kind (`subagent_type`), when stored.
    pub subagent_type: Option<String>,
    /// When it was made, epoch ms.
    pub at_ms: Option<i64>,
    /// Its result came.
    pub done: bool,
    /// It failed (an error, or a command's non-zero exit).
    pub failed: bool,
    /// Its result came but the store doesn't say whether it worked (AJ-E1616:
    /// Muse Code keeps a command's exit inside the result's free text, not
    /// in a field): neither failed nor passed, so a test run it was reads
    /// as unknown, never as passing.
    pub outcome_unknown: bool,
    /// The files it changed (an edit's or a write's), the store's paths.
    pub changed: Vec<String>,
    /// The lines it added and removed, when the store says; `None` for a
    /// call that changed files without saying (files only).
    pub lines: Option<LinesChanged>,
    /// AJ-E3708: the task list it wrote, as a count, when it writes one.
    pub tasks: Option<crate::excerpts::TaskTally>,
    /// AJ-E3706: what it shipped (a commit, a pull request), read from
    /// its command and the head of its output by the one parser.
    pub shipped: Vec<crate::shipped::Shipped>,
}

/// A part of a turn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StoredPart {
    /// Words.
    Words(String),
    /// A tool call.
    Call(Box<StoredCall>),
    /// 0.5.5 J18: the tool stopped the agent's turn at a limit (its own
    /// record of it, never its words): the turn's last part.
    Limit(crate::live::LimitHit),
}

/// One turn: one speaker's messages in a row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredTurn {
    /// Its key: where it starts in the session (its first message's row),
    /// the same in every read, increasing with the conversation.
    pub key: u64,
    /// Who spoke.
    pub speaker: StoredSpeaker,
    /// When its last message was written (completed), epoch ms.
    pub at_ms: Option<i64>,
    /// The model an assistant turn ran on.
    pub model: Option<String>,
    /// Its parts, in order.
    pub parts: Vec<StoredPart>,
}

/// A read of one session's turns.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StoredTurns {
    /// The session's rows when read.
    pub stamp: StoreStamp,
    /// Its turns, oldest first.
    pub turns: Vec<StoredTurn>,
    /// Where they start, when earlier messages weren't read; `None` when
    /// they reach the session's start.
    pub earlier: Option<u64>,
}

/// A store's link (`<store>#<id>`) split, when `reference` is one to a
/// store file named `file`: the store and the session's id.
#[must_use]
pub fn store_parts(reference: &Path, file: &str) -> Option<(std::path::PathBuf, String)> {
    let text = reference.to_string_lossy();
    let (db, id) = text.rsplit_once('#')?;
    (db.ends_with(file) && !id.is_empty()).then(|| (std::path::PathBuf::from(db), id.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stamp_reads_like_a_transcripts_and_a_link_splits() {
        let stamp = StoreStamp {
            messages: 12,
            changed_ms: 99,
            parts: 40,
        };
        assert_eq!(stamp.text(), "12:99.40");
        assert_eq!(
            store_parts(Path::new("/w/cli/db/db.sqlite#sess_1"), "db.sqlite"),
            Some(("/w/cli/db/db.sqlite".into(), "sess_1".to_owned()))
        );
        assert_eq!(store_parts(Path::new("/w/db.sqlite#"), "db.sqlite"), None);
        assert_eq!(store_parts(Path::new("/w/a.jsonl"), "db.sqlite"), None);
    }
}

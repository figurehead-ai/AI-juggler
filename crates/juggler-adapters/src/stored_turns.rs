//! AJ-E3705 Part C: the turns of a conversation a tool keeps in a store,
//! reached by its link (`<store>#<id>`), for the readers that take a
//! conversation's path and know no tool: the last-messages read, the turn
//! review, the feed's summary, the diff stat ([`changes`]).
//!
//! The same reader each adapter's
//! [`juggler_adapter::ToolTranscripts::stored_turns`] answers with: the
//! stores below, one per adapter that declares
//! [`juggler_adapter::Capabilities::STORED_TURNS`] (the conformance kit
//! holds the two answers alike). Whether a store's turns are read at all
//! is the caller's gate (the adapter's declaration for that kind of App,
//! and Last messages on); a link that is no store's is `None`, and the
//! caller reads it as a transcript file.

use std::path::Path;

use juggler_adapter::stored_turns::{
    StoreStamp, StoredPart, StoredSpeaker, StoredTurns, StoredWindow,
};
use juggler_adapter::subagents::LinesChanged;

use crate::turn_changes::{FileChange, NAMES_MAX, SLACK_MS, TurnChanges};

/// One kind of store whose turns an adapter reads: a database of every
/// session (the `OpenCode` family's, `common::store_turns`), an index
/// whose rows point at each session's own log (Muse Code's,
/// [`crate::muse_turns`], AJ-E1616), or a session's record file with its
/// log beside it (Kimi Code's `state.json` and `agents/main/wire.jsonl`,
/// AJ-E1617; Grok Build's `summary.json` and `updates.jsonl`, AJ-E1618).
/// Hermes Agent's `state.db` (AJ-E1619) is a database of every session.
pub(crate) trait TurnStore: Sync {
    /// Whether `reference` is a link into this store.
    fn owns(&self, reference: &Path) -> bool;
    /// Its links are a session's record file (a log beside it holds the
    /// turns), not a link that names no file.
    fn record_is_file(&self) -> bool {
        false
    }
    /// The turns `window` names of the session it links to; `None` when
    /// it can't be read in the shape known (refused whole).
    fn read(&self, reference: &Path, window: StoredWindow) -> Option<StoredTurns>;
    /// What that session is now.
    fn stamp(&self, reference: &Path) -> Option<StoreStamp>;
}

/// An adapter's stored-turns answers in its `ToolTranscripts` impl
/// (`stored_turns`, `stored_turns_stamp`), both from its one store, so
/// each adapter states it in one line and answers as [`read`] does.
macro_rules! declare_stored_turns {
    ($store:path) => {
        fn stored_turns(
            &self,
            reference: &std::path::Path,
            window: juggler_adapter::stored_turns::StoredWindow,
        ) -> Option<juggler_adapter::stored_turns::StoredTurns> {
            crate::stored_turns::TurnStore::read(&$store, reference, window)
        }
        fn stored_turns_stamp(
            &self,
            reference: &std::path::Path,
        ) -> Option<juggler_adapter::stored_turns::StoreStamp> {
            crate::stored_turns::TurnStore::stamp(&$store, reference)
        }
    };
}
pub(crate) use declare_stored_turns;

/// Every store whose turns an adapter reads.
static STORES: [&dyn TurnStore; 6] = [
    &crate::zcode_sessions::TURNS,
    &crate::opencode_store::TURNS,
    &crate::muse_turns::TURNS,
    &crate::kimi_sessions::turns::TURNS,
    &crate::grok_turns::TURNS,
    &crate::hermes_turns::TURNS,
];

fn family_of(reference: &Path) -> Option<&'static dyn TurnStore> {
    // A link names no file (a file never answers one), and a record is
    // a file.
    let file = reference.is_file();
    STORES
        .iter()
        .copied()
        .find(|store| store.record_is_file() == file && store.owns(reference))
}

/// Whether `reference` is a link into a store whose turns are read.
#[must_use]
pub fn is_store(reference: &Path) -> bool {
    family_of(reference).is_some()
}

/// The turns `window` names of the conversation `reference` links to;
/// `None` when it links to no store read here, or the store can't be read
/// in the shape known.
#[must_use]
pub fn read(reference: &Path, window: StoredWindow) -> Option<StoredTurns> {
    family_of(reference)?.read(reference, window)
}

/// What that conversation is now (its stamp), from one small query.
#[must_use]
pub fn stamp(reference: &Path) -> Option<StoreStamp> {
    family_of(reference)?.stamp(reference)
}

/// What the turn that ended by `until` (the last one when `None`) of the
/// conversation `reference` links to changed, as
/// [`crate::turn_changes::turn_changes`] says it of a transcript: the
/// files its edit and write calls changed and their lines (files only when
/// one doesn't say). `None` when `reference` is no store read here;
/// `Some(None)` when the turn changed no file or can't be read.
#[must_use]
pub fn changes(reference: &Path, until: Option<i64>) -> Option<Option<TurnChanges>> {
    let family = family_of(reference)?;
    Some(
        family
            .read(reference, StoredWindow::Last)
            .and_then(|read| changes_in(&read, until)),
    )
}

/// The turn's changes in a read: from its request (the last one at or
/// before `until`) to the next.
fn changes_in(read: &StoredTurns, until: Option<i64>) -> Option<TurnChanges> {
    let start = read.turns.iter().rposition(|turn| {
        turn.speaker == StoredSpeaker::You
            && until.is_none_or(|until| turn.at_ms.is_some_and(|at| at <= until + SLACK_MS))
    })?;
    let calls = read.turns[start + 1..]
        .iter()
        .take_while(|turn| turn.speaker == StoredSpeaker::Assistant)
        .flat_map(|turn| &turn.parts)
        .filter_map(|part| match part {
            StoredPart::Call(call) if !call.failed && !call.changed.is_empty() => Some(call),
            _ => None,
        });
    let mut out = TurnChanges {
        start: read.turns[start].key,
        lines: Some(LinesChanged::default()),
        ..TurnChanges::default()
    };
    for call in calls {
        for path in &call.changed {
            let name = crate::tool_summary::tail_of_path(path);
            let at = if let Some(at) = out.per_file.iter().position(|file| file.name == name) {
                at
            } else {
                out.files += 1;
                if out.names.len() < NAMES_MAX {
                    out.names.push(name.clone());
                }
                out.per_file.push(FileChange {
                    name,
                    lines: Some(LinesChanged::default()),
                });
                out.per_file.len() - 1
            };
            let file = &mut out.per_file[at];
            match call.lines {
                Some(lines) if call.changed.len() == 1 => {
                    for sum in [file.lines.as_mut(), out.lines.as_mut()]
                        .into_iter()
                        .flatten()
                    {
                        sum.added += lines.added;
                        sum.removed += lines.removed;
                    }
                }
                // A call that doesn't say what it changed: files only.
                _ => {
                    file.lines = None;
                    out.lines = None;
                }
            }
        }
    }
    out.per_file.truncate(NAMES_MAX);
    (out.files > 0).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use juggler_adapter::stored_turns::{StoredCall, StoredTurn};

    fn turn(key: u64, speaker: StoredSpeaker, at: i64, parts: Vec<StoredPart>) -> StoredTurn {
        StoredTurn {
            key,
            speaker,
            at_ms: Some(at),
            model: None,
            parts,
        }
    }

    fn edit(path: &str, lines: Option<(u64, u64)>, failed: bool) -> StoredPart {
        StoredPart::Call(Box::new(StoredCall {
            tool: "Edit".into(),
            changed: vec![path.into()],
            lines: lines.map(|(added, removed)| LinesChanged { added, removed }),
            failed,
            done: true,
            ..StoredCall::default()
        }))
    }

    #[test]
    fn a_turns_edits_are_summed_per_file_and_a_silent_one_says_files_only() {
        let read = StoredTurns {
            turns: vec![
                turn(
                    1,
                    StoredSpeaker::You,
                    10_000,
                    vec![StoredPart::Words("fix".into())],
                ),
                turn(
                    2,
                    StoredSpeaker::Assistant,
                    20_000,
                    vec![edit("/w/src/a.rs", Some((5, 1)), false)],
                ),
                turn(
                    3,
                    StoredSpeaker::You,
                    30_000,
                    vec![StoredPart::Words("more".into())],
                ),
                turn(
                    4,
                    StoredSpeaker::Assistant,
                    40_000,
                    vec![
                        edit("/w/src/a.rs", Some((2, 2)), false),
                        edit("/w/src/b.rs", Some((9, 0)), false),
                        // A failed call changed nothing.
                        edit("/w/src/c.rs", Some((1, 0)), true),
                    ],
                ),
            ],
            ..StoredTurns::default()
        };
        let last = changes_in(&read, None).unwrap();
        assert_eq!(last.start, 3);
        assert_eq!(last.files, 2);
        assert_eq!(last.names, ["src/a.rs", "src/b.rs"]);
        assert_eq!(
            last.lines,
            Some(LinesChanged {
                added: 11,
                removed: 2
            })
        );
        let first = changes_in(&read, Some(25_000)).unwrap();
        assert_eq!(first.start, 1);
        assert_eq!(
            first.lines,
            Some(LinesChanged {
                added: 5,
                removed: 1
            })
        );
        let mut silent = read.clone();
        silent.turns[3].parts.push(edit("/w/src/d.rs", None, false));
        let silent = changes_in(&silent, None).unwrap();
        assert_eq!(silent.files, 3);
        assert_eq!(silent.lines, None, "files only");
        assert_eq!(changes_in(&read, Some(5)), None, "no request by then");
    }
}

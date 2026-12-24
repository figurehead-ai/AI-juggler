//! Where a session stands in the tree of who works for whom, by what its
//! rail row says: the one place this feature decides it, for the rows and
//! the counts alike.
//!
//! No rule of the rail's is written here. What needs the user is Needs
//! you's own list, a snoozed one left out ([`Needs`], as the rail, Home
//! and the bell read it); whether a session works or is paused is said by
//! the row its rail row is made from.

use std::collections::HashMap;

use serde::Serialize;
use ts_rs::TS;

use crate::features::conversations::dto::ConversationInfo;
use crate::features::notifications::{centre, needs};
use crate::features::sessions::dto::InstanceInfo;
use crate::features::sessions::read_model::working_now;
use crate::state::AppState;

/// Where a session stands, in the tree's order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub enum Standing {
    /// It works now.
    Working,
    /// It waits for the user: a need Needs you counts.
    Waiting,
    /// It stopped partway, out of usage: calm, and not finished.
    Paused,
    /// None of these.
    #[default]
    Finished,
}

impl Standing {
    /// Its heading's word.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Working => "working",
            Self::Waiting => "waiting",
            Self::Paused => "paused",
            Self::Finished => "finished",
        }
    }

    /// Of one that needs `need`, `works` now, or is `paused`: a need the
    /// rail counts first ("Done, review it" is a note it doesn't), as its
    /// row says why it needs you over what it is doing.
    #[must_use]
    pub fn of(need: Option<&Need>, works: bool, paused: bool) -> Self {
        if need.is_some_and(Need::counts) {
            Self::Waiting
        } else if works {
            Self::Working
        } else if paused {
            Self::Paused
        } else {
            Self::Finished
        }
    }
}

/// The states that count as working now, in the words the UI reads
/// (`conversations::scan::State::word`).
///
/// "Working in background" (its reply ended, a command or a watcher it
/// started still runs) belongs here once a session's state can say it.
const WORKING: &[&str] = &["working"];

/// The state of a session that waits on the user.
const ASKS_YOU: &str = "asks_you";

/// Whether an open session in `state` works now.
#[must_use]
pub fn works(state: Option<&str>) -> bool {
    state.is_some_and(|word| WORKING.contains(&word))
}

/// Whether AI Juggler's own session works now, as the rail reads it: its
/// need is Needs you's to say (a snoozed one is none).
#[must_use]
pub fn own_works(row: &InstanceInfo) -> bool {
    working_now(&InstanceInfo {
        needs_attention: None,
        ..row.clone()
    })
}

/// Why a session needs the user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Need {
    /// Needs you's word (`asks`, `limit`, `stuck`, …).
    pub kind: String,
    /// It was worked out, not reported.
    pub probably: bool,
}

impl Need {
    fn new(kind: &str, probably: bool) -> Self {
        Self {
            kind: kind.to_owned(),
            probably,
        }
    }

    /// Of a session with no rail row yet, from its state alone.
    #[must_use]
    pub fn asking(state: Option<&str>, probably: bool) -> Option<Self> {
        (state == Some(ASKS_YOU)).then(|| Self::new("asks", probably))
    }

    /// Whether the rail counts it (D-117: a note is listed, never counted).
    #[must_use]
    pub fn counts(&self) -> bool {
        centre::attention_level(&self.kind, centre::LevelFacts::default()) >= 2
    }
}

/// Needs you now, by what each is about, the snoozed ones left out.
pub struct Needs(HashMap<String, Need>);

impl Needs {
    /// As stored now.
    #[must_use]
    pub fn read(state: &AppState) -> Self {
        let rows = state
            .storage
            .lock()
            .map(|storage| centre::open_needs(&storage, crate::commands::now_millis(), usize::MAX))
            .unwrap_or_default();
        Self(
            rows.into_iter()
                .map(|row| {
                    let probably = row.facts.probably == Some(true);
                    (row.subject, Need::new(&row.kind, probably))
                })
                .collect(),
        )
    }

    /// An own session's. Needs you leaves out what the rail doesn't list
    /// (archived, its project forgotten): that one says its own.
    #[must_use]
    pub fn own(&self, row: &InstanceInfo) -> Option<Need> {
        if row.unlisted.is_some() {
            return needs::session_kind(row).map(|kind| Need::new(kind, kind == "stuck"));
        }
        self.0.get(&format!("s:{}", row.id)).cloned()
    }

    /// Another app's session's, by the same rule.
    #[must_use]
    pub fn theirs(&self, row: &ConversationInfo) -> Option<Need> {
        if row.unlisted.is_some() || row.archived_here {
            return needs::conversation_kind(row, None).map(|kind| Need::new(kind, row.probably));
        }
        self.0
            .get(&format!("c:{}/{}", row.account_id, row.id))
            .cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_need_the_rail_counts_comes_first_and_a_note_moves_nothing() {
        let need = |kind: &str| Need::new(kind, false);
        for kind in ["asks", "limit", "resume", "stuck", "failed"] {
            assert_eq!(
                Standing::of(Some(&need(kind)), true, true),
                Standing::Waiting,
                "{kind}"
            );
        }
        let review = need("review");
        assert_eq!(
            Standing::of(Some(&review), false, false),
            Standing::Finished
        );
        assert_eq!(Standing::of(None, true, false), Standing::Working);
        assert_eq!(Standing::of(None, false, true), Standing::Paused);
    }
}

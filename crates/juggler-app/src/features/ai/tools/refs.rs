//! ADR-0040 §3.5: the run's ref table. Every record a run may name has a
//! handle the app issued: the question's chips (`@1`, `@2`) and every row
//! a tool returned (`r1`, `r2`, …, stable for the whole run, a
//! sub-agent's imported). The model sees handles, never raw ids or paths;
//! a tool given a handle the table doesn't hold gets `UnknownRef`.

use serde::{Deserialize, Serialize};

use super::Row;
use crate::features::bot::dto::BotRowKind;

/// What a reference names (ADR-0040 §7): the owning module's kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub enum RefKind {
    /// A post in Home's feed (`n:12`, `l:34`, `w:56`, `t:78`, `m:90`, …).
    FeedItem,
    /// A session.
    Session,
    /// A task.
    Task,
    /// An Account.
    Account,
    /// A project.
    Project,
    /// A pool.
    Pool,
    /// An App (a desktop app or profile, a CLI folder).
    App,
    /// Something the user told Bot to remember.
    Memory,
}

impl RefKind {
    /// Its word in the model's lines and the step list.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::FeedItem => "feed item",
            Self::Session => "session",
            Self::Task => "task",
            Self::Account => "account",
            Self::Project => "project",
            Self::Pool => "pool",
            Self::App => "app",
            Self::Memory => "memory",
        }
    }

    /// The kind a result row is.
    #[must_use]
    pub const fn of_row(kind: BotRowKind) -> Self {
        match kind {
            BotRowKind::Session => Self::Session,
            BotRowKind::Task => Self::Task,
            BotRowKind::Account => Self::Account,
            BotRowKind::Memory => Self::Memory,
            BotRowKind::FeedItem => Self::FeedItem,
            BotRowKind::Pool => Self::Pool,
            BotRowKind::App => Self::App,
            BotRowKind::Project => Self::Project,
        }
    }
}

/// A handle as the model writes it (`@1`, `r3`).
pub type Handle = String;

/// What a handle names: a kind and the owning module's id; ids only.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Issued {
    /// Its kind.
    pub kind: RefKind,
    /// The owning module's id.
    pub id: String,
    /// Its name as shown (a chip's, or the row's title after the guard);
    /// never an instruction to the model.
    pub name: String,
}

/// The longest handle said back to the model (an unknown one is cut).
const HANDLE_SHOWN: usize = 12;

/// `handle` as it is said back in an error: cut, and only handle-like
/// characters, so an error can't carry the model's text into a prompt.
#[must_use]
pub fn shown_handle(handle: &str) -> String {
    handle
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '@')
        .take(HANDLE_SHOWN)
        .collect()
}

/// A handle as the model may write it, bare: surrounding spaces,
/// brackets and quotes off (`[r4]`, `'r4'`, `“@1”` name `r4` and `@1`;
/// 0.5.7, must 45 on Reports: refs copied with their brackets from the
/// text read as made-up ones). Every lookup takes it.
#[must_use]
pub fn bare(handle: &str) -> &str {
    handle.trim().trim_matches(|c: char| {
        c.is_whitespace()
            || matches!(
                c,
                '[' | ']' | '(' | ')' | '"' | '\'' | '`' | '“' | '”' | '‘' | '’'
            )
    })
}

/// The run's ref table (ADR-0040 §3.5).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RefTable {
    /// The question's chips, `@1` first.
    chips: Vec<Issued>,
    /// Every row a tool returned, `r1` first, with the row as it was
    /// returned (the answer's check reads these).
    rows: Vec<(Issued, Row)>,
}

impl RefTable {
    /// A table holding the question's chips.
    #[must_use]
    pub fn with_chips(chips: Vec<Issued>) -> Self {
        Self {
            chips,
            rows: Vec::new(),
        }
    }

    /// The record `handle` names.
    #[must_use]
    pub fn get(&self, handle: &str) -> Option<&Issued> {
        let handle = bare(handle);
        if let Some(n) = handle.strip_prefix('@') {
            let n: usize = n.parse().ok()?;
            return self.chips.get(n.checked_sub(1)?);
        }
        self.row_at(handle).map(|(issued, _)| issued)
    }

    fn row_at(&self, handle: &str) -> Option<&(Issued, Row)> {
        let n: usize = handle.strip_prefix('r')?.parse().ok()?;
        self.rows.get(n.checked_sub(1)?)
    }

    /// The row `handle` names (`rN` only).
    #[must_use]
    pub fn row(&self, handle: &str) -> Option<&Row> {
        self.row_at(bare(handle)).map(|(_, row)| row)
    }

    /// Issues a handle for `row`: the one it already has when the same
    /// record was returned before (stable for the run), the row then kept
    /// as now read.
    pub fn issue(&mut self, row: &Row) -> Handle {
        let kind = RefKind::of_row(row.kind);
        if let Some(at) = self
            .rows
            .iter()
            .position(|(issued, _)| issued.kind == kind && issued.id == row.id)
        {
            if let Some(slot) = self.rows.get_mut(at) {
                slot.1 = row.clone();
            }
            return format!("r{}", at + 1);
        }
        self.rows.push((
            Issued {
                kind,
                id: row.id.clone(),
                name: row.title.clone(),
            },
            row.clone(),
        ));
        format!("r{}", self.rows.len())
    }

    /// The question's chips, in order.
    #[must_use]
    pub fn chips(&self) -> &[Issued] {
        &self.chips
    }

    /// Every issued row, in handle order (`r1` first): the answer's check
    /// numbers them as their handles.
    pub fn rows(&self) -> impl Iterator<Item = &Row> {
        self.rows.iter().map(|(_, row)| row)
    }

    /// How many rows were issued: the run's distinct records.
    #[must_use]
    pub fn issued(&self) -> usize {
        self.rows.len()
    }

    /// The handle of the row naming `kind` and `id`, if issued.
    #[must_use]
    pub fn handle_of(&self, kind: RefKind, id: &str) -> Option<Handle> {
        self.rows
            .iter()
            .position(|(issued, _)| issued.kind == kind && issued.id == id)
            .map(|at| format!("r{}", at + 1))
    }
}

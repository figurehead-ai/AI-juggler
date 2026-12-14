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

    /// The row kind it is (the inverse of [`Self::of_row`]).
    #[must_use]
    pub const fn row_kind(self) -> BotRowKind {
        match self {
            Self::Session => BotRowKind::Session,
            Self::Task => BotRowKind::Task,
            Self::Account => BotRowKind::Account,
            Self::Memory => BotRowKind::Memory,
            Self::FeedItem => BotRowKind::FeedItem,
            Self::Pool => BotRowKind::Pool,
            Self::App => BotRowKind::App,
            Self::Project => BotRowKind::Project,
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

/// What a name said as a handle names ([`by_name`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ByName {
    /// Exactly one record.
    One(Issued),
    /// Several records, or names near it: the model picks (at most
    /// [`CANDIDATES`]).
    Several(Vec<Issued>),
    /// Nothing like it.
    Unknown,
}

/// The most candidates a refused name offers.
pub const CANDIDATES: usize = 5;

/// What `said` names in `world` (0.5.7 ship bar): the one record whose
/// name it is (its whole title, or the title's first part before " · "),
/// any case; else the record a name the user gave names (`aliases`, the
/// memory's rows: "the stripe one" names "checkout-tests"); else, when
/// several records have that name or names near it (the same letters
/// and digits, one holding the other: "birchmobilea"), those, for the
/// model to pick. A handle's shape (`r4`, `@1`) or a hidden name is never
/// matched.
#[must_use]
pub fn by_name(world: &crate::features::bot::world::World, aliases: &[Row], said: &str) -> ByName {
    // 0.5.7 (the control run, must 39: "Alder · Claude (old)" lost its
    // ")" to the trim and named both Alder accounts): the name as written
    // first.
    let written = said.trim().to_lowercase();
    let said = bare(said).to_lowercase();
    let handle_like = |s: &str| {
        s.strip_prefix(['r', '@'])
            .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
    };
    if said.is_empty() || handle_like(&said) {
        return ByName::Unknown;
    }
    let first = |title: &str| {
        title
            .to_lowercase()
            .split(" \u{b7} ")
            .next()
            .unwrap_or("")
            .trim()
            .to_owned()
    };
    let mut all: Vec<Issued> = world
        .accounts
        .iter()
        .chain(&world.sessions)
        .chain(&world.tasks)
        .chain(&world.pools)
        .filter(|row| !row.name_hidden)
        .map(|row| Issued {
            kind: RefKind::of_row(row.kind),
            id: row.id.clone(),
            name: row.title.clone(),
        })
        .chain(world.projects.iter().map(|p| Issued {
            kind: RefKind::Project,
            id: p.id.clone(),
            name: p.name.clone(),
        }))
        .collect();
    all.dedup_by(|a, b| a.kind == b.kind && a.id == b.id);
    let named = |key: &str| -> Vec<Issued> {
        all.iter()
            .filter(|i| i.name.to_lowercase() == key || first(&i.name) == key)
            .cloned()
            .collect()
    };
    let exact = Some(named(&written))
        .filter(|found| found.len() == 1)
        .unwrap_or_else(|| named(&said));
    match exact.len() {
        1 => return ByName::One(exact.into_iter().next().unwrap_or_else(|| unreachable!())),
        0 => {}
        _ => return ByName::Several(exact.into_iter().take(CANDIDATES).collect()),
    }
    // A name the user gave: the record it is about, when that is one.
    let given: Vec<Issued> = aliases
        .iter()
        .filter(|row| {
            row.memory_key
                .as_deref()
                .is_some_and(|k| k.starts_with("alias:"))
                && row.title.to_lowercase() == said
        })
        .filter_map(|row| row.about.as_deref())
        .flat_map(|about| named(&about.to_lowercase()))
        .collect();
    if let [one] = given.as_slice() {
        return ByName::One(one.clone());
    }
    let letters = |s: &str| -> String {
        s.chars()
            .filter(char::is_ascii_alphanumeric)
            .flat_map(char::to_lowercase)
            .collect()
    };
    let said_letters = letters(&said);
    if said_letters.len() < 4 {
        return ByName::Unknown;
    }
    // A name holding what was said (a cut handle) first, then a name it
    // holds.
    let mut near: Vec<(bool, Issued)> = all
        .iter()
        .filter_map(|i| {
            let name = letters(&first(&i.name));
            let holds = name.contains(&said_letters);
            (name.len() >= 4 && (holds || said_letters.contains(&name)))
                .then(|| (!holds, i.clone()))
        })
        .collect();
    near.sort_by_key(|(later, _)| *later);
    let near: Vec<Issued> = near.into_iter().map(|(_, i)| i).take(CANDIDATES).collect();
    if near.is_empty() {
        ByName::Unknown
    } else {
        ByName::Several(near)
    }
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

    /// A handle for a record a refused name offered (its row as named,
    /// until a tool reads it): the one it already has when issued.
    pub fn issue_named(&mut self, issued: &Issued) -> Handle {
        if let Some(handle) = self.handle_of(issued.kind, &issued.id) {
            return handle;
        }
        let row = crate::features::bot::world::empty_row(
            issued.kind.row_kind(),
            issued.id.clone(),
            issued.name.clone(),
        );
        self.issue(&row)
    }

    /// 0.5.7: what a refused name is told, never a refusal with nothing
    /// to go on: each record it may be (`of`) with the handle this run now
    /// issues, so the next step picks one. The words passed aren't said
    /// back (a reply repeated them as a fact).
    pub fn offer(&mut self, of: &[Issued]) -> String {
        let picks: Vec<String> = of
            .iter()
            .map(|i| {
                format!(
                    "{} ({} \u{201c}{}\u{201d})",
                    self.issue_named(i),
                    i.kind.word(),
                    i.name
                )
            })
            .collect();
        format!(
            "unknown_ref: pick one of these by its handle and call again: {}",
            picks.join("; ")
        )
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

    /// 0.5.9 (AJ-E3872): the handles [`Self::issue`] gives `rows` when
    /// they are issued in this order, so a tool's facts name each record
    /// by the handle the loop issues its rows (the `world` tool).
    #[must_use]
    pub fn would_issue(&self, rows: &[Row]) -> Vec<Handle> {
        let mut fresh: Vec<(RefKind, &str)> = Vec::new();
        rows.iter()
            .map(|row| {
                let kind = RefKind::of_row(row.kind);
                if let Some(handle) = self.handle_of(kind, &row.id) {
                    return handle;
                }
                let at = fresh
                    .iter()
                    .position(|(k, id)| *k == kind && *id == row.id)
                    .unwrap_or_else(|| {
                        fresh.push((kind, row.id.as_str()));
                        fresh.len() - 1
                    });
                format!("r{}", self.rows.len() + at + 1)
            })
            .collect()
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

//! The Bot memory screen (0.5.6; Bot memory v2 §9, 0.5.10): what Bot
//! keeps, as **memories, not things**: Patterns, Facts, what the user
//! said, Watches, Rules and what Bot noticed while idle, each a named,
//! consolidated sentence with its counts and dates, grouped by what it is
//! about, a page at a time; one memory opened (where it came from, why
//! it's kept, its tier, the dated events it rests on, when Bot used it,
//! older versions, what it's connected to); the upkeep log
//! ([`super::dream_log`]) and the map ([`super::memory_map`]).
//!
//! **Kinds are data.** Which node kinds are rows, of which sort, and how
//! each says its words come from the registry
//! ([`crate::features::ai::world::pack`]: `listed_kinds`, `records`,
//! `Said`); core's SQL reads them as a [`Listing`]. No `match` over a kind
//! name here.
//!
//! **A row can't be meaningless** (the maintainer, 2026-12-14: "A account
//! · went very well" many times over). [`row_of`] refuses a row without a
//! named subject (its name snapshot, or the user), without a sentence
//! (what happened or holds, whole: a name or value it needs and can't have
//! leaves it out) or without a date. An entity is never a row (it is a
//! row's chip, a filter and a node on the map); a score is never a row's
//! words.
//!
//! **Bounded and stored:** the tiles are one grouped count; a page is at
//! most [`PAGE`] rows by a keyset cursor, with one read of the names its
//! sentences and chips need (the entities' name snapshots, `props.name`)
//! and one of its links; nothing re-reads notices or gathers the world per
//! row. A detail reads one memory, its dated evidence (at most the
//! [`EVIDENCE_SHOWN`] newest), its last [`USES_SHOWN`] uses, its versions
//! and a one-step map.
//!
//! **PAT-USE (the screen's usability reasoning, 6 points):**
//! 1. *Who and when:* the multi-subscription user who wants to know what
//!    Bot believes about their Accounts and projects, after a week of
//!    work or when an answer surprised them.
//! 2. *Task:* see what Bot keeps about one thing, check it against what
//!    happened, and correct or forget what is wrong.
//! 3. *Path:* one tab of the Bot page; the subjects' side column picks a
//!    thing; each row says the whole fact in one sentence, its second line
//!    says what kind of memory it is, how many events it rests on, where
//!    it came from, its tier and when Bot last used it; opening it lists
//!    the dated events with a door to their record.
//! 4. *Errors prevented:* no row without a name and a date, so nothing
//!    reads "A account"; Forget names what it forgets; Correct starts a
//!    new note in the user's words rather than editing Bot's evidence.
//! 5. *Feedback:* counts on the sort filters and subjects; a forgotten row
//!    leaves the list at once; an empty filter says so in words.
//! 6. *Accessibility and load:* every chip and action is a real button
//!    with a name; the list is the map's text alternative; pages of 20,
//!    subjects paged too; light and dark at AA contrast.

use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, LazyLock};

use juggler_core::storage::Storage;
use juggler_core::storage::memory::screen::{
    EntityRow, ItemRow, ListedKind, Listing, ScreenFilter, ScreenTier,
};
use juggler_core::storage::memory::world_names::NAME_PROP as NAME;
use juggler_core::storage::memory::{Actor, Kind, Record};
use serde::Serialize;
use serde_json::Value;

use super::dto::{BotMemoryInfo, BotRowKind};
use super::memory_map::BotMemoryMapInfo;
use crate::error::{AppError, AppResult};
use crate::features::ai::memory::memory_error;
use crate::features::ai::world::identity::Identity;
use crate::features::ai::world::lifecycle::RETIRED_AT as RETIRED;
use crate::features::ai::world::memories;
use crate::features::ai::world::pack::{self, Said, Sort};
use crate::features::ai::world::resolve::quoted;
use crate::paging::{Page, PageRequest, SortKey};
use crate::state::AppState;

/// Rows in a page unless asked (the mock: "Show 20 more").
pub const PAGE: usize = 20;
/// Subjects in a page of the side column unless asked.
pub const SUBJECTS_PAGE: usize = 12;
/// The uses a detail lists (the rest are counted).
pub const USES_SHOWN: u32 = 3;
/// The dated events a detail lists (the rest are counted).
pub const EVIDENCE_SHOWN: usize = 10;
/// The chips a row shows beside its subject.
pub const CHIPS_SHOWN: u32 = 3;

/// The links a memory names its entities by.
const CHIP_LINKS: &[&str] = &["involves", "about"];

/// One entity as a row names it: its kind's word and its name, and how
/// its page opens.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotMemoryChipInfo {
    /// Its node key (the subject filter and the map read it).
    pub key: String,
    /// Its kind.
    pub kind: String,
    /// Its kind's word ("Account").
    pub word: String,
    /// Its name ("Work"; the user: "You").
    pub name: String,
    /// The Bot row kind its page opens as, if it has one.
    pub row: Option<BotRowKind>,
    /// Its id (its page is opened by it).
    pub id: String,
    /// Its record is gone (retired): named from its snapshot, no page.
    pub gone: bool,
}

/// One sort's filter and its count.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotMemorySortInfo {
    /// Its code (`pattern`, `state`, …, `reflection`).
    pub sort: String,
    /// Its word ("Pattern", "Bot noticed").
    pub word: String,
    /// Its rows, not put away.
    pub count: u32,
}

/// The tiles and filters.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotMemorySummaryInfo {
    /// Short-term: new, not reused yet.
    pub short: u32,
    /// Mid-term: reused.
    pub mid: u32,
    /// Long-term: kept until forgotten.
    pub long: u32,
    /// Put away by the upkeep (kept, out of Bot's answers).
    pub away: u32,
    /// Each sort with rows, in the registry's order, reflections last.
    pub sorts: Vec<BotMemorySortInfo>,
    /// What the user told Bot (Forget everything forgets it).
    pub told: u32,
    /// What Bot noticed from what the user does (Forget everything
    /// forgets it too).
    pub noticed: u32,
    /// Questions in the conversation.
    pub questions: u32,
    /// Watches kept (they are listed in Watches).
    pub watches: u32,
    /// Learn from what I do is on.
    pub learning: bool,
    /// The forget sheet's backup words, word for word.
    pub forget_and_backups: String,
}

/// One memory of the list.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotMemoryItemInfo {
    /// Its node key (the detail and the map are read by it).
    pub key: String,
    /// Its sort's code, or `reflection` for what the model wrote.
    pub sort: String,
    /// That sort's word ("Pattern", "Fact", "You said", "Watch", "Rule",
    /// "Bot noticed").
    pub sort_word: String,
    /// The world model's kind.
    pub kind: String,
    /// The sentence Bot itself uses ("Account “Work” hit its usage limit
    /// 7 times on 5 days since 1 Dec, mostly Thursday afternoon").
    pub text: String,
    /// What it is about (its group on the list).
    pub subject: BotMemoryChipInfo,
    /// The other things it names.
    pub chips: Vec<BotMemoryChipInfo>,
    /// The dated events (or sources) it rests on, in all.
    pub events: u32,
    /// Where it came from, in words.
    pub from_words: String,
    /// `short`, `mid` or `long`.
    pub tier: String,
    /// When the upkeep put it away, if it did.
    #[ts(type = "number | null")]
    pub away_ms: Option<i64>,
    /// When it last happened, was said or learned.
    #[ts(type = "number")]
    pub at_ms: i64,
    /// When Bot last used it.
    #[ts(type = "number | null")]
    pub used_ms: Option<i64>,
    /// How often Bot used it (at least).
    pub uses: u32,
    /// For what the user told Bot: the memory as the rest of Bot shows it
    /// (its words, Edit and Forget).
    pub memory: Option<BotMemoryInfo>,
    /// For what Bot noticed from the user's actions: its key for Forget
    /// (not learned again for 90 days).
    pub noticed_key: Option<String>,
    /// Why Bot noticed it.
    pub why: Option<String>,
    /// The user told Bot this: permanent, only the user changes or forgets
    /// it (the maintainer's rule, 2026-12-06; dreaming never moves it).
    pub permanent: bool,
    /// Forget works on it here; when not, why not (in words).
    pub forget_blocked: Option<String>,
}

/// A turn a memory came from or was used in.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotMemoryUseInfo {
    /// The turn's id (the conversation opens at it).
    pub turn: String,
    /// When it was asked.
    #[ts(type = "number")]
    pub at_ms: i64,
    /// The question (empty once cleared).
    pub question: String,
}

/// An older version of a memory.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotMemoryVersionInfo {
    /// Its words.
    pub text: String,
    /// When it was said.
    #[ts(type = "number")]
    pub at_ms: i64,
}

/// One dated event a memory rests on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotMemoryEvidenceInfo {
    /// When it happened.
    #[ts(type = "number")]
    pub at_ms: i64,
    /// What its source record says, while it is kept ("Work hit its
    /// weekly limit"); empty once the record is gone.
    pub words: String,
    /// Its source record is still kept.
    pub kept: bool,
    /// What its record is from (its session, else its project), while that
    /// still has a name and a page: the line opens it.
    pub source: Option<BotMemoryChipInfo>,
}

/// One memory opened.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotMemoryDetailInfo {
    /// The memory.
    pub item: BotMemoryItemInfo,
    /// Where it came from: the turn it was said in.
    pub from: Option<BotMemoryUseInfo>,
    /// Where it came from, in words.
    pub from_words: String,
    /// Why it's kept.
    pub why_kept: String,
    /// How it moves between tiers (by its kind's rules).
    pub moves: String,
    /// The dated events it rests on, newest first.
    pub evidence: Vec<BotMemoryEvidenceInfo>,
    /// Events not listed.
    pub evidence_more: u32,
    /// The last uses, newest first.
    pub uses: Vec<BotMemoryUseInfo>,
    /// Uses not listed.
    pub uses_more: u32,
    /// Older versions, newest first.
    pub versions: Vec<BotMemoryVersionInfo>,
    /// What it is connected to, one step out.
    pub map: BotMemoryMapInfo,
}

/// One subject of the side column.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotMemorySubjectInfo {
    /// The thing.
    pub subject: BotMemoryChipInfo,
    /// Its memories under the filter.
    pub rows: u32,
}

fn count(n: u64) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

fn storage_error(error: juggler_core::storage::memory::MemoryError) -> AppError {
    memory_error(error)
}

fn bad(message: &str) -> AppError {
    AppError::Validation {
        subject: "memory",
        message: message.to_owned(),
    }
}

/// The user's entity key (the self-named entity): the subject of a
/// memory with none of its own.
fn you() -> String {
    pack::kinds()
        .iter()
        .find(|k| k.self_named)
        .and_then(|k| pack::entity_key(k.name, k.strong_key))
        .unwrap_or_default()
}

/// What the screen lists, from the registry (built once).
#[must_use]
pub fn listing() -> &'static Listing {
    static LISTING: LazyLock<Listing> = LazyLock::new(|| {
        let mut kinds = Vec::new();
        for k in pack::listed_kinds() {
            if k.said == Said::Record {
                kinds.extend(pack::records().iter().map(|r| ListedKind {
                    kind: k.name.to_owned(),
                    record: Some(r.name.to_owned()),
                    sort: r.sort.code().to_owned(),
                    label: false,
                }));
            } else {
                kinds.push(ListedKind {
                    kind: k.name.to_owned(),
                    record: None,
                    sort: k.sort.code().to_owned(),
                    label: k.said == Said::Label,
                });
            }
        }
        let mins: Vec<(&str, u32)> = pack::events()
            .iter()
            .map(|e| (e.name, e.pattern_min))
            .collect();
        let says: Vec<(&str, &str)> = pack::events()
            .iter()
            .map(|e| (e.name, e.sentence))
            .chain(pack::predicates().iter().map(|p| (p.name, p.sentence)))
            .collect();
        Listing::new(&kinds, &mins, &says, &you(), pack::REFLECTION)
    });
    &LISTING
}

/// A sort code's word ("Pattern"; the reflection code: "Bot noticed").
#[must_use]
pub fn sort_word(code: &str) -> &'static str {
    if code == pack::REFLECTION {
        return pack::REFLECTION_WORD;
    }
    Sort::of_code(code).map_or("", Sort::word)
}

/// The tiles and filters (one grouped count, two record counts).
///
/// # Errors
///
/// Storage failures.
pub fn summary(storage: &Storage) -> AppResult<BotMemorySummaryInfo> {
    let screen = storage.memory_screen();
    let counts = if storage.world().installed() {
        screen.listed(listing()).counts().map_err(storage_error)?
    } else {
        juggler_core::storage::memory::screen::ScreenCounts::default()
    };
    let order = Sort::ALL
        .iter()
        .filter(|s| s.listed())
        .map(|s| s.code())
        .chain([pack::REFLECTION]);
    let sorts = order
        .filter_map(|code| {
            let n = counts.sort(code);
            (n > 0).then(|| BotMemorySortInfo {
                sort: code.to_owned(),
                word: sort_word(code).to_owned(),
                count: count(n),
            })
        })
        .collect();
    let records = |kinds: &[Kind]| {
        let codes: Vec<&str> = kinds.iter().map(|k| k.as_str()).collect();
        screen.current_records(&codes).map_or(0, count)
    };
    Ok(BotMemorySummaryInfo {
        short: count(counts.short),
        mid: count(counts.mid),
        long: count(counts.long),
        away: count(counts.away),
        sorts,
        told: records(&[Kind::Preference, Kind::Note]),
        noticed: records(&[Kind::Observed]),
        questions: storage.chat().count().map_or(0, |c| c.turns),
        watches: super::commands::kept_watches(storage),
        learning: crate::features::learning::enabled(storage),
        forget_and_backups: crate::features::ai::memory::FORGET_AND_BACKUPS.to_owned(),
    })
}

/// One memory the screen lists, as Bot's memory topic reads it: the row
/// as the list shows it, and the predicate a State says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BotListed {
    /// The row, as the list shows it.
    pub item: BotMemoryItemInfo,
    /// A State's predicate (`usual_account`, `report_pref`, …).
    pub predicate: Option<String>,
}

/// 0.5.11 (the control run on Bot's memory rows 1–3 and 42: the topic
/// counted facts it never named): the rows of `sort` the list shows, put
/// away ones aside, read through the screen's own listing, sentences and
/// refusals ([`row_of`]), at most `limit`, the most recently used first:
/// what the screen shows and what Bot is given about its memory come
/// from one reader.
#[must_use]
pub fn listed_for_bot(storage: &Storage, sort: &str, limit: u32, now_ms: i64) -> Vec<BotListed> {
    if !storage.world().installed() {
        return Vec::new();
    }
    let Ok(filter) = filter_of(None, Some(sort), None, None) else {
        return Vec::new();
    };
    let screen = storage.memory_screen();
    let mut rows = screen
        .listed(listing())
        .page(&filter, None, limit)
        .unwrap_or_default();
    rows.sort_by(|a, b| b.rank().cmp(&a.rank()).then(b.id.cmp(&a.id)));
    let (names, links) = names_for(storage, &rows);
    rows.iter()
        .filter_map(|row| {
            let item = row_of(storage, &names, &links, row, now_ms)?;
            let predicate = row
                .props
                .get("predicate")
                .and_then(Value::as_str)
                .map(str::to_owned);
            Some(BotListed { item, predicate })
        })
        .collect()
}

/// [`listed_for_bot`] for these nodes, in this order, as the list shows
/// each (0.5.11: Bot's memory lines name the strongest Patterns,
/// [`crate::features::ai::world::memories::strongest_patterns`], never the
/// list's latest page re-sorted). Those the list doesn't show are left out.
#[must_use]
pub fn listed_for_bot_keys(storage: &Storage, keys: &[String], now_ms: i64) -> Vec<BotListed> {
    if !storage.world().installed() {
        return Vec::new();
    }
    let screen = storage.memory_screen();
    let listed = screen.listed(listing());
    let rows: Vec<ItemRow> = keys
        .iter()
        .filter_map(|key| listed.item(key).ok().flatten())
        .collect();
    let (names, links) = names_for(storage, &rows);
    rows.iter()
        .filter_map(|row| {
            let item = row_of(storage, &names, &links, row, now_ms)?;
            let predicate = row
                .props
                .get("predicate")
                .and_then(Value::as_str)
                .map(str::to_owned);
            Some(BotListed { item, predicate })
        })
        .collect()
}

/// The filter the screen asked for.
///
/// # Errors
///
/// A tier, sort or subject this screen doesn't have.
pub fn filter_of<'a>(
    tier: Option<&str>,
    sort: Option<&'a str>,
    subject: Option<&'a str>,
    words: Option<&'a str>,
) -> AppResult<ScreenFilter<'a>> {
    let tier = tier
        .map(|t| ScreenTier::parse(t).ok_or_else(|| bad("not_a_tier")))
        .transpose()?;
    if let Some(code) = sort
        && sort_word(code).is_empty()
    {
        return Err(bad("not_a_sort"));
    }
    if let Some(key) = subject
        && pack::kind_of_key(key).is_none_or(|k| k.sort != Sort::Entity)
    {
        return Err(bad("not_a_subject"));
    }
    Ok(ScreenFilter {
        tier,
        sort,
        subject,
        words: words.map(str::trim).filter(|w| !w.is_empty()),
    })
}

/// The names a page's sentences and chips need, read in one go: each
/// entity's name snapshot (Bot memory v2 §5: `props.name`, refreshed at
/// every sync), and which of them are retired.
#[derive(Debug, Default)]
pub struct Names {
    entities: HashMap<String, EntityRow>,
}

impl Names {
    /// The entities of `keys`.
    #[must_use]
    pub fn read(storage: &Storage, keys: &BTreeSet<String>) -> Self {
        let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
        let rows = storage.memory_screen().entities(&keys).unwrap_or_default();
        Self {
            entities: rows.into_iter().map(|e| (e.key.clone(), e)).collect(),
        }
    }

    /// An entity as a chip; `None` when it can't be named (no snapshot:
    /// never "A account").
    #[must_use]
    pub fn chip(&self, key: &str) -> Option<BotMemoryChipInfo> {
        let kind = pack::kind_of_key(key).filter(|k| k.sort == Sort::Entity)?;
        let row = self.entities.get(key);
        let name = if kind.self_named {
            kind.word.to_owned()
        } else {
            row.and_then(|e| e.props.get(NAME).and_then(Value::as_str))
                .map(str::trim)
                .filter(|n| !n.is_empty())?
                .to_owned()
        };
        let id = row
            .and_then(|e| e.props.get("id").and_then(Value::as_str))
            .map(str::to_owned)
            .or_else(|| key.split_once(':').map(|(_, id)| id.to_owned()))
            .unwrap_or_default();
        let gone =
            row.is_some_and(|e| e.closed || e.props.get(RETIRED).is_some_and(|v| !v.is_null()));
        Some(BotMemoryChipInfo {
            key: key.to_owned(),
            kind: kind.name.to_owned(),
            word: kind.word.to_owned(),
            name,
            // The registry names it by its wire name, as serde reads it.
            row: kind
                .row
                .filter(|_| !gone)
                .and_then(|wire| serde_json::from_value(Value::from(wire)).ok()),
            id,
            gone,
        })
    }

    /// An entity in a sentence's words: `Account “Work”`, `You`.
    #[must_use]
    pub fn said(&self, key: &str) -> Option<String> {
        let chip = self.chip(key)?;
        let kind = pack::kind(&chip.kind)?;
        Some(if kind.self_named {
            chip.name
        } else {
            format!("{} {}", chip.word, quoted(&chip.name))
        })
    }
}

/// The entity keys a node's sentence may name: its subject, the values
/// every occurrence shared, its object.
pub(crate) fn named_in(props: &Value, out: &mut BTreeSet<String>) {
    let mut add = |v: &Value| {
        if let Some(text) = v.as_str()
            && pack::kind_of_key(text).is_some_and(|k| k.sort == Sort::Entity)
        {
            out.insert(text.to_owned());
        }
    };
    for name in ["subject", "object"] {
        if let Some(v) = props.get(name) {
            add(v);
        }
    }
    for group in ["same", "roles"] {
        if let Some(map) = props.get(group).and_then(Value::as_object) {
            map.values().for_each(&mut add);
        }
    }
}

/// A node's sentence, by how its kind says its words (no `match` over
/// kind names: the registry's [`Said`]). `None`: it can't be said whole.
#[must_use]
pub fn sentence(storage: &Storage, names: &Names, row: &ItemRow, now_ms: i64) -> Option<String> {
    let kind = pack::kind(&row.kind)?;
    let zone = crate::features::schedule::zone::local();
    let name_of = |key: &str| names.said(key);
    let text = match kind.said {
        Said::Pointer => names.said(&row.key),
        Said::Record => {
            let (_, id) = row.key.split_once(':')?;
            let record = storage.memory().current_by_subject(id).ok().flatten()?;
            (!record.untrusted).then_some(record.text)
        }
        Said::Turn => {
            let (_, id) = row.key.split_once(':')?;
            let turn = storage.chat().turn(id).ok().flatten()?;
            (!turn.redacted).then_some(turn.question)
        }
        // The one memory API's sentence (Bot says it alike); a node
        // with no form or predicate of its own by its trusted label.
        Said::Label => memories::sentence_of(&row.kind, &row.props, &name_of, now_ms, &zone)
            .or_else(|| (!row.untrusted).then(|| row.label.clone())),
        Said::Pattern | Said::Event | Said::State => {
            memories::sentence_of(&row.kind, &row.props, &name_of, now_ms, &zone)
        }
    }?;
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

fn int(props: &Value, name: &str) -> i64 {
    props.get(name).and_then(Value::as_i64).unwrap_or(0)
}

/// The user stated it (their authority: permanent, never moved by the
/// upkeep).
fn stated(row: &ItemRow) -> bool {
    row.authority == gyrus::Authority::User.as_str()
}

/// When a row's memory last happened, was said or learned.
fn when(row: &ItemRow) -> i64 {
    let last = int(&row.props, "last_seen");
    if last > 0 { last } else { row.as_of }
}

/// Where a memory came from, in words, by who wrote it and its record.
fn from_words(row: &ItemRow, record: Option<&Record>) -> String {
    use juggler_core::storage::memory::SourceKind;
    match record.map(|r| r.source) {
        Some(SourceKind::ChatTurn) => return "Your words in the conversation".to_owned(),
        Some(SourceKind::Settings) => return "Your settings".to_owned(),
        Some(SourceKind::HomeFeed) => return "Your More or Less like this on Home".to_owned(),
        Some(SourceKind::WatchesView) => return "The Watches page".to_owned(),
        Some(SourceKind::Observation) => return "What you pin, open, skip and ask".to_owned(),
        Some(_) => return "AI Juggler".to_owned(),
        None => {}
    }
    if stated(row) {
        "You told Bot".to_owned()
    } else if row.authority == gyrus::Authority::Model.as_str() {
        "Bot, while idle, from the memories it cites".to_owned()
    } else if int(&row.props, "evidence_total") > 0 {
        "AI Juggler's notices and records".to_owned()
    } else {
        "AI Juggler's own records".to_owned()
    }
}

/// A listed row as the list shows it; `None` when it can't mean anything
/// (no named subject, no whole sentence, no date) or holds another
/// agent's words.
#[must_use]
pub fn row_of<S: std::hash::BuildHasher>(
    storage: &Storage,
    names: &Names,
    links: &HashMap<String, Vec<String>, S>,
    row: &ItemRow,
    now_ms: i64,
) -> Option<BotMemoryItemInfo> {
    let sort = row.sort.clone()?;
    let subject = names.chip(row.subject.as_deref()?)?;
    let text = sentence(storage, names, row, now_ms)?;
    let at_ms = when(row);
    if at_ms <= 0 {
        return None;
    }
    let mut item = BotMemoryItemInfo {
        key: row.key.clone(),
        sort_word: sort_word(&sort).to_owned(),
        sort,
        kind: row.kind.clone(),
        text,
        chips: links
            .get(&row.key)
            .into_iter()
            .flatten()
            .filter(|k| **k != subject.key)
            .filter_map(|k| names.chip(k))
            .take(usize::try_from(CHIPS_SHOWN).unwrap_or(3))
            .collect(),
        subject,
        events: count(u64::try_from(int(&row.props, "evidence_total")).unwrap_or(0)),
        from_words: from_words(row, None),
        tier: row.tier.clone(),
        away_ms: row.archived_at,
        at_ms,
        used_ms: row.last_used,
        uses: count(u64::try_from(row.use_count.max(0)).unwrap_or(0)),
        memory: None,
        noticed_key: None,
        why: None,
        permanent: stated(row),
        forget_blocked: None,
    };
    if row.record.is_some()
        && let Some((_, id)) = row.key.split_once(':')
        && let Some(record) = storage.memory().current_by_subject(id).ok().flatten()
    {
        item.from_words = from_words(row, Some(&record));
        item.at_ms = record.as_of_ms;
        item.uses = item
            .uses
            .max(count(u64::try_from(record.use_count.max(0)).unwrap_or(0)));
        item.used_ms = item.used_ms.max(record.last_used_ms);
        if matches!(record.kind, Kind::Preference | Kind::Note)
            && super::memory::forgettable(&record.subject_key)
        {
            item.memory = Some(super::memory::info_of(&record, 0));
        } else if record.kind == Kind::Observed {
            item.noticed_key = Some(record.subject_key.clone());
            item.why = record
                .payload
                .get("why")
                .and_then(Value::as_str)
                .map(str::to_owned);
        } else {
            item.forget_blocked =
                Some("It’s kept with its watch. Remove the watch on the Watches page.".to_owned());
        }
    } else if stated(row) {
        item.forget_blocked =
            Some("You told Bot this. Say “Forget …” in the conversation.".to_owned());
    }
    Some(item)
}

/// The names and links a set of rows needs, in two reads.
#[must_use]
pub fn names_for(storage: &Storage, rows: &[ItemRow]) -> (Names, HashMap<String, Vec<String>>) {
    let keys: Vec<&str> = rows.iter().map(|r| r.key.as_str()).collect();
    let linked = storage
        .memory_screen()
        .linked_from(&keys, CHIP_LINKS, CHIPS_SHOWN + 1)
        .unwrap_or_default();
    let mut wanted = BTreeSet::new();
    let mut links: HashMap<String, Vec<String>> = HashMap::new();
    for (from, to) in linked {
        if pack::kind_of_key(&to).is_some_and(|k| k.sort == Sort::Entity) {
            wanted.insert(to.clone());
            links.entry(from).or_default().push(to);
        }
    }
    for row in rows {
        named_in(&row.props, &mut wanted);
        if let Some(subject) = &row.subject {
            wanted.insert(subject.clone());
        }
    }
    (Names::read(storage, &wanted), links)
}

/// One page of the list, grouped by subject, newest use first in each.
///
/// # Errors
///
/// A cursor this app didn't make; storage failures.
pub fn page(
    storage: &Storage,
    filter: &ScreenFilter<'_>,
    request: &PageRequest,
    now_ms: i64,
) -> AppResult<Page<BotMemoryItemInfo>> {
    if !storage.world().installed() {
        return Ok(Page::empty());
    }
    let limit = request.limit_or(PAGE);
    // The cursor: (rank negated, id) and the subject as the key's id.
    let after = request.start_after()?;
    let after = after
        .as_ref()
        .map(|key| {
            let rank = key
                .ranks
                .first()
                .copied()
                .ok_or_else(|| bad("bad_cursor"))?;
            let id = key.ranks.get(1).copied().ok_or_else(|| bad("bad_cursor"))?;
            Ok::<_, AppError>((key.id.as_str(), -rank, id))
        })
        .transpose()?;
    let screen = storage.memory_screen();
    let listed = screen.listed(listing());
    let rows = listed
        .page(filter, after, at_most(limit))
        .map_err(storage_error)?;
    let next_cursor = next_after(&rows, limit, |row| {
        Some(SortKey::new(
            vec![-row.rank(), row.id],
            row.subject.clone()?,
        ))
    });
    let total = listed.total(filter).map_err(storage_error)?;
    let (names, links) = names_for(storage, &rows);
    Ok(Page {
        items: rows
            .iter()
            .filter_map(|row| row_of(storage, &names, &links, row, now_ms))
            .collect(),
        next_cursor,
        total: Some(total),
    })
}

/// A page's size as storage reads it.
fn at_most(limit: usize) -> u32 {
    u32::try_from(limit).unwrap_or(u32::MAX)
}

/// The next page's cursor: the last row's key, when the page is full.
fn next_after<T>(rows: &[T], limit: usize, key: impl Fn(&T) -> Option<SortKey>) -> Option<String> {
    if rows.len() == limit {
        rows.last().and_then(key).map(|k| k.cursor())
    } else {
        None
    }
}

/// One page of the subjects the filtered memories are about, most first.
///
/// # Errors
///
/// A cursor this app didn't make; storage failures.
pub fn subjects(
    storage: &Storage,
    filter: &ScreenFilter<'_>,
    request: &PageRequest,
) -> AppResult<Page<BotMemorySubjectInfo>> {
    if !storage.world().installed() {
        return Ok(Page::empty());
    }
    let limit = request.limit_or(SUBJECTS_PAGE);
    let after = request.start_after()?;
    let after = after
        .as_ref()
        .map(|key| {
            let n = key
                .ranks
                .first()
                .copied()
                .ok_or_else(|| bad("bad_cursor"))?;
            Ok::<_, AppError>((u64::try_from(-n).unwrap_or(0), key.id.as_str()))
        })
        .transpose()?;
    let listed = storage.memory_screen().listed(listing());
    let rows = listed
        .subjects(filter, after, at_most(limit))
        .map_err(storage_error)?;
    let next_cursor = next_after(&rows, limit, |r| {
        Some(SortKey::new(
            vec![-i64::try_from(r.rows).unwrap_or(i64::MAX)],
            r.key.clone(),
        ))
    });
    let total = listed.subject_count(filter).map_err(storage_error)?;
    let keys: BTreeSet<String> = rows.iter().map(|r| r.key.clone()).collect();
    let names = Names::read(storage, &keys);
    Ok(Page {
        items: rows
            .iter()
            .filter_map(|r| {
                Some(BotMemorySubjectInfo {
                    subject: names.chip(&r.key)?,
                    rows: count(r.rows),
                })
            })
            .collect(),
        next_cursor,
        total: Some(total),
    })
}

fn tier_word(tier: &str) -> &'static str {
    match tier {
        "short" => "short-term",
        "mid" => "mid-term",
        _ => "long-term",
    }
}

fn days(n: f64) -> String {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a kind's rule, a few days"
    )]
    let whole = n.round().max(0.0) as u64;
    if whole == 1 {
        "a day".to_owned()
    } else {
        format!("{whole} days")
    }
}

/// How an item moves between tiers, by its kind's rules (the pack's
/// `TierRules`): where it is, what moves it up, what moves it down.
#[must_use]
pub fn moves_words(pack: Option<&gyrus::Pack>, row: &ItemRow) -> String {
    if stated(row) {
        return format!(
            "In {}. Permanent: you told Bot this, so it stays as it is until you change or forget it.",
            tier_word(&row.tier)
        );
    }
    let rules = pack
        .and_then(|p| p.kind_index(&row.kind).and_then(|k| p.kind(k)))
        .map(|spec| spec.tiers);
    let Some(rules) = rules else {
        return format!("In {}.", tier_word(&row.tier));
    };
    let uses = row.use_count.max(0);
    let up = match row.tier.as_str() {
        "short" => format!(
            " It moves to mid-term after {} uses ({uses} so far).",
            rules.promote_short_after
        ),
        "mid" => format!(
            " It moves to long-term after {} uses ({uses} so far).",
            rules.promote_mid_after
        ),
        _ => String::new(),
    };
    let down = {
        let mut words = format!(
            " Unused for {}, it steps down",
            days(rules.demote_after_days)
        );
        if let Some(away) = rules.archive_after_days {
            words.push_str("; unused for ");
            words.push_str(&days(away));
            words.push_str(", it's put away (kept, but left out of answers until it's used again)");
        }
        words.push('.');
        words
    };
    format!("In {}.{up}{down}", tier_word(&row.tier))
}

/// Why a memory is kept, by its sort (the sorts are fixed in code: each
/// has its own rules, §3) and, for a record, its kind.
fn why_kept(item: &BotMemoryItemInfo, record: Option<&Record>) -> String {
    if record.is_some_and(|r| r.kind == Kind::Observed) {
        return "Bot noticed it from what you do. It fades when you stop, and goes when you forget it."
            .to_owned();
    }
    if item.sort == pack::REFLECTION {
        return "Bot wrote this while idle, from the memories it cites, and checked every name and number in it. It stays on trial until a later pattern agrees; one that disagrees retires it."
            .to_owned();
    }
    match Sort::of_code(&item.sort) {
        Some(Sort::Pattern) => "Bot keeps how often this happens and when, so it can tell a one-off from a habit. The count and the dates never fade; the pattern steps down a tier when nothing new happens.".to_owned(),
        Some(Sort::State) => "A fact your records don't keep, so Bot does. When something newer replaces it, it's closed, not deleted.".to_owned(),
        Some(Sort::Note) => "You asked Bot to remember it. Kept until you forget it.".to_owned(),
        Some(Sort::Commitment) => "A watch you set. Kept until it's done or you remove it.".to_owned(),
        Some(Sort::Procedure) => "A rule Bot follows. Kept while it keeps working.".to_owned(),
        _ => "Bot keeps it while it's useful.".to_owned(),
    }
}

/// The dated events a memory rests on (its `evidence`, newest first),
/// each with what its source record says while that record is kept.
fn evidence(storage: &Storage, props: &Value) -> (Vec<BotMemoryEvidenceInfo>, u32) {
    let list = props
        .get("evidence")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let total = u64::try_from(int(props, "evidence_total")).unwrap_or(0);
    let notices = storage.notices();
    let read: Vec<(i64, Option<juggler_core::storage::Notice>)> = list
        .iter()
        .take(EVIDENCE_SHOWN)
        .filter_map(|e| {
            let at_ms = e.get("at").and_then(Value::as_i64)?;
            let notice = e
                .get("id")
                .and_then(Value::as_str)
                .and_then(|id| id.strip_prefix("notice:"))
                .and_then(|n| n.parse::<i64>().ok())
                .and_then(|n| notices.get(n).ok().flatten());
            Some((at_ms, notice))
        })
        .collect();
    let identity = Identity::load(storage);
    let sources: Vec<Option<String>> = read
        .iter()
        .map(|(_, n)| n.as_ref().and_then(|n| source_key(n, &identity)))
        .collect();
    let names = Names::read(storage, &sources.iter().flatten().cloned().collect());
    let shown: Vec<BotMemoryEvidenceInfo> = read
        .into_iter()
        .zip(sources)
        .map(|((at_ms, notice), source)| {
            let words = notice.map(|n| n.title).unwrap_or_default();
            BotMemoryEvidenceInfo {
                at_ms,
                kept: !words.is_empty(),
                words,
                source: source
                    .and_then(|key| names.chip(&key))
                    .filter(|chip| chip.row.is_some()),
            }
        })
        .collect();
    let more = total.saturating_sub(u64::try_from(shown.len()).unwrap_or(0));
    (shown, count(more))
}

/// The node key of what a notice is from: its session, else its project,
/// else its Account, by the registry's entity for that row. An Account
/// notice names a folder, so its key goes through identity (the folder
/// is an alias of its Account) like every write does.
fn source_key(notice: &juggler_core::storage::Notice, identity: &Identity) -> Option<String> {
    let data: Value = serde_json::from_str(&notice.data).ok()?;
    let target = data.get("target")?;
    let of = |field: &str, row: BotRowKind| {
        let id = target.get(field).and_then(Value::as_str)?;
        identity.key(pack::entity_of_row(row.wire())?.name, id)
    };
    of("session_id", BotRowKind::Session)
        .or_else(|| of("project_id", BotRowKind::Project))
        .or_else(|| of("account_id", BotRowKind::Account))
}

fn use_of(used: juggler_core::storage::memory::screen::UsedIn) -> BotMemoryUseInfo {
    BotMemoryUseInfo {
        turn: used.turn,
        at_ms: used.at_ms,
        question: used.question,
    }
}

/// The node key an item is opened by: a node's own key as it is; a
/// memory's own key (`note:…`, `alias:…`, `observed:…`, from a door in the
/// conversation) or `subject:<id>` as its record's node.
#[must_use]
pub fn node_key(storage: &Storage, key: &str) -> String {
    let store = storage.memory();
    let record = match key.strip_prefix("subject:") {
        Some(subject) => store.current_by_subject(subject).ok().flatten(),
        None if pack::kind_of_key(key).is_some() => None,
        None => store.current(key).ok().flatten(),
    };
    record.map_or_else(
        || key.to_owned(),
        |r| juggler_core::storage::memory::world::memory_key(&r.subject_id),
    )
}

/// One memory the list shows, by its key, as the list shows it (0.5.11,
/// item 7: Bot's last resort links it, and its link opens it here).
/// `Ok(None)`: it is gone or isn't a memory the list shows.
///
/// # Errors
///
/// Storage failures.
pub fn item(storage: &Storage, key: &str, now_ms: i64) -> AppResult<Option<BotMemoryItemInfo>> {
    Ok(listed_item(storage, key, now_ms)?.map(|(_, item)| item))
}

fn listed_item(
    storage: &Storage,
    key: &str,
    now_ms: i64,
) -> AppResult<Option<(ItemRow, BotMemoryItemInfo)>> {
    if !storage.world().installed() {
        return Ok(None);
    }
    let screen = storage.memory_screen();
    let Some(row) = screen.listed(listing()).item(key).map_err(storage_error)? else {
        return Ok(None);
    };
    let (names, links) = names_for(storage, std::slice::from_ref(&row));
    Ok(row_of(storage, &names, &links, &row, now_ms).map(|item| (row, item)))
}

/// One memory opened: read only now (the list never reads it).
/// `Ok(None)`: it is gone (forgotten meanwhile) or isn't a memory.
///
/// # Errors
///
/// Storage failures.
pub fn detail(
    storage: &Storage,
    pack: Option<&gyrus::Pack>,
    key: &str,
    map: BotMemoryMapInfo,
    now_ms: i64,
) -> AppResult<Option<BotMemoryDetailInfo>> {
    let Some((row, item)) = listed_item(storage, key, now_ms)? else {
        return Ok(None);
    };
    let screen = storage.memory_screen();
    let subject = row
        .record
        .as_ref()
        .and_then(|_| key.split_once(':').map(|(_, id)| id));
    let record = subject.and_then(|s| storage.memory().current_by_subject(s).ok().flatten());
    let source_turn = record
        .as_ref()
        .filter(|r| r.source == juggler_core::storage::memory::SourceKind::ChatTurn)
        .and_then(|r| r.source_id.clone());
    let from = source_turn
        .as_deref()
        .and_then(|turn| storage.chat().turn(turn).ok().flatten())
        .map(|turn| BotMemoryUseInfo {
            question: if turn.redacted {
                String::new()
            } else {
                turn.question
            },
            turn: turn.id,
            at_ms: turn.at_ms,
        });
    let (uses, more) = match subject {
        Some(subject) => screen
            .used_in(subject, source_turn.as_deref(), USES_SHOWN)
            .map_err(storage_error)?,
        None => (Vec::new(), 0),
    };
    let shown = u64::try_from(uses.len()).unwrap_or(0);
    let versions = record
        .as_ref()
        .and_then(|r| storage.memory().history(&r.subject_key).ok())
        .unwrap_or_default()
        .into_iter()
        .filter(|v| v.superseded_by.is_some())
        .rev()
        .map(|v| BotMemoryVersionInfo {
            text: v.text,
            at_ms: v.as_of_ms,
        })
        .collect();
    let (evidence, evidence_more) = evidence(storage, &row.props);
    Ok(Some(BotMemoryDetailInfo {
        from_words: item.from_words.clone(),
        why_kept: why_kept(&item, record.as_ref()),
        moves: moves_words(pack, &row),
        evidence,
        evidence_more,
        item,
        from,
        uses: uses.into_iter().map(use_of).collect(),
        uses_more: count(more.saturating_sub(shown)),
        versions,
        map,
    }))
}

/// Forgets one memory Bot keeps that isn't a record the user stated
/// (those are forgotten through their own sheet): the node, and a
/// pattern's events with it; the staged backup is dropped, as every
/// forget drops it. Something it was learned from may teach it again.
///
/// # Errors
///
/// Not a listed memory, or one forgotten its own way; the world model's
/// refusal; storage.
pub fn forget_item(state: &Arc<AppState>, key: &str) -> AppResult<()> {
    let storage = crate::commands::lock_storage_arc(state)?;
    let now = crate::commands::now_millis();
    let row = storage
        .memory_screen()
        .listed(listing())
        .item(key)
        .map_err(storage_error)?
        .ok_or_else(|| bad("not_a_memory"))?;
    if row.record.is_some() || stated(&row) {
        return Err(bad("forgotten_its_own_way"));
    }
    let mut batch = gyrus::Batch::new();
    let events = pack::Sort::Event.node_kind().unwrap_or_default();
    for event in storage
        .world()
        .linked_to(key, INSTANCE_OF, events, FORGET_EVENTS_MAX)
        .unwrap_or_default()
    {
        batch.op(gyrus::Op::Remove { key: event.key });
    }
    batch.op(gyrus::Op::Remove {
        key: key.to_owned(),
    });
    state.world.write(state, &storage, &batch, now)?;
    crate::backup::drop_staged(&storage, &state.data_dir)?;
    Ok(())
}

/// A pattern's events link to it by this.
const INSTANCE_OF: &str = "instance_of";
/// The most events one forget removes with their pattern (the rest are
/// compacted by the upkeep anyway).
const FORGET_EVENTS_MAX: usize = 500;

/// What Forget everything forgot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotForgotAllInfo {
    /// What the user told Bot.
    pub told: u32,
    /// What Bot noticed.
    pub noticed: u32,
}

/// The memories forgotten a page at a time (one transaction and one index
/// rebuild per page, never one per record).
const FORGET_PAGE: u32 = 200;

/// Forget everything (the memory screen's footer): every memory the user
/// told Bot (names, what matters, notes, the feed's More or Less like
/// this; [`super::memory::forgettable`]) and everything Bot noticed,
/// through the store's one forget, the world model's nodes with them; then
/// learning's own forget clears the observations they came from
/// ([`crate::features::learning::forget_learned`]), and the staged backup
/// is dropped, as every forget drops it. The conversation, watches,
/// sessions and tasks stay.
///
/// # Errors
///
/// Storage failures (each page is all or nothing).
pub fn forget_everything(state: &Arc<AppState>) -> AppResult<BotForgotAllInfo> {
    // What Bot holds about the user themselves (their name and language as
    // States, what they asked for in reports and the feed, AJ-E3885) goes
    // too; it takes the storage lock itself, so before ours.
    crate::features::ai::memory::forget_entity(
        state,
        crate::features::ai::world::link::USER_KEY,
        &Actor::User,
    )?;
    let storage = crate::commands::lock_storage_arc(state)?;
    let now = crate::commands::now_millis();
    let store = storage.memory();
    let mut out = BotForgotAllInfo::default();
    for kind in [Kind::Preference, Kind::Note, Kind::Observed] {
        let told = kind != Kind::Observed;
        let mut after: Option<(i64, String)> = None;
        loop {
            let page = store
                .current_of_kind(
                    kind,
                    after.as_ref().map(|(at, id)| (*at, id.as_str())),
                    FORGET_PAGE,
                )
                .map_err(memory_error)?;
            let Some(last) = page.last() else {
                break;
            };
            after = Some((last.created_ms, last.id.clone()));
            let keys: Vec<&str> = page
                .iter()
                .map(|r| r.subject_key.as_str())
                .filter(|key| !told || super::memory::forgettable(key))
                .collect();
            if !keys.is_empty() {
                let forgotten = store
                    .forget_many_with_world(&keys, &Actor::User, now, state.world.graph())
                    .map_err(memory_error)?;
                let n = u32::try_from(forgotten.subjects).unwrap_or(u32::MAX);
                if told {
                    out.told += n;
                } else {
                    out.noticed += n;
                }
            }
            if page.len() < usize::try_from(FORGET_PAGE).unwrap_or(usize::MAX) {
                break;
            }
        }
    }
    let noticed = crate::features::learning::forget_learned(&storage, now)?;
    out.noticed += u32::try_from(noticed).unwrap_or(u32::MAX);
    // What the user's settings still ask (each watch, feed lean and report
    // preference) is kept by its own page: said again, as it is now, so
    // Bot still knows it (a watch is forgotten on the Watches page).
    crate::features::watches::memory::all(state, &storage);
    crate::features::feed::commands::prefs::memory_all(state, &storage);
    crate::features::reports::prefs::memory_all(state, &storage);
    crate::backup::drop_staged(&storage, &state.data_dir)?;
    Ok(out)
}

#[cfg(test)]
#[path = "memory_screen_tests.rs"]
mod tests;

//! The Bot memory screen (0.5.6, the approved mock plus the coordinator's
//! three additions): what Bot keeps, with its tier as the world model
//! holds it (immediate, short, mid, long), a page at a time; one item's
//! detail (where it came from, why it's kept, when Bot used it, older
//! versions, what it's connected to); the upkeep log ([`super::dream_log`])
//! and the map ([`super::memory_map`]).
//!
//! **Bounded:** the tiles are one count read; a page is at most
//! [`PAGE`] rows by a keyset cursor; a detail reads one item, its last
//! [`USES_SHOWN`] uses, its versions (at most the store's twenty) and a
//! one-step map of at most [`super::memory_map::DETAIL_NEIGHBOURS`].
//!
//! **Honest about what isn't stored:** the immediate tier is the working
//! set of the question being answered, never stored, so it has no count;
//! when an item moved between tiers isn't recorded (the idle pass changes
//! the tier in place), so the screen says how it moves, not when it did.

use std::sync::Arc;

use juggler_core::storage::Storage;
use juggler_core::storage::memory::screen::{ItemRow, ScreenFilter, ScreenTier, Source};
use juggler_core::storage::memory::{Actor, Kind, Record};
use serde::Serialize;

use super::dto::BotMemoryInfo;
use super::memory_map::BotMemoryMapInfo;
use crate::error::{AppError, AppResult};
use crate::features::ai::memory::memory_error;
use crate::paging::{Page, PageRequest, SortKey};
use crate::state::AppState;

/// Rows in a page unless asked (the mock: "Show 20 more").
pub const PAGE: usize = 20;
/// The uses a detail lists (the rest are counted).
pub const USES_SHOWN: u32 = 3;

/// The tiles and segments.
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
    /// What the user told Bot.
    pub told: u32,
    /// What Bot noticed.
    pub noticed: u32,
    /// The user's earlier questions Bot keeps.
    pub asked: u32,
    /// Facts and rules.
    pub facts: u32,
    /// Questions in the conversation.
    pub questions: u32,
    /// Watches kept (they are listed in Watches).
    pub watches: u32,
    /// Learn from what I do is on.
    pub learning: bool,
    /// The forget sheet's backup words, word for word.
    pub forget_and_backups: String,
}

/// One item of the list.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotMemoryItemInfo {
    /// Its node key (the detail and the map are read by it).
    pub key: String,
    /// `told`, `noticed`, `asked` or `facts`.
    pub source: String,
    /// The world model's kind (`memory`, `turn_summary`, `fact`, …).
    pub kind: String,
    /// What it says, in the words it was kept in.
    pub text: String,
    /// `short`, `mid` or `long`.
    pub tier: String,
    /// When the upkeep put it away, if it did.
    #[ts(type = "number | null")]
    pub away_ms: Option<i64>,
    /// When it was said or seen.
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
    /// For what Bot noticed: its key for Forget (not learned again for 90
    /// days) and its why.
    pub noticed_key: Option<String>,
    /// Why Bot noticed it.
    pub why: Option<String>,
    /// The user told Bot this: permanent, only the user changes or forgets
    /// it (the maintainer's rule, 2026-12-06; dreaming never moves it).
    pub permanent: bool,
    /// 0.5.7, the memory score: why it is kept, in a word or two each
    /// (`important`, `failed hard`), shown before its uses and age; empty
    /// for what the user told Bot (permanent says it all).
    pub kept: Vec<String>,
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

/// One item opened.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotMemoryDetailInfo {
    /// The item.
    pub item: BotMemoryItemInfo,
    /// Where it came from: the turn it was said in.
    pub from: Option<BotMemoryUseInfo>,
    /// Where it came from, in words, when not a turn (a setting, the feed,
    /// what the user does).
    pub from_words: String,
    /// Why it's kept.
    pub why_kept: String,
    /// How it moves between tiers (by its kind's rules).
    pub moves: String,
    /// The last uses, newest first.
    pub uses: Vec<BotMemoryUseInfo>,
    /// Uses not listed.
    pub uses_more: u32,
    /// Older versions, newest first.
    pub versions: Vec<BotMemoryVersionInfo>,
    /// What it is connected to, one step out.
    pub map: BotMemoryMapInfo,
}

fn count(n: u64) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

fn storage_error(error: juggler_core::storage::memory::MemoryError) -> AppError {
    crate::features::ai::memory::memory_error(error)
}

/// The tiles and segments (one count read).
///
/// # Errors
///
/// Storage failures.
pub fn summary(storage: &Storage) -> AppResult<BotMemorySummaryInfo> {
    let counts = if storage.world().installed() {
        storage.memory_screen().counts().map_err(storage_error)?
    } else {
        juggler_core::storage::memory::screen::ScreenCounts::default()
    };
    Ok(BotMemorySummaryInfo {
        short: count(counts.short),
        mid: count(counts.mid),
        long: count(counts.long),
        away: count(counts.away),
        told: count(counts.told),
        noticed: count(counts.noticed),
        asked: count(counts.asked),
        facts: count(counts.facts),
        questions: storage.chat().count().map_or(0, |c| c.turns),
        watches: super::commands::kept_watches(storage),
        learning: crate::features::learning::enabled(storage),
        forget_and_backups: crate::features::ai::memory::FORGET_AND_BACKUPS.to_owned(),
    })
}

fn bad(message: &str) -> AppError {
    AppError::Validation {
        subject: "memory",
        message: message.to_owned(),
    }
}

/// The filter the screen asked for.
///
/// # Errors
///
/// A tier or a source this screen doesn't have.
pub fn filter_of<'a>(
    tier: Option<&str>,
    source: Option<&str>,
    words: Option<&'a str>,
) -> AppResult<ScreenFilter<'a>> {
    let tier = tier
        .map(|t| ScreenTier::parse(t).ok_or_else(|| bad("not_a_tier")))
        .transpose()?;
    let source = source
        .map(|s| Source::parse(s).ok_or_else(|| bad("not_a_source")))
        .transpose()?;
    Ok(ScreenFilter {
        tier,
        source,
        words: words.map(str::trim).filter(|w| !w.is_empty()),
    })
}

fn is_told(record: &Record) -> bool {
    matches!(record.kind, Kind::Preference | Kind::Note)
        && super::memory::forgettable(&record.subject_key)
}

/// A stored row as the list shows it; `None` when what it points at is
/// gone or holds another agent's words (never shown as Bot's memory). An
/// entity kept for an outcome is named by kind only (see [`item_named`]).
#[must_use]
pub fn item_of(storage: &Storage, row: &ItemRow) -> Option<BotMemoryItemInfo> {
    item_named(storage, row, None)
}

/// An item whose name is read live from the records (an entity kept for
/// an outcome): the page command reads them only when a page holds one.
#[must_use]
pub fn named_live(item: &BotMemoryItemInfo) -> bool {
    kept_for_outcome(&item.kind)
}

/// An entity kind the list shows while the score keeps one for an
/// outcome (`juggler_core`'s screen lists them): the registry's
/// `listed_when_kept` (Bot memory v2 §4; the screen's move to v2's rows
/// retires it).
fn kept_for_outcome(kind: &str) -> bool {
    crate::features::ai::world::pack::kind(kind).is_some_and(|k| k.listed_when_kept)
}

/// An entity's name, read live from the records (`world`).
fn entity_name(
    storage: &Storage,
    world: Option<&super::world::World>,
    row: &ItemRow,
) -> Option<String> {
    world
        .and_then(|w| crate::features::ai::world::resolve::resolve(storage, w, &row.key, None))
        .map(|r| r.name)
        .filter(|n| !n.trim().is_empty())
}

/// An entity kept for an outcome, as the list says it: "Account “Work”",
/// or by kind alone without its name.
fn entity_text(row: &ItemRow, name: Option<&str>) -> Option<String> {
    let kind = match row.kind.as_str() {
        "session" => "Session",
        "account" => "Account",
        "project" => "Project",
        "task" => "Task",
        "pool" => "Pool",
        "app" => "App",
        _ => return None,
    };
    Some(name.map_or_else(
        || format!("A {}", kind.to_lowercase()),
        |name| {
            format!(
                "{kind} {}",
                crate::features::ai::world::resolve::quoted(name)
            )
        },
    ))
}

/// The world model's pack, for its kinds' half-lives (built once).
fn world_pack() -> Option<&'static gyrus::Pack> {
    static PACK: std::sync::OnceLock<Option<gyrus::Pack>> = std::sync::OnceLock::new();
    PACK.get_or_init(|| crate::features::ai::world::pack::pack().ok())
        .as_ref()
}

/// Notices read for one reason, at most.
const REASON_READS: usize = 500;

/// What happened to an entity kept for an outcome, specific and short
/// ("Lab hit its limit 3 times this week"), from the notices of the last
/// two half-lives of its kind (at most a year); see
/// [`crate::features::ai::world::outcome_reason`].
fn outcome_reason(
    storage: &Storage,
    world: &super::world::World,
    row: &ItemRow,
    name: &str,
) -> Option<String> {
    use crate::features::ai::world::outcome_reason as words;
    let half = world_pack()
        .and_then(|p| p.kind(p.kind_index(&row.kind)?))
        .map_or(30.0, |k| k.half_life_days);
    #[expect(
        clippy::cast_possible_truncation,
        reason = "at most a year in ms fits an i64"
    )]
    let window_ms = ((half * 2.0).min(365.0) * 86_400_000.0) as i64;
    let notices = storage
        .notices()
        .of_kinds_since(
            &words::KINDS,
            world.now_ms.saturating_sub(window_ms),
            REASON_READS,
        )
        .ok()?;
    words::reason(
        &row.key,
        &row.kind,
        name,
        &notices,
        world.now_ms,
        half,
        &crate::features::schedule::zone::local(),
    )
}

/// [`item_of`], with the records (`world`) that name an entity kept for an
/// outcome.
#[must_use]
pub fn item_named(
    storage: &Storage,
    row: &ItemRow,
    world: Option<&super::world::World>,
) -> Option<BotMemoryItemInfo> {
    item_with_reason(storage, row, world).map(|(item, _)| item)
}

/// [`item_named`], and what happened to an entity kept for an outcome in
/// its specific words (which its `kept` then holds in place of the
/// general one).
fn item_with_reason(
    storage: &Storage,
    row: &ItemRow,
    world: Option<&super::world::World>,
) -> Option<(BotMemoryItemInfo, Option<String>)> {
    let mut reason = None;
    let mut item = BotMemoryItemInfo {
        key: row.key.clone(),
        source: row.source().as_str().to_owned(),
        kind: row.kind.clone(),
        text: String::new(),
        tier: row.tier.clone(),
        away_ms: row.archived_at,
        at_ms: row.as_of,
        used_ms: row.last_used,
        uses: u32::try_from(row.use_count.max(0)).unwrap_or(u32::MAX),
        memory: None,
        noticed_key: None,
        why: None,
        permanent: row.authority == "user",
        kept: kept_words(row),
    };
    let (prefix, id) = row.key.split_once(':')?;
    match (row.kind.as_str(), prefix) {
        ("memory", "memory") => {
            let record = storage.memory().current_by_subject(id).ok().flatten()?;
            if record.untrusted {
                return None;
            }
            item.text.clone_from(&record.text);
            item.at_ms = record.as_of_ms;
            item.uses = item
                .uses
                .max(u32::try_from(record.use_count.max(0)).unwrap_or(u32::MAX));
            item.used_ms = item.used_ms.max(record.last_used_ms);
            if is_told(&record) {
                item.memory = Some(super::memory::info_of(&record, 0));
            } else if record.kind == Kind::Observed {
                item.noticed_key = Some(record.subject_key.clone());
                item.why = record
                    .payload
                    .get("why")
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_owned);
            }
        }
        ("turn_summary", "turn") => {
            let turn = storage.chat().turn(id).ok().flatten()?;
            if turn.redacted || turn.question.trim().is_empty() {
                return None;
            }
            item.text = turn.question;
            item.at_ms = turn.at_ms;
        }
        (kind, _) if kept_for_outcome(kind) && row.label.trim().is_empty() => {
            let name = entity_name(storage, world, row);
            item.text = entity_text(row, name.as_deref())?;
            reason = world
                .zip(name.as_deref())
                .and_then(|(world, name)| outcome_reason(storage, world, row, name));
            if let Some(words) = &reason {
                let general = outcome_words(row);
                item.kept.retain(|w| Some(w.as_str()) != general);
                item.kept.push(words.clone());
            }
        }
        _ => {
            if row.untrusted || row.label.trim().is_empty() {
                return None;
            }
            item.text.clone_from(&row.label);
        }
    }
    Some((item, reason))
}

/// A row as the list shows it. 0.5.10 (the maintainer called the screen
/// absurd: "Account … went very well", nothing else): an entity whose only
/// content is its score, with nothing specific that happened to it, is no
/// memory row; it stays on the map and under its entity.
fn listed(
    storage: &Storage,
    row: &ItemRow,
    world: Option<&super::world::World>,
) -> Option<BotMemoryItemInfo> {
    let (item, reason) = item_with_reason(storage, row, world)?;
    let score_only = kept_for_outcome(&row.kind) && row.label.trim().is_empty() && reason.is_none();
    (!score_only).then_some(item)
}

/// One page of the list, newest use first.
///
/// # Errors
///
/// A cursor this app didn't make; storage failures.
pub fn page(
    storage: &Storage,
    filter: &ScreenFilter<'_>,
    request: &PageRequest,
    world: Option<&super::world::World>,
) -> AppResult<Page<BotMemoryItemInfo>> {
    if !storage.world().installed() {
        return Ok(Page::empty());
    }
    let limit = request.limit_or(PAGE);
    let after = request
        .start_after()?
        .map(|key| {
            let rank = key
                .ranks
                .first()
                .copied()
                .ok_or_else(|| bad("bad_cursor"))?;
            let id = key.id.parse::<i64>().map_err(|_| bad("bad_cursor"))?;
            Ok::<_, AppError>((-rank, id))
        })
        .transpose()?;
    let screen = storage.memory_screen();
    let rows = screen
        .page(filter, after, u32::try_from(limit).unwrap_or(u32::MAX))
        .map_err(storage_error)?;
    let next_cursor = (rows.len() == limit)
        .then(|| rows.last())
        .flatten()
        .map(|row| SortKey::new(vec![-row.rank()], row.id.to_string()).cursor());
    let total = screen.total(filter).map_err(storage_error)?;
    Ok(Page {
        items: rows
            .iter()
            .filter_map(|row| listed(storage, row, world))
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
    if row.authority == "user" {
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

/// The outcome an item records, in words: `None` below the score's
/// engrain-mid line (an outcome too slight to keep it on its own); hard
/// from the engrain-long line.
fn outcome_words(row: &ItemRow) -> Option<&'static str> {
    if row.intensity < f64::from(gyrus::score::ENGRAIN_MID) {
        return None;
    }
    let hard = row.intensity >= f64::from(gyrus::score::ENGRAIN_LONG);
    Some(match (row.valence.signum(), hard) {
        (-1, true) => "failed hard",
        (-1, false) => "went wrong",
        (1, true) => "went very well",
        (1, false) => "went well",
        (_, true) => "a strong outcome",
        (_, false) => "an outcome",
    })
}

/// Why the memory score keeps an item, a word or two each (see
/// [`BotMemoryItemInfo::kept`]): how much it matters, then the outcome it
/// records. Uses and age the list shows already.
#[must_use]
pub fn kept_words(row: &ItemRow) -> Vec<String> {
    if row.authority == "user" {
        return Vec::new();
    }
    let mut kept = Vec::new();
    if row
        .importance
        .is_some_and(|i| i >= f64::from(gyrus::score::IMPORTANT))
    {
        kept.push("important".to_owned());
    }
    if let Some(words) = outcome_words(row) {
        kept.push(words.to_owned());
    }
    kept
}

/// The score's part of why an item is kept: the model's rating and its
/// reason, and how much slower its outcome makes it fade.
fn score_words(row: &ItemRow) -> String {
    use std::fmt::Write as _;
    let mut words = String::new();
    if row.authority == "user" {
        return words;
    }
    if let (Some(_), Some(importance)) = (row.rated, row.importance) {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "0..=1 as 1..=10"
        )]
        let of_ten = (importance * 10.0).round().clamp(1.0, 10.0) as u8;
        let _ = write!(words, " Bot rates it {of_ten} of 10 for your work");
        let reason = row.matters.trim();
        if reason.is_empty() {
            words.push('.');
        } else {
            let _ = write!(words, ": {reason}.");
        }
    }
    if let Some(outcome) = outcome_words(row) {
        let slower = 1.0 + gyrus::score::STRETCH * row.intensity.clamp(0.0, 1.0);
        let what = match outcome {
            "an outcome" | "a strong outcome" => "records an outcome",
            other => other,
        };
        let _ = write!(words, " It {what}, so it fades {slower:.1}× slower.");
    }
    words
}

fn why_kept(row: &ItemRow, record: Option<&Record>, reason: Option<&str>) -> String {
    format!(
        "{}{}",
        why_kept_by_source(row, record, reason),
        score_words(row)
    )
}

fn why_kept_by_source(row: &ItemRow, record: Option<&Record>, reason: Option<&str>) -> String {
    match (row.source(), record.map(|r| r.kind)) {
        (Source::Told, Some(Kind::Preference | Kind::Note)) => {
            "You asked Bot to remember it. Kept until you forget it.".to_owned()
        }
        (Source::Told, _) => "You set it. Kept while it's set.".to_owned(),
        (Source::Noticed, _) => {
            "Bot noticed it from what you do. It fades when you stop, and goes when you forget it."
                .to_owned()
        }
        (Source::Asked, _) => {
            "One of your questions, kept so Bot can follow the conversation and what it was about."
                .to_owned()
        }
        (Source::Facts, _) if kept_for_outcome(&row.kind) => match reason {
            Some(reason) => format!(
                "Bot keeps this for what happened in it: {reason}. It fades as that grows old."
            ),
            None => {
                "Bot keeps this for what happened in it. It fades as that grows old.".to_owned()
            }
        },
        (Source::Facts, _) => {
            "A link between your records Bot keeps. It changes when they change.".to_owned()
        }
    }
}

fn from_words(row: &ItemRow, record: Option<&Record>) -> String {
    use juggler_core::storage::memory::SourceKind;
    match record.map(|r| r.source) {
        Some(SourceKind::ChatTurn) => "Your words in the conversation".to_owned(),
        Some(SourceKind::Settings) => "Your settings".to_owned(),
        Some(SourceKind::HomeFeed) => "Your More or Less like this on Home".to_owned(),
        Some(SourceKind::WatchesView) => "The Watches page".to_owned(),
        Some(SourceKind::Observation) => "What you pin, open, skip and ask".to_owned(),
        Some(_) => "AI Juggler".to_owned(),
        None if row.kind == "turn_summary" => "Your question in the conversation".to_owned(),
        None => "AI Juggler's own records".to_owned(),
    }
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
        None if key.starts_with("memory:") || key.starts_with("turn:") => None,
        None => store.current(key).ok().flatten(),
    };
    record.map_or_else(
        || key.to_owned(),
        |r| juggler_core::storage::memory::world::memory_key(&r.subject_id),
    )
}

/// One item opened: read only now (the list never reads it).
/// `Ok(None)`: it is gone (forgotten meanwhile).
///
/// # Errors
///
/// Storage failures.
pub fn detail(
    storage: &Storage,
    pack: Option<&gyrus::Pack>,
    key: &str,
    map: BotMemoryMapInfo,
    world: Option<&super::world::World>,
) -> AppResult<Option<BotMemoryDetailInfo>> {
    if !storage.world().installed() {
        return Ok(None);
    }
    let screen = storage.memory_screen();
    let Some(row) = screen.item(key).map_err(storage_error)? else {
        return Ok(None);
    };
    let Some((item, reason)) = item_with_reason(storage, &row, world) else {
        return Ok(None);
    };
    let subject = key.strip_prefix("memory:");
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
    Ok(Some(BotMemoryDetailInfo {
        from_words: from_words(&row, record.as_ref()),
        why_kept: why_kept(&row, record.as_ref(), reason.as_deref()),
        moves: moves_words(pack, &row),
        item,
        from,
        uses: uses.into_iter().map(use_of).collect(),
        uses_more: count(more.saturating_sub(shown)),
        versions,
        map,
    }))
}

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
    crate::backup::drop_staged(&storage, &state.data_dir)?;
    Ok(out)
}

#[cfg(test)]
#[path = "memory_screen_tests.rs"]
mod tests;

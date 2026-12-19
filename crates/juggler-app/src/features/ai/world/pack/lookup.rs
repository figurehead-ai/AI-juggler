//! Reading the registry, and the one key function (Bot memory v2 §4,
//! §5): every entity key comes from [`entity_key_in`] (its strong key, or
//! the strong key an alias stands for), and every memory's key is built
//! from its subject's entity key by [`event_key`], [`pattern_key`],
//! [`state_key`] or [`form_key`]. A key always encodes through
//! [`stored::entity_key`], so an id with a space or one too long is
//! hashed, never refused.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use juggler_core::storage::memory::world as stored;

use super::events::EVENTS;
use super::facts::{FORMS, PREDICATES, QUALITIES};
use super::kinds::{ALIASES, KINDS, LINK_WORDS, LINKS, RECORDS};
use super::types::{
    AliasKind, Bucket, EventKind, Field, FormKind, LinkKind, NodeKind, Predicate, QualityDim,
    RecordKind, Said, Scale, Sort, Source,
};

/// Every node kind.
#[must_use]
pub const fn kinds() -> &'static [NodeKind] {
    KINDS
}

/// The node kind named `name`.
#[must_use]
pub fn kind(name: &str) -> Option<&'static NodeKind> {
    KINDS.iter().find(|k| k.name == name)
}

/// The node kind a node key is of (by its prefix: `turn:` is a turn's
/// summary).
#[must_use]
pub fn kind_of_key(key: &str) -> Option<&'static NodeKind> {
    let (prefix, _) = key.split_once(':')?;
    KINDS.iter().find(|k| k.prefix == prefix)
}

/// The entity kind `name`, if it is one.
#[must_use]
pub fn entity(name: &str) -> Option<&'static NodeKind> {
    kind(name).filter(|k| k.sort == Sort::Entity)
}

/// `name` is an entity kind.
#[must_use]
pub fn is_entity(name: &str) -> bool {
    entity(name).is_some()
}

/// The entity kinds' names.
pub fn entity_kinds() -> impl Iterator<Item = &'static str> {
    KINDS
        .iter()
        .filter(|k| k.sort == Sort::Entity)
        .map(|k| k.name)
}

/// The kinds whose words are embedded for whole-prompt search.
#[must_use]
pub fn embedded_kinds() -> &'static [&'static str] {
    static EMBEDDED: LazyLock<Vec<&'static str>> = LazyLock::new(|| {
        KINDS
            .iter()
            .filter(|k| k.embedded)
            .map(|k| k.name)
            .collect()
    });
    &EMBEDDED
}

/// The embedded kinds that are entities: their words are said with
/// their kind word ("pool Nightly batch").
#[must_use]
pub fn embedded_entity_kinds() -> &'static [&'static str] {
    static NAMED: LazyLock<Vec<&'static str>> = LazyLock::new(|| {
        KINDS
            .iter()
            .filter(|k| k.embedded && k.sort == Sort::Entity)
            .map(|k| k.name)
            .collect()
    });
    &NAMED
}

/// The links the app's records give an entity of `kind`: (link kind,
/// the related entity's kind, the record field holding its id), from the
/// predicates' `from_records`, in the registry's order.
pub fn record_links(kind: &str) -> impl Iterator<Item = (&'static str, &'static str, Field)> + '_ {
    PREDICATES.iter().flat_map(move |p| {
        p.from_records
            .iter()
            .filter(move |(subject, _, _)| *subject == kind)
            .map(move |(_, object, field)| (p.link.unwrap_or(p.name), *object, *field))
    })
}

/// The entity kind whose records are Bot rows of `row` (a Bot row
/// kind's wire name: `session`, `pool`).
#[must_use]
pub fn entity_of_row(row: &str) -> Option<&'static NodeKind> {
    KINDS
        .iter()
        .find(|k| k.sort == Sort::Entity && k.row == Some(row))
}

/// Every event kind.
#[must_use]
pub const fn events() -> &'static [EventKind] {
    EVENTS
}

/// The event kind named `name`.
#[must_use]
pub fn event(name: &str) -> Option<&'static EventKind> {
    EVENTS.iter().find(|e| e.name == name)
}

/// The event kind a notice of `kind` with `key` records, if any.
#[must_use]
pub fn event_for_notice(kind: &str, key: &str) -> Option<&'static EventKind> {
    EVENTS.iter().find(|e| {
        e.sources.iter().any(|s| match s {
            Source::Notice {
                kind: k,
                key_suffix,
            } => *k == kind && key_suffix.is_none_or(|suffix| key.ends_with(suffix)),
            _ => false,
        })
    })
}

/// Every predicate.
#[must_use]
pub const fn predicates() -> &'static [Predicate] {
    PREDICATES
}

/// The predicate named `name`.
#[must_use]
pub fn predicate(name: &str) -> Option<&'static Predicate> {
    PREDICATES.iter().find(|p| p.name == name)
}

/// 0.5.11 (the control run on Bot's memory rows): whether a State of
/// `name` is one of the user's own settings said as a fact about them
/// (`name_is`, `report_pref`, …: the user's node its only subject, a
/// value its object). What it holds is what a told record keeps, so
/// Bot's memory topic says it once, as told.
#[must_use]
pub fn about_you(name: &str) -> bool {
    predicate(name)
        .is_some_and(|p| p.subjects == ["user"] && matches!(p.object, super::types::Object::Value))
}

/// Every quality dimension.
#[must_use]
pub const fn qualities() -> &'static [QualityDim] {
    QUALITIES
}

/// The quality dimension named `name`.
#[must_use]
pub fn quality(name: &str) -> Option<&'static QualityDim> {
    QUALITIES.iter().find(|q| q.name == name)
}

/// Every Note, Commitment and Procedure kind.
#[must_use]
pub const fn forms() -> &'static [FormKind] {
    FORMS
}

/// The Note, Commitment or Procedure kind named `name`.
#[must_use]
pub fn form(name: &str) -> Option<&'static FormKind> {
    FORMS.iter().find(|f| f.name == name)
}

/// Every id space that is an alias of an entity's strong key (§5).
#[must_use]
pub const fn alias_kinds() -> &'static [AliasKind] {
    ALIASES
}

/// The alias id space `name` (a kind's `alias_keys` entry).
#[must_use]
pub fn alias_kind(name: &str) -> Option<&'static AliasKind> {
    ALIASES.iter().find(|a| a.name == name)
}

/// Every link kind.
#[must_use]
pub const fn links() -> &'static [LinkKind] {
    LINKS
}

/// A link kind in words, read from source to target ("runs in"); "linked
/// to" for one the registry gives none.
#[must_use]
pub fn link_words(name: &str) -> &'static str {
    LINK_WORDS
        .iter()
        .find(|(link, _)| *link == name)
        .map_or("linked to", |(_, words)| *words)
}

/// The ADR-0037 record kinds a `memory` node's row may hold, with their
/// sort.
#[must_use]
pub const fn records() -> &'static [RecordKind] {
    RECORDS
}

/// The sort of a row whose node points at a record of `name`; `None`: no
/// row.
#[must_use]
pub fn record_sort(name: &str) -> Option<Sort> {
    RECORDS.iter().find(|r| r.name == name).map(|r| r.sort)
}

/// The node kinds the memory screen lists (§9): a memory sort's kinds
/// that hold words of their own or point at what does. Entities and
/// events are not among them.
pub fn listed_kinds() -> impl Iterator<Item = &'static NodeKind> {
    KINDS
        .iter()
        .filter(|k| k.sort.listed() && k.said != Said::Pointer)
}

/// The sort of whatever the registry calls `name`: a node kind, an event
/// kind (Event), a predicate (State), a quality dimension (Quality) or a
/// Note, Commitment or Procedure kind.
#[must_use]
pub fn sort_of(name: &str) -> Option<Sort> {
    kind(name)
        .map(|k| k.sort)
        .or_else(|| event(name).map(|_| Sort::Event))
        .or_else(|| predicate(name).map(|_| Sort::State))
        .or_else(|| quality(name).map(|_| Sort::Quality))
        .or_else(|| form(name).map(|f| f.sort))
}

/// The registry's every name, each with its sort (what the
/// kinds-as-data lint and the UI read).
#[must_use]
pub fn names() -> Vec<(&'static str, Sort)> {
    KINDS
        .iter()
        .map(|k| (k.name, k.sort))
        .chain(EVENTS.iter().map(|e| (e.name, Sort::Event)))
        .chain(PREDICATES.iter().map(|p| (p.name, Sort::State)))
        .chain(QUALITIES.iter().map(|q| (q.name, Sort::Quality)))
        .chain(FORMS.iter().map(|f| (f.name, f.sort)))
        .collect()
}

/// A word's sign on an ordinal dimension: its lowest word -1, its
/// highest +1, the middle 0 (`outcome`: bad -1, ok 0, good +1).
#[must_use]
pub fn valence(dim: &str, word: &str) -> Option<i8> {
    let Scale::Ordinal(words) = quality(dim)?.scale else {
        return None;
    };
    let at = words.iter().position(|w| *w == word)?;
    let twice = 2 * i64::try_from(at).ok()? - i64::try_from(words.len()).ok()? + 1;
    Some(match twice.signum() {
        -1 => -1,
        1 => 1,
        _ => 0,
    })
}

/// How an id that may be an alias reads as its entity's strong id
/// (§5: an Account named by one of its folders).
pub trait Aliases {
    /// The strong id `id` stands for when it is an alias of an entity of
    /// `kind`; `None` when it is a strong id itself, or unknown.
    fn strong_id(&self, kind: &str, id: &str) -> Option<String>;
}

/// No aliases: every id is taken as the strong id it is.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoAliases;

impl Aliases for NoAliases {
    fn strong_id(&self, _kind: &str, _id: &str) -> Option<String> {
        None
    }
}

/// Aliases known now: (kind, alias) → strong id (the identity step fills
/// it from the app's records, e.g. each folder → its Account).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AliasMap(BTreeMap<(String, String), String>);

impl AliasMap {
    /// An empty map.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// With `alias` of an entity of `kind` standing for `strong`.
    #[must_use]
    pub fn with(mut self, kind: &str, alias: &str, strong: &str) -> Self {
        self.insert(kind, alias, strong);
        self
    }

    /// Notes that `alias` of `kind` stands for `strong`.
    pub fn insert(&mut self, kind: &str, alias: &str, strong: &str) {
        self.0
            .insert((kind.to_owned(), alias.to_owned()), strong.to_owned());
    }
}

impl Aliases for AliasMap {
    fn strong_id(&self, kind: &str, id: &str) -> Option<String> {
        self.0.get(&(kind.to_owned(), id.to_owned())).cloned()
    }
}

/// THE key function: the node key of the entity of `kind` that `id`
/// names, by its strong key: an id that is an alias (a kind that
/// declares `alias_keys`) is read as the strong id it stands for. `None`
/// for a kind the registry doesn't hold as an entity, or an empty id.
#[must_use]
pub fn entity_key_in(kind: &str, id: &str, aliases: &dyn Aliases) -> Option<String> {
    let row = entity(kind)?;
    if id.trim().is_empty() {
        return None;
    }
    let strong = if row.alias_keys.is_empty() {
        None
    } else {
        aliases.strong_id(row.name, id)
    };
    Some(stored::entity_key(
        row.prefix,
        strong.as_deref().unwrap_or(id),
    ))
}

/// [`entity_key_in`] with no aliases known.
#[must_use]
pub fn entity_key(kind: &str, id: &str) -> Option<String> {
    entity_key_in(kind, id, &NoAliases)
}

/// An existing node's key, re-read through the aliases: the canonical
/// key of the entity it names (an old `account:<folder>` node's
/// Account). `id` is the node's real id when its key holds a hash (its
/// props' `id`). `None` when the key isn't an entity's, or a hashed key
/// comes without its id.
#[must_use]
pub fn rekey(key: &str, id: Option<&str>, aliases: &dyn Aliases) -> Option<String> {
    let row = kind_of_key(key).filter(|k| k.sort == Sort::Entity)?;
    let (_, rest) = key.split_once(':')?;
    let id = if rest.starts_with(stored::HASHED) {
        id?
    } else {
        rest
    };
    entity_key_in(row.name, id, aliases)
}

/// The key of a v2 memory of `sort` from its parts, as one key: plain
/// when it is a code, hashed otherwise (the parts stay in its props).
fn memory_key(sort: Sort, parts: &[&str]) -> Option<String> {
    let node = sort.node_kind()?;
    if parts.iter().any(|p| p.trim().is_empty()) {
        return None;
    }
    Some(stored::entity_key(node, &parts.join(":")))
}

/// The one-word form of `words` a key holds (lower case, single spaces).
fn said(words: &str) -> String {
    gyrus::normalise(words)
}

/// The span `at_ms` falls in for `bucket`, on the user's clock: `2026-12-14`
/// (a day), `2026-12-14T09` (an hour), `2026-W51` (an ISO week).
#[must_use]
pub fn bucket_key(bucket: Bucket, at_ms: i64, zone: &jiff::tz::TimeZone) -> Option<String> {
    let at = jiff::Timestamp::from_millisecond(at_ms)
        .ok()?
        .to_zoned(zone.clone());
    let date = at.date();
    Some(match bucket {
        Bucket::Hour => format!("{date}T{:02}", at.hour()),
        Bucket::Day => date.to_string(),
        Bucket::Week => {
            let week = date.iso_week_date();
            format!("{:04}-W{:02}", week.year(), week.week())
        }
    })
}

/// The key of the event node `kind` about `subject_key` (an entity key)
/// for the bucket `at_ms` falls in: repeats inside it are one node (§3).
#[must_use]
pub fn event_key(
    kind: &str,
    subject_key: &str,
    at_ms: i64,
    zone: &jiff::tz::TimeZone,
) -> Option<String> {
    event_key_split(kind, subject_key, &[], at_ms, zone)
}

/// [`event_key`] for a kind that splits by values ([`EventKind::split_by`]):
/// `split` holds them, in the row's order (empty for a kind that
/// doesn't). `None` when their number isn't the row's.
#[must_use]
pub fn event_key_split(
    kind: &str,
    subject_key: &str,
    split: &[&str],
    at_ms: i64,
    zone: &jiff::tz::TimeZone,
) -> Option<String> {
    let row = event(kind)?;
    if split.len() != row.split_by.len() {
        return None;
    }
    let bucket = bucket_key(row.bucket, at_ms, zone)?;
    let mut parts = vec![row.name, bucket.as_str(), subject_key];
    parts.extend_from_slice(split);
    memory_key(Sort::Event, &parts)
}

/// The key of the pattern of event `kind` about `subject_key`: one per
/// (event kind, subject).
#[must_use]
pub fn pattern_key(kind: &str, subject_key: &str) -> Option<String> {
    pattern_key_split(kind, subject_key, &[])
}

/// [`pattern_key`] for a kind that splits by values: one per (event
/// kind, subject, `split`), `split` in [`EventKind::split_by`]'s order.
/// `None` when their number isn't the row's.
#[must_use]
pub fn pattern_key_split(kind: &str, subject_key: &str, split: &[&str]) -> Option<String> {
    let row = event(kind)?;
    if split.len() != row.split_by.len() {
        return None;
    }
    let mut parts = vec![row.name, subject_key];
    parts.extend_from_slice(split);
    memory_key(Sort::Pattern, &parts)
}

/// The key of the State `subject_key` `predicate` `object` (an entity key
/// for an entity object, the words for a value): one per (subject,
/// predicate, object); a functional predicate's old one is closed, not
/// replaced.
#[must_use]
pub fn state_key(predicate: &str, subject_key: &str, object: &str) -> Option<String> {
    let row = self::predicate(predicate)?;
    let object = match row.object {
        super::types::Object::Kinds(_) => object.to_owned(),
        super::types::Object::Value => said(object),
    };
    memory_key(Sort::State, &[row.name, subject_key, &object])
}

/// The key of a Note, Commitment or Procedure of kind `form`, from what
/// makes it one: a Note's subject, a Commitment's owner, trigger and
/// action, a Procedure's condition and action (words are compared in
/// lower case, single spaces).
#[must_use]
pub fn form_key(form: &str, identity: &[&str]) -> Option<String> {
    let row = self::form(form)?;
    let parts: Vec<String> = identity.iter().map(|p| said(p)).collect();
    let mut all: Vec<&str> = vec![row.name];
    all.extend(parts.iter().map(String::as_str));
    memory_key(row.sort, &all)
}

/// The `{name}`s a sentence template holds.
#[must_use]
pub fn placeholders(template: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            break;
        };
        out.push(&after[..close]);
        rest = &after[close + 1..];
    }
    out
}

/// A sentence template filled: each `{name}` by `fill(name)`. `None`
/// when one has no value (or an empty one), so a sentence is whole or
/// isn't said (§9: no row without its subject and what).
#[must_use]
pub fn render(template: &str, fill: impl Fn(&str) -> Option<String>) -> Option<String> {
    let mut out = String::with_capacity(template.len() + 16);
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let close = after.find('}')?;
        let value = fill(&after[..close]).filter(|v| !v.trim().is_empty())?;
        out.push_str(&value);
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    Some(out)
}

/// "once", "twice", "7 times".
#[must_use]
pub fn times_words(count: u64) -> String {
    match count {
        1 => "once".to_owned(),
        2 => "twice".to_owned(),
        n => format!("{n} times"),
    }
}

/// A Pattern's sentence (§9's first line): its event kind's words, then
/// how often, on how many days, since when ("Account “Work” hit its
/// usage limit 7 times on 5 days since 1 Dec"). `since` is said by the
/// caller in the user's words; `fill` fills the event's own sentence.
#[must_use]
pub fn pattern_sentence(
    kind: &str,
    count: u64,
    days: u64,
    since: &str,
    fill: impl Fn(&str) -> Option<String>,
) -> Option<String> {
    let what = render(event(kind)?.sentence, fill)?;
    if count == 0 || days == 0 || since.trim().is_empty() {
        return None;
    }
    let on = if days == 1 {
        "on 1 day".to_owned()
    } else {
        format!("on {days} days")
    };
    Some(format!("{what} {} {on} since {since}", times_words(count)))
}

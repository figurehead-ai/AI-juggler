//! Bot memory v2's one memory API for its consumers (`bot-memory-v2.md`
//! §10, 0.5.10): every reader of what Bot remembers (smart context, the
//! briefings, Bot's tools, about) reads Events, Patterns, States, Notes,
//! Commitments and Procedures here, never an entity's intensity or a kind
//! list of its own; and every consumer that writes one goes through the
//! write path ([`super::gate`]) with [`batch_for`].
//!
//! - **A memory is said whole or not at all** ([`sentence`]): the
//!   registry's template filled from the stored values, every entity it
//!   names in the user's words, read now from its module or, for one that
//!   is gone, from its name snapshot (§5). Never "A account".
//! - **Who said it and when** ([`said`], [`line()`]): a memory's line for a
//!   model carries its source ("you said", "Bot noticed, not confirmed")
//!   and its age or its span, composed by code.
//! - **Reads by subject and by window** ([`about`], [`happened`]), and a
//!   Pattern's "first time or again?" ([`repeat`]).
//! - **Salience is derived** ([`salience`]): an entity's from the Patterns
//!   about it (recency, count, the worst outcome), at rank time, never
//!   written on it (§7.6).

use std::sync::Arc;

use gyrus::{Authority, Batch, Label, NewNode, NodeRow, Snapshot, Tier};
use jiff::tz::TimeZone;
use juggler_core::storage::Storage;
use juggler_core::storage::memory::world::WorldReader;
use serde_json::Value;

use super::event::{int, text};
use super::gate::{Candidate, Live, Stored, Writer, Written};
use super::pack::{self, Aliases, Object, Sort};
use crate::features::bot::world::World;
use crate::state::AppState;

/// The memory sorts that are nodes of their own (an entity is a pointer,
/// a quality is never a node).
pub const MEMORY_SORTS: [Sort; 6] = [
    Sort::Event,
    Sort::Pattern,
    Sort::State,
    Sort::Note,
    Sort::Commitment,
    Sort::Procedure,
];

/// The link from a memory to the entities it involves (the registry's).
const INVOLVES: &str = "involves";

/// The v2 memory sort a node kind is, when it is one of
/// [`MEMORY_SORTS`]'s own kinds (`event`, `pattern` …).
#[must_use]
pub fn memory_sort(kind: &str) -> Option<Sort> {
    MEMORY_SORTS
        .into_iter()
        .find(|sort| sort.node_kind() == Some(kind))
}

/// An entity key in the user's words: `Account “Work”`, `Session “web”`,
/// "You" for the user. Read now from its module; one that is gone is
/// named by its snapshot (`props.name`, §5); `None` when neither names it.
#[must_use]
pub fn name_of(storage: &Storage, world: &World, key: &str) -> Option<String> {
    if key == super::link::USER_KEY {
        return pack::kind_of_key(key).map(|k| k.word.to_owned());
    }
    let kind = pack::kind_of_key(key).filter(|k| k.sort == Sort::Entity)?;
    if let Some(words) = super::outcome_reason::entity_words(storage, world, key) {
        return Some(words);
    }
    let row = storage.world().node(key).ok().flatten()?;
    let name = row
        .props
        .get(juggler_core::storage::memory::world_names::NAME_PROP)
        .and_then(Value::as_str)
        .filter(|n| !n.trim().is_empty())?;
    Some(format!("{} {}", kind.word, super::resolve::quoted(name)))
}

/// A value a memory names: an entity key said by `name_of`, other words
/// as they are.
fn value_words(value: &str, name_of: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    if pack::kind_of_key(value).is_some_and(|k| k.sort == Sort::Entity) {
        name_of(value)
    } else {
        Some(value.to_owned())
    }
}

/// A memory node's sentence, the one Bot itself uses (§9's first line):
/// a Pattern's with how often and since when, an Event's with when, a
/// State's predicate, a Note's, Commitment's or Procedure's form. `None`
/// when it can't be said whole.
#[must_use]
pub fn sentence(
    row: &NodeRow,
    name_of: &dyn Fn(&str) -> Option<String>,
    now_ms: i64,
    zone: &TimeZone,
) -> Option<String> {
    sentence_of(&row.kind, &row.props, name_of, now_ms, zone)
}

/// [`sentence`] by a node's kind and props: the memory screen's rows are
/// read through it too, so Bot and the screen say a memory alike.
#[must_use]
pub fn sentence_of(
    kind: &str,
    props: &Value,
    name_of: &dyn Fn(&str) -> Option<String>,
    now_ms: i64,
    zone: &TimeZone,
) -> Option<String> {
    match memory_sort(kind)? {
        Sort::Pattern => super::outcome_reason::pattern_line(props, name_of, now_ms, zone),
        Sort::Event => super::outcome_reason::event_line(props, name_of, now_ms, zone),
        Sort::State => {
            let p = pack::predicate(text(props, "predicate")?)?;
            let subject = name_of(text(props, "subject")?)?;
            let raw = text(props, "object")?;
            let object = match p.object {
                Object::Kinds(_) => name_of(raw)?,
                Object::Value => super::resolve::quoted(raw),
            };
            pack::render(p.sentence, |at| match at {
                SUBJECT => Some(subject.clone()),
                OBJECT => Some(object.clone()),
                // The rest of a sentence the subject begins (a
                // reflection's words), as written: not a quoted value.
                REST => Some(raw.to_owned()),
                _ => None,
            })
        }
        Sort::Note | Sort::Commitment | Sort::Procedure => {
            let form = pack::form(text(props, "form")?)?;
            pack::render(form.sentence, |field| {
                props
                    .get(field)
                    .and_then(Value::as_str)
                    .and_then(|v| value_words(v, name_of))
            })
        }
        Sort::Entity | Sort::Quality => None,
    }
}

/// A sentence's subject placeholder.
const SUBJECT: &str = "subject";
/// A State's object placeholder.
const OBJECT: &str = "object";
/// A State's placeholder for its object's words as the rest of the
/// sentence its subject begins ("{subject} {rest}").
const REST: &str = "rest";

/// Who a memory's words are, for its line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The user said or set it.
    User,
    /// Bot noticed it (a reflection), not yet confirmed by a later
    /// pattern.
    Noticed,
    /// Bot noticed it, and a later pattern agreed.
    Confirmed,
    /// The app's own records.
    App,
}

impl Source {
    fn of(row: &NodeRow) -> Self {
        match row.authority {
            Authority::User => Self::User,
            Authority::Model
                if row.props.get("probation").and_then(Value::as_bool) == Some(true) =>
            {
                Self::Noticed
            }
            Authority::Model => Self::Confirmed,
            _ => Self::App,
        }
    }
}

/// A memory, said: its key, sort, sentence, source and evidence.
#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    /// Its node key.
    pub key: String,
    /// Its sort.
    pub sort: Sort,
    /// Its sentence ([`sentence`]).
    pub sentence: String,
    /// Whose it is.
    pub source: Source,
    /// When it was last stated (epoch ms).
    pub at_ms: i64,
    /// Its newest dated evidence ids (`notice:12`, `turn:t-3`).
    pub evidence: Vec<String>,
    /// How many pieces of evidence it rests on in all.
    pub evidence_total: i64,
    /// The entity it is about.
    pub subject: Option<String>,
}

/// A memory node as [`Said`]; `None` when it isn't a current memory (an
/// entity, a closed State) or can't be said whole.
#[must_use]
pub fn said(
    row: &NodeRow,
    name_of: &dyn Fn(&str) -> Option<String>,
    now_ms: i64,
    zone: &TimeZone,
) -> Option<Said> {
    let sort = memory_sort(&row.kind)?;
    if row.valid_to.is_some() || row.archived {
        return None;
    }
    let sentence = sentence(row, name_of, now_ms, zone)?;
    let evidence = row
        .props
        .get("evidence")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|e| e.get("id").and_then(Value::as_str).map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    Some(Said {
        key: row.key.clone(),
        sort,
        sentence,
        source: Source::of(row),
        at_ms: row.as_of,
        evidence,
        evidence_total: int(&row.props, "evidence_total"),
        subject: text(&row.props, "subject").map(str::to_owned),
    })
}

/// A memory's line for a model: its sentence, then whose it is and how
/// old ("you said, 2 days ago"; "Bot noticed, not yet confirmed"); a
/// Pattern or Event already says when.
#[must_use]
pub fn line(said: &Said, now_ms: i64) -> String {
    let age = super::resolve::age_words(now_ms, said.at_ms);
    match (said.source, said.sort) {
        (Source::User, _) => format!("{} (you said, {age})", said.sentence),
        (Source::Noticed, _) => format!("{} (Bot noticed, not yet confirmed)", said.sentence),
        (Source::Confirmed, _) => format!("{} (Bot noticed, {age})", said.sentence),
        (Source::App, Sort::Pattern | Sort::Event) => said.sentence.clone(),
        (Source::App, _) => format!("{} ({age})", said.sentence),
    }
}

/// How sure Bot is of something it noticed, in a plain word, from the
/// confidence the memory already has (0..=1): "sure" from a clear
/// pattern up (learning's [`crate::features::learning::derive::CLEAR`]),
/// "fairly sure" from a reflection on probation up
/// ([`super::gate::PROBATION_CONFIDENCE`]), else "not sure yet".
#[must_use]
pub fn sure_words(confidence: f32) -> &'static str {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a confidence of 0..=1: f32 holds it"
    )]
    let clear = crate::features::learning::derive::CLEAR as f32;
    if confidence >= clear {
        "sure"
    } else if confidence >= super::gate::PROBATION_CONFIDENCE {
        "fairly sure"
    } else {
        "not sure yet"
    }
}

/// Up to `per_sort` current memories of each sort about the entity
/// `key` (linked `involves` to it): its strongest Patterns
/// ([`strongest_patterns`]), the latest of every other sort.
#[must_use]
pub fn about(reader: &WorldReader<'_>, key: &str, per_sort: usize, now_ms: i64) -> Vec<NodeRow> {
    MEMORY_SORTS
        .iter()
        .flat_map(|sort| {
            // 0.5.11 (the reviewer): its Patterns are the strongest over
            // every one about it, never the latest few.
            if *sort == Sort::Pattern {
                let which = Which {
                    involves: Some(key),
                    ..Which::default()
                };
                return strongest_patterns(reader, now_ms, which, per_sort);
            }
            sort.node_kind()
                .map(|kind| {
                    reader
                        .linked_to(key, INVOLVES, kind, per_sort)
                        .unwrap_or_default()
                })
                .unwrap_or_default()
        })
        .filter(|row| row.valid_to.is_none() && !row.archived)
        .collect()
}

/// Which Patterns [`strongest_patterns`] ranks (none set: all of them).
#[derive(Clone, Copy, Debug, Default)]
pub struct Which<'a> {
    /// Only those whose subject is a record of this entity kind
    /// (`"account"`).
    pub of_kind: Option<&'a str>,
    /// Only those that involve this record (its node key), as subject or
    /// in another role.
    pub involves: Option<&'a str>,
    /// Only those last stated since then, epoch ms.
    pub since: Option<i64>,
}

/// **The one place Bot picks Patterns** (0.5.11, the reviewer: a card
/// that read the 30 latest Patterns and sorted those named a burst of
/// one-off acts, never the habit seen 16 times last week): over every
/// current Pattern, the most counted first, then the strongest now
/// ([`super::pattern::by_strength`]), the first `limit`. SQLite ranks by
/// count over all of them and hands back the ties at the cut whole
/// ([`WorldReader::ranked`]), so the order is exact ([`Which`] narrows
/// them). The user's card, Bot's memory lines, the walk's seeds and an
/// entity's salience and reason all read here.
#[must_use]
pub fn strongest_patterns(
    reader: &WorldReader<'_>,
    now_ms: i64,
    which: Which<'_>,
    limit: usize,
) -> Vec<NodeRow> {
    let Some(kind) = Sort::Pattern.node_kind() else {
        return Vec::new();
    };
    let prefix = match which.of_kind {
        Some(name) => match pack::kind(name) {
            Some(kind) => Some(format!("{}:", kind.prefix)),
            None => return Vec::new(),
        },
        None => None,
    };
    let mut rows = reader
        .ranked(
            kind,
            gyrus::store::Ranked {
                by: "count",
                subject: prefix.as_deref(),
                linked: which.involves.map(|key| (key, INVOLVES)),
                since: which.since,
                limit,
            },
        )
        .unwrap_or_default();
    rows.sort_by(|a, b| {
        int(&b.props, "count")
            .cmp(&int(&a.props, "count"))
            .then_with(|| super::pattern::by_strength(b, a, now_ms))
    });
    rows.truncate(limit);
    rows
}

/// 0.5.11: whether an observed thing (`observed:<kind>:…`, a learning
/// record's subject and its Patterns' `about`) is a group of feed posts:
/// its kind as the observation kept it.
#[must_use]
pub fn about_the_feed(about: &str) -> bool {
    about.split(':').nth(1) == Some("group")
}

/// A Pattern about a group of feed posts ([`about_the_feed`]): said apart
/// from the user's own habits.
#[must_use]
pub fn of_the_feed(row: &NodeRow) -> bool {
    row.props
        .pointer("/same/about")
        .and_then(Value::as_str)
        .is_some_and(about_the_feed)
}

/// [`strongest_patterns`] for a reader that says the user's own habits
/// and the feed's apart (the card, Bot's memory lines): the first
/// `own_max` own and `feed_max` feed Patterns that `take` makes something
/// of, each group in the strongest's order. `take` gets each row and
/// whether it is the feed's; `None` (one that can't be said, or isn't
/// the reader's) uses no place. A feed Pattern counted under `feed_least`
/// is never the feed's: once the count falls under it, the feed is done.
/// Read in growing pages until both groups are done or no Pattern is
/// left: never a fixed first few shared by both, so the feed's many never
/// crowd out the user's own (0.5.11, the reviewer).
pub fn strongest_own_and_feed<T>(
    reader: &WorldReader<'_>,
    now_ms: i64,
    ((own_max, feed_max), feed_least): ((usize, usize), i64),
    take: &mut dyn FnMut(&NodeRow, bool) -> Option<T>,
) -> (Vec<T>, Vec<T>) {
    let mut limit = (own_max + feed_max).max(1) * 4;
    loop {
        let rows = strongest_patterns(reader, now_ms, Which::default(), limit);
        let (mut own, mut feed) = (Vec::new(), Vec::new());
        let mut feed_done = feed_max == 0;
        for row in &rows {
            // The rows come by count, highest first.
            feed_done |= int(&row.props, "count") < feed_least;
            let of_feed = of_the_feed(row);
            let (list, most) = if of_feed {
                if feed_done {
                    continue;
                }
                (&mut feed, feed_max)
            } else {
                (&mut own, own_max)
            };
            if list.len() < most
                && let Some(made) = take(row, of_feed)
            {
                list.push(made);
            }
            feed_done |= feed.len() >= feed_max;
            if own.len() >= own_max && feed_done {
                break;
            }
        }
        let done = own.len() >= own_max && feed_done;
        if done || rows.len() < limit {
            return (own, feed);
        }
        limit = limit.saturating_mul(4);
    }
}

/// Up to `limit` Events that happened in `window` (epoch ms, both ends
/// in), the latest first: a briefing's "what changed".
#[must_use]
pub fn happened(reader: &WorldReader<'_>, window: (i64, i64), limit: usize) -> Vec<NodeRow> {
    let Some(kind) = Sort::Event.node_kind() else {
        return Vec::new();
    };
    reader.between(kind, window, limit).unwrap_or_default()
}

/// Whether a Pattern's latest occurrence is its first, or a repeat.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Repeat {
    /// It never happened before `since`.
    New,
    /// It happened before too: how often in all, on how many days, since
    /// when.
    Again {
        /// Every occurrence.
        count: i64,
        /// Distinct days.
        days: i64,
        /// The first occurrence, epoch ms.
        first_ms: i64,
    },
}

/// A Pattern's "is this new?" for a window starting at `since_ms`: new
/// when its first occurrence is in the window.
#[must_use]
pub fn repeat(pattern: &Value, since_ms: i64) -> Repeat {
    let first_ms = int(pattern, "first_seen");
    if first_ms >= since_ms {
        return Repeat::New;
    }
    Repeat::Again {
        count: int(pattern, "count"),
        days: int(pattern, "distinct_days"),
        first_ms,
    }
}

/// 0.5.10: "11 times on 5 days since 1 Dec", the counts and dates a
/// Pattern rests on (a tool's evidence beside a sentence the user knows
/// in other words); `None` without a count.
#[must_use]
pub fn counted_words(pattern: &Value, now_ms: i64, zone: &TimeZone) -> Option<String> {
    let count = u64::try_from(int(pattern, "count"))
        .ok()
        .filter(|n| *n > 0)?;
    let days = u64::try_from(int(pattern, "distinct_days")).unwrap_or(0);
    let day = |ms: i64| {
        jiff::Timestamp::from_millisecond(ms)
            .ok()
            .map(|t| t.to_zoned(zone.clone()).date())
    };
    let since = super::outcome_reason::day_month(day(int(pattern, "first_seen"))?, day(now_ms)?);
    let on = if days == 1 {
        "on 1 day".to_owned()
    } else {
        format!("on {days} days")
    };
    Some(format!("{} {on} since {since}", pack::times_words(count)))
}

/// The days a Pattern's "lately" counts back.
pub const RECENT_DAYS: i64 = 7;

/// 0.5.10 (AJ-E3888, §11.5's gate: "when did Work last hit its limit?"
/// and "how often this week?" were asked of a line that said only the
/// span): a Pattern's last time and its last [`RECENT_DAYS`] days, from
/// its dated evidence, for a model's line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recent {
    /// "last time yesterday at 3:10 PM".
    pub last: String,
    /// "3 times on 3 days in the last 7 days" ("at least" when the kept
    /// evidence doesn't reach back that far); none when none fell in it.
    pub lately: Option<String>,
    /// The same said of the span before it: "3 of them on 3 days in the
    /// last 7 days" ("all of them" when every one did).
    pub of_them: Option<String>,
}

/// [`Recent`] of `pattern`; `None` without a last time.
#[must_use]
pub fn recent_words(pattern: &Value, now_ms: i64, zone: &TimeZone) -> Option<Recent> {
    let last = int(pattern, "last_seen");
    let zoned = |ms: i64| {
        jiff::Timestamp::from_millisecond(ms)
            .ok()
            .map(|t| t.to_zoned(zone.clone()))
    };
    let (at, today) = (zoned(last).filter(|_| last > 0)?, zoned(now_ms)?);
    let hour = match at.hour() % 12 {
        0 => 12,
        h => h,
    };
    let half = if at.hour() < 12 { "AM" } else { "PM" };
    let when = super::outcome_reason::when_words(at.date(), today.date());
    let last = format!("last time {when} at {hour}:{:02} {half}", at.minute());
    let since = now_ms - RECENT_DAYS * 86_400_000;
    let kept: Vec<i64> = pattern
        .get("evidence")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|e| e.get("at").and_then(Value::as_i64))
                .collect()
        })
        .unwrap_or_default();
    let recent: Vec<i64> = kept.iter().copied().filter(|at| *at >= since).collect();
    let days: std::collections::BTreeSet<jiff::civil::Date> = recent
        .iter()
        .filter_map(|ms| zoned(*ms).map(|z| z.date()))
        .collect();
    // The kept list is the newest; when all of it is in the window and
    // more happened, the window may hold more.
    let partial = recent.len() == kept.len() && int(pattern, "evidence_total") > len_i64(&kept);
    let count = u64::try_from(recent.len()).unwrap_or(0);
    let on = if days.len() == 1 {
        "on 1 day".to_owned()
    } else {
        format!("on {} days", days.len())
    };
    let lately = (count > 0).then(|| {
        format!(
            "{}{} {on} in the last {RECENT_DAYS} days",
            if partial { "at least " } else { "" },
            pack::times_words(count)
        )
    });
    let of_them = (count > 0).then(|| {
        let all = !partial && count == u64::try_from(int(pattern, "evidence_total")).unwrap_or(0);
        if all {
            format!("all of them in the last {RECENT_DAYS} days")
        } else {
            format!(
                "{}{count} of them {on} in the last {RECENT_DAYS} days",
                if partial { "at least " } else { "" },
            )
        }
    });
    Some(Recent {
        last,
        lately,
        of_them,
    })
}

/// 0.5.10 (AJ-E3888, the real-model runs: the small model said one count
/// of two and lost the other; with the last 7 days first it lost the
/// span, with the span first the last 7 days): a Pattern's `line` with
/// its last [`RECENT_DAYS`] days and its last time said of its span, in
/// one phrase: "… hit its usage limit 7 times on 5 days since 2 Dec, 3 of
/// them on 3 days in the last 7 days (last time yesterday at 3:42 PM),
/// mostly in the afternoon". With none lately: the span, then "none in
/// the last 7 days" and the last time.
#[must_use]
pub fn recent_first(line: &str, pattern: &Value, now_ms: i64, zone: &TimeZone) -> String {
    let Some(recent) = recent_words(pattern, now_ms, zone) else {
        return line.to_owned();
    };
    match (&recent.lately, counted_words(pattern, now_ms, zone)) {
        (Some(_), Some(span)) if line.contains(&span) => {
            let of_them = recent.of_them.as_deref().unwrap_or_default();
            line.replacen(&span, &format!("{span}, {of_them} ({})", recent.last), 1)
        }
        (Some(lately), _) => format!("{line}; {lately} ({})", recent.last),
        (None, _) => format!(
            "{line}; none in the last {RECENT_DAYS} days ({})",
            recent.last
        ),
    }
}

fn len_i64(list: &[i64]) -> i64 {
    i64::try_from(list.len()).unwrap_or(i64::MAX)
}

/// The Pattern learned with the record whose node is `memory_key`
/// (learning's, `derived_from` it), when there is one.
#[must_use]
pub fn pattern_of_record(reader: &WorldReader<'_>, memory_key: &str) -> Option<NodeRow> {
    reader
        .linked_to(memory_key, DERIVED_FROM, Sort::Pattern.node_kind()?, 1)
        .ok()?
        .into_iter()
        .find(|row| row.valid_to.is_none())
}

/// The link from what was learned to the record it was learned with.
const DERIVED_FROM: &str = "derived_from";

/// The patterns read for one entity's salience.
const SALIENCE_READ: usize = 20;

/// An entity's salience now, 0..=1, from the Patterns about it (§7.6):
/// the strongest one's outcome faded to now, raised by how often it
/// happened; 0 with none. Derived at rank time, never stored.
#[must_use]
pub fn salience(reader: &WorldReader<'_>, key: &str, now_ms: i64) -> f32 {
    // 0.5.11 (the reviewer): over its strongest Patterns, never its
    // latest few.
    let which = Which {
        involves: Some(key),
        ..Which::default()
    };
    let rows = strongest_patterns(reader, now_ms, which, SALIENCE_READ);
    rows.iter()
        .filter(|row| row.valid_to.is_none() && !row.archived)
        .map(|row| {
            let half = row
                .props
                .get("half_life")
                .and_then(Value::as_f64)
                .unwrap_or(30.0);
            let faded =
                gyrus::score::as_of_now(row.intensity, now_ms.saturating_sub(row.as_of), half);
            #[expect(clippy::cast_precision_loss, reason = "a count, small")]
            let often = ((1.0 + int(&row.props, "count").max(0) as f64).ln() / 20f64.ln()).min(1.0);
            #[expect(clippy::cast_possible_truncation, reason = "0..=1")]
            let often = often as f32;
            (faded * (0.5 + 0.5 * often)).clamp(0.0, 1.0)
        })
        .fold(0.0, f32::max)
}

/// [`Stored`] with the user's own node always there: a memory about the
/// user (their name, a watch, what they do) is written with it
/// ([`batch_for`] adds the node when the store has none yet).
struct WithUser<'a> {
    stored: &'a dyn Stored,
}

impl Stored for WithUser<'_> {
    fn has(&self, key: &str) -> bool {
        key == super::link::USER_KEY || self.stored.has(key)
    }

    fn props(&self, key: &str) -> Option<Value> {
        self.stored.props(key)
    }

    fn states_about(&self, subject: &str) -> Vec<(String, Value)> {
        self.stored.states_about(subject)
    }
}

/// The user's own node (the bearer of their name, language, watches and
/// habits).
fn user_node(at_ms: i64) -> Option<NewNode> {
    let kind = pack::kind_of_key(super::link::USER_KEY)?;
    Some(NewNode {
        tier: Tier::Long,
        authority: Authority::App,
        ..NewNode::new(kind.name, super::link::USER_KEY, Label::none(), at_ms)
    })
}

/// `candidates` through the write path over what `snap` and SQLite hold,
/// every entity keyed through `aliases` on the user's clock: the batch
/// (the user's node first when the store has none yet) and what each
/// write did.
#[must_use]
pub fn batch_for(
    snap: &Snapshot,
    reader: WorldReader<'_>,
    aliases: &dyn Aliases,
    zone: &TimeZone,
    candidates: &[Candidate],
) -> (Batch, Vec<Written>) {
    let live = Live { snap, reader };
    let stored = WithUser { stored: &live };
    let mut writer = Writer::new(&stored, aliases, zone);
    let written: Vec<Written> = candidates.iter().map(|c| writer.write(c)).collect();
    let body = writer.finish();
    let mut batch = Batch::new();
    let needs_user = live.snap.id_of(super::link::USER_KEY).is_none()
        && body
            .ops
            .iter()
            .any(|op| op_names(op, super::link::USER_KEY));
    if needs_user
        && let Some(node) = user_node(candidates.iter().map(|c| c.at_ms).max().unwrap_or(0))
    {
        batch.node(node);
    }
    batch.ops.extend(body.ops);
    (batch, written)
}

/// The op names the node `key` (writes it or links to it).
fn op_names(op: &gyrus::Op, key: &str) -> bool {
    match op {
        gyrus::Op::Link(link) => link.src == key || link.dst == key,
        gyrus::Op::Upsert(node) => node.key == key,
        _ => false,
    }
}

/// Writes `candidates` through the write path and the world model's store
/// gate, in one short hold of `storage`; what each write did (empty when
/// the index isn't ready: the caller's records still hold it, and the next
/// upkeep pass writes it).
pub fn write(
    state: &Arc<AppState>,
    storage: &Storage,
    candidates: &[Candidate],
    now_ms: i64,
) -> Vec<Written> {
    let Some(snap) = state.world.ready(state, storage) else {
        return Vec::new();
    };
    let identity = super::identity::Identity::load(storage);
    let zone = crate::features::schedule::zone::local();
    let (batch, written) = batch_for(&snap, storage.world(), &identity, &zone, candidates);
    drop(snap);
    if !batch.is_empty() {
        let _ = state.world.write_counted(state, storage, &batch, now_ms);
    }
    written
}

//! What happened, in plain and specific words (Bot memory v2 §9, 0.5.10):
//! an Event or a Pattern said as the sentence Bot itself uses, built by
//! code from the registry's template and the stored values. "Account
//! “Work” hit its usage limit 7 times on 5 days since 1 Dec, mostly
//! Thursday afternoon". Never "went very well": a quality is said only
//! on its named event.
//!
//! - **A pattern** ([`pattern_line`]): its event kind's sentence, how
//!   often, on how many days, since when, and its usual day and time.
//! - **An event** ([`event_line`]): the sentence, how often in its bucket
//!   and when ("3 times today", "on Friday", "on 20 Nov").
//! - **An entity** ([`entity_reason`]): the strongest pattern about it
//!   now, short (the memory screen's reason until its rows are memories).
//! - A sentence is whole or isn't said: a name or value it needs and
//!   can't have leaves it out (no "A account").

use jiff::civil::Date;
use jiff::tz::TimeZone;
use juggler_core::storage::memory::world::WorldReader;
use serde_json::Value;

use super::event::{int, text};
use super::pack;
use super::pattern;

/// The longest entity reason, in characters.
pub const MAX_CHARS: usize = 60;

/// A month's short English name (`1` is "Jan"); empty past December.
pub(crate) fn month_short(m: i8) -> &'static str {
    [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ]
    .get(usize::try_from(m - 1).unwrap_or(0))
    .copied()
    .unwrap_or("")
}

fn weekday(day: jiff::civil::Weekday) -> &'static str {
    pattern::WEEKDAYS
        .get(usize::try_from(day.to_monday_zero_offset()).unwrap_or(0))
        .copied()
        .unwrap_or("")
}

fn date_of(ms: i64, zone: &TimeZone) -> Option<Date> {
    jiff::Timestamp::from_millisecond(ms)
        .ok()
        .map(|t| t.to_zoned(zone.clone()).date())
}

fn days_between(earlier: Date, later: Date) -> i32 {
    earlier
        .until(later)
        .map_or(i32::MAX, |span| span.get_days())
}

/// "20 Nov", with the year when it isn't this year's.
#[must_use]
pub fn day_month(day: Date, today: Date) -> String {
    if day.year() == today.year() {
        format!("{} {}", day.day(), month_short(day.month()))
    } else {
        format!("{} {} {}", day.day(), month_short(day.month()), day.year())
    }
}

/// When something happened: "today", "yesterday", "on Friday" (this past
/// week), "on 20 Nov".
#[must_use]
pub fn when_words(at: Date, today: Date) -> String {
    match days_between(at, today) {
        0 => "today".to_owned(),
        1 => "yesterday".to_owned(),
        2..=6 => format!("on {}", weekday(at.weekday())),
        _ => format!("on {}", day_month(at, today)),
    }
}

/// A value a memory's sentence names: an entity key said by `name_of`,
/// any other words as they are.
fn said(value: &str, name_of: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    if pack::kind_of_key(value).is_some_and(|k| k.sort == pack::Sort::Entity) {
        name_of(value)
    } else {
        Some(value.to_owned())
    }
}

/// A pattern's sentence (§9's first line): "Account “Work” hit its usage
/// limit 7 times on 5 days since 1 Dec, mostly Thursday afternoon".
/// `name_of` says an entity key in the user's words (`Account “Work”`);
/// `None` when the pattern can't be said whole.
#[must_use]
pub fn pattern_line(
    props: &Value,
    name_of: &dyn Fn(&str) -> Option<String>,
    now_ms: i64,
    zone: &TimeZone,
) -> Option<String> {
    let kind = text(props, "event")?;
    let subject = pattern::subject(props)?;
    let count = u64::try_from(int(props, "count")).ok()?;
    let days = u64::try_from(int(props, "distinct_days")).ok()?;
    let today = date_of(now_ms, zone)?;
    let since = day_month(date_of(int(props, "first_seen"), zone)?, today);
    let fill = |p: &str| {
        if p == SUBJECT {
            return name_of(subject);
        }
        props
            .pointer(&format!("/same/{p}"))
            .and_then(Value::as_str)
            .and_then(|v| said(v, name_of))
    };
    let line = pack::pattern_sentence(kind, count, days, &since, fill)?;
    Some(match pattern::shape(props, now_ms, zone).when_words() {
        Some(when) => format!("{line}, {when}"),
        None => line,
    })
}

/// An event's sentence: "Account “Work” hit its usage limit 3 times
/// today", "Session “web” stopped with an error on Friday".
#[must_use]
pub fn event_line(
    props: &Value,
    name_of: &dyn Fn(&str) -> Option<String>,
    now_ms: i64,
    zone: &TimeZone,
) -> Option<String> {
    let what = what_words(props, name_of)?;
    let today = date_of(now_ms, zone)?;
    let when = when_words(date_of(int(props, "last"), zone)?, today);
    let count = u64::try_from(int(props, "count")).ok()?;
    Some(if count > 1 {
        format!("{what} {} {when}", pack::times_words(count))
    } else {
        format!("{what} {when}")
    })
}

/// What an Event says happened, with no when ("Account “Work” hit its
/// limit"): its kind's sentence, every role, field and quality filled;
/// `None` when it can't be said whole. Bot v3 §3.3: an Event's and its
/// Pattern's label, so phrase search finds them.
#[must_use]
pub fn what_words(props: &Value, name_of: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    let row = pack::event(text(props, "event")?)?;
    let subject = text(props, "subject")?;
    let fill = |p: &str| {
        if p == SUBJECT {
            return name_of(subject);
        }
        props
            .pointer(&format!("/roles/{p}"))
            .or_else(|| props.pointer(&format!("/fields/{p}")))
            .or_else(|| props.pointer(&format!("/qualities/{p}")))
            .and_then(Value::as_str)
            .and_then(|v| said(v, name_of))
    };
    pack::render(row.sentence, fill)
}

/// An entity key in the user's words, read now from its module
/// (`Account “Work”`, `Session “web”`); `None` when it can't be named.
#[must_use]
pub fn entity_words(
    storage: &juggler_core::storage::Storage,
    world: &crate::features::bot::world::World,
    key: &str,
) -> Option<String> {
    let kind = pack::kind_of_key(key).filter(|k| k.sort == pack::Sort::Entity)?;
    let name = super::resolve::resolve(storage, world, key, None)?.name;
    if name.trim().is_empty() {
        return None;
    }
    Some(format!("{} {}", kind.word, super::resolve::quoted(&name)))
}

/// A sentence's subject placeholder.
const SUBJECT: &str = "subject";

/// The patterns read for one entity's reason.
const PATTERNS_READ: usize = 50;

/// `name` shortened to `chars` characters, with an ellipsis.
fn shortened(name: &str, chars: usize) -> String {
    if name.chars().count() <= chars {
        return name.to_owned();
    }
    let kept: String = name.chars().take(chars.saturating_sub(1)).collect();
    format!("{}\u{2026}", kept.trim_end())
}

/// What happened to the entity `key` (named `name`), from the strongest
/// pattern about it now (its outcome's strength faded to now, then its
/// count): "Lab hit its usage limit 3 times on 2 days since 20 Nov",
/// at most [`MAX_CHARS`] characters (a long name is shortened, never the
/// count). `None` when no pattern is about it. Entities carry no outcome
/// of their own (§7.6): this is read from their memories.
#[must_use]
pub fn entity_reason(
    reader: &WorldReader<'_>,
    key: &str,
    name: &str,
    now_ms: i64,
    zone: &TimeZone,
) -> Option<String> {
    // 0.5.11 (the reviewer): its strongest Patterns, never its latest few.
    let which = super::memories::Which {
        involves: Some(key),
        ..super::memories::Which::default()
    };
    let rows = super::memories::strongest_patterns(reader, now_ms, which, PATTERNS_READ);
    let best = rows
        .iter()
        .filter(|row| pattern::subject(&row.props) == Some(key))
        .max_by(|a, b| pattern::by_strength(a, b, now_ms))?;
    let compose = |name: &str| {
        let mut props = best.props.clone();
        // The reason is short: its usual day and time are the row's.
        props["weekdays"] = Value::Null;
        props["hours"] = Value::Null;
        let own = |k: &str| (k == key).then(|| name.to_owned());
        pattern_line(&props, &own, now_ms, zone)
    };
    let full = compose(name)?;
    let over = full.chars().count().saturating_sub(MAX_CHARS);
    if over == 0 {
        return Some(full);
    }
    let room = name.chars().count().saturating_sub(over).max(4);
    compose(&shortened(name, room))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

    use serde_json::json;

    use super::*;

    /// 2026-12-14 12:00 UTC, a Monday.
    const NOW: i64 = 1_797_249_600_000;
    const DAY: i64 = 86_400_000;

    fn names(key: &str) -> Option<String> {
        match key {
            "account:acct-work" => Some("Account \u{201c}Work\u{201d}".to_owned()),
            "account:acct-home" => Some("Account \u{201c}Home\u{201d}".to_owned()),
            _ => None,
        }
    }

    /// The maintainer's example: seven limit hits on five days, said with
    /// the count, the days, since when and the usual time.
    #[test]
    fn a_pattern_says_what_how_often_and_since_when() {
        let props = json!({
            "event": "limit_hit",
            "subject": "account:acct-work",
            "count": 7,
            "distinct_days": 5,
            "first_seen": NOW - 13 * DAY,
            "weekdays": [0, 0, 0, 6, 1, 0, 0],
            "hours": [0,0,0,0,0,0,0,0,0,0,0,0,0,0,5,2,0,0,0,0,0,0,0,0],
        });
        assert_eq!(
            pattern_line(&props, &names, NOW, &TimeZone::UTC).unwrap(),
            "Account \u{201c}Work\u{201d} hit its usage limit 7 times on 5 days since 1 Dec, \
             mostly Thursday afternoon"
        );
        // A subject that can't be named isn't said at all.
        let mut gone = props.clone();
        gone["subject"] = json!("account:acct-gone");
        assert_eq!(pattern_line(&gone, &names, NOW, &TimeZone::UTC), None);
    }

    /// A value every occurrence had is named; one that varied makes the
    /// sentence unsayable rather than wrong.
    #[test]
    fn a_pattern_names_only_what_every_occurrence_had() {
        let mut props = json!({
            "event": "switch_done",
            "subject": "account:acct-work",
            "count": 3,
            "distinct_days": 2,
            "first_seen": NOW - 2 * DAY,
            "same": { "to_account": "account:acct-home" },
        });
        let line = pattern_line(&props, &names, NOW, &TimeZone::UTC).unwrap();
        assert!(
            line.contains("moved to Account \u{201c}Home\u{201d} 3 times"),
            "{line}"
        );
        props["same"]["to_account"] = Value::Null;
        assert_eq!(pattern_line(&props, &names, NOW, &TimeZone::UTC), None);
    }

    /// An event says how often in its day and when.
    #[test]
    fn an_event_says_how_often_and_when() {
        let props = json!({
            "event": "session_failed",
            "subject": "session:s-web",
            "count": 2,
            "last": NOW - DAY,
        });
        let name =
            |k: &str| (k == "session:s-web").then(|| "Session \u{201c}web\u{201d}".to_owned());
        assert_eq!(
            event_line(&props, &name, NOW, &TimeZone::UTC).unwrap(),
            "Session \u{201c}web\u{201d} stopped with an error twice yesterday"
        );
    }
}

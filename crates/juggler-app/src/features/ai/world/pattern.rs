//! A Pattern node (Bot memory v2 §3, §7.5, §8.2): one event kind's
//! repeats about one subject, consolidated into one general event with
//! its counts and dates (Conway's general events; complementary
//! learning systems). The write path counts every
//! occurrence on it at once ([`occur`]); dreaming compacts the old event
//! nodes into it and works out its shape ([`shape`]); its counts never
//! fade.
//!
//! The props a pattern keeps:
//!
//! | prop | what |
//! |---|---|
//! | `event`, `subject` | the event kind and the subject's entity key |
//! | `count` | every occurrence |
//! | `first_seen`, `last_seen` | epoch ms |
//! | `distinct_days` | the days it happened on (a burst counts one: the spacing effect) |
//! | `days` | the newest [`DAYS_KEPT`] of those days (`2026-12-14`), newest first |
//! | `evidence`, `evidence_total` | its dated evidence, as an event's |
//! | `tally` | per quality dimension, each value's count (`outcome`: bad 5, good 2) |
//! | `last` | per dimension, the newest value |
//! | `weekdays`, `hours` | occurrences per weekday (Monday first) and hour, on the user's clock |
//! | `shape` | dreaming's facts: rate per week, usual day and time, trend, worst and last outcome |
//! | `same` | per role, field or quality its sentence may name: the value every occurrence had, `null` once two differ |
//! | `rolled_up` | event nodes compacted into it |
//! | `half_life` | the event kind's, days |

use serde_json::{Map, Value, json};

use super::event::{Occurrence, add_evidence, int, text};
use super::pack::{self, Scale};

/// The newest distinct days a pattern lists.
pub const DAYS_KEPT: usize = 64;

const DAY_MS: i64 = 86_400_000;

fn counts(props: &Value, name: &str, len: usize) -> Vec<i64> {
    let mut out: Vec<i64> = props
        .get(name)
        .and_then(Value::as_array)
        .map(|a| a.iter().map(|v| v.as_i64().unwrap_or(0)).collect())
        .unwrap_or_default();
    out.resize(len, 0);
    out
}

/// Which of two patterns is the stronger now: its outcome's strength
/// faded to `now_ms` (its own half-life, else 30 days), then its count.
#[must_use]
pub fn by_strength(a: &gyrus::NodeRow, b: &gyrus::NodeRow, now_ms: i64) -> std::cmp::Ordering {
    let strength = |row: &gyrus::NodeRow| {
        let half = row
            .props
            .get("half_life")
            .and_then(Value::as_f64)
            .unwrap_or(30.0);
        gyrus::score::as_of_now(row.intensity, now_ms.saturating_sub(row.as_of), half)
    };
    strength(a)
        .total_cmp(&strength(b))
        .then(int(&a.props, "count").cmp(&int(&b.props, "count")))
}

/// The days a pattern lists, newest first.
#[must_use]
pub fn days(props: &Value) -> Vec<String> {
    props
        .get("days")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|d| d.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

/// A pattern's props after one more `occurrence` (`props`: as stored,
/// `None` for a new pattern). The caller has checked the occurrence is
/// new on its event ([`super::event::occur`]).
#[must_use]
pub fn occur(props: Option<&Value>, occurrence: &Occurrence<'_>) -> Value {
    let mut out = props
        .filter(|p| p.is_object())
        .cloned()
        .unwrap_or_else(|| Value::Object(Map::new()));
    let at = occurrence.at;
    add_evidence(&mut out, occurrence.evidence, at.ms);
    let fresh = props.is_none();
    out["event"] = json!(occurrence.kind);
    out["subject"] = json!(occurrence.subject);
    out["count"] = json!(int(&out, "count") + 1);
    let first = if fresh {
        at.ms
    } else {
        int(&out, "first_seen").min(at.ms)
    };
    let last = int(&out, "last_seen").max(at.ms);
    out["first_seen"] = json!(first);
    out["last_seen"] = json!(last);
    out["half_life"] = json!(occurrence.half_life);
    // Distinct days: a day it already happened on counts once. A day
    // older than every day listed (read very late) is taken as new.
    let mut listed = days(&out);
    let oldest = listed.last().cloned();
    let known = listed.contains(&at.day)
        || (listed.len() >= DAYS_KEPT && oldest.as_deref().is_some_and(|o| at.day.as_str() < o));
    if !known {
        out["distinct_days"] = json!(int(&out, "distinct_days") + 1);
        listed.push(at.day.clone());
        listed.sort_unstable_by(|a, b| b.cmp(a));
        listed.truncate(DAYS_KEPT);
    }
    out["days"] = json!(listed);
    let mut weekdays = counts(&out, "weekdays", 7);
    weekdays[usize::from(at.weekday.min(6))] += 1;
    out["weekdays"] = json!(weekdays);
    let mut hours = counts(&out, "hours", 24);
    hours[usize::from(at.hour.min(23))] += 1;
    out["hours"] = json!(hours);
    let mut tally = out
        .get("tally")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let mut newest = out
        .get("last")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    for (dim, value) in occurrence.qualities {
        let mut on = tally
            .get(dim)
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        let n = on.get(value).and_then(Value::as_i64).unwrap_or(0) + 1;
        on.insert(value.clone(), json!(n));
        tally.insert(dim.clone(), Value::Object(on));
        if at.ms >= last {
            newest.insert(dim.clone(), json!(value));
        }
    }
    out["tally"] = Value::Object(tally);
    out["last"] = Value::Object(newest);
    // What every occurrence had in common, so its sentence can name it
    // ("moved to Account “Home”" only when every switch went there).
    let mut same = out
        .get("same")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let values = occurrence
        .roles
        .iter()
        .map(|(r, k)| ((*r).to_owned(), k.clone()))
        .chain(occurrence.fields.iter().cloned())
        .chain(occurrence.qualities.iter().cloned());
    for (name, value) in values {
        let kept = match same.get(&name) {
            None if fresh => json!(value),
            Some(Value::String(was)) if *was == value => json!(value),
            _ => Value::Null,
        };
        same.insert(name, kept);
    }
    out["same"] = Value::Object(same);
    out
}

/// A part of the day, as a sentence says it.
const PARTS: [(&str, std::ops::Range<usize>); 4] = [
    ("morning", 5..12),
    ("afternoon", 12..17),
    ("evening", 17..22),
    ("night", 22..29),
];

/// The weekdays' names, Monday first.
pub const WEEKDAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// The fewest occurrences before a pattern has a usual day or time.
pub const SHAPE_MIN: i64 = 3;
/// The share of occurrences a day or part of the day needs to be "mostly".
pub const MOSTLY: f64 = 0.5;

/// The days a trend compares (the last ones against the ones before).
pub const TREND_DAYS: i64 = 14;

/// A pattern's shape (§8.2), all by code: how often a week, its usual
/// day and part of the day, its trend, its worst and last outcome.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shape {
    /// Occurrences per week over its span (at least a week).
    pub per_week: f64,
    /// The weekday most of it happens on, if one does.
    pub weekday: Option<&'static str>,
    /// The part of the day most of it happens in, if one does.
    pub part: Option<&'static str>,
    /// `more`, `same` or `fewer` (the trend dimension's words) days than
    /// the [`TREND_DAYS`] before, once there is enough to say.
    pub trend: Option<&'static str>,
    /// The worst outcome it had.
    pub worst: Option<String>,
    /// Its last outcome.
    pub last: Option<String>,
}

#[expect(clippy::cast_precision_loss, reason = "counts are small")]
fn share(n: i64, of: i64) -> f64 {
    if of <= 0 { 0.0 } else { n as f64 / of as f64 }
}

/// The index and count of the largest of `counts`.
fn top(counts: &[i64]) -> Option<(usize, i64)> {
    counts
        .iter()
        .copied()
        .enumerate()
        .max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0)))
}

/// `props`' shape as of `now_ms` on the user's clock `zone`.
#[must_use]
pub fn shape(props: &Value, now_ms: i64, zone: &jiff::tz::TimeZone) -> Shape {
    let count = int(props, "count");
    let first = int(props, "first_seen");
    #[expect(clippy::cast_precision_loss, reason = "days in ms fit an f64")]
    let weeks = ((now_ms.saturating_sub(first)) as f64 / (7.0 * DAY_MS as f64)).max(1.0);
    #[expect(clippy::cast_precision_loss, reason = "counts are small")]
    let per_week = count as f64 / weeks;
    let weekdays = counts(props, "weekdays", 7);
    let hours = counts(props, "hours", 24);
    let enough = count >= SHAPE_MIN;
    let weekday = top(&weekdays)
        .filter(|(_, n)| enough && share(*n, count) >= MOSTLY)
        .map(|(i, _)| WEEKDAYS[i]);
    let parts: Vec<i64> = PARTS
        .iter()
        .map(|(_, range)| range.clone().map(|h| hours[h % 24]).sum())
        .collect();
    let part = top(&parts)
        .filter(|(_, n)| enough && share(*n, count) >= MOSTLY)
        .map(|(i, _)| PARTS[i].0);
    let trend = trend(props, now_ms, zone);
    let outcome = OUTCOME;
    let worst = match pack::quality(outcome).map(|q| q.scale) {
        Some(Scale::Ordinal(words)) => words
            .iter()
            .find(|w| {
                props
                    .pointer(&format!("/tally/{outcome}/{w}"))
                    .and_then(Value::as_i64)
                    .unwrap_or(0)
                    > 0
            })
            .map(|w| (*w).to_owned()),
        _ => None,
    };
    let last = props
        .pointer(&format!("/last/{outcome}"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    Shape {
        per_week,
        weekday,
        part,
        trend,
        worst,
        last,
    }
}

/// The dimension a pattern's worst and last outcome are on.
const OUTCOME: &str = "outcome";

/// More or fewer days with it in the last [`TREND_DAYS`] than in the
/// ones before; `None` with fewer than [`SHAPE_MIN`] days in both.
fn trend(props: &Value, now_ms: i64, zone: &jiff::tz::TimeZone) -> Option<&'static str> {
    let today = jiff::Timestamp::from_millisecond(now_ms)
        .ok()?
        .to_zoned(zone.clone())
        .date();
    let mut recent = 0;
    let mut before = 0;
    for day in days(props) {
        let Ok(date) = day.parse::<jiff::civil::Date>() else {
            continue;
        };
        let ago = date
            .until(today)
            .map_or(i64::MAX, |s| i64::from(s.get_days()));
        if (0..TREND_DAYS).contains(&ago) {
            recent += 1;
        } else if (TREND_DAYS..2 * TREND_DAYS).contains(&ago) {
            before += 1;
        }
    }
    if recent + before < SHAPE_MIN {
        return None;
    }
    let words = match pack::quality(TREND).map(|q| q.scale) {
        Some(Scale::Ordinal(words)) if words.len() == 3 => words,
        _ => return None,
    };
    Some(match recent.cmp(&before) {
        std::cmp::Ordering::Less => words[0],
        std::cmp::Ordering::Equal => words[1],
        std::cmp::Ordering::Greater => words[2],
    })
}

/// The dimension a pattern's trend is on.
const TREND: &str = "trend";

impl Shape {
    /// As stored in a pattern's props.
    #[must_use]
    pub fn to_json(&self) -> Value {
        json!({
            "per_week": (self.per_week * 10.0).round() / 10.0,
            "weekday": self.weekday,
            "part": self.part,
            "trend": self.trend,
            "worst": self.worst,
            "last": self.last,
        })
    }

    /// "mostly Thursday afternoon", "mostly on Thursdays", "mostly in the
    /// afternoon"; `None` when it has no usual day or time.
    #[must_use]
    pub fn when_words(&self) -> Option<String> {
        match (self.weekday, self.part) {
            (Some(day), Some(part)) => Some(format!("mostly {day} {part}")),
            (Some(day), None) => Some(format!("mostly on {day}s")),
            (None, Some(part)) => Some(format!("mostly in the {part}")),
            (None, None) => None,
        }
    }
}

/// The pattern's subject (an entity key).
#[must_use]
pub fn subject(props: &Value) -> Option<&str> {
    text(props, "subject")
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

    use super::super::event::Moment;
    use super::*;

    /// Monday 2026-11-30, 00:00 UTC.
    const MON: i64 = 1_795_996_800_000;
    const DAY: i64 = 86_400_000;
    const HOUR: i64 = 3_600_000;

    fn replay(times: &[i64]) -> Value {
        let mut props: Option<Value> = None;
        for (n, at) in times.iter().enumerate() {
            let moment = Moment::of(*at, &jiff::tz::TimeZone::UTC).unwrap();
            let id = format!("notice:{n}");
            let quality = [("outcome".to_owned(), "bad".to_owned())];
            let o = Occurrence {
                kind: "limit_hit",
                subject: "account:acct-work",
                bucket: &moment.day,
                roles: &[],
                qualities: &quality,
                fields: &[],
                at: &moment,
                evidence: &id,
                half_life: 30.0,
            };
            props = Some(occur(props.as_ref(), &o));
        }
        props.unwrap()
    }

    /// A burst of 20 in one hour counts one day (§11.2).
    #[test]
    fn a_burst_counts_one_day() {
        let burst: Vec<i64> = (0..20).map(|m| MON + 9 * HOUR + m * 60_000).collect();
        let props = replay(&burst);
        assert_eq!(int(&props, "count"), 20);
        assert_eq!(int(&props, "distinct_days"), 1);
    }

    /// Most of it on Thursday afternoons: said so; a spread says nothing.
    #[test]
    fn the_shape_says_the_usual_day_and_time() {
        let thu = MON + 3 * DAY;
        let props = replay(&[
            thu + 14 * HOUR,
            thu + 7 * DAY + 15 * HOUR,
            thu + 14 * DAY + 13 * HOUR,
            MON + 9 * HOUR,
        ]);
        let shape = shape(&props, thu + 15 * DAY, &jiff::tz::TimeZone::UTC);
        assert_eq!(
            shape.when_words().as_deref(),
            Some("mostly Thursday afternoon")
        );
        assert_eq!(shape.worst.as_deref(), Some("bad"));
        assert_eq!(shape.last.as_deref(), Some("bad"));
        let spread = replay(&[
            MON + 8 * HOUR,
            MON + DAY + 14 * HOUR,
            MON + 2 * DAY + 19 * HOUR,
        ]);
        assert_eq!(shape_of(&spread).when_words(), None);
    }

    fn shape_of(props: &Value) -> Shape {
        shape(props, MON + 20 * DAY, &jiff::tz::TimeZone::UTC)
    }

    /// More days with it lately than the fortnight before: more often.
    #[test]
    fn the_trend_compares_the_last_fortnight_with_the_one_before() {
        let now = MON + 28 * DAY;
        let props = replay(&[
            MON + DAY,
            MON + 15 * DAY,
            MON + 17 * DAY,
            MON + 20 * DAY,
            MON + 24 * DAY,
        ]);
        assert_eq!(
            shape(&props, now, &jiff::tz::TimeZone::UTC).trend,
            Some("more")
        );
    }
}

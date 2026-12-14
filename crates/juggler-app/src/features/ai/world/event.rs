//! An Event node (Bot memory v2 §3, §7.4): something that happened, with
//! roles and a time (Davidson, Parsons; frame semantics). One node per
//! occurrence **bucket**: (event kind, subject, the kind's bucket, e.g. a
//! day on the user's clock). A repeat inside the bucket adds to its
//! `count`, moves `last` and adds its dated evidence; it never makes a
//! node.
//!
//! The props an event node keeps (read by code, not by SQL filters):
//!
//! | prop | what |
//! |---|---|
//! | `event` | the event kind (a registry row) |
//! | `subject` | the subject's canonical entity key |
//! | `bucket` | the span it covers (`2026-12-14`) |
//! | `count` | occurrences in the bucket |
//! | `at`, `last` | the first and the last, epoch ms |
//! | `roles` | role → entity key, for the roles the record named |
//! | `qualities` | dimension → value (the newest supersedes) |
//! | `fields` | the other values its sentence names |
//! | `evidence` | the newest [`EVIDENCE_KEPT`] `{id, at}`, newest first |
//! | `evidence_total` | every piece of evidence it was written from |
//! | `half_life` | the event kind's, days (gyrus fades it by this) |

use jiff::tz::TimeZone;
use serde_json::{Map, Value, json};

/// The dated evidence a memory lists (the rest is counted).
pub const EVIDENCE_KEPT: usize = 20;

/// When something happened, on the user's clock.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moment {
    /// Epoch ms.
    pub ms: i64,
    /// Its day (`2026-12-14`).
    pub day: String,
    /// Its hour, 0..24.
    pub hour: u8,
    /// Its weekday, Monday 0.
    pub weekday: u8,
}

impl Moment {
    /// `ms` on `zone`'s clock.
    #[must_use]
    pub fn of(ms: i64, zone: &TimeZone) -> Option<Self> {
        let at = jiff::Timestamp::from_millisecond(ms)
            .ok()?
            .to_zoned(zone.clone());
        Some(Self {
            ms,
            day: at.date().to_string(),
            hour: u8::try_from(at.hour()).ok()?,
            weekday: u8::try_from(at.weekday().to_monday_zero_offset()).ok()?,
        })
    }
}

/// One occurrence, as the write path resolved it.
#[derive(Clone, Copy, Debug)]
pub struct Occurrence<'a> {
    /// The event kind.
    pub kind: &'a str,
    /// The subject's entity key.
    pub subject: &'a str,
    /// Its bucket.
    pub bucket: &'a str,
    /// (role, entity key) for each role the world holds.
    pub roles: &'a [(&'static str, String)],
    /// (dimension, value) on it.
    pub qualities: &'a [(String, String)],
    /// (field, words) its sentence names.
    pub fields: &'a [(String, String)],
    /// When.
    pub at: &'a Moment,
    /// Its evidence id (`notice:12`).
    pub evidence: &'a str,
    /// The event kind's half-life, days.
    pub half_life: f64,
}

/// What one occurrence did to its event node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// A new node (the first in its bucket).
    Added,
    /// A repeat in the bucket.
    Counted,
}

fn object(props: Option<&Value>) -> Map<String, Value> {
    props
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default()
}

/// An integer prop.
#[must_use]
pub fn int(props: &Value, name: &str) -> i64 {
    props.get(name).and_then(Value::as_i64).unwrap_or(0)
}

/// A string prop.
#[must_use]
pub fn text<'a>(props: &'a Value, name: &str) -> Option<&'a str> {
    props.get(name).and_then(Value::as_str)
}

/// Adds `id` at `at` to `props`' dated evidence: the newest
/// [`EVIDENCE_KEPT`], newest first, and `evidence_total`; `false` (and
/// nothing changed) when `id` is listed already.
pub fn add_evidence(props: &mut Value, id: &str, at: i64) -> bool {
    if !props.is_object() {
        *props = Value::Object(Map::new());
    }
    let mut list: Vec<(String, i64)> = props
        .get("evidence")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|e| Some((e.get("id")?.as_str()?.to_owned(), e.get("at")?.as_i64()?)))
                .collect()
        })
        .unwrap_or_default();
    if list.iter().any(|(known, _)| known == id) {
        return false;
    }
    list.push((id.to_owned(), at));
    list.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    list.truncate(EVIDENCE_KEPT);
    let total = int(props, "evidence_total") + 1;
    props["evidence"] = Value::Array(
        list.into_iter()
            .map(|(id, at)| json!({ "id": id, "at": at }))
            .collect(),
    );
    props["evidence_total"] = json!(total);
    true
}

/// An event node's props after `occurrence` (`props`: as stored, `None`
/// for a new node), and what changed; `None` when the occurrence's
/// evidence is held already (the same record read again).
#[must_use]
pub fn occur(props: Option<&Value>, occurrence: &Occurrence<'_>) -> Option<(Value, Change)> {
    let mut out = Value::Object(object(props));
    if !add_evidence(&mut out, occurrence.evidence, occurrence.at.ms) {
        return None;
    }
    let change = if props.is_some() {
        Change::Counted
    } else {
        Change::Added
    };
    let at = occurrence.at.ms;
    let first = match change {
        Change::Added => at,
        Change::Counted => int(&out, "at").min(at),
    };
    let last = int(&out, "last").max(at);
    out["event"] = json!(occurrence.kind);
    out["subject"] = json!(occurrence.subject);
    out["bucket"] = json!(occurrence.bucket);
    out["count"] = json!(int(&out, "count") + 1);
    out["at"] = json!(first);
    out["last"] = json!(last);
    out["half_life"] = json!(occurrence.half_life);
    let mut roles = object(out.get("roles"));
    for (role, key) in occurrence.roles {
        roles.insert((*role).to_owned(), json!(key));
    }
    out["roles"] = Value::Object(roles);
    // A newer value supersedes on its dimension (the pattern keeps the
    // history), an older one read late never does.
    if at >= last {
        let mut qualities = object(out.get("qualities"));
        for (dim, value) in occurrence.qualities {
            qualities.insert(dim.clone(), json!(value));
        }
        out["qualities"] = Value::Object(qualities);
        let mut fields = object(out.get("fields"));
        for (name, words) in occurrence.fields {
            fields.insert(name.clone(), json!(words));
        }
        out["fields"] = Value::Object(fields);
    }
    Some((out, change))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

    use super::*;

    fn moment(ms: i64) -> Moment {
        Moment::of(ms, &TimeZone::UTC).unwrap()
    }

    fn occurrence<'a>(at: &'a Moment, evidence: &'a str) -> Occurrence<'a> {
        Occurrence {
            kind: "limit_hit",
            subject: "account:acct-work",
            bucket: "2026-12-14",
            roles: &[],
            qualities: &[],
            fields: &[],
            at,
            evidence,
            half_life: 30.0,
        }
    }

    /// 2026-12-14 09:00 UTC, a Monday.
    const MON_9: i64 = 1_797_238_800_000;
    const HOUR: i64 = 3_600_000;

    /// A repeat in the bucket counts on the node: its count, its last
    /// time and its dated evidence; the same record again changes nothing.
    #[test]
    fn a_repeat_counts_on_its_bucket_and_the_same_record_is_known() {
        let first = moment(MON_9);
        let (props, change) = occur(None, &occurrence(&first, "notice:1")).unwrap();
        assert_eq!(change, Change::Added);
        assert_eq!(first.weekday, 0);
        assert_eq!(first.hour, 9);
        let later = moment(MON_9 + 3 * HOUR);
        let (props, change) = occur(Some(&props), &occurrence(&later, "notice:2")).unwrap();
        assert_eq!(change, Change::Counted);
        assert_eq!(int(&props, "count"), 2);
        assert_eq!(
            (int(&props, "at"), int(&props, "last")),
            (MON_9, MON_9 + 3 * HOUR)
        );
        assert_eq!(int(&props, "evidence_total"), 2);
        assert_eq!(props["evidence"][0]["id"], "notice:2", "newest first");
        assert!(occur(Some(&props), &occurrence(&later, "notice:2")).is_none());
    }

    /// The dated evidence keeps the newest 20 and counts the rest.
    #[test]
    fn evidence_keeps_the_newest_and_counts_all() {
        let mut props = json!({});
        for n in 0..25 {
            assert!(add_evidence(
                &mut props,
                &format!("notice:{n}"),
                MON_9 + n * HOUR
            ));
        }
        assert_eq!(props["evidence"].as_array().unwrap().len(), EVIDENCE_KEPT);
        assert_eq!(int(&props, "evidence_total"), 25);
        assert_eq!(props["evidence"][0]["id"], "notice:24");
    }
}

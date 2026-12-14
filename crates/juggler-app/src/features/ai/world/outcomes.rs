//! What happened to the user's work, written as Events (Bot memory v2
//! §7, 0.5.10; it replaces 0.5.7's outcome folded into an entity). A
//! notice AI Juggler already keeps (the Needs you list and Earlier) is
//! one occurrence of the registry's event kind for it
//! ([`super::pack::event_for_notice`]): a limit hit, a session that
//! stopped with an error, a pull request merged. Each goes through the
//! write path ([`super::gate`]): one Event node per occurrence bucket and
//! its Pattern, with the count, the dates and the evidence; the entity
//! it happened to is linked, never scored.
//!
//! - **Read from the notices**, each once, by a cursor (app setting
//!   [`AFTER`]), [`PER_READ`] at a time until caught up, inside the idle
//!   upkeep (a question or the pass's write budget stops it).
//! - **Rules, no model call:** the event kinds, their roles and qualities
//!   are registry rows. A notice's roles are read from its target by the
//!   role's entity kind (`<kind>_id`), so a new role is a row, not Rust.
//! - **Every session alike**, however it was started: a session in the
//!   user's own app is named by its Account and conversation, as the
//!   world's rows name it.
//! - **Accounts land on the Account:** every key goes through the
//!   registry's alias-aware key function with the identity step's folder
//!   → Account map.
//! - **A subject the world doesn't hold yet waits** ([`WAITING`]): it is
//!   tried again each pass for up to [`WAIT_MS`], then dropped.

use gyrus::Batch;
use jiff::tz::TimeZone;
use juggler_core::storage::Notice;
use serde_json::{Map, Value};

use super::gate::{Candidate, Provenance, Refused, Stored, What, Writer, Written};
use super::pack::{self, Aliases};

/// Where the reader is (the last notice row read).
pub const AFTER: &str = "world.outcomes_after";
/// Notices read at a time (the upkeep reads on until caught up).
pub const PER_READ: usize = 500;
/// The notices whose subject the world didn't hold yet: `[[id, first
/// tried ms], …]`.
pub const WAITING: &str = "world.events_waiting";
/// How long a notice waits for its subject.
pub const WAIT_MS: i64 = 86_400_000;
/// The most notices waiting at once (the oldest go first).
pub const WAITING_MAX: usize = 200;

/// The occurrence a notice records, as a write-path candidate; `None`
/// for a notice that records none (a reminder, a digest, a sign-in).
#[must_use]
pub fn candidate(notice: &Notice) -> Option<Candidate> {
    let event = pack::event_for_notice(&notice.kind, &notice.key)?;
    let target = target_of(notice);
    let roles = event
        .roles
        .iter()
        .filter_map(|role| {
            let id = target
                .get(&format!("{}_id", role.kind))
                .and_then(Value::as_str)
                .filter(|id| !id.trim().is_empty())?;
            Some((role.name.to_owned(), id.to_owned()))
        })
        .collect();
    Some(Candidate {
        what: What::Event {
            kind: event.name.to_owned(),
            roles,
            qualities: Vec::new(),
            fields: Vec::new(),
        },
        at_ms: notice.created_at,
        provenance: Provenance::Notice {
            kind: notice.kind.clone(),
            key: notice.key.clone(),
            id: notice.id,
        },
    })
}

/// A notice's target, with the ids it implies filled in: its session (a
/// session in the user's own app is named by its Account and
/// conversation, as the world's rows name it) and its project (the
/// notice's own when its target has none).
fn target_of(notice: &Notice) -> Map<String, Value> {
    let mut target = serde_json::from_str::<Value>(&notice.data)
        .ok()
        .and_then(|data| data.get("target").cloned())
        .and_then(|t| t.as_object().cloned())
        .unwrap_or_default();
    let typed: crate::features::notifications::centre::NoticeTarget =
        serde_json::from_value(Value::Object(target.clone())).unwrap_or_default();
    if let Some(session) = crate::features::feed::page::session_of(&typed) {
        target
            .entry(SESSION_ID)
            .or_insert_with(|| Value::String(session));
    }
    if let Some(project) = &notice.project_id {
        target
            .entry(PROJECT_ID)
            .or_insert_with(|| Value::String(project.clone()));
    }
    target
}

/// A notice target's session and project fields.
const SESSION_ID: &str = "session_id";
/// See [`SESSION_ID`].
const PROJECT_ID: &str = "project_id";

/// What one read of notices did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Read {
    /// The last notice row read.
    pub last: Option<i64>,
    /// New event nodes.
    pub added: usize,
    /// Repeats counted on an existing one.
    pub counted: usize,
    /// Notices already held (read again).
    pub known: usize,
    /// Notices whose subject the world doesn't hold yet.
    pub waiting: Vec<i64>,
    /// Refused by the gate, by reason.
    pub refused: Vec<(Refused, usize)>,
}

/// The events `notices` record, written over what `stored` holds, every
/// entity keyed through `aliases`, on the user's clock `zone`: the batch
/// and what it did.
#[must_use]
pub fn batch(
    notices: &[Notice],
    stored: &dyn Stored,
    aliases: &dyn Aliases,
    zone: &TimeZone,
) -> (Batch, Read) {
    let mut writer = Writer::new(stored, aliases, zone);
    let mut read = Read {
        last: notices.last().map(|n| n.id),
        ..Read::default()
    };
    for notice in notices {
        let Some(candidate) = candidate(notice) else {
            continue;
        };
        match writer.write(&candidate) {
            Written::Added(_) => read.added += 1,
            Written::Counted(_) | Written::Superseded(_) => read.counted += 1,
            Written::Known(_) => read.known += 1,
            Written::Waiting => read.waiting.push(notice.id),
            Written::Refused(_) => {}
        }
    }
    read.refused = writer.refused.iter().map(|(r, n)| (*r, *n)).collect();
    (writer.finish(), read)
}

/// The waiting list as stored.
#[must_use]
pub fn waiting_of(stored: Option<&str>) -> Vec<(i64, i64)> {
    stored
        .and_then(|s| serde_json::from_str::<Vec<(i64, i64)>>(s).ok())
        .unwrap_or_default()
}

/// The waiting list after a pass: what still waits (with when it first
/// did), those newly waiting from `now_ms`, none older than [`WAIT_MS`],
/// at most [`WAITING_MAX`] (the newest kept).
#[must_use]
pub fn still_waiting(was: &[(i64, i64)], waiting: &[i64], now_ms: i64) -> Vec<(i64, i64)> {
    let mut out: Vec<(i64, i64)> = waiting
        .iter()
        .map(|id| {
            let since = was
                .iter()
                .find(|(w, _)| w == id)
                .map_or(now_ms, |(_, since)| *since);
            (*id, since)
        })
        .filter(|(_, since)| now_ms.saturating_sub(*since) < WAIT_MS)
        .collect();
    out.sort_unstable();
    out.dedup_by_key(|(id, _)| *id);
    let over = out.len().saturating_sub(WAITING_MAX);
    out.drain(..over);
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

    use std::collections::{HashMap, HashSet};

    use serde_json::json;

    use super::*;
    use crate::features::ai::world::event::int;
    use crate::features::ai::world::pack::{AliasMap, NoAliases};

    /// What a test's world holds: entity keys, and the props written.
    #[derive(Default)]
    pub(crate) struct Held {
        pub entities: HashSet<String>,
        pub props: HashMap<String, Value>,
    }

    impl Stored for Held {
        fn has(&self, key: &str) -> bool {
            self.entities.contains(key) || self.props.contains_key(key)
        }

        fn props(&self, key: &str) -> Option<Value> {
            self.props.get(key).cloned()
        }

        fn states_about(&self, _subject: &str) -> Vec<(String, Value)> {
            Vec::new()
        }
    }

    impl Held {
        fn with(keys: &[&str]) -> Self {
            Self {
                entities: keys.iter().map(|k| (*k).to_owned()).collect(),
                props: HashMap::new(),
            }
        }

        /// Takes a written batch in, as the store would.
        fn take(&mut self, batch: &Batch) {
            for op in &batch.ops {
                if let gyrus::Op::Upsert(node) = op {
                    self.props.insert(node.key.clone(), node.props.clone());
                }
            }
        }
    }

    /// 2026-12-01 00:00 UTC, a Tuesday.
    const DEC_1: i64 = 1_796_083_200_000;
    const DAY: i64 = 86_400_000;
    const HOUR: i64 = 3_600_000;

    fn notice(id: i64, kind: &str, key: &str, data: &str, at: i64) -> Notice {
        Notice {
            id,
            key: key.to_owned(),
            kind: kind.to_owned(),
            data: data.to_owned(),
            created_at: at,
            ..Notice::default()
        }
    }

    fn pattern(held: &Held, kind: &str, subject: &str) -> Value {
        held.props[&pack::pattern_key(kind, subject).unwrap()].clone()
    }

    /// The maintainer's example (§1, §11.2): Account “Work” hits its limit
    /// 7 times on 5 days. One Pattern with count 7, 5 distinct days and 7
    /// dated pieces of evidence; one Event per day, the day with two hits
    /// counting 2. No account node is scored.
    #[test]
    fn seven_limit_hits_on_five_days_are_one_pattern_with_its_dates() {
        let work = r#"{"target": {"account_id": "acct-work"}}"#;
        let times = [
            DEC_1 + 9 * HOUR,
            DEC_1 + 2 * DAY + 14 * HOUR,
            DEC_1 + 2 * DAY + 16 * HOUR,
            DEC_1 + 6 * DAY + 15 * HOUR,
            DEC_1 + 9 * DAY + 14 * HOUR,
            DEC_1 + 9 * DAY + 15 * HOUR,
            DEC_1 + 13 * DAY + 13 * HOUR,
        ];
        let notices: Vec<Notice> = times
            .iter()
            .enumerate()
            .map(|(n, at)| {
                let id = i64::try_from(n).unwrap() + 1;
                notice(id, "limit", &format!("limit:{id}"), work, *at)
            })
            .collect();
        let mut held = Held::with(&["account:acct-work"]);
        let (written, read) = batch(&notices, &held, &NoAliases, &TimeZone::UTC);
        assert_eq!((read.added, read.counted, read.last), (5, 2, Some(7)));
        assert!(
            !written.ops.iter().any(|op| matches!(
                op,
                gyrus::Op::Reinforce { key, .. } if key.starts_with("account:")
            )),
            "an entity is never scored"
        );
        held.take(&written);
        let p = pattern(&held, "limit_hit", "account:acct-work");
        assert_eq!(int(&p, "count"), 7);
        assert_eq!(int(&p, "distinct_days"), 5);
        assert_eq!(int(&p, "evidence_total"), 7);
        let dates: Vec<i64> = p["evidence"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["at"].as_i64().unwrap())
            .collect();
        let mut want = times.to_vec();
        want.reverse();
        assert_eq!(dates, want, "every date, newest first");
        assert_eq!(p["tally"]["outcome"]["bad"], 7);
        assert_eq!(int(&p, "first_seen"), times[0]);
        assert_eq!(int(&p, "last_seen"), times[6]);
        let day3 =
            pack::event_key("limit_hit", "account:acct-work", times[1], &TimeZone::UTC).unwrap();
        assert_eq!(int(&held.props[&day3], "count"), 2);
        let events = held
            .props
            .keys()
            .filter(|k| k.starts_with("event:"))
            .count();
        assert_eq!(events, 5);
        // The same notices read again change nothing.
        let (again, read) = batch(&notices, &held, &NoAliases, &TimeZone::UTC);
        assert_eq!((read.added, read.counted, read.known), (0, 0, 7));
        held.take(&again);
        assert_eq!(
            int(&pattern(&held, "limit_hit", "account:acct-work"), "count"),
            7
        );
        let line = super::super::outcome_reason::pattern_line(
            &pattern(&held, "limit_hit", "account:acct-work"),
            &|k| (k == "account:acct-work").then(|| "Account \u{201c}Work\u{201d}".to_owned()),
            DEC_1 + 14 * DAY,
            &TimeZone::UTC,
        )
        .unwrap();
        assert!(
            line.starts_with(
                "Account \u{201c}Work\u{201d} hit its usage limit 7 times on 5 days since 1 Dec"
            ),
            "{line}"
        );
    }

    /// NA1's night away (`docs/qa/scenarios/NA1-back-after-a-night-away.toml`):
    /// a CLI session ends, a Desktop conversation on Work ends, a Codex
    /// conversation ends, the shop's Codex session stops with an error,
    /// Personal's Desktop conversation hits its limit, and ten memory
    /// alerts and a digest arrive. Events and Patterns with the right
    /// counts, the Desktop and CLI sessions alike; the alerts and the
    /// digest record nothing. A second error on the shop session the same
    /// night counts on its day's event.
    #[test]
    fn na1_shaped_notices_become_events_and_patterns_with_their_counts() {
        let back = DEC_1 + 30 * HOUR;
        let min = 60_000;
        let conv = |account: &str, c: &str| crate::features::sessions::seen::source_key(account, c);
        let work_night = conv("acct-work", "app-work-night-2");
        let codex_night = conv("acct-chatgpt", "cx-night-0");
        let personal_night = conv("acct-personal", "app-personal-night-0");
        let mut notices = vec![
            notice(
                1,
                "finished",
                "finished:w2",
                r#"{"target": {"account_id": "acct-work", "conversation_id": "app-work-night-2"}}"#,
                back - 600 * min,
            ),
            notice(
                2,
                "finished",
                "finished:s-feed",
                r#"{"target": {"session_id": "s-feed", "project_id": "p-blog"}}"#,
                back - 540 * min,
            ),
            notice(
                3,
                "failed",
                "failed:s-tests:1",
                r#"{"target": {"session_id": "s-tests", "project_id": "p-shop"}}"#,
                back - 430 * min,
            ),
            notice(
                4,
                "limit",
                "limit:personal",
                r#"{"target": {"account_id": "acct-personal", "conversation_id": "app-personal-night-0"}}"#,
                back - 280 * min,
            ),
            notice(
                5,
                "finished",
                "finished:cx0",
                r#"{"target": {"account_id": "acct-chatgpt", "conversation_id": "cx-night-0"}}"#,
                back - 200 * min,
            ),
            notice(
                6,
                "digest",
                "digest:1",
                r#"{"target": {}}"#,
                back - 100 * min,
            ),
            notice(
                7,
                "failed",
                "failed:s-tests:2",
                r#"{"target": {"session_id": "s-tests", "project_id": "p-shop"}}"#,
                back - 420 * min,
            ),
        ];
        for n in 0..10 {
            notices.push(notice(
                10 + n,
                "machine",
                &format!("memory_pressure:{n}"),
                r#"{"target": {}}"#,
                back - (n + 1) * 60 * min,
            ));
        }
        let entities = [
            "account:acct-work".to_owned(),
            "account:acct-personal".to_owned(),
            "account:acct-chatgpt".to_owned(),
            "project:p-shop".to_owned(),
            "project:p-blog".to_owned(),
            "session:s-feed".to_owned(),
            "session:s-tests".to_owned(),
            pack::entity_key("session", &work_night).unwrap(),
            pack::entity_key("session", &codex_night).unwrap(),
            pack::entity_key("session", &personal_night).unwrap(),
        ];
        let mut held = Held::with(&entities.iter().map(String::as_str).collect::<Vec<_>>());
        let (written, read) = batch(&notices, &held, &NoAliases, &TimeZone::UTC);
        held.take(&written);
        assert_eq!((read.added, read.counted), (5, 1), "{read:?}");
        let failed = pattern(&held, "session_failed", "session:s-tests");
        assert_eq!(int(&failed, "count"), 2);
        assert_eq!(int(&failed, "distinct_days"), 1);
        assert_eq!(failed["same"]["project"], "project:p-shop");
        let limit = pattern(&held, "limit_hit", "account:acct-personal");
        assert_eq!(int(&limit, "count"), 1);
        assert_eq!(
            limit["same"]["session"],
            json!(pack::entity_key("session", &personal_night).unwrap())
        );
        for session in [
            pack::entity_key("session", &work_night).unwrap(),
            "session:s-feed".to_owned(),
            pack::entity_key("session", &codex_night).unwrap(),
        ] {
            let finished = pattern(&held, "session_finished", &session);
            assert_eq!(int(&finished, "count"), 1, "{session}");
            assert_eq!(finished["tally"]["outcome"]["good"], 1);
        }
        let patterns = held
            .props
            .keys()
            .filter(|k| k.starts_with("pattern:"))
            .count();
        assert_eq!(patterns, 5, "{:?}", held.props.keys().collect::<Vec<_>>());
        let events = held
            .props
            .keys()
            .filter(|k| k.starts_with("event:"))
            .count();
        assert_eq!(events, 5);
    }

    /// A notice that names an Account by one of its folders lands on the
    /// Account through the identity step's aliases; one whose subject the
    /// world doesn't hold yet waits.
    #[test]
    fn a_folder_lands_on_its_account_and_an_unknown_subject_waits() {
        let held = Held::with(&["account:acct-work"]);
        let notices = [
            notice(
                1,
                "limit",
                "limit:1",
                r#"{"target": {"account_id": "claude-work"}}"#,
                DEC_1,
            ),
            notice(
                2,
                "limit",
                "limit:2",
                r#"{"target": {"account_id": "acct-new"}}"#,
                DEC_1,
            ),
        ];
        let aliases = AliasMap::new().with("account", "claude-work", "acct-work");
        let (written, read) = batch(&notices, &held, &aliases, &TimeZone::UTC);
        assert_eq!(read.added, 1);
        assert_eq!(read.waiting, vec![2]);
        assert!(written.ops.iter().any(|op| matches!(
            op,
            gyrus::Op::Upsert(n) if n.key == pack::pattern_key("limit_hit", "account:acct-work").unwrap()
        )));
    }

    /// The waiting list keeps when each first waited, drops those past a
    /// day, and keeps the newest [`WAITING_MAX`].
    #[test]
    fn the_waiting_list_is_small_and_drops_after_a_day() {
        let was = vec![(1, DEC_1), (2, DEC_1 + DAY)];
        let now = DEC_1 + DAY + HOUR;
        assert_eq!(
            still_waiting(&was, &[1, 2, 3], now),
            vec![(2, DEC_1 + DAY), (3, now)]
        );
        let many: Vec<i64> = (0..300).collect();
        let kept = still_waiting(&[], &many, now);
        assert_eq!(kept.len(), WAITING_MAX);
        assert_eq!(kept[0].0, 100);
    }
}

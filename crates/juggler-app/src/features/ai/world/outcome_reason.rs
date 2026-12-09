//! Why the memory score keeps an entity, in plain and specific words
//! (0.5.7): the outcome behind it, how often or when, and the thing it
//! happened to, read from the notices the score was built from.
//! "Lab hit its limit 3 times this week", "A session on shop failed
//! yesterday", "A pull request on web merged on Wednesday". Successes have
//! the same shape as failures.
//!
//! - **One outcome:** the strongest of those behind the item now, each
//!   notice's strength faded by its age as the score fades it
//!   ([`gyrus::score::as_of_now`]).
//! - **Composed by code** from the outcome table's kinds; no model call.
//! - **Short:** at most [`MAX_CHARS`] characters; a long name is
//!   shortened, never the outcome or its count.

use jiff::civil::Date;
use jiff::tz::TimeZone;
use juggler_core::storage::Notice;

use super::outcomes::{ends, outcome};

/// The longest reason, in characters.
pub const MAX_CHARS: usize = 60;

/// The notice kinds the outcome table weighs (see [`outcome`]).
pub const KINDS: [&str; 8] = [
    "limit",
    "cap",
    "failed",
    "restarted",
    "stuck",
    "quota",
    "pr",
    "finished",
];

/// One outcome, as the words name it (`limit` and `cap` read alike).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Happened {
    Limit,
    Failed,
    Restarted,
    Stuck,
    Quota,
    Merged,
    Finished,
}

fn happened(notice: &Notice) -> Option<Happened> {
    outcome(&notice.kind, &notice.key)?;
    Some(match notice.kind.as_str() {
        "limit" | "cap" => Happened::Limit,
        "failed" => Happened::Failed,
        "restarted" => Happened::Restarted,
        "stuck" => Happened::Stuck,
        "quota" => Happened::Quota,
        "pr" => Happened::Merged,
        "finished" => Happened::Finished,
        _ => return None,
    })
}

/// What happened to `name` (a node of `node_kind`), the subject and verb
/// of the reason, for one time (`many` false) or several.
fn subject(what: Happened, node_kind: &str, name: &str, many: bool) -> String {
    let within = if node_kind == "account" { "in" } else { "on" };
    let sessions = if many { "Sessions" } else { "A session" };
    match (what, node_kind) {
        (Happened::Limit, "account") => format!("{name} hit its limit"),
        (Happened::Limit, "session") => format!("{name} hit a limit"),
        (Happened::Limit, _) => format!("Work on {name} hit a limit"),
        (Happened::Quota, "account") => format!("{name} ran low on room"),
        (Happened::Quota, _) => format!("The account for {name} ran low on room"),
        (Happened::Merged, "session") => format!("{name} got a pull request merged"),
        (Happened::Merged, "account") if many => format!("Pull requests from {name} merged"),
        (Happened::Merged, "account") => format!("A pull request from {name} merged"),
        (Happened::Merged, _) if many => format!("Pull requests on {name} merged"),
        (Happened::Merged, _) => format!("A pull request on {name} merged"),
        (other, "session") => format!("{name} {}", verb(other)),
        (other, _) => format!("{sessions} {within} {name} {}", verb(other)),
    }
}

fn verb(what: Happened) -> &'static str {
    match what {
        Happened::Failed => "failed",
        Happened::Restarted => "crashed and restarted",
        Happened::Stuck => "got stuck",
        Happened::Finished => "finished their work",
        Happened::Limit | Happened::Quota | Happened::Merged => "",
    }
}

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
    use jiff::civil::Weekday as W;
    match day {
        W::Monday => "Monday",
        W::Tuesday => "Tuesday",
        W::Wednesday => "Wednesday",
        W::Thursday => "Thursday",
        W::Friday => "Friday",
        W::Saturday => "Saturday",
        W::Sunday => "Sunday",
    }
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
fn day_month(day: Date, today: Date) -> String {
    if day.year() == today.year() {
        format!("{} {}", day.day(), month_short(day.month()))
    } else {
        format!("{} {} {}", day.day(), month_short(day.month()), day.year())
    }
}

/// When one outcome happened: "today", "yesterday", "on Friday" (this
/// past week), "on 20 Nov".
fn once_words(at: Date, today: Date) -> String {
    match days_between(at, today) {
        0 => "today".to_owned(),
        1 => "yesterday".to_owned(),
        2..=6 => format!("on {}", weekday(at.weekday())),
        _ => format!("on {}", day_month(at, today)),
    }
}

/// How often and since when: "3 times this week" (this calendar week,
/// from Monday), "3 times since Friday", "3 times since 20 Nov".
fn times_words(count: usize, first: Date, today: Date) -> String {
    let monday = today
        .checked_sub(jiff::Span::new().days(i64::from(today.weekday().to_monday_zero_offset())))
        .unwrap_or(today);
    if first >= monday {
        format!("{count} times this week")
    } else if days_between(first, today) <= 6 {
        format!("{count} times since {}", weekday(first.weekday()))
    } else {
        format!("{count} times since {}", day_month(first, today))
    }
}

/// `name` shortened to `chars` characters, with an ellipsis.
fn shortened(name: &str, chars: usize) -> String {
    if name.chars().count() <= chars {
        return name.to_owned();
    }
    let kept: String = name.chars().take(chars.saturating_sub(1)).collect();
    format!("{}\u{2026}", kept.trim_end())
}

/// Why `node_key` (a node of `node_kind`, named `name`) is kept, from the
/// outcome `notices` behind it; `None` when none of them lands on it.
/// Each notice's strength is faded by its age over `half_life_days`, the
/// node kind's, and the strongest outcome is the one named.
#[must_use]
pub fn reason(
    node_key: &str,
    node_kind: &str,
    name: &str,
    notices: &[Notice],
    now_ms: i64,
    half_life_days: f64,
    zone: &TimeZone,
) -> Option<String> {
    // (outcome, faded strength, count, first, last) per outcome.
    let mut seen: Vec<(Happened, f32, usize, i64, i64)> = Vec::new();
    for notice in notices {
        let Some(what) = happened(notice) else {
            continue;
        };
        let Some((_, x, _)) = ends(notice).into_iter().find(|(key, _, _)| key == node_key) else {
            continue;
        };
        let faded =
            gyrus::score::as_of_now(x, now_ms.saturating_sub(notice.created_at), half_life_days);
        let at = notice.created_at;
        match seen.iter_mut().find(|(w, ..)| *w == what) {
            Some(entry) => {
                entry.1 += faded;
                entry.2 += 1;
                entry.3 = entry.3.min(at);
                entry.4 = entry.4.max(at);
            }
            None => seen.push((what, faded, 1, at, at)),
        }
    }
    let (what, _, count, first, last) = seen
        .into_iter()
        .max_by(|a, b| a.1.total_cmp(&b.1).then(a.4.cmp(&b.4)))?;
    let today = date_of(now_ms, zone)?;
    let when = if count == 1 {
        once_words(date_of(last, zone)?, today)
    } else {
        times_words(count, date_of(first, zone)?, today)
    };
    let compose = |name: &str| format!("{} {when}", subject(what, node_kind, name, count > 1));
    let full = compose(name);
    let over = full.chars().count().saturating_sub(MAX_CHARS);
    if over == 0 {
        return Some(full);
    }
    let room = name.chars().count().saturating_sub(over).max(4);
    Some(compose(&shortened(name, room)))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

    use super::*;
    use juggler_core::storage::memory::world::entity_key;

    /// 2026-11-24 (a Tuesday), noon UTC.
    const NOW: i64 = 1_795_521_600_000;
    const DAY: i64 = 86_400_000;

    fn notice(id: i64, kind: &str, key: &str, target: &str, days_ago: i64) -> Notice {
        Notice {
            id,
            key: key.to_owned(),
            kind: kind.to_owned(),
            data: format!(r#"{{"target": {target}}}"#),
            created_at: NOW - days_ago * DAY,
            ..Notice::default()
        }
    }

    fn of(key: &str, kind: &str, name: &str, notices: &[Notice]) -> String {
        reason(key, kind, name, notices, NOW, 90.0, &TimeZone::UTC).unwrap()
    }

    /// Each reason names the outcome, how often or when, and the node.
    #[test]
    fn a_reason_names_the_outcome_the_count_or_time_and_the_node() {
        let lab = r#"{"account_id": "acct-lab"}"#;
        let limits = [
            notice(1, "limit", "limit:1", lab, 0),
            notice(2, "limit", "limit:2", lab, 1),
            notice(3, "limit", "limit:3", lab, 1),
        ];
        assert_eq!(
            of(
                &entity_key("account", "acct-lab"),
                "account",
                "Lab",
                &limits
            ),
            "Lab hit its limit 3 times this week"
        );
        let shop = r#"{"session_id": "s-1", "project_id": "p-shop"}"#;
        let failed = [notice(4, "failed", "failed:s-1", shop, 1)];
        assert_eq!(
            of(&entity_key("project", "p-shop"), "project", "shop", &failed),
            "A session on shop failed yesterday"
        );
        assert_eq!(
            of(
                &entity_key("session", "s-1"),
                "session",
                "checkout",
                &failed
            ),
            "checkout failed yesterday"
        );
        // A success has the same shape.
        let merged = [notice(
            5,
            "pr",
            "pr:gh/web#4:merged",
            r#"{"project_id": "p-web"}"#,
            6,
        )];
        assert_eq!(
            of(&entity_key("project", "p-web"), "project", "web", &merged),
            "A pull request on web merged on Wednesday"
        );
        let older = [
            notice(6, "failed", "failed:a", shop, 20),
            notice(7, "failed", "failed:b", shop, 9),
        ];
        assert_eq!(
            of(&entity_key("project", "p-shop"), "project", "shop", &older),
            "Sessions on shop failed 2 times since 4 Nov"
        );
    }

    /// The strongest outcome now is named: a limit outweighs two finishes,
    /// an old failure fades below a recent merge.
    #[test]
    fn the_strongest_outcome_now_is_the_one_named() {
        let lab = r#"{"account_id": "acct-lab", "project_id": "p-web"}"#;
        let notices = [
            notice(1, "finished", "f:1", lab, 0),
            notice(2, "finished", "f:2", lab, 0),
            notice(3, "limit", "limit:1", lab, 2),
            notice(4, "digest", "d:1", lab, 0),
        ];
        assert_eq!(
            of(
                &entity_key("account", "acct-lab"),
                "account",
                "Lab",
                &notices
            ),
            "Lab hit its limit on Sunday"
        );
        let web = r#"{"project_id": "p-web"}"#;
        let faded = [
            notice(5, "failed", "failed:x", web, 400),
            notice(6, "pr", "pr:gh/web#9:merged", web, 0),
        ];
        assert_eq!(
            of(&entity_key("project", "p-web"), "project", "web", &faded),
            "A pull request on web merged today"
        );
    }

    /// Nothing behind the node: no reason. A long name is shortened; the
    /// outcome and its count never are.
    #[test]
    fn short_and_only_from_what_landed_on_the_node() {
        let other = [notice(
            1,
            "failed",
            "failed:s",
            r#"{"account_id": "acct-b"}"#,
            0,
        )];
        assert_eq!(
            reason(
                &entity_key("account", "acct-a"),
                "account",
                "A",
                &other,
                NOW,
                90.0,
                &TimeZone::UTC
            ),
            None
        );
        let long = "a very long project name that goes on and on and on";
        let shop = r#"{"project_id": "p-long"}"#;
        let failed = [
            notice(2, "failed", "failed:1", shop, 0),
            notice(3, "failed", "failed:2", shop, 1),
        ];
        let words = of(&entity_key("project", "p-long"), "project", long, &failed);
        assert!(words.chars().count() <= MAX_CHARS, "{words}");
        assert!(words.ends_with("failed 2 times this week"), "{words}");
        assert!(words.contains('\u{2026}'), "{words}");
    }
}

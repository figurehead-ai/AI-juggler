//! What a session needs of the user, worked out in one place for every
//! session alike: one in AI Juggler's terminal and one in another app,
//! Desktop or CLI. Its row carries the result (`need`); Needs you (and so
//! the bell and the one count), the rail, History, the Floor and Bot read
//! it, and none works a need out itself.
//!
//! The kinds: `asks`, `stuck`, `limit`, `resume` (its limit has reset:
//! room again), `failed`, `review`. Needs you is for sessions that are
//! open and wait on the user:
//!
//! - A session that closed at its limit waits on no one: it is no need,
//!   before or after the reset. Its row and History say it stopped at its
//!   limit, and after the reset that it can go on. A session in another
//!   app is a need only while it's open.
//! - One that stopped with an error is `failed`: it broke during the
//!   user's work, and nobody knows unless it's said. Not while the crash
//!   restarter is still trying, or once it went on in the session that
//!   replaced it; once the restarter gives up, it is.
//! - `review`, `resume` and `failed` end once the user has looked at the
//!   session since the need began (its last activity, its reset, its
//!   failure). Their seen marks are capped ([`MARKS_KEPT`]), but a mark
//!   that still holds a need back is never let go ([`trim_marks`]).
//! - A need at level 0 (D-117: a session parked until its reset) is no
//!   need.

use std::collections::{HashMap, HashSet};

use crate::features::conversations::dto::ConversationInfo;
use crate::features::notifications::centre;
use crate::features::sessions::dto::{InstanceInfo, NeedsAttention};
use crate::state::AppState;

/// The seen marks (AJ-E2107), as the window keeps them: when the user last
/// looked at each session, by its key ([`session_key`],
/// [`conversation_key`]).
pub const SEEN_KEY: &str = "conversation_seen";

/// It asks the user something.
pub const ASKS: &str = "asks";
/// The no-output rule's guess: its turn runs and nothing moves.
pub const STUCK: &str = "stuck";
/// Open at its usage limit, the reset still ahead (or not known).
pub const LIMIT: &str = "limit";
/// Open at its usage limit, and the reset has passed: room again.
pub const RESUME: &str = "resume";
/// It stopped with an error.
pub const FAILED: &str = "failed";
/// It finished something the user hasn't looked at.
pub const REVIEW: &str = "review";

/// Every kind, as the rows carry it.
pub const KINDS: [&str; 6] = [ASKS, STUCK, LIMIT, RESUME, FAILED, REVIEW];

/// `word` as one of [`KINDS`]; `None` for anything else.
#[must_use]
pub fn kind(word: &str) -> Option<&'static str> {
    KINDS.into_iter().find(|kind| *kind == word)
}

/// Whether a need of `kind` is worked out by AI Juggler rather than
/// reported by the session's tool or process (H36): `stuck`, the
/// no-output rule's guess. Every view then says "Probably stuck".
#[must_use]
pub fn worked_out(kind: &str) -> bool {
    kind == STUCK
}

/// Whether the user has looked at the session (`looked_ms`, the latest of
/// AI Juggler's seen mark and the app's own last view) since `since_ms`:
/// a `review` or `resume` need is over then.
#[must_use]
pub fn looked_since(looked_ms: Option<i64>, since_ms: i64) -> bool {
    looked_ms.is_some_and(|at| at >= since_ms)
}

/// The key the rail and Needs you mark a session's row by: `s:<id>` for
/// one in AI Juggler's terminal.
#[must_use]
pub fn session_key(id: &str) -> String {
    format!("s:{id}")
}

/// The key of a session in another app's row: `c:<account>/<id>`.
#[must_use]
pub fn conversation_key(account: &str, id: &str) -> String {
    format!("c:{account}/{id}")
}

/// The need of a session in AI Juggler's terminal. `looked_ms`: when the
/// user last looked at it (its seen mark); `restarting`: the crash
/// restarter is trying it again now (`sessions::restart::restarting`).
///
/// Its attention, else a status that is one. The tool's own word wins on
/// an ask (the rc29 walk: an answered ask stayed "Asks you" while its tool
/// said Idle). At its limit while open; room again while open
/// (`limits::ROOM_RULE`), until looked at since its reset. One that ended
/// at its limit (`limits::EXIT_RULE`), before or after the reset
/// (`limits::RESET_RULE`), is closed: no need. A failure until looked at
/// since, never while it's being restarted or went on in its successor.
#[must_use]
pub fn of_session(
    row: &InstanceInfo,
    looked_ms: Option<i64>,
    restarting: bool,
) -> Option<&'static str> {
    use crate::features::sessions::limits;
    let exact = row
        .runtime
        .as_ref()
        .and_then(|runtime| runtime.state.as_deref());
    let calm = exact.is_some_and(|state| state != "asks_you" && state != "ended");
    let reason = row.attention.as_ref();
    let rule = reason.map(|reason| reason.rule.as_str());
    let attention = row.needs_attention.or(match row.status.as_str() {
        "waiting_user" => Some(NeedsAttention::WaitingUser),
        "stuck" => Some(NeedsAttention::Stuck),
        "quota_blocked" => Some(NeedsAttention::QuotaBlocked),
        "failed" => Some(NeedsAttention::Failed),
        _ => None,
    })?;
    let kind = match attention {
        NeedsAttention::WaitingUser if calm => return None,
        NeedsAttention::WaitingUser => ASKS,
        NeedsAttention::Stuck => STUCK,
        // Ended at its limit (the exit classifier's mark), or ended there
        // and its limit reset since: closed, so waiting on no one.
        NeedsAttention::QuotaBlocked | NeedsAttention::LimitReset
            if matches!(rule, Some(limits::EXIT_RULE | limits::RESET_RULE)) =>
        {
            return None;
        }
        NeedsAttention::QuotaBlocked => LIMIT,
        NeedsAttention::LimitReset if looked_since(looked_ms, since_of(row)) => return None,
        NeedsAttention::LimitReset => RESUME,
        // The restarter's try, or the session it went on in, is the news.
        NeedsAttention::Failed if restarting || row.went_on_in.is_some() => return None,
        NeedsAttention::Failed if looked_since(looked_ms, since_of(row)) => return None,
        NeedsAttention::Failed => FAILED,
    };
    let facts = centre::LevelFacts {
        parked: row.parked.is_some(),
        ..centre::LevelFacts::default()
    };
    (centre::attention_level(kind, facts) > 0).then_some(kind)
}

/// When a session's need began: its attention's start (its reset, the
/// restarter giving up), else its last activity, else its start.
fn since_of(row: &InstanceInfo) -> i64 {
    row.attention
        .as_ref()
        .map(|reason| reason.since_ms)
        .or(row.last_activity_ms)
        .unwrap_or(row.started_at_ms)
}

/// The need of a session in another app. `stuck`: the no-output rule's
/// verdict on it (`sessions::attention::conversation_stuck`); `looked_ms`:
/// AI Juggler's seen mark on its row; `now_ms`: now.
///
/// Open only: closed, it waits on no one (its row says why it stopped).
/// A session AI Juggler runs on the conversation is its own row.
#[must_use]
pub fn of_conversation(
    c: &ConversationInfo,
    stuck: bool,
    looked_ms: Option<i64>,
    now_ms: i64,
) -> Option<&'static str> {
    if !c.live || c.session_id.is_some() {
        return None;
    }
    let looked = looked_ms.max(c.viewed_ms);
    match c.state.as_deref() {
        Some("asks_you") => return Some(ASKS),
        _ if stuck => return Some(STUCK),
        Some("working") => return None,
        _ => {}
    }
    if let Some(paused) = &c.paused {
        return match paused.resets_at_ms {
            Some(reset) if reset <= now_ms => (!looked_since(looked, reset)).then_some(RESUME),
            _ => Some(LIMIT),
        };
    }
    let last = c.last_activity_ms.unwrap_or(0);
    (c.state.as_deref() == Some("done_review") && last > 0 && !looked_since(looked, last))
        .then_some(REVIEW)
}

/// The seen marks, epoch ms by key; none when they can't be read (a need
/// then shows until it's looked at again: never hidden by a failed read).
#[must_use]
pub fn seen_marks(storage: &juggler_core::storage::Storage) -> HashMap<String, i64> {
    storage
        .app_settings()
        .get(SEEN_KEY)
        .ok()
        .flatten()
        .and_then(|raw| serde_json::from_str::<HashMap<String, serde_json::Number>>(&raw).ok())
        // Epoch ms, whole numbers as the window writes them; any other
        // mark reads as none (its need shows until looked at again).
        .map(|marks| {
            marks
                .into_iter()
                .filter_map(|(key, at)| Some((key, at.as_i64()?)))
                .collect()
        })
        .unwrap_or_default()
}

/// The most seen marks kept, the newest, besides those that still hold a
/// need back ([`trim_marks`]).
pub const MARKS_KEPT: usize = 300;

/// Lets the oldest of the seen `marks` go past [`MARKS_KEPT`], but never
/// one in `held` (a look that still holds a session's need back: a
/// failure, room again, finished work reviewed), nor one on a session of
/// AI Juggler's that stopped with an error, whose failure would be news
/// again on its row wherever it shows. The setting is written only when a
/// mark goes; the window adds its marks to what's stored
/// (`ui/src/lib/seen.ts`), so one let go stays gone.
pub fn trim_marks<M: std::hash::BuildHasher, S: std::hash::BuildHasher>(
    storage: &juggler_core::storage::Storage,
    marks: &HashMap<String, i64, M>,
    held: &HashSet<String, S>,
) {
    if marks.len() <= MARKS_KEPT {
        return;
    }
    let mut newest: Vec<(&String, &i64)> = marks.iter().collect();
    newest.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
    let failed = |key: &str| {
        key.strip_prefix("s:").is_some_and(|id| {
            storage
                .sessions()
                .get(&juggler_core::model::SessionId::new(id))
                .is_ok_and(|record| record.status == juggler_core::model::SessionStatus::Failed)
        })
    };
    let kept: HashMap<&String, &i64> = newest
        .into_iter()
        .enumerate()
        .filter(|(at, (key, _))| *at < MARKS_KEPT || held.contains(*key) || failed(key.as_str()))
        .map(|(_, mark)| mark)
        .collect();
    if kept.len() < marks.len()
        && let Ok(raw) = serde_json::to_string(&kept)
    {
        let _ = storage.app_settings().set(SEEN_KEY, &raw);
    }
}

/// Each of `rows` with its need on it, as the window gets them
/// (`restarting`: the sessions the crash restarter is trying again).
pub fn stamp_sessions<S: std::hash::BuildHasher, R: std::hash::BuildHasher>(
    rows: &mut [InstanceInfo],
    seen: &HashMap<String, i64, S>,
    restarting: &std::collections::HashSet<String, R>,
) {
    for row in rows {
        let looked = seen.get(&session_key(&row.id)).copied();
        row.need = of_session(row, looked, restarting.contains(&row.id)).map(str::to_owned);
    }
}

/// Each of `rows` with its need on it, as the window gets them: the
/// no-output rule's verdicts and the seen marks read now. Takes the storage
/// lock for a moment; the caller holds none. Verdicts that can't be read
/// stamp no stuck here; Needs you, whose list the rail marks its rows by,
/// keeps what it last knew then (`notifications::needs::read_sources`).
pub fn stamp_conversations(state: &AppState, rows: &mut [ConversationInfo], now_ms: i64) {
    let seen = state
        .storage
        .lock()
        .map(|storage| seen_marks(&storage))
        .unwrap_or_default();
    let verdicts = super::attention::stuck_verdicts(state).unwrap_or_default();
    for row in rows {
        let stuck = verdicts.contains(&super::seen::key_of(row));
        let looked = seen
            .get(&conversation_key(&row.account_id, &row.id))
            .copied();
        row.need = of_conversation(row, stuck, looked, now_ms).map(str::to_owned);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::sessions::limits;
    use juggler_core::model::{AttentionReason, SessionStatus};

    /// A stored session in `status` marked `rule` since `since_ms`, as the
    /// read model makes its row.
    fn row(status: SessionStatus, rule: Option<&str>, since_ms: i64) -> InstanceInfo {
        let dir = tempfile::tempdir().unwrap();
        let storage = juggler_core::storage::Storage::open_in_memory().unwrap();
        crate::test_support::main_on_work(&storage, dir.path());
        let mut record = crate::test_support::instance("s", "rec", status, dir.path().join("work"));
        record.attention = rule.map(|rule| AttentionReason {
            rule: rule.to_owned(),
            inputs: vec![],
            since_ms,
        });
        storage.sessions().insert(&record).unwrap();
        crate::features::sessions::read_model::session_infos_snapshot(&storage)
            .unwrap()
            .remove(0)
    }

    /// The rc29 walk: an answered ask's "Asks you" stayed in Needs you
    /// about 1.5 min while the session's row read Idle (its tool's own
    /// word). What the tool says now wins: it asks only while it says it
    /// asks.
    #[test]
    fn a_session_its_tool_calls_idle_asks_nothing() {
        let says = |state: Option<&str>| {
            let mut asks = row(SessionStatus::WaitingUser, None, 0);
            asks.runtime = state.map(|state| crate::features::runtime::dto::RuntimeInfo {
                state: Some(state.to_owned()),
                ..crate::features::runtime::dto::RuntimeInfo::default()
            });
            of_session(&asks, None, false)
        };
        assert_eq!(says(Some("idle")), None);
        assert_eq!(says(Some("working")), None);
        assert_eq!(says(Some("asks_you")), Some(ASKS));
        // No word of its own (a terminal without hooks): its stored state.
        assert_eq!(says(None), Some(ASKS));
        // Other needs stand whatever it says.
        let mut limit = row(SessionStatus::QuotaBlocked, Some(limits::RULE), 0);
        limit.runtime = Some(crate::features::runtime::dto::RuntimeInfo {
            state: Some("idle".to_owned()),
            ..crate::features::runtime::dto::RuntimeInfo::default()
        });
        assert_eq!(of_session(&limit, None, false), Some(LIMIT));
    }

    /// At its limit and room again only while open; closed at its limit,
    /// before its reset or after, no need; room again ends once looked at
    /// since the reset.
    #[test]
    fn a_limit_needs_you_only_while_open() {
        let open = row(SessionStatus::QuotaBlocked, Some(limits::RULE), 1_000);
        assert_eq!(of_session(&open, None, false), Some(LIMIT));
        let room = row(SessionStatus::Running, Some(limits::ROOM_RULE), 5_000);
        assert_eq!(of_session(&room, None, false), Some(RESUME));
        assert_eq!(of_session(&room, Some(4_999), false), Some(RESUME));
        assert_eq!(
            of_session(&room, Some(5_000), false),
            None,
            "looked at since"
        );
        for rule in [limits::EXIT_RULE, limits::RESET_RULE] {
            let closed = row(SessionStatus::QuotaBlocked, Some(rule), 1_000);
            assert_eq!(of_session(&closed, None, false), None, "{rule}");
        }
    }

    /// A session that stopped with an error needs the user: it broke
    /// during their work. Not while the crash restarter tries it again,
    /// nor once it went on in the session that replaced it; and only
    /// until the user has looked at it since it failed.
    #[test]
    fn a_failure_needs_you_until_looked_at_never_while_it_restarts() {
        let mut failed = row(SessionStatus::Failed, Some("restart_gave_up"), 7_000);
        assert_eq!(of_session(&failed, None, false), Some(FAILED), "shown");
        assert_eq!(of_session(&failed, Some(6_999), false), Some(FAILED));
        assert_eq!(
            of_session(&failed, Some(7_000), false),
            None,
            "looked at since"
        );
        assert_eq!(of_session(&failed, None, true), None, "being restarted");
        failed.went_on_in = Some("s-next".to_owned());
        assert_eq!(
            of_session(&failed, None, false),
            None,
            "went on in its successor"
        );
        // No attention record: since its last activity.
        let mut plain = row(SessionStatus::Failed, None, 0);
        plain.last_activity_ms = Some(3_000);
        assert_eq!(of_session(&plain, Some(2_999), false), Some(FAILED));
        assert_eq!(of_session(&plain, Some(3_000), false), None);
    }

    /// A look at the very moment of the last activity counts as having
    /// seen it, as the rail's `looked < last` has always read it.
    #[test]
    fn a_look_at_the_last_activity_has_seen_it() {
        let mut c = crate::test_support::conversation("c-1");
        c.live = true;
        c.state = Some("done_review".to_owned());
        c.last_activity_ms = Some(1_000);
        assert_eq!(of_conversation(&c, false, None, 2_000), Some(REVIEW));
        assert_eq!(of_conversation(&c, false, Some(999), 2_000), Some(REVIEW));
        assert_eq!(of_conversation(&c, false, Some(1_000), 2_000), None);
        c.live = false;
        assert_eq!(of_conversation(&c, false, None, 2_000), None, "closed");
    }

    /// The need `table`'s list gives for `facts`: its first case whose
    /// facts all hold.
    fn by_table(list: &serde_json::Value, facts: &serde_json::Value) -> Option<String> {
        list.as_array()
            .unwrap()
            .iter()
            .find(|case| {
                case.as_object()
                    .unwrap()
                    .iter()
                    .filter(|(key, _)| key.as_str() != "need")
                    .all(|(key, value)| &facts[key.as_str()] == value)
            })
            .and_then(|case| case["need"].as_str().map(str::to_owned))
    }

    /// The one table the window reads needs from
    /// (`ui/src/lib/fixtures/session-needs.json`: the design preview's
    /// stand-in backend and the tests' rows) is this rule's, over every
    /// combination of the facts it reads.
    #[test]
    fn the_windows_table_is_this_rule() {
        use serde_json::json;
        let table: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../../ui/src/lib/fixtures/session-needs.json"
        ))
        .unwrap();
        let base = row(SessionStatus::Running, None, 0);
        let attentions = [
            None,
            Some(NeedsAttention::WaitingUser),
            Some(NeedsAttention::Stuck),
            Some(NeedsAttention::QuotaBlocked),
            Some(NeedsAttention::LimitReset),
            Some(NeedsAttention::Failed),
        ];
        let word = |attention: Option<NeedsAttention>| {
            attention.map(|attention| serde_json::to_value(attention).unwrap())
        };
        // Every combination of four yes-or-no facts.
        let four = |bits: u8| (bits & 1 != 0, bits & 2 != 0, bits & 4 != 0, bits & 8 != 0);
        for attention in attentions {
            for (closed, calm, parked, looked, restarting) in (0..32_u8)
                .map(|bits| (bits >= 16, four(bits % 16)))
                .map(|(restarting, (a, b, c, d))| (a, b, c, d, restarting))
            {
                let mut r = base.clone();
                r.needs_attention = attention;
                let rule = match (closed, attention) {
                    (true, Some(NeedsAttention::LimitReset)) => limits::RESET_RULE,
                    (true, _) => limits::EXIT_RULE,
                    (false, _) => limits::ROOM_RULE,
                };
                r.attention = Some(crate::features::sessions::dto::AttentionInfo {
                    rule: rule.to_owned(),
                    inputs: vec![],
                    since_ms: 1_000,
                });
                r.runtime = calm.then(|| crate::features::runtime::dto::RuntimeInfo {
                    state: Some("idle".to_owned()),
                    ..crate::features::runtime::dto::RuntimeInfo::default()
                });
                r.parked = parked.then(|| "estimated".to_owned());
                let facts = json!({
                    "attention": word(attention), "closed": closed, "calm": calm,
                    "parked": parked, "looked": looked, "restarting": restarting,
                });
                assert_eq!(
                    of_session(&r, looked.then_some(1_000), restarting).map(str::to_owned),
                    by_table(&table["sessions"], &facts),
                    "{facts}"
                );
            }
        }
        let states = [
            None,
            Some("working"),
            Some("idle"),
            Some("asks_you"),
            Some("done_review"),
        ];
        for state in states {
            for paused in ["none", "ahead", "passed"] {
                for (live, run, stuck, looked) in (0..16_u8).map(four) {
                    let mut c = crate::test_support::conversation("c");
                    c.live = live;
                    c.session_id = run.then(|| "s".to_owned());
                    c.state = state.map(str::to_owned);
                    c.last_activity_ms = Some(1_000);
                    c.viewed_ms = None;
                    let resets = match paused {
                        "ahead" => Some(9_000),
                        "passed" => Some(2_000),
                        _ => None,
                    };
                    c.paused = resets.map(|reset| super::super::paused::PausedInfo {
                        resets_at_ms: Some(reset),
                        ..super::super::paused::PausedInfo::default()
                    });
                    let since = if paused == "passed" { 2_000 } else { 1_000 };
                    let facts = json!({
                        "live": live, "run": run, "state": state, "stuck": stuck,
                        "paused": paused, "looked": looked,
                    });
                    assert_eq!(
                        of_conversation(&c, stuck, looked.then_some(since), 5_000)
                            .map(str::to_owned),
                        by_table(&table["conversations"], &facts),
                        "{facts}"
                    );
                }
            }
        }
    }

    #[test]
    fn every_kind_reads_back() {
        for word in KINDS {
            assert_eq!(kind(word), Some(word));
        }
        assert_eq!(kind("signin"), None);
    }
}

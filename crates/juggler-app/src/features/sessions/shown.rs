//! 0.5.11 (the maintainer's ruling: one definition in Rust, used by every
//! screen and by Bot): which sessions the rail and Home list, and which of
//! them are open. Each row the window gets carries the answer
//! (`InstanceInfo::unlisted` and `open`, `ConversationInfo::unlisted` and
//! `open`), so the window never works it out again; Bot, the menu bar's
//! Open now and Needs you call these same functions.
//!
//! Every session is treated alike, however it was started: the only split
//! is the kind of row (a stored session, or one the conversation index
//! holds), each with the facts its own reader has.

use std::collections::HashSet;
use std::sync::Arc;

use crate::features::conversations::dto::ConversationInfo;
use crate::features::sessions::dto::InstanceInfo;
use crate::state::AppState;

/// Why the rail doesn't list an archived session.
pub const ARCHIVED: &str = "archived; History keeps it";
/// Why the rail doesn't list a session of a forgotten project.
pub const PROJECT_FORGOTTEN: &str = "its project is forgotten; History keeps it";
/// Why the rail and Home don't list a session in an app the user turned
/// off in Settings › Desktop apps.
pub const APP_TURNED_OFF: &str = "its app's sessions are turned off in Settings";

/// The projects forgotten now, by id: forgotten, and not worked in since
/// (`manage::is_forgotten`, the Projects screen's rule).
#[must_use]
pub fn forgotten_projects(storage: &juggler_core::storage::Storage) -> HashSet<String> {
    storage
        .projects()
        .list()
        .unwrap_or_default()
        .into_iter()
        .filter(crate::manage::is_forgotten)
        .map(|project| project.id.to_string())
        .collect()
}

/// Why the rail and Home don't list a stored session (`None`: they do):
/// it's archived, or its project is forgotten (`forgotten`,
/// [`forgotten_projects`]). History keeps both; Bot still finds it by its
/// name or its time, never in a count or whole list.
#[must_use]
pub fn session_unlisted<S: std::hash::BuildHasher>(
    row: &InstanceInfo,
    forgotten: &HashSet<String, S>,
) -> Option<&'static str> {
    if row.lifecycle.as_deref() == Some("archived") {
        return Some(ARCHIVED);
    }
    row.project_id
        .as_ref()
        .filter(|id| forgotten.contains(*id))
        .map(|_| PROJECT_FORGOTTEN)
}

/// Why the rail and Home don't list a conversation-index session (`None`:
/// they do): the app it is open in (its first place) is turned off in
/// Settings › Desktop apps (`hidden_apps`,
/// `crate::features::notifications::needs::hidden_apps`).
#[must_use]
pub fn conversation_unlisted<S: std::hash::BuildHasher>(
    row: &ConversationInfo,
    hidden_apps: &HashSet<String, S>,
) -> Option<&'static str> {
    row.places
        .first()
        .and_then(|place| place.app_id.as_ref())
        .is_some_and(|id| hidden_apps.contains(id))
        .then_some(APP_TURNED_OFF)
}

/// Whether a stored session is open now, as Home's and the rail's open
/// counts, the menu bar's Open now and Bot read it: its status is a live
/// one (starting, running, waiting on the user, stuck, at its limit), its
/// tool doesn't say it ended, it didn't end at its limit
/// (`limits::closed_at_limit`: closed, it waits on no one), and it isn't
/// parked. A parked session waits
/// for its limit's reset: it isn't open, whatever its tool still holds.
/// A snooze quiets a need; it never closes a session, and a pin never
/// opens one (ADR-0032).
#[must_use]
pub fn session_open(row: &InstanceInfo) -> bool {
    row.parked.is_none()
        && matches!(
            row.status.as_str(),
            "starting" | "running" | "waiting_user" | "stuck" | "quota_blocked"
        )
        && row
            .runtime
            .as_ref()
            .and_then(|runtime| runtime.state.as_deref())
            != Some("ended")
        && !(row.status == "quota_blocked"
            && matches!(
                row.attention.as_ref().map(|reason| reason.rule.as_str()),
                Some(super::limits::EXIT_RULE | super::limits::RESET_RULE)
            ))
}

/// Whether a conversation-index session is open now: a process runs it,
/// and not as a headless run ([`super::seen::open`], the one rule).
#[must_use]
pub const fn conversation_open(row: &ConversationInfo) -> bool {
    super::seen::open(row)
}

/// Whether a conversation-index session is running now as a headless run
/// ([`super::seen::running_headless`]): not open, by [`conversation_open`],
/// and never ended while its process runs. A technical state of the
/// session, never who started it.
#[must_use]
pub const fn conversation_running_headless(row: &ConversationInfo) -> bool {
    super::seen::running_headless(row)
}

/// Which of a list's state counts a session is in: Open, Ended or
/// Archived (`SessionsCountsInfo`), or none of them while it runs in the
/// background (a live headless run: not open, and not ended). Every
/// session counts in All. The relation counts, the session list's own
/// counts and which rows its Open, Ended and Archived tabs show all read
/// this one value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Standing {
    /// Open now.
    Open,
    /// Running in the background: a live headless run.
    Background,
    /// Ended, not archived.
    #[default]
    Ended,
    /// Archived in AI Juggler, and not running.
    Archived,
}

impl Standing {
    /// A stored session's: open (`open`), else archived or ended.
    #[must_use]
    pub const fn of_session(open: bool, archived: bool) -> Self {
        if open {
            Self::Open
        } else if archived {
            Self::Archived
        } else {
            Self::Ended
        }
    }
}

/// A conversation-index session's [`Standing`]: open by
/// [`conversation_open`]; running in the background by
/// [`conversation_running_headless`]; else archived in AI Juggler, or
/// ended.
#[must_use]
pub const fn conversation_standing(row: &ConversationInfo) -> Standing {
    if conversation_open(row) {
        Standing::Open
    } else if conversation_running_headless(row) {
        Standing::Background
    } else {
        Standing::of_session(false, row.archived_here)
    }
}

/// `rows` with each one's [`session_unlisted`], [`session_open`] and need
/// (`sessions::need`) on it, as the window gets them. Takes the storage
/// lock for a moment; the caller holds none.
#[must_use]
pub fn stamp_sessions(state: &Arc<AppState>, mut rows: Vec<InstanceInfo>) -> Vec<InstanceInfo> {
    let (forgotten, seen) = state
        .storage
        .lock()
        .map(|storage| {
            (
                forgotten_projects(&storage),
                super::need::seen_marks(&storage),
            )
        })
        .unwrap_or_default();
    for row in &mut rows {
        row.unlisted = session_unlisted(row, &forgotten).map(str::to_owned);
        row.open = session_open(row);
    }
    super::need::stamp_sessions(&mut rows, &seen, &super::restart::restarting(state));
    rows
}

/// `rows` with each one's [`conversation_unlisted`] and
/// [`conversation_open`] on it, as the window gets them (its need is
/// stamped once its pause is in: `sessions::need::stamp_conversations`).
pub fn stamp_conversations<S: std::hash::BuildHasher>(
    rows: &mut [ConversationInfo],
    hidden_apps: &HashSet<String, S>,
) {
    for row in rows {
        row.unlisted = conversation_unlisted(row, hidden_apps).map(str::to_owned);
        row.open = conversation_open(row);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A stored session in `status`, as the read model makes its row.
    fn row(status: &str) -> InstanceInfo {
        use juggler_core::model::SessionStatus;
        let status = match status {
            "starting" => SessionStatus::Starting,
            "running" => SessionStatus::Running,
            "waiting_user" => SessionStatus::WaitingUser,
            "stuck" => SessionStatus::Stuck,
            "quota_blocked" => SessionStatus::QuotaBlocked,
            "finished" => SessionStatus::Finished,
            "stopped" => SessionStatus::Stopped,
            "failed" => SessionStatus::Failed,
            _ => SessionStatus::HandedOver,
        };
        let dir = tempfile::tempdir().unwrap();
        let storage = juggler_core::storage::Storage::open_in_memory().unwrap();
        crate::test_support::main_on_work(&storage, dir.path());
        storage
            .sessions()
            .insert(&crate::test_support::instance(
                "s",
                "rec",
                status,
                dir.path().join("work"),
            ))
            .unwrap();
        crate::features::sessions::read_model::session_infos_snapshot(&storage)
            .unwrap()
            .remove(0)
    }

    #[test]
    fn a_live_status_is_open_and_a_parked_or_ended_one_is_not() {
        for status in [
            "starting",
            "running",
            "waiting_user",
            "stuck",
            "quota_blocked",
        ] {
            assert!(session_open(&row(status)), "{status}");
        }
        for status in ["finished", "stopped", "failed", "handed_over"] {
            assert!(!session_open(&row(status)), "{status}");
        }
        let mut parked = row("quota_blocked");
        parked.parked = Some("measured".to_owned());
        assert!(!session_open(&parked), "a parked session isn't open");
        let mut ended = row("running");
        ended.runtime = Some(crate::features::runtime::dto::RuntimeInfo {
            state: Some("ended".to_owned()),
            ..crate::features::runtime::dto::RuntimeInfo::default()
        });
        assert!(!session_open(&ended), "its tool says it ended");
    }

    /// A conversation-index session, closed, in no app.
    fn conversation() -> ConversationInfo {
        crate::test_support::conversation("c")
    }

    /// The one table the window reads these rules from
    /// (`ui/src/lib/fixtures/sessions-shown.json`: the design preview's
    /// stand-in backend and the tests' rows) is these functions', case by
    /// case over every combination of the facts they read.
    #[test]
    fn the_windows_table_is_this_rule() {
        let table: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../../ui/src/lib/fixtures/sessions-shown.json"
        ))
        .unwrap();
        let fact = |case: &serde_json::Value, key: &str| case[key].as_bool().unwrap();
        let reason = |case: &serde_json::Value| {
            case["unlisted"]
                .as_str()
                .map(|key| table["reasons"][key].as_str().unwrap())
        };
        assert_eq!(table["reasons"]["archived"], ARCHIVED);
        assert_eq!(table["reasons"]["project_forgotten"], PROJECT_FORGOTTEN);
        assert_eq!(table["reasons"]["app_turned_off"], APP_TURNED_OFF);
        for case in table["open"]["sessions"].as_array().unwrap() {
            let mut r = row(case["status"].as_str().unwrap());
            if fact(case, "parked") {
                r.parked = Some("estimated".to_owned());
            }
            r.runtime = Some(crate::features::runtime::dto::RuntimeInfo {
                state: Some(
                    if fact(case, "ended") {
                        "ended"
                    } else {
                        "working"
                    }
                    .to_owned(),
                ),
                ..crate::features::runtime::dto::RuntimeInfo::default()
            });
            assert_eq!(session_open(&r), fact(case, "open"), "{case}");
        }
        let conversation = conversation();
        for case in table["open"]["conversations"].as_array().unwrap() {
            let c = ConversationInfo {
                live: fact(case, "live"),
                background: fact(case, "background"),
                ..conversation.clone()
            };
            assert_eq!(conversation_open(&c), fact(case, "open"), "{case}");
        }
        let forgotten: HashSet<String> = ["p-gone".to_owned()].into();
        for case in table["unlisted"]["sessions"].as_array().unwrap() {
            let mut r = row("running");
            if fact(case, "archived") {
                r.lifecycle = Some("archived".to_owned());
            }
            r.project_id = Some(
                if fact(case, "project_forgotten") {
                    "p-gone"
                } else {
                    "p-kept"
                }
                .to_owned(),
            );
            assert_eq!(session_unlisted(&r, &forgotten), reason(case), "{case}");
        }
        let hidden: HashSet<String> = ["terminal".to_owned()].into();
        for case in table["unlisted"]["conversations"].as_array().unwrap() {
            let app = if fact(case, "app_turned_off") {
                "terminal"
            } else {
                "claude-app"
            };
            let c = ConversationInfo {
                places: vec![crate::features::conversations::dto::PlaceInfo {
                    app: app.to_owned(),
                    shown: app.to_owned(),
                    app_id: Some(app.to_owned()),
                    profile: None,
                    instance: None,
                    pid: 7,
                    kind: None,
                    app_pid: None,
                    label: app.to_owned(),
                }],
                ..conversation.clone()
            };
            assert_eq!(conversation_unlisted(&c, &hidden), reason(case), "{case}");
        }
    }

    /// The visual gate on 0.5.11 (the replica's idle CLI sessions left
    /// Open now in the preview): an idle session in a running app is
    /// open, whatever kind of app it is in, and with no activity at all.
    #[test]
    fn an_idle_session_in_a_running_app_is_open() {
        let place = |app: &str, kind: &str| crate::features::conversations::dto::PlaceInfo {
            app: app.to_owned(),
            shown: app.to_owned(),
            app_id: Some(app.to_lowercase()),
            profile: None,
            instance: None,
            pid: 7,
            kind: Some(kind.to_owned()),
            app_pid: Some(6),
            label: app.to_owned(),
        };
        for (app, kind) in [("Claude", "desktop"), ("Terminal", "terminal")] {
            let idle = ConversationInfo {
                live: true,
                background: false,
                state: Some("idle".to_owned()),
                pid: Some(7),
                places: vec![place(app, kind)],
                last_activity_ms: None,
                started_ms: None,
                ..conversation()
            };
            assert!(conversation_open(&idle), "an idle {kind} app's session");
        }
        for status in [
            "starting",
            "running",
            "waiting_user",
            "stuck",
            "quota_blocked",
        ] {
            let mut r = row(status);
            r.runtime = Some(crate::features::runtime::dto::RuntimeInfo {
                state: Some("idle".to_owned()),
                ..crate::features::runtime::dto::RuntimeInfo::default()
            });
            assert!(session_open(&r), "an idle stored session, {status}");
        }
    }

    #[test]
    fn an_archived_session_or_a_forgotten_projects_is_unlisted() {
        let forgotten: HashSet<String> = ["p-gone".to_owned()].into();
        let mut archived = row("finished");
        archived.lifecycle = Some("archived".to_owned());
        assert_eq!(session_unlisted(&archived, &forgotten), Some(ARCHIVED));
        let mut gone = row("running");
        gone.project_id = Some("p-gone".to_owned());
        assert_eq!(session_unlisted(&gone, &forgotten), Some(PROJECT_FORGOTTEN));
        let mut kept = row("running");
        kept.project_id = Some("p-kept".to_owned());
        assert_eq!(session_unlisted(&kept, &forgotten), None);
    }
}

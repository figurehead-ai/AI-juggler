//! The event kinds (Bot memory v2 §4, §7.1): what happens to the user's
//! work, each with its roles, the span one node covers, its qualities,
//! retention and words. A new kind of happening is a row here.
//!
//! **The outcome rules** (0.5.7's table, ADR-0038's 2026-12-07
//! amendment) live here too: a notice of a row's `sources` is that
//! event, its `importance` how strong one is, its `outcome` the sign.
//! Read from the notices AI Juggler already keeps (checked on Dev's
//! database, read-only, 2026-12-07: failed, limit, pr, stuck, finished,
//! quota). Every event about a session names its Account and project too,
//! so the outcome reaches them as it did (its project feels 0.6 of it).

use super::types::{Bucket, EventKind, Role, Source};

/// The roles every outcome a notice records has: its session, its
/// Account and its project (each when the notice names it).
const AT_WORK: [Role; 3] = [
    Role::maybe("session", "session"),
    Role::maybe("account", "account"),
    Role::maybe("project", "project").share(0.6),
];

/// [`AT_WORK`] about its session (the session required).
const SESSION_AT_WORK: &[Role] = &[Role::of("session", "session"), AT_WORK[1], AT_WORK[2]];

/// [`AT_WORK`] about its Account.
const ACCOUNT_AT_WORK: &[Role] = &[AT_WORK[0], Role::of("account", "account"), AT_WORK[2]];

/// [`AT_WORK`] about its project.
const PROJECT_AT_WORK: &[Role] = &[
    AT_WORK[0],
    AT_WORK[1],
    Role::of("project", "project").share(0.6),
];

/// A notice source.
const fn notice(kind: &'static str) -> Source {
    Source::Notice {
        kind,
        key_suffix: None,
    }
}

/// An event kind's defaults: a day's bucket, kept 30 days before it
/// compacts (the notices it is read from are kept 30 days), its pattern
/// shown from 2.
const fn kind(name: &'static str, subject_role: &'static str, roles: &'static [Role]) -> EventKind {
    EventKind {
        name,
        roles,
        subject_role,
        bucket: Bucket::Day,
        qualities: &[],
        fields: &[],
        outcome: None,
        retention: 30.0,
        pattern_min: 2,
        sentence: "",
        half_life: 30.0,
        importance: 0.3,
        sources: &[],
        split_by: &[],
    }
}

/// Every event kind.
pub const EVENTS: &[EventKind] = &[
    EventKind {
        qualities: &["outcome", "severity"],
        outcome: Some("bad"),
        sentence: "{subject} hit its usage limit",
        importance: 0.6,
        sources: &[notice("limit")],
        ..kind("limit_hit", "account", ACCOUNT_AT_WORK)
    },
    EventKind {
        qualities: &["outcome"],
        outcome: Some("bad"),
        sentence: "{subject} reached its monthly cap",
        importance: 0.6,
        sources: &[notice("cap")],
        ..kind("cap_reached", "account", ACCOUNT_AT_WORK)
    },
    EventKind {
        qualities: &["outcome", "severity"],
        outcome: Some("bad"),
        pattern_min: 1,
        sentence: "{subject} stopped with an error",
        importance: 0.5,
        sources: &[notice("failed")],
        ..kind("session_failed", "session", SESSION_AT_WORK)
    },
    EventKind {
        qualities: &["outcome"],
        outcome: Some("bad"),
        sentence: "{subject} crashed and was started again",
        importance: 0.3,
        sources: &[notice("restarted")],
        ..kind("session_restarted", "session", SESSION_AT_WORK)
    },
    EventKind {
        qualities: &["outcome"],
        outcome: Some("bad"),
        sentence: "{subject} seemed stuck",
        importance: 0.3,
        sources: &[notice("stuck")],
        ..kind("session_stuck", "session", SESSION_AT_WORK)
    },
    EventKind {
        qualities: &["outcome", "level"],
        outcome: Some("bad"),
        sentence: "{subject} was running out of room",
        importance: 0.3,
        sources: &[notice("quota")],
        ..kind("running_low", "account", ACCOUNT_AT_WORK)
    },
    EventKind {
        qualities: &["outcome"],
        outcome: Some("good"),
        sentence: "{subject} had a pull request merged",
        importance: 0.4,
        // A pull request closed unmerged records no outcome.
        sources: &[Source::Notice {
            kind: "pr",
            key_suffix: Some(":merged"),
        }],
        ..kind("pr_merged", "project", PROJECT_AT_WORK)
    },
    EventKind {
        qualities: &["outcome"],
        outcome: Some("good"),
        sentence: "{subject} finished its work",
        importance: 0.2,
        sources: &[notice("finished")],
        ..kind("session_finished", "session", SESSION_AT_WORK)
    },
    EventKind {
        sentence: "{subject} needed you",
        sources: &[Source::Module("needs")],
        ..kind("need_raised", "session", SESSION_AT_WORK)
    },
    EventKind {
        sentence: "{subject} ended",
        importance: 0.2,
        sources: &[Source::Module("sessions")],
        ..kind(
            "session_ended",
            "session",
            &[
                Role::of("session", "session"),
                Role::maybe("project", "project"),
                Role::maybe("app", "app"),
            ],
        )
    },
    EventKind {
        qualities: &["outcome"],
        sentence: "{subject} was closed",
        sources: &[Source::Module("tasks")],
        ..kind(
            "task_closed",
            "task",
            &[
                Role::of("task", "task"),
                Role::maybe("pool", "pool"),
                Role::maybe("project", "project"),
            ],
        )
    },
    EventKind {
        qualities: &["outcome"],
        sentence: "{subject} moved to {to_account}",
        importance: 0.4,
        sources: &[Source::Module("switch")],
        ..kind(
            "switch_done",
            "session",
            &[
                Role::of("session", "session"),
                Role::of("to_account", "account"),
                Role::maybe("from_account", "account"),
            ],
        )
    },
    EventKind {
        sentence: "{subject} was added",
        sources: &[Source::Module("accounts")],
        ..kind(
            "account_added",
            "account",
            &[Role::of("account", "account")],
        )
    },
    EventKind {
        qualities: &["outcome"],
        outcome: Some("bad"),
        sentence: "{subject} was signed out",
        importance: 0.5,
        pattern_min: 1,
        sources: &[Source::Module("accounts")],
        ..kind(
            "sign_in_ended",
            "account",
            &[Role::of("account", "account")],
        )
    },
    EventKind {
        qualities: &["level"],
        sentence: "{subject} passed {level} of its usage",
        importance: 0.4,
        sources: &[Source::Module("usage")],
        ..kind(
            "usage_crossed",
            "account",
            &[Role::of("account", "account")],
        )
    },
    EventKind {
        sentence: "{subject}'s agent reported its progress",
        sources: &[Source::Module("reports")],
        ..kind(
            "progress_note",
            "session",
            &[
                Role::of("session", "session"),
                Role::maybe("project", "project"),
            ],
        )
    },
    EventKind {
        sentence: "{subject} asked about {topic}",
        importance: 0.2,
        half_life: 14.0,
        sources: &[Source::User],
        ..kind(
            "question_asked",
            "user",
            &[Role::of("user", "user"), Role::of("topic", "topic")],
        )
    },
    // What Bot noticed the user do (ADR-0042 §7.2): one event per
    // observation of an act, one Pattern per thing acted on (`about`, its
    // code: the feed group or the record) and act (`act`, its signal: 0.5.11,
    // "dismissed “usage” posts" never counted as "acted on" with the
    // opens), its words in `what`.
    EventKind {
        sentence: "{subject} {what}",
        fields: &["what", "about", "act"],
        split_by: &["about", "act"],
        importance: 0.4,
        half_life: 90.0,
        sources: &[Source::Module("learning")],
        ..kind(
            "action_observed",
            "user",
            &[Role::of("user", "user"), Role::maybe("project", "project")],
        )
    },
];

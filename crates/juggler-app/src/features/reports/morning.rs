//! AJ-E3878 step 6 (0.5.10): two more days for the briefing gate, shaped
//! like the maintainer's own mornings, with generic names from the persona
//! bank (`docs/qa/bot-personas/`). Every session is weighed the same way,
//! whatever app it runs in: the only split is the App kind (`desktop`), as
//! the records carry it.
//!
//! - **Maya's morning** ([`maya`]): her 7:00 AM report over 11 PM to 7 AM.
//!   Her agents only worked through the night: no task closed, no pull
//!   request merged, nothing measured. "invoice-app" has its docs (what it
//!   is for, its plan), one agent's last words and its progress note, and
//!   a session still working; "landing-site" has its docs and an agent
//!   that ended turns and wrote nothing; "cli-tools" has no docs, and its
//!   one session ended a turn and works on. The day the maintainer's 0.5.9
//!   report fell to "“shop-api” is moving, and the fact that it is
//!   described as moving shows it is progressing."
//! - **NA1's night** ([`night`]): the night-away lab's projects (shop,
//!   blog, invoice-cli; `docs/qa/scenarios/NA1-back-after-a-night-away.toml`)
//!   at its 5:00 AM report: a question to the user, a crash restarted with
//!   failing tests, a finish with its agent's note, an Account at its
//!   limit, in two Claude app profiles and two CLI apps.

#![allow(
    clippy::unwrap_used,
    reason = "a test fixture: a failed step fails the test"
)]

use std::collections::HashMap;

use super::model::Seed;
use super::notes::{Note, NoteLine};
use super::outcome::Outcome;
use crate::features::{
    ai::tools::Row,
    bot::{
        dto::{BotRowKind, BotState},
        world::tests_support::row,
    },
    digest::{
        rollup::{DigestInfo, DigestLineInfo},
        scheduler::{Due, Trigger},
    },
};

pub use super::fleet::{HOUR, MIN};

/// The day's midnight (UTC), as the report day's.
pub const DAY: i64 = super::report_day::DAY;

/// One day for the gate: its name and its seed.
pub struct Day {
    /// Its name in the gate's lines.
    pub name: String,
    /// The report's seed, as the runtime builds one.
    pub seed: Seed,
}

/// One session of a day.
struct Spec {
    id: &'static str,
    name: &'static str,
    project: &'static str,
    app: &'static str,
    desktop: bool,
    state: BotState,
    at_ms: i64,
}

fn row_of(spec: &Spec) -> Row {
    let mut r = row(BotRowKind::Session, spec.name, Some(spec.state));
    r.id = spec.id.to_owned();
    r.project = Some(spec.project.to_owned());
    r.project_id = Some(format!("p:{}", spec.project));
    r.app_label = Some(spec.app.to_owned());
    r.app_id = Some(format!("app:{}", spec.app));
    r.desktop = spec.desktop;
    r.at_ms = Some(spec.at_ms);
    r
}

fn line_of(spec: &Spec, state: &str) -> DigestLineInfo {
    DigestLineInfo {
        session_id: spec.id.to_owned(),
        name: spec.name.to_owned(),
        level: 1,
        state: state.to_owned(),
        at_ms: spec.at_ms,
        ..DigestLineInfo::default()
    }
}

fn answered(id: &str, project: &str, at_ms: i64, words: &str) -> Note {
    Note {
        line: NoteLine {
            session_id: id.to_owned(),
            outcome: "answered".to_owned(),
            at_ms: Some(at_ms),
            why: None,
        },
        project: Some(format!("p:{project}")),
        answer: Some(super::notes::clean(words)),
    }
}

/// A seed over `start..end` from its sessions, lines, notes and docs.
fn seed_of(
    (start, end): (i64, i64),
    specs: &[Spec],
    lines: Vec<DigestLineInfo>,
    notes: Vec<Note>,
    docs: &[(&str, &[&str])],
) -> Seed {
    let rows: Vec<Row> = specs.iter().map(row_of).collect();
    let outcomes: Vec<Outcome> = lines
        .iter()
        .map(|l| Outcome::of(l, rows.iter().find(|r| r.id == l.session_id)))
        .collect();
    let mut seed = Seed::plain(
        Due {
            start_ms: start,
            end_ms: end,
            agents: lines.iter().map(|l| l.session_id.clone()).collect(),
            trigger: Trigger::Scheduled,
            important: Vec::new(),
            long: false,
        },
        rows,
        outcomes,
        HashMap::new(),
    );
    seed.rollup = DigestInfo {
        start_ms: start,
        end_ms: end,
        lines,
        ..DigestInfo::default()
    };
    seed.notes = notes;
    seed.folders = specs
        .iter()
        .map(|s| (s.id.to_owned(), format!("folder:{}", s.app)))
        .collect();
    seed.docs = docs
        .iter()
        .map(|(p, d)| {
            (
                format!("p:{p}"),
                d.iter().map(|s| (*s).to_owned()).collect(),
            )
        })
        .collect();
    seed
}

/// What "recurring-invoices"' agent answered for its progress note.
pub const MAYA_NOTE: &str = "Recurring invoices are in and tested for month-end dates. Left: the reminder emails. Nothing blocks me.";

/// Maya's 7:00 AM report (11 PM to 7 AM).
#[must_use]
pub fn maya() -> Day {
    let start = DAY - HOUR;
    let end = DAY + 7 * HOUR;
    let specs = [
        Spec {
            id: "maya-recurring",
            name: "recurring-invoices",
            project: "invoice-app",
            app: "Claude Code \u{b7} Personal",
            desktop: false,
            state: BotState::Idle,
            at_ms: DAY + 5 * HOUR + 40 * MIN,
        },
        Spec {
            id: "maya-payouts",
            name: "payouts-page",
            project: "invoice-app",
            app: "Codex",
            desktop: false,
            state: BotState::Working,
            at_ms: DAY + 6 * HOUR + 55 * MIN,
        },
        Spec {
            id: "maya-pricing",
            name: "pricing-copy",
            project: "landing-site",
            app: "Claude \u{b7} Work",
            desktop: true,
            state: BotState::Idle,
            at_ms: DAY + 2 * HOUR + 10 * MIN,
        },
        Spec {
            id: "maya-csv",
            name: "csv-export",
            project: "cli-tools",
            app: "Claude Code \u{b7} Personal",
            desktop: false,
            state: BotState::Working,
            at_ms: DAY + 6 * HOUR + 30 * MIN,
        },
    ];
    let lines = vec![
        DigestLineInfo {
            turns: Some(6),
            picked: Some("Recurring invoices now go out on the 1st of each month; I added tests for the month-end dates.".to_owned()),
            ..line_of(&specs[0], "idle")
        },
        DigestLineInfo {
            turns: Some(2),
            picked: Some("Wiring the payouts table to the Stripe balance endpoint.".to_owned()),
            ..line_of(&specs[1], "working")
        },
        DigestLineInfo {
            turns: Some(3),
            ..line_of(&specs[2], "idle")
        },
        DigestLineInfo {
            turns: Some(1),
            ..line_of(&specs[3], "working")
        },
    ];
    let notes = vec![answered(
        "maya-recurring",
        "invoice-app",
        DAY + 6 * HOUR + 58 * MIN,
        MAYA_NOTE,
    )];
    let mut seed = seed_of(
        (start, end),
        &specs,
        lines,
        notes,
        &[
            (
                "invoice-app",
                &[
                    "# Invoice app\nSends invoices for freelancers and tracks who has paid.",
                    "# Plan\nRecurring invoices first, then the payouts page and the reminder emails.",
                ],
            ),
            (
                "landing-site",
                &[
                    "# Landing site\nThe marketing site for the invoice app: pricing, FAQ and sign-up.",
                ],
            ),
        ],
    );
    seed.notes_next = 2;
    Day {
        name: "maya morning".to_owned(),
        seed: seed.with_notes_marked(),
    }
}

/// The question "checkout-flow" asks (its agent's words).
pub const NIGHT_QUESTION: &str = "Stripe test keys are missing from .env.local. Should I mock the payment step, or will you add the keys?";

/// What "feed-rss"' agent answered for its progress note.
pub const NIGHT_NOTE: &str =
    "The RSS feed is live at /feed.xml with the last 20 posts. Left: a link to it in the footer.";

/// NA1's 5:00 AM report (3 AM to 5 AM).
#[must_use]
pub fn night() -> Day {
    let start = DAY + 3 * HOUR;
    let end = DAY + 5 * HOUR;
    let specs = [
        Spec {
            id: "na1-checkout",
            name: "checkout-flow",
            project: "shop",
            app: "Claude Code \u{b7} Max",
            desktop: false,
            state: BotState::AsksYou,
            at_ms: DAY + 4 * HOUR + 12 * MIN,
        },
        Spec {
            id: "na1-tests",
            name: "test-suite",
            project: "shop",
            app: "Codex",
            desktop: false,
            state: BotState::Working,
            at_ms: DAY + 4 * HOUR + 40 * MIN,
        },
        Spec {
            id: "na1-feed",
            name: "feed-rss",
            project: "blog",
            app: "Claude \u{b7} Work",
            desktop: true,
            state: BotState::Finished,
            at_ms: DAY + 3 * HOUR + 50 * MIN,
        },
        Spec {
            id: "na1-migrate",
            name: "db-migrate",
            project: "invoice-cli",
            app: "Claude \u{b7} Personal",
            desktop: true,
            state: BotState::Limit,
            at_ms: DAY + 4 * HOUR + 5 * MIN,
        },
    ];
    let lines = vec![
        DigestLineInfo {
            level: 2,
            notable: true,
            quote: Some(NIGHT_QUESTION.to_owned()),
            quote_kind: Some("asks".to_owned()),
            ..line_of(&specs[0], "asks")
        },
        DigestLineInfo {
            notable: true,
            restarted: true,
            failed: Some(2),
            passed: Some(38),
            turns: Some(2),
            ..line_of(&specs[1], "working")
        },
        DigestLineInfo {
            notable: true,
            files: Some(4),
            passed: Some(12),
            turns: Some(3),
            ..line_of(&specs[2], "finished")
        },
        DigestLineInfo {
            level: 2,
            notable: true,
            ..line_of(&specs[3], "limit")
        },
    ];
    let notes = vec![answered(
        "na1-feed",
        "blog",
        DAY + 4 * HOUR + 58 * MIN,
        NIGHT_NOTE,
    )];
    let seed = seed_of(
        (start, end),
        &specs,
        lines,
        notes,
        &[
            (
                "shop",
                &["# Shop\nA small storefront for handmade goods, with Stripe checkout."],
            ),
            (
                "blog",
                &["# Blog\nA static blog with posts in Markdown and an RSS feed."],
            ),
        ],
    );
    Day {
        name: "na1 night".to_owned(),
        seed: seed.with_notes_marked(),
    }
}

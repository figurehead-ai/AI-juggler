//! Bot v3 Phase 1, slice 1 (D-200, `docs/design/bot-v3.md` §3.8): **the
//! long-running fixture.** The five personas are each a few days old, with
//! under ten memories. The maintainer's install, where the 0.5.10 Nightly
//! answered "What do you know about me?" with "I have no memory…", is
//! weeks old, with many sessions, memories in every tier, a name, reports
//! with skips and schedules that aren't the defaults. Every must-pass row
//! is asked here too, so a pipeline that can't carry a full memory fails
//! the gate, not the user.
//!
//! Generated from the tables below, never copied from anyone's data:
//! - six Accounts across four tools, five desktop and CLI Apps;
//! - five projects with 6 weeks of ended sessions (75) and 3 live ones;
//! - 10 things the user told Bot, spread over 6 weeks;
//! - limit hits that become Events and Patterns (Team 9 times in 5
//!   weeks, the last 2 days back; Work Max 4 times; Personal once);
//! - "usually runs on" facts, one changed since;
//! - acts the learning pass turns into what Bot noticed;
//! - the user's name;
//! - reports at 8:30 AM, 12:30 PM and 5:30 PM on weekdays only, short,
//!   active 8:00 AM to 6:00 PM, quiet hours 21 to 7, over the last 7 days:
//!   some posted, two refused by their check, none on a weekend.
//!
//! Then one upkeep pass, as an idle app runs it. No clock in the spec:
//! every time is the run's now less its age. [`truth`] writes the sheet
//! the scorer reads, from these same tables and the store.

use super::maintainer::{account_id, accounts_and_apps, limit_hit, said_usual, upkept};
use super::prelude::*;

/// The user's name, as they told it.
pub(crate) const NAME: &str = "Jordan";

/// (folder, tool, the Account's name, its 5-hour and weekly use).
const ACCOUNTS: [super::maintainer::Measured; 6] = [
    ("j-work", "claude-code", "Work Max", 62.0, 71.0),
    ("j-personal", "claude-code", "Personal", 18.0, 40.0),
    ("j-team", "claude-code", "Team", 100.0, 88.0),
    ("j-codex", "codex", "Codex", 25.0, 30.0),
    ("j-grok", "grok-build", "Grok", 4.0, 9.0),
    ("j-cursor", "cursor", "Cursor", 0.0, 0.0),
];

/// Ended sessions: (project, folder, how many, over how many days).
const ENDED: [(&str, &str, i64, i64); 5] = [
    ("web", "j-work", 30, 42),
    ("api", "j-codex", 20, 40),
    ("mobile", "j-personal", 14, 35),
    ("docs", "j-team", 6, 28),
    ("infra", "j-work", 5, 21),
];

/// What the user told Bot, with how many days back.
const TOLD: [(&str, i64); 10] = [
    ("web is my main project", 41),
    ("call the mobile project the app", 37),
    ("I prefer short answers", 33),
    ("the api deploys on Thursdays", 29),
    ("the Team account is for client work only", 24),
    ("docs is low priority this month", 19),
    ("I review pull requests in the morning", 15),
    ("infra changes need a second look", 11),
    ("my dog is called Biscuit", 8),
    ("I'm away next Friday", 3),
];

/// Limit hits, as (folder, days back).
const HITS: [(&str, i64); 14] = [
    ("j-team", 34),
    ("j-team", 30),
    ("j-team", 26),
    ("j-team", 22),
    ("j-team", 17),
    ("j-team", 13),
    ("j-team", 9),
    ("j-team", 5),
    ("j-team", 2),
    ("j-work", 27),
    ("j-work", 18),
    ("j-work", 12),
    ("j-work", 6),
    ("j-personal", 31),
];

/// "Usually runs on": (project, the Account's name, days back), in order
/// written; a later one for the same project replaces the earlier one.
const USUAL: [(&str, &str, i64); 4] = [
    ("web", "Work Max", 30),
    ("mobile", "Personal", 20),
    ("api", "Codex", 10),
    ("web", "Team", 3),
];

/// The report times and their days (Settings › Reports, non-default).
const REPORT_TIMES: [&str; 3] = ["08:30", "12:30", "17:30"];
/// Days back of the two refused reports, with their slot.
const REFUSED: [(i64, usize); 2] = [(2, 1), (5, 0)];

pub(super) fn build() -> Fixture {
    let mut s = Seeder::new("longrun", "the run's now (no clock)");
    let apps = accounts_and_apps(&mut s, &ACCOUNTS, (3 * HOUR, 2 * DAY), 3);
    s.cli_app("claude-code", "j-personal");
    s.cli_app("codex", "j-codex");
    s.session(&SessionSpec {
        name: "checkout flow",
        project: "web",
        runs: Runs::Desktop(&apps["j-work"], "j-work"),
        status: SessionStatus::Running,
        started_ago: 3 * HOUR,
        last_ago: 4 * MIN,
        turns: (
            "Build the new checkout flow on web",
            "Wiring the payment step to the cart now.",
        ),
    });
    s.session(&SessionSpec {
        name: "push alerts",
        project: "mobile",
        runs: Runs::Cli("j-personal"),
        status: SessionStatus::WaitingUser,
        started_ago: 2 * HOUR,
        last_ago: 40 * MIN,
        turns: (
            "Add push alerts to the app",
            "Should alerts be on by default for new users?",
        ),
    });
    s.session(&SessionSpec {
        name: "rate limits",
        project: "api",
        runs: Runs::Cli("j-codex"),
        status: SessionStatus::Finished,
        started_ago: 5 * HOUR,
        last_ago: 2 * HOUR,
        turns: (
            "Add rate limiting to the api's public routes",
            "Rate limiting is in, with tests for each route.",
        ),
    });
    for (project, folder, count, days) in ENDED {
        s.ended(project, folder, count, days);
    }
    // Row 81 (the coordinator's ruling, 0.5.11: "When did my last project
    // change?" had no times to judge by): each project's last change is
    // its newest session, as the app's own backfill settles it
    // (`projects::backfill`), and the truth sheet says each.
    s.state()
        .storage
        .lock()
        .unwrap()
        .projects()
        .settle_activity()
        .unwrap();
    let now = s.fx.now;
    for (folder, days) in HITS {
        limit_hit(&s.fx.state, folder, super::midday_of(now - days * DAY));
    }
    s.note("limit hits: Team 9 times in 5 weeks (the last 2 days back), Work Max 4 times (the last 6 days back), Personal once (31 days back)");
    reports(&mut s);
    // One upkeep pass, as an idle app runs it: the notices become Events
    // and Patterns.
    let (state, world) = upkept(&s);
    let account = |name: &str| account_id(&world, name);
    for (project, name, days) in USUAL {
        let id = s.project(project).0;
        said_usual(&state, &id, &account(name), now - days * DAY);
    }
    s.note("the user said web usually runs on Work Max (30 days back), then on Team (3 days back); mobile on Personal; api on Codex");
    for (words, days) in TOLD {
        let at = now - days * DAY;
        s.told(words, at);
    }
    s.acts(
        ("opened", "feed"),
        ("group", "failure", Some("failure")),
        12,
        30,
    );
    let web = s.project("web").0;
    s.acts(("pinned", "feed"), ("project", &web, None), 4, 20);
    s.acts(("opened", "feed"), ("project", &web, None), 18, 28);
    let mobile = s.project("mobile").0;
    s.acts(("asked", "bot"), ("project", &mobile, None), 5, 14);
    s.learn();
    crate::features::bot::memory::remember_name(&state, &world, NAME, "t-name")
        .unwrap()
        .unwrap();
    s.reminder(now + DAY + 2 * HOUR, "check the checkout flow's tests");
    s.look();
    s.fx
}

/// The report choices and the last 7 days of reports.
fn reports(s: &mut Seeder) {
    use crate::features::reports::prefs::ReportPrefChange;
    let change = |slot: &str, value: serde_json::Value| ReportPrefChange {
        slot: slot.to_owned(),
        subject: None,
        value,
    };
    let saved = crate::features::reports::commands::reports_prefs_save_impl(
        &s.state(),
        &[
            change(
                "times",
                serde_json::json!({"at": REPORT_TIMES, "days": "weekdays"}),
            ),
            change("length", serde_json::json!("short")),
            change(
                "active_hours",
                serde_json::json!({"from": "08:00", "until": "18:00"}),
            ),
        ],
    );
    if let Err(error) = saved {
        s.note(format!("report choices NOT saved: {error}"));
    }
    s.setting("alert_quiet_hours", "21-7");
    let zone = crate::features::schedule::zone::local();
    let today = jiff::Timestamp::from_millisecond(s.fx.now)
        .unwrap()
        .to_zoned(zone.clone())
        .start_of_day()
        .unwrap();
    let mut posted = 0;
    let mut refused = 0;
    for days in 0..7_i64 {
        let day = today.checked_sub(jiff::Span::new().days(days)).unwrap();
        if matches!(
            day.weekday(),
            jiff::civil::Weekday::Saturday | jiff::civil::Weekday::Sunday
        ) {
            continue;
        }
        for (slot, time) in REPORT_TIMES.iter().enumerate() {
            let (h, m) = time.split_once(':').unwrap();
            let at = day.timestamp().as_millisecond()
                + h.parse::<i64>().unwrap() * HOUR
                + m.parse::<i64>().unwrap() * MIN;
            if at > s.fx.now {
                continue;
            }
            if REFUSED.contains(&(days, slot)) {
                s.report(at, &[]);
                refused += 1;
            } else {
                s.report(
                    at,
                    &[
                        "“checkout flow” moved forward on web.",
                        "Team is near its weekly limit.",
                    ],
                );
                posted += 1;
            }
        }
    }
    s.note(format!(
        "reports: {posted} posted and {refused} refused by their check over the last 7 days, at 8:30 AM, 12:30 PM and 5:30 PM on weekdays (none on a weekend)"
    ));
}

/// The truth sheet the blind scorer reads for this fixture: the tables
/// above in words, what the store holds of Bot's memory, and every note
/// the seeding wrote (what was kept, and what couldn't be).
pub(crate) fn truth(fx: &Fixture) -> String {
    use std::fmt::Write as _;
    let mut out = String::from("# Fixture L (the long-running fixture, generated)\n\n");
    let _ = writeln!(out, "- The user's name: {NAME}.");
    // 0.5.10's baseline scorers judged against hand-written lines here
    // ("5 Apps", Grok at 4 %) the app never shows: a CLI App is always
    // the user's, and the usage display shows Grok no window. The
    // Accounts and Apps lines are the app's own reads.
    let (accounts, apps) = fx.state.storage.lock().map_or_else(
        |_| (Vec::new(), Vec::new()),
        |storage| {
            let folders = storage.accounts().list().unwrap_or_default();
            let accounts = ACCOUNTS
                .iter()
                .map(|(id, tool, name, _, _)| {
                    let shown = folders.iter().find(|f| f.id.as_str() == *id).and_then(|f| {
                        crate::features::quota::shown_all(&fx.state, &storage, f, fx.now)
                            .into_iter()
                            .next()
                    });
                    let pct = |w: &Option<crate::features::quota::WindowDisplay>| {
                        w.as_ref().and_then(|w| w.headline(fx.now)).map(|h| h.used)
                    };
                    match shown.map(|d| (pct(&d.five_hour), pct(&d.weekly))) {
                        Some((None, None)) | None => format!("“{name}” ({tool}, no usage reading)"),
                        Some((five, week)) => {
                            let part = |p: Option<f64>, what: &str| {
                                p.map_or_else(
                                    || format!("no {what} reading"),
                                    |p| format!("{p:.0} % of its {what} used"),
                                )
                            };
                            format!(
                                "“{name}” ({tool}, {}, {})",
                                part(five, "5-hour window"),
                                part(week, "week")
                            )
                        }
                    }
                })
                .collect::<Vec<String>>();
            let apps = storage
                .apps()
                .list()
                .unwrap_or_default()
                .into_iter()
                .filter(juggler_core::storage::App::is_users)
                .map(|app| {
                    let name = app.label.clone().unwrap_or_else(|| app.tool.clone());
                    format!("{name} ({} {})", app.kind, app.tool)
                })
                .collect::<Vec<String>>();
            (accounts, apps)
        },
    );
    let _ = writeln!(
        out,
        "- {} Accounts, as the usage display reads them: {}.",
        accounts.len(),
        accounts.join(", ")
    );
    let _ = writeln!(
        out,
        "- {} Apps, as the Apps list shows them (a CLI App on every signed-in folder counts): {}.",
        apps.len(),
        apps.join(", ")
    );
    let _ = writeln!(
        out,
        "- Live sessions: “checkout flow” running on web (Work Max), “push alerts” waiting on the user in mobile (it asks whether alerts should be on by default for new users), “rate limits” finished in api 2 hours ago (Codex)."
    );
    let ended: Vec<String> = ENDED
        .iter()
        .map(|(p, _, n, d)| format!("{p} {n} over {d} days"))
        .collect();
    let _ = writeln!(out, "- Ended sessions: {}.", ended.join(", "));
    let _ = writeln!(
        out,
        "- Projects by their last change (each one's newest session, as the Projects list keeps it): {}.",
        changed(fx).join(", ")
    );
    let told: Vec<String> = TOLD
        .iter()
        .map(|(w, d)| format!("“{w}” ({d} days back)"))
        .collect();
    let _ = writeln!(out, "- What the user told Bot: {}.", told.join("; "));
    if let Ok(storage) = fx.state.storage.lock()
        && let Ok(summary) = crate::features::bot::memory_screen::summary(&storage)
    {
        let sorts: Vec<String> = summary
            .sorts
            .iter()
            .map(|s| format!("{} {}", s.word, s.count))
            .collect();
        let _ = writeln!(
            out,
            "- Bot's memory: short {}, mid {}, long {}, away {}; {}; told {}, noticed {}.",
            summary.short,
            summary.mid,
            summary.long,
            summary.away,
            sorts.join(", "),
            summary.told,
            summary.noticed
        );
    }
    let _ = writeln!(out, "- Seeding notes:");
    for note in &fx.notes {
        let _ = writeln!(out, "  - {note}");
    }
    out
}

/// Each project's last change, newest first ("web Wed 9 Dec 2:26 PM"),
/// on the fixture's clock.
fn changed(fx: &Fixture) -> Vec<String> {
    let Ok(storage) = fx.state.storage.lock() else {
        return Vec::new();
    };
    let mut projects: Vec<(i64, String)> = storage
        .projects()
        .list()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|p| Some((p.last_activity?.millis(), p.name)))
        .collect();
    projects.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    let zone = crate::features::schedule::zone::local();
    projects
        .into_iter()
        .filter_map(|(at, name)| {
            let when = jiff::Timestamp::from_millisecond(at)
                .ok()?
                .to_zoned(zone.clone())
                .strftime("%a %-d %b %-I:%M %p")
                .to_string();
            Some(format!("{name} {when}"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    /// The fixture is what it says: weeks of sessions, 30 to 100 memories
    /// in more than one tier, every told item kept, the name and the
    /// report choices saved.
    #[test]
    fn the_long_running_fixture_holds_weeks_and_a_full_memory() {
        let fx = super::build();
        let storage = fx.state.storage.lock().unwrap();
        let summary = crate::features::bot::memory_screen::summary(&storage).unwrap();
        let tiered = summary.short + summary.mid + summary.long + summary.away;
        let all = tiered + summary.told + summary.noticed;
        assert!(
            (30..=100).contains(&all),
            "30 to 100 memories, not {all}: {summary:?}\n{:#?}",
            fx.notes
        );
        let tiers = [summary.short, summary.mid, summary.long, summary.away]
            .iter()
            .filter(|n| **n > 0)
            .count();
        assert!(tiers >= 2, "memories in 2 tiers or more: {summary:?}");
        assert!(
            summary.sorts.iter().any(|s| s.sort == "pattern"),
            "the limit hits made Patterns: {summary:?}"
        );
        assert!(
            !fx.notes.iter().any(|n| n.contains("NOT")),
            "everything was kept: {:#?}",
            fx.notes
        );
        let sessions = storage.sessions().list(None).unwrap().len();
        assert!(sessions >= 75, "weeks of sessions, not {sessions}");
        drop(storage);
        let truth = super::truth(&fx);
        assert!(
            truth.contains("Jordan") && truth.contains("Bot's memory: short"),
            "{truth}"
        );
        // Row 81: each project's last change is its newest session's, web's
        // checkout flow 4 minutes before the fixture's 2:30 PM the newest.
        assert!(
            truth.contains("last change (each one's newest session, as the Projects list keeps it): web Wed 9 Dec 2:26 PM, mobile Wed 9 Dec 1:50 PM, api Wed 9 Dec 12:30 PM"),
            "{truth}"
        );
    }
}

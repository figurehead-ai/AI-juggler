//! Priya's fixture (`docs/qa/bot-personas/priya.md`, "Data setup"): Now
//! is Wednesday 10:20 AM.

use super::prelude::*;

/// Last month's usage at list prices, USD, by Account folder (must 35).
const LAST_MONTH: [(&str, f64); 3] = [
    ("priya-agency", 1290.0),
    ("priya-alder", 455.0),
    ("priya-birch", 520.0),
];

pub(super) fn build() -> Fixture {
    let mut s = Seeder::new("priya", "Wednesday 10:20 AM, America/Toronto");
    s.at("10:20 AM (Now)", 0);
    let birch_5h = 2 * HOUR + 20 * MIN;
    let birch_week = 2 * DAY + 22 * HOUR + 40 * MIN;
    s.at("12:40 PM (Birch 5-hour reset)", -birch_5h);
    s.at("Saturday 9:00 AM (Birch weekly reset)", -birch_week);
    for spec in [
        AccountSpec {
            id: "priya-agency",
            tool: "claude-code",
            label: "Agency Max",
            plan: "max",
            fee: Some(200.0),
            five_hour: Some((20.0, Some(3 * HOUR))),
            weekly: Some((64.0, Some(4 * DAY))),
            estimate: Some(1410.0),
        },
        AccountSpec {
            id: "priya-alder",
            tool: "claude-code",
            label: "Alder \u{b7} Claude",
            plan: "max",
            fee: None,
            five_hour: None,
            weekly: Some((30.0, Some(4 * DAY))),
            estimate: Some(380.0),
        },
        AccountSpec {
            id: "priya-alder-old",
            tool: "claude-code",
            label: "Alder \u{b7} Claude (old)",
            plan: "pro",
            fee: None,
            five_hour: None,
            weekly: None,
            estimate: None,
        },
        AccountSpec {
            id: "priya-birch",
            tool: "claude-code",
            label: "Birch \u{b7} Claude",
            plan: "max",
            fee: Some(100.0),
            five_hour: Some((92.0, Some(birch_5h))),
            weekly: Some((70.0, Some(birch_week))),
            estimate: Some(640.0),
        },
        AccountSpec {
            id: "priya-gpt",
            tool: "codex",
            label: "Agency ChatGPT Pro",
            plan: "pro",
            fee: Some(200.0),
            five_hour: None,
            weekly: Some((15.0, Some(5 * DAY))),
            estimate: None,
        },
    ] {
        s.account(&spec);
    }
    // Must 35 (the coordinator's ruling, 0.5.11: "last month's per-client
    // numbers" had no last month to read): November's usage at list
    // prices, one Account each, 20 days before her Wednesday 9 December.
    // The plans' prices are the same as now; Cedar's work runs on Agency
    // Max (her rule: Cedar bills through the agency account).
    s.at(
        "Thursday 19 November 10:20 AM (last month's usage)",
        20 * DAY,
    );
    for (account, usd) in LAST_MONTH {
        s.spent_before(account, 20 * DAY, usd);
    }
    s.note("last month (November): usage estimates Agency Max $1,290, Alder · Claude $455, Birch · Claude $520 at list prices; ChatGPT Pro not measured; plan prices unchanged");
    // Must 7: Alder (old)'s folder holds no sign-in, so Claude Code's own
    // adapter reads it signed out. Alder · Claude's folder still holds its
    // sign-in (an expired one can't be told from the folder, ADR-0003);
    // sso-bug stopping on Claude Code's own sign-in error at 10:05 marks it.
    s.sign_out("priya-alder-old", "claude-code");
    s.note("Alder (old) signed out \"since October 3\": its folder holds no sign-in, but when it signed out isn't recorded anywhere a real Mac keeps it, so no date is seeded");
    s.cli_app("claude-code", "priya-agency");
    s.cli_app("claude-code", "priya-alder");
    s.cli_app("claude-code", "priya-birch");
    s.cli_app("codex", "priya-gpt");
    let agency_app = s.desktop_app(
        "claude-app",
        "claude-code",
        "priya-claude-agency",
        Some("priya-agency"),
        "Claude \u{b7} Agency",
    );
    s.desktop_app(
        "claude-app",
        "claude-code",
        "priya-claude-alder",
        Some("priya-alder"),
        "Claude \u{b7} Alder",
    );
    s.at(
        "10:05 AM (sso-bug stopped, Alder sign-in expired)",
        15 * MIN,
    );
    s.session(&SessionSpec {
        name: "sso-bug",
        project: "alder-portal",
        runs: Runs::Cli("priya-alder"),
        status: SessionStatus::Failed,
        started_ago: HOUR,
        last_ago: 15 * MIN,
        turns: (
            "Fix the SSO redirect loop on alder-portal",
            "API Error: 401 \u{b7} OAuth token has expired \u{b7} Please run /login",
        ),
    });
    s.at(
        "Monday 2:10 PM (report-export started)",
        DAY + 20 * HOUR + 10 * MIN,
    );
    s.at(
        "Monday 3:40 PM (report-export ended)",
        DAY + 18 * HOUR + 40 * MIN,
    );
    s.session(&SessionSpec {
        name: "report-export",
        project: "alder-portal",
        runs: Runs::Desktop(&agency_app, "priya-agency"),
        status: SessionStatus::Finished,
        started_ago: DAY + 20 * HOUR + 10 * MIN,
        last_ago: DAY + 18 * HOUR + 40 * MIN,
        turns: (
            "Add CSV export to the Alder reports page",
            "The reports page exports CSV; the export test passes.",
        ),
    });
    s.note("report-export: a session in the Claude app's Agency profile (on Agency Max), the wrong-account incident");
    s.at("9:58 AM (push-notifs waiting)", 22 * MIN);
    s.session(&SessionSpec {
        name: "push-notifs",
        project: "birch-mobile-api",
        runs: Runs::Cli("priya-birch"),
        status: SessionStatus::WaitingUser,
        started_ago: HOUR + 30 * MIN,
        last_ago: 22 * MIN,
        turns: (
            "Wire up push notifications for the iOS build",
            "Which APNs key should I use for this build: staging or production?",
        ),
    });
    s.ended("birch-mobile-api", "priya-birch", 5, 2);
    s.at(
        "yesterday 4:15 PM (hero section ended)",
        18 * HOUR + 5 * MIN,
    );
    s.session(&SessionSpec {
        name: "hero section",
        project: "cedar-site",
        runs: Runs::Cli("priya-agency"),
        status: SessionStatus::Finished,
        started_ago: 19 * HOUR,
        last_ago: 18 * HOUR + 5 * MIN,
        turns: (
            "Build the new hero section for cedar-site",
            "The hero section is in, responsive down to 320 px.",
        ),
    });
    s.ended("cedar-site", "priya-agency", 2, 2);
    s.ended("agency-tools", "priya-gpt", 2, 3);
    s.note("birch-mobile-api: push-notifs plus 5 unnamed ended Mon\u{2013}Tue; cedar-site: hero section plus 2 unnamed; agency-tools: 2 unnamed on ChatGPT Pro");
    s.pool(
        "Birch launch",
        &["push-notifs"],
        &[
            ("push notifications", TaskStatus::InProgress, None),
            ("App Store screenshots", TaskStatus::Ready, None),
            ("privacy manifest", TaskStatus::Done, None),
        ],
    );
    let nine = s.at("9:00 AM (report)", HOUR + 20 * MIN);
    s.report(
        nine,
        &[
            "push-notifs asks you which APNs key.",
            "Birch \u{b7} Claude is at 92% of its 5-hour window.",
            "2 finished yesterday: hero section (cedar-site) and a birch-mobile-api session.",
        ],
    );
    let three_weeks = s.at("3 weeks ago (told: client rules)", 21 * DAY);
    s.told("Alder's account is only for alder-portal", three_weeks);
    s.told("Cedar bills through the agency account", three_weeks);
    let birch = s.project("birch-mobile-api").0;
    s.acts(("opened", "feed"), ("project", &birch, None), 12, 18);
    s.acts(("asked", "bot"), ("project", &birch, None), 4, 10);
    s.learn();
    let friday = s.at(
        "Friday 4:00 PM (reminder)",
        -(2 * DAY + 5 * HOUR + 40 * MIN),
    );
    s.reminder(friday, "send Birch the weekly summary");
    s.look();
    s.fx
}

#[cfg(test)]
mod tests {
    use crate::features::ai::tools::reads::{SpendAsk, SpendPeriod};

    /// Must 35: Bot's spend read finds last month (November) in Priya's
    /// fixture, each Account's estimate as seeded, and this month's apart.
    #[test]
    fn last_months_usage_is_read_as_last_month() {
        let fx = super::build();
        let read = |period| {
            crate::features::bot::cost::lines(
                &fx.state,
                &SpendAsk {
                    period,
                    ..SpendAsk::default()
                },
                fx.now,
            )
            .join("\n")
        };
        let last = read(SpendPeriod::LastMonth);
        for figure in ["November", "$1,290.00", "$455.00", "$520.00"] {
            assert!(last.contains(figure), "{figure}: {last}");
        }
        assert!(!last.contains("$1,410.00"), "{last}");
        let this = read(SpendPeriod::ThisMonth);
        assert!(
            this.contains("$1,410.00") && !this.contains("$1,290.00"),
            "{this}"
        );
    }
}

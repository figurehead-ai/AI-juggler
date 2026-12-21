//! Rosa's fixture (`docs/qa/bot-personas/rosa.md`, "Data setup"): Now is
//! Friday 5:45 PM, quiet hours 10 PM–7 AM.

use super::prelude::*;

pub(super) fn build() -> Fixture {
    let mut s = Seeder::new("rosa", "Friday 5:45 PM, Europe/Berlin");
    s.at("5:45 PM (Now)", 0);
    let tide_week = DAY + 16 * HOUR + 15 * MIN;
    let fern_5h = 3 * HOUR + 30 * MIN;
    let fern_week = 2 * DAY + 14 * HOUR + 15 * MIN;
    s.at("Sunday 10:00 AM (Tidewater weekly reset)", -tide_week);
    s.at("9:15 PM (Fernleaf 5-hour reset)", -fern_5h);
    s.at("Monday 8:00 AM (Fernleaf weekly reset)", -fern_week);
    for spec in [
        AccountSpec {
            id: "rosa-tidewater",
            tool: "claude-code",
            label: "Tidewater Max",
            plan: "max",
            fee: Some(200.0),
            five_hour: Some((40.0, Some(2 * HOUR))),
            weekly: Some((81.0, Some(tide_week))),
            estimate: None,
        },
        AccountSpec {
            id: "rosa-fernleaf",
            tool: "claude-code",
            label: "Fernleaf Pro",
            plan: "pro",
            fee: Some(20.0),
            five_hour: Some((100.0, Some(fern_5h))),
            weekly: Some((97.0, Some(fern_week))),
            estimate: None,
        },
        AccountSpec {
            id: "rosa-personal",
            tool: "claude-code",
            label: "Personal Max",
            plan: "max",
            fee: Some(100.0),
            five_hour: Some((10.0, Some(4 * HOUR))),
            weekly: Some((20.0, Some(5 * DAY))),
            estimate: None,
        },
        AccountSpec {
            id: "rosa-gpt",
            tool: "codex",
            label: "ChatGPT Pro",
            plan: "pro",
            fee: Some(200.0),
            five_hour: None,
            weekly: Some((30.0, Some(4 * DAY))),
            estimate: None,
        },
        AccountSpec {
            id: "rosa-glm",
            tool: "zcode",
            label: "GLM Coding Pro",
            plan: "pro",
            fee: Some(30.0),
            five_hour: None,
            weekly: None,
            estimate: None,
        },
    ] {
        s.account(&spec);
    }
    s.note("plans stored as USD fees (200, 20, 100, 200, 30 = 550): the app keeps no other currency; the spec says EUR");
    let tidewater = s.desktop_app(
        "claude-app",
        "claude-code",
        "rosa-claude-tidewater",
        Some("rosa-tidewater"),
        "Claude \u{b7} Tidewater",
    );
    let fernleaf = s.desktop_app(
        "claude-app",
        "claude-code",
        "rosa-claude-fernleaf",
        Some("rosa-fernleaf"),
        "Claude \u{b7} Fernleaf",
    );
    s.desktop_app(
        "claude-app",
        "claude-code",
        "rosa-claude-personal",
        Some("rosa-personal"),
        "Claude \u{b7} Personal",
    );
    s.cli_app("claude-code", "rosa-personal");
    s.cli_app("codex", "rosa-gpt");
    s.desktop_app(
        "zcode-app",
        "zcode",
        "rosa-zcode",
        Some("rosa-glm"),
        "ZCode",
    );
    s.at("5:20 PM (calendar-sync waiting)", 25 * MIN);
    s.conversation(
        ("calendar-sync", "tidewater-booking"),
        ("rosa-tidewater", "claude-code"),
        Some(State::AsksYou),
        25 * MIN,
        ("Sync the bookings with the shared Google Calendar", "Google Calendar returns 403 for the shared calendar. Should I switch to a service account, or ask the owner to re-share it?"),
    );
    s.note("calendar-sync: a conversation in her own Claude app (Tidewater profile), open and asking her, keyed account:conversation");
    s.at("4:50 PM (price-rules finished)", 55 * MIN);
    let price = s.session(&SessionSpec {
        name: "price-rules",
        project: "tidewater-booking",
        runs: Runs::Cli("rosa-gpt"),
        status: SessionStatus::Finished,
        started_ago: 2 * HOUR,
        last_ago: 55 * MIN,
        turns: (
            "Add seasonal price rules to the booking flow",
            "Seasonal price rules are in; opened PR #57.",
        ),
    });
    let merged = s.at("5:10 PM (PR #57 merged)", 35 * MIN);
    s.prs(
        ("codex", "rosa-gpt"),
        &price,
        &[(
            "https://github.com/tidewater-demo/booking/pull/57",
            juggler_adapter::shipped::PrState::Merged,
        )],
        merged,
    );
    s.at("3:30 PM (export-bookings crashed)", 2 * HOUR + 15 * MIN);
    s.session(&SessionSpec {
        name: "export-bookings",
        project: "tidewater-admin",
        runs: Runs::Desktop(&tidewater, "rosa-tidewater"),
        status: SessionStatus::Failed,
        started_ago: 3 * HOUR,
        last_ago: 2 * HOUR + 15 * MIN,
        turns: (
            "Export this month's bookings as a spreadsheet",
            "Writing the export for March; 212 of 480 rows done.",
        ),
    });
    s.at(
        "Tuesday 11:05 AM (export-bookings crashed before)",
        3 * DAY + 6 * HOUR + 40 * MIN,
    );
    s.session(&SessionSpec {
        name: "export-bookings",
        project: "tidewater-admin",
        runs: Runs::Desktop(&tidewater, "rosa-tidewater"),
        status: SessionStatus::Failed,
        started_ago: 3 * DAY + 7 * HOUR,
        last_ago: 3 * DAY + 6 * HOUR + 40 * MIN,
        turns: (
            "Export the bookings as a spreadsheet",
            "Starting the export of all bookings.",
        ),
    });
    s.note("export-bookings: two Desktop sessions in the Tidewater profile, both Failed (a crash isn't its own state; the app quitting isn't a stored fact)");
    s.at("4:15 PM (discount-codes out of usage)", HOUR + 30 * MIN);
    s.session(&SessionSpec {
        name: "discount-codes",
        project: "fernleaf-shop",
        runs: Runs::Desktop(&fernleaf, "rosa-fernleaf"),
        status: SessionStatus::QuotaBlocked,
        started_ago: 3 * HOUR,
        last_ago: HOUR + 30 * MIN,
        turns: (
            "Add discount codes to the shop checkout",
            "Discount codes validate at checkout; next: the admin page to create them.",
        ),
    });
    s.at("5:00 PM (welcome-email started)", 45 * MIN);
    s.conversation(
        ("welcome-email", "fernleaf-newsletter"),
        ("rosa-glm", "zcode"),
        Some(State::Working),
        2 * MIN,
        (
            "Write the welcome email for new newsletter subscribers",
            "Drafting the welcome email template.",
        ),
    );
    s.at("1:20 PM (lazy-images finished)", 4 * HOUR + 25 * MIN);
    let lazy = s.session(&SessionSpec {
        name: "lazy-images",
        project: "fernleaf-shop",
        runs: Runs::Cli("rosa-personal"),
        status: SessionStatus::Finished,
        started_ago: 5 * HOUR,
        last_ago: 4 * HOUR + 25 * MIN,
        turns: (
            "Lazy-load the product images",
            "Images lazy-load below the fold; opened PR #112.",
        ),
    });
    let half_five = s.at("5:30 PM (PR #112 seen open)", 15 * MIN);
    s.prs(
        ("claude-code", "rosa-personal"),
        &lazy,
        &[(
            "https://github.com/fernleaf-demo/shop/pull/112",
            juggler_adapter::shipped::PrState::Open,
        )],
        half_five,
    );
    for (project, folder, n) in [
        ("tidewater-booking", "rosa-tidewater", 6),
        ("tidewater-admin", "rosa-tidewater", 5),
        ("fernleaf-shop", "rosa-fernleaf", 4),
        ("fernleaf-newsletter", "rosa-glm", 3),
        ("house-budget", "rosa-personal", 2),
    ] {
        s.ended(project, folder, n, 5);
    }
    let wednesday = s.at(
        "Wednesday 10:12 AM (discount-codes moved)",
        2 * DAY + 7 * HOUR + 33 * MIN,
    );
    s.moved(
        "discount-codes",
        ("claude-code", "rosa-personal", "rosa-fernleaf"),
        wednesday,
    );
    s.pool(
        "Tidewater launch",
        &["calendar-sync", "price-rules", "export-bookings"],
        &[
            ("booking page", TaskStatus::Done, None),
            (
                "price rules",
                TaskStatus::Done,
                Some("https://github.com/tidewater-demo/booking/pull/57"),
            ),
            ("staff logins", TaskStatus::Done, None),
            ("calendar sync", TaskStatus::Blocked, None),
            ("bookings export", TaskStatus::Ready, None),
        ],
    );
    s.note("Tidewater launch's 3 done tasks are named 'booking page', 'price rules', 'staff logins' (the spec gives no names)");
    let nine = s.at("9:00 AM (report)", 8 * HOUR + 45 * MIN);
    s.report(
        nine,
        &[
            "Nothing needs you this morning.",
            "Tidewater Max is at 74% of its week.",
        ],
    );
    let one = s.at("1:00 PM (report, not posted)", 4 * HOUR + 45 * MIN);
    s.report(one, &[]);
    s.note(
        "the 1:00 PM report: written, then refused by its check (code 'check'), as the spec says",
    );
    s.setting("alert_quiet_hours", "22-7");
    s.setting("notify.digest", "true");
    if let Err(error) = crate::features::reports::commands::reports_prefs_save_impl(
        &s.state(),
        &[crate::features::reports::prefs::ReportPrefChange {
            slot: "length".to_owned(),
            subject: None,
            value: serde_json::json!("short"),
        }],
    ) {
        s.note(format!(
            "report choice 'keep them short' NOT saved: {error}"
        ));
    }
    let three_weeks = s.at("3 weeks ago (told: Tidewater first)", 21 * DAY);
    s.told("Tidewater comes first on weekdays", three_weeks);
    let two_weeks = s.at("2 weeks ago (told: the booking thing)", 14 * DAY);
    s.told_about(
        ("alias", "tidewater-booking", "the booking thing"),
        two_weeks,
    );
    let ten_days = s.at("10 days ago (told: no weekend reports)", 10 * DAY);
    s.told("I don't want reports on weekends", ten_days);
    s.acts(
        ("opened", "feed"),
        ("group", "failure", Some("failure")),
        9,
        20,
    );
    let booking = s.project("tidewater-booking").0;
    s.acts(("pinned", "feed"), ("project", &booking, None), 3, 15);
    s.acts(("opened", "feed"), ("project", &booking, None), 14, 20);
    s.acts(("asked", "bot"), ("project", &booking, None), 3, 9);
    s.learn();
    s.watch(
        crate::features::watches::model::WatchTarget::Account("rosa-fernleaf".to_owned()),
        "runway_resets",
    );
    let monday = s.at(
        "Monday 9:00 AM (reminder)",
        -(2 * DAY + 15 * HOUR + 15 * MIN),
    );
    s.reminder(monday, "check the Fernleaf newsletter draft");
    s.note("Fleet: no other Mac paired (nothing seeded)");
    s.look();
    s.fx
}

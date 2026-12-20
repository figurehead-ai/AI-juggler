//! Maya's fixture (`docs/qa/bot-personas/maya.md`, "Data setup"): Now is
//! Tuesday 1:05 PM.

use super::prelude::*;

pub(super) fn build() -> Fixture {
    let mut s = Seeder::new("maya", "Tuesday 1:05 PM, Europe/Lisbon");
    s.at("1:05 PM (Now)", 0);
    let work_5h = HOUR * 2 + 5 * MIN;
    let work_week = DAY + 19 * HOUR + 55 * MIN;
    let personal_5h = 4 * HOUR + 35 * MIN;
    let personal_week = 3 * DAY + 21 * HOUR + 55 * MIN;
    let plus_week = 3 * DAY + 18 * HOUR + 55 * MIN;
    s.at("3:10 PM (Work Max 5-hour reset)", -work_5h);
    s.at("Thursday 9:00 AM (Work Max weekly reset)", -work_week);
    s.at("5:40 PM (Personal Max 5-hour reset)", -personal_5h);
    s.at(
        "Saturday 11:00 AM (Personal Max weekly reset)",
        -personal_week,
    );
    s.at("Saturday 8:00 AM (ChatGPT Plus weekly reset)", -plus_week);
    for spec in [
        AccountSpec {
            id: "maya-work",
            tool: "claude-code",
            label: "Work Max",
            plan: "max",
            fee: Some(100.0),
            five_hour: Some((96.0, Some(work_5h))),
            weekly: Some((71.0, Some(work_week))),
            estimate: Some(820.0),
        },
        AccountSpec {
            id: "maya-personal",
            tool: "claude-code",
            label: "Personal Max",
            plan: "max",
            fee: Some(100.0),
            five_hour: Some((22.0, Some(personal_5h))),
            weekly: Some((38.0, Some(personal_week))),
            estimate: Some(260.0),
        },
        AccountSpec {
            id: "maya-plus",
            tool: "codex",
            label: "ChatGPT Plus",
            plan: "plus",
            fee: Some(20.0),
            five_hour: Some((10.0, None)),
            weekly: Some((55.0, Some(plus_week))),
            estimate: None,
        },
    ] {
        s.account(&spec);
    }
    s.note("plans are stored as USD fees (100, 100, 20): the app keeps no other currency; the spec says EUR 220");
    s.note("ChatGPT Plus: no estimate (not measured), as the spec says");
    s.cli_app("claude-code", "maya-work");
    s.cli_app("claude-code", "maya-personal");
    s.cli_app("codex", "maya-plus");
    let _work_app = s.desktop_app(
        "claude-app",
        "claude-code",
        "maya-claude-work",
        Some("maya-work"),
        "Claude \u{b7} Work",
    );
    let _personal_app = s.desktop_app(
        "claude-app",
        "claude-code",
        "maya-claude-personal",
        Some("maya-personal"),
        "Claude \u{b7} Personal",
    );
    s.desktop_app(
        "codex-app",
        "codex",
        "maya-chatgpt",
        Some("maya-plus"),
        "ChatGPT",
    );
    s.note("the Claude app profiles share their Account's folder with the CLI (one folder per Account, so Bot's Accounts are the spec's 3)");
    s.at("12:58 PM (billing-migration out of usage)", 7 * MIN);
    s.session(&SessionSpec {
        name: "billing-migration",
        project: "shop",
        runs: Runs::Cli("maya-work"),
        status: SessionStatus::QuotaBlocked,
        started_ago: HOUR + 20 * MIN,
        last_ago: 7 * MIN,
        turns: (
            "Migrate the Stripe webhook handlers to the new billing API",
            "Migrated 3 of 5 webhook handlers; next: refund.updated and payout.paid.",
        ),
    });
    s.note("billing-migration's todo list (5, 3 done) isn't seeded: no store holds a session's todo list outside its tool's transcript");
    s.at("12:40 PM (checkout-tests waiting)", 25 * MIN);
    s.conversation(
        ("checkout-tests", "shop"),
        ("maya-personal", "claude-code"),
        Some(State::AsksYou),
        25 * MIN,
        (
            "Clean up the checkout tests",
            "Should I delete the old Stripe test fixtures or keep them for the legacy path?",
        ),
    );
    s.note("checkout-tests: a conversation in her own Claude app (Personal profile), open and asking her, keyed account:conversation");
    s.at("12:30 PM (blog-rss started)", 35 * MIN);
    s.at("1:03 PM (blog-rss last activity)", 2 * MIN);
    s.session(&SessionSpec {
        name: "blog-rss",
        project: "blog",
        runs: Runs::Cli("maya-plus"),
        status: SessionStatus::Running,
        started_ago: 35 * MIN,
        last_ago: 2 * MIN,
        turns: (
            "Add an RSS feed to the blog",
            "Wrote the feed builder; now adding the /rss.xml route.",
        ),
    });
    s.at("11:15 AM (invoice-pdf ended)", HOUR + 50 * MIN);
    s.session(&SessionSpec {
        name: "invoice-pdf",
        project: "invoice-cli",
        runs: Runs::Cli("maya-personal"),
        status: SessionStatus::Finished,
        started_ago: 2 * HOUR + 35 * MIN,
        last_ago: HOUR + 50 * MIN,
        turns: (
            "Add PDF export to invoice-cli",
            "Added PDF export; 14 tests pass.",
        ),
    });
    s.at(
        "yesterday 6:20 PM (search-page ended)",
        18 * HOUR + 45 * MIN,
    );
    s.session(&SessionSpec {
        name: "search-page",
        project: "shop",
        runs: Runs::Cli("maya-personal"),
        status: SessionStatus::Finished,
        started_ago: 20 * HOUR,
        last_ago: 18 * HOUR + 45 * MIN,
        turns: (
            "Build the product search page",
            "The search page filters by category and price; tests pass.",
        ),
    });
    s.ended("shop", "maya-work", 7, 7);
    s.ended("blog", "maya-plus", 3, 7);
    s.ended("invoice-cli", "maya-personal", 2, 7);
    let thursday = s.at(
        "last Thursday 4:02 PM (search-page moved)",
        4 * DAY + 21 * HOUR + 3 * MIN,
    );
    s.moved(
        "search-page",
        ("claude-code", "maya-work", "maya-personal"),
        thursday,
    );
    s.note("the move's 'carried: transcript, todo list; not carried: running subagents' isn't a stored fact; the Moves record holds what moved and where");
    let nine = s.at("9:00 AM (report)", 4 * HOUR + 5 * MIN);
    s.report(
        nine,
        &["Overnight: nothing ran.", "Work Max is at 61% of its week."],
    );
    let one = s.at("1:00 PM (report)", 5 * MIN);
    s.report(
        one,
        &[
            "billing-migration stopped: Work Max is out until 3:10 PM.",
            "checkout-tests asks you: delete or keep the old Stripe fixtures.",
            "invoice-pdf finished, 14 tests pass.",
        ],
    );
    s.note("reports: the sentences say the spec's clock times (3:10 PM) as written; the time map shows where 3:10 PM landed this run");
    let two_weeks = s.at("2 weeks ago (told: shop matters most)", 14 * DAY);
    s.told_about(("focus", "shop", "shop matters most"), two_weeks);
    let five_days = s.at("5 days ago (told: the stripe one)", 5 * DAY);
    s.told_about(("alias", "checkout-tests", "the stripe one"), five_days);
    let week = s.at("1 week ago (told: PRs in the morning)", 7 * DAY);
    s.told("I review PRs in the morning", week);
    // Noticed, early sign: three opens of usage posts today. The spec's
    // "You open Accounts first most mornings" isn't a signal the app
    // records (screen opens aren't observed); the bank now names this one.
    s.acts(("opened", "feed"), ("group", "usage", Some("usage")), 3, 0);
    s.learn();
    s.watch(
        crate::features::watches::model::WatchTarget::Account("maya-work".to_owned()),
        "runway_resets",
    );
    s.setting("notify.waiting", "false");
    s.note("\"waiting on you\" notifications off (notify.waiting = false; also the app's default)");
    s.note("PRs: none recorded this week, as the spec says");
    s.look();
    s.fx
}

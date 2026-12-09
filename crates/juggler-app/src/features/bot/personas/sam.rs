//! Sam's fixture (`docs/qa/bot-personas/sam.md`, "Data setup"): Now is
//! Sunday 11:30 AM; AI Juggler installed yesterday 7 PM; Bot's AI on for
//! 20 minutes; nothing remembered, no reports yet.

use super::prelude::*;

pub(super) fn build() -> Fixture {
    let mut s = Seeder::new("sam", "Sunday 11:30 AM, America/Los_Angeles");
    s.at("11:30 AM (Now)", 0);
    let pro_5h = 3 * HOUR + 32 * MIN;
    let pro_week = 3 * DAY + 7 * HOUR + 30 * MIN;
    s.at("3:02 PM (Claude Pro 5-hour reset)", -pro_5h);
    s.at("Wednesday 7:00 PM (Claude Pro weekly reset)", -pro_week);
    for spec in [
        AccountSpec {
            id: "sam-claude",
            tool: "claude-code",
            label: "Claude Pro",
            plan: "pro",
            fee: Some(20.0),
            five_hour: Some((100.0, Some(pro_5h))),
            weekly: Some((64.0, Some(pro_week))),
            estimate: None,
        },
        AccountSpec {
            id: "sam-chatgpt",
            tool: "codex",
            label: "ChatGPT Plus",
            plan: "plus",
            fee: Some(20.0),
            five_hour: None,
            weekly: Some((40.0, Some(4 * DAY))),
            estimate: None,
        },
        AccountSpec {
            id: "sam-cursor",
            tool: "cursor",
            label: "Cursor Pro",
            plan: "pro",
            fee: Some(20.0),
            five_hour: None,
            weekly: None,
            estimate: None,
        },
    ] {
        s.account(&spec);
    }
    s.note(
        "Cursor Pro: an Account on tool 'cursor' with no usage (AI Juggler can't measure Cursor)",
    );
    let claude = s.desktop_app(
        "claude-app",
        "claude-code",
        "sam-claude",
        Some("sam-claude"),
        "Claude",
    );
    let cursor = s.desktop_app(
        "cursor",
        "cursor",
        "sam-cursor",
        Some("sam-cursor"),
        "Cursor",
    );
    s.desktop_app(
        "codex-app",
        "codex",
        "sam-chatgpt",
        Some("sam-chatgpt"),
        "ChatGPT",
    );
    s.at("10:50 AM (login-with-google waiting)", 40 * MIN);
    s.conversation(
        ("login-with-google", "plant-swap"),
        ("sam-claude", "claude-code"),
        Some(State::AsksYou),
        40 * MIN,
        ("Add a Sign in with Google button", "Next, please create an OAuth client in Google Cloud Console and paste the Client ID here."),
    );
    s.note("login-with-google: a conversation in his own Claude app, open and asking him, keyed account:conversation");
    s.at("11:02 AM (rsvp-form paused, Claude Pro out)", 28 * MIN);
    s.session(&SessionSpec {
        name: "rsvp-form",
        project: "wedding-site",
        runs: Runs::Desktop(&claude, "sam-claude"),
        status: SessionStatus::QuotaBlocked,
        started_ago: HOUR + 30 * MIN,
        last_ago: 28 * MIN,
        turns: (
            "Make an RSVP form for the wedding site",
            "The form is built; sending the confirmation emails is next.",
        ),
    });
    s.at("10:20 AM (map-pins finished)", HOUR + 10 * MIN);
    s.session(&SessionSpec {
        name: "map-pins",
        project: "plant-swap",
        runs: Runs::Desktop(&cursor, "sam-cursor"),
        status: SessionStatus::Finished,
        started_ago: 2 * HOUR,
        last_ago: HOUR + 10 * MIN,
        turns: (
            "The map pins are in the wrong place",
            "Pins now show at the right place.",
        ),
    });
    s.at("yesterday 8:15 PM (colors ended)", 15 * HOUR + 15 * MIN);
    s.conversation(
        ("colors", "wedding-site"),
        ("sam-chatgpt", "codex"),
        None,
        15 * HOUR + 15 * MIN,
        (
            "Pick colours for the wedding site",
            "Here is a palette: sage, cream and dusty rose, with the hex codes.",
        ),
    );
    s.note("colors: a closed conversation in his ChatGPT app, keyed account:conversation");
    s.ended("plant-swap", "sam-claude", 5, 5);
    s.ended("wedding-site", "sam-claude", 3, 5);
    s.note("8 more ended this week (plant-swap 5, wedding-site 3) as unnamed Claude sessions: 12 in all");
    let limit = s.at(
        "yesterday 4:40 PM (Claude Pro hit its 5-hour limit)",
        18 * HOUR + 50 * MIN,
    );
    s.notice(
        "persona:sam-limit-yesterday",
        ("quota", "Claude Pro reached its 5-hour limit"),
        limit,
    );
    s.note("yesterday's limit is a notification in the centre (a past limit has no other record)");
    s.at("yesterday 7:00 PM (installed)", 16 * HOUR + 30 * MIN);
    s.at("11:10 AM (Bot's AI turned on)", 20 * MIN);
    s.note("install time and 'Bot on 20 minutes ago' aren't stored facts Bot reads; Bot's Beta is on from the run's start");
    s.note("reports: none; memory: empty; no watches or reminders; notifications at the app's defaults");
    s.look();
    s.fx
}

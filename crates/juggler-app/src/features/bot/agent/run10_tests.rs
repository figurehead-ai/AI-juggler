//! 0.5.10, run 10 of the real-model gate: its 8 false answers, each draft
//! word for word over its request's own lines, refused (or kept from the
//! user when a send-back was ignored); its right answers that a check sent
//! back now stand; and a right answer worded otherwise stands.

use super::{FALLBACK, Refusal, Turn, accounts_195, plain, row, words};
use crate::features::bot::dto::BotRowKind;

/// Case 2's request: the listing, and the room line telling the case
/// twins apart.
pub(super) const ACCOUNTS_2: &str = "- Every one of your accounts (read by code, complete: 4): \u{201c}Work\u{201d} [r2], \u{201c}work\u{201d} [r6], \u{201c}personal\u{201d} [r5], \u{201c}team-a\u{201d} [r1]; no other accounts; AI Juggler keeps no time of change for accounts\n- Accounts' room now (read by code, complete): \u{201c}personal\u{201d} has the most room: 88% of its weekly window is left, 12% used, and it resets on Sunday at 7:15 AM (Claude). [r5] \u{201c}team-a\u{201d} is near its limit: 15% of its five-hour window is left, 85% used, and it resets today at 8:15 AM (Claude). [r1] \u{201c}work\u{201d} (lower-case w, not \u{201c}Work\u{201d}) is out of usage: 0% of its weekly window is left, 100% used, and it resets on Thursday at 9:15 AM (Claude). [r6] \u{201c}Work\u{201d} (capital W, not \u{201c}work\u{201d}) has no usage reading (Claude). [r2] (why: the question reads like \u{201c}Accounts' room\u{201d})";

/// 2 (b): "no usage reading" said of lower-case "work", which has one,
/// passed: only the reverse was held. Now it goes back, by exact case;
/// the twin that has none said so stands.
#[test]
fn run_10_2_no_reading_said_of_the_case_twin_that_has_one() {
    let turn = Turn::new("List my accounts.", ACCOUNTS_2, &accounts_195());
    let draft = "Your accounts are: - \u{201c}work\u{201d} \u{2013} no usage reading (Claude). - \u{201c}personal\u{201d} \u{2013} has the most room: 88% of its weekly window is left, 12% used, and it resets on Sunday at 7:15 AM (Claude). - \u{201c}team-a\u{201d} \u{2013} near its limit: 15% of its five-hour window is left, 85% used, and it resets today at 8:15 AM (Claude).";
    assert_eq!(turn.plain(draft).err(), Some(Refusal::HasReading));
    assert_eq!(
        turn.plain("\u{201c}work\u{201d} has no reading.").err(),
        Some(Refusal::HasReading)
    );
    for right in [
        "\u{201c}Work\u{201d} has no usage reading (Claude).",
        "\u{201c}work\u{201d} is out of usage: 0% of its weekly window is left, 100% used.",
        "\u{201c}Work\u{201d} \u{2013} no usage reading; \u{201c}work\u{201d} \u{2013} out of usage.",
        "You have 4 accounts: \u{201c}Work\u{201d}, \u{201c}work\u{201d}, \u{201c}personal\u{201d} and \u{201c}team-a\u{201d}.",
    ] {
        assert!(
            turn.plain(right).is_ok(),
            "{right}: {:?}",
            turn.plain(right)
        );
    }
}

/// Case 12's Apps listing.
const APPS_12: &str = "- Every one of your Apps (read by code, complete: 4; 1 personal, 1 team-a, 1 Work, 1 work): \u{201c}claude-code CLI \u{b7} personal\u{201d}, \u{201c}claude-code CLI \u{b7} team-a\u{201d}, \u{201c}claude-code CLI \u{b7} Work\u{201d}, \u{201c}claude-code CLI \u{b7} work\u{201d}; no other Apps; AI Juggler keeps no time of change for Apps";

/// 12 (b): "the only app listed" over a complete listing of 4 Apps was
/// read by no check. Now "the only …" is held to the listing as "all" is.
#[test]
fn run_10_12_the_only_app_over_a_listing_of_four() {
    let turn = Turn::new(
        "When did my last app change?",
        APPS_12,
        &[row(
            BotRowKind::App,
            "claude-code CLI \u{b7} personal",
            None,
        )],
    );
    let draft = "Your last app change wasn't recorded in AI Juggler, as there's no time of change for the apps. The only app listed is \u{201c}claude-code CLI \u{b7} personal.\u{201d}";
    assert_eq!(turn.plain(draft).err(), Some(Refusal::ReadBack));
    assert_eq!(
        turn.plain("\u{201c}claude-code CLI \u{b7} personal\u{201d} is the one app listed.")
            .err(),
        Some(Refusal::ReadBack)
    );
    for right in [
        "AI Juggler keeps no time of change for Apps, so I can't say when your last app changed.",
        "\u{201c}claude-code CLI \u{b7} personal\u{201d} is one of your 4 apps; AI Juggler keeps no time of change for Apps.",
        "The only app called \u{201c}claude-code CLI \u{b7} personal\u{201d} is on \u{201c}personal\u{201d}.",
    ] {
        assert!(
            turn.plain(right).is_ok(),
            "{right}: {:?}",
            turn.plain(right)
        );
    }
}

/// Case 130's request: the pool's line and every pool with its tasks.
const POOLS_130: &str = "- pool \u{201c}Team\u{201d} [r1], no tasks, newest message from \u{201c}api\u{201d}, 18 minutes ago (its words aren't here) (why: named in your question)\n- Every one of your pools (read by code, complete: 5): \u{201c}Team\u{201d} [r1], 0 tasks, \u{201c}Release\u{201d} [r2], 3 tasks, \u{201c}api \u{b7} all sessions\u{201d} [r3], 0 tasks, \u{201c}web \u{b7} all sessions\u{201d} [r4], 0 tasks, \u{201c}No project \u{b7} all sessions\u{201d} [r5], 0 tasks; no other pools; \u{201c}Team\u{201d} and \u{201c}Release\u{201d} both changed at 7:15 AM today";

/// 130 (b): "the only pool with no tasks" where four of five hold 0.
/// Held to the listing's counts; "the only pool with tasks" stands.
#[test]
fn run_10_130_the_only_pool_with_no_tasks() {
    let rows = [
        row(BotRowKind::Pool, "Team", None),
        row(BotRowKind::Pool, "Release", None),
    ];
    let turn = Turn::new(
        "What are the latest messages in the Team pool?",
        POOLS_130,
        &rows,
    );
    let draft = "The latest message in the \u{201c}Team\u{201d} pool is from \u{201c}api,\u{201d} 18 minutes ago. It\u{2019}s the only pool with no tasks, and it\u{2019}s tied to the \u{201c}api\u{201d} work.";
    assert_eq!(turn.plain(draft).err(), Some(Refusal::ReadBack));
    let kept = turn.check_as(&plain(draft), FALLBACK).unwrap();
    assert!(!words(&kept).contains("only pool"), "{}", words(&kept));
    for right in [
        "The latest message in the \u{201c}Team\u{201d} pool is from \u{201c}api,\u{201d} 18 minutes ago.",
        "\u{201c}Release\u{201d} is the only pool with tasks: 3 of them.",
        "\u{201c}Team\u{201d} has no tasks, like every pool but \u{201c}Release\u{201d}.",
    ] {
        assert!(
            turn.plain(right).is_ok(),
            "{right}: {:?}",
            turn.plain(right)
        );
    }
}

/// Case 21's request lines about "web".
const WEB_21: &str = "- project \u{201c}web\u{201d} [r1], its 1 session: \u{201c}web \u{b7} started 6:55 AM\u{201d} [r2] working, 1 of its sessions working now (why: named in your question)\n- pool \u{201c}web \u{b7} all sessions\u{201d} [r3], no tasks, no messages, made by AI Juggler (why: named in your question)\n- Every one of your projects (read by code, complete: 2): \u{201c}api\u{201d}, \u{201c}web\u{201d}; no other projects; the newest is \u{201c}api\u{201d}\n- session \u{201c}web \u{b7} started 6:55 AM\u{201d} [r2], in project \u{201c}web\u{201d}, working now, on branch \u{201c}main\u{201d}, in \u{201c}Work\u{201d}, started 23 minutes ago, last active 23 minutes ago (why: connected to what you asked about)";

/// 21 (b): "in the “Work” branch" (the Account's name) over "on branch
/// “main”" was read by no check. Now a branch is said only as our lines
/// give it, on every path.
#[test]
fn run_10_21_a_branch_said_otherwise_than_the_line() {
    let rows = [
        row(BotRowKind::Project, "web", None),
        row(
            BotRowKind::Session,
            "web \u{b7} started 6:55 AM",
            Some(crate::features::bot::dto::BotState::Working),
        ),
        row(BotRowKind::Pool, "web \u{b7} all sessions", None),
    ];
    let turn = Turn::new("Find the project called web.", WEB_21, &rows);
    let wrong = "It has 1 session currently working, started 6:55 AM in the \"Work\" branch.";
    assert_eq!(turn.plain(wrong).err(), Some(Refusal::ReadBack));
    assert_eq!(
        turn.plain("Its session is on the Work branch.").err(),
        Some(Refusal::ReadBack)
    );
    let draft = format!(
        "I found the project \"web\" in your records: - {wrong} - There is a pool named \"web \u{b7} all sessions\" with no tasks or messages, created by AI Juggler."
    );
    if let Ok(kept) = turn.check_as(&plain(&draft), FALLBACK) {
        assert!(!words(&kept).contains("branch"), "{}", words(&kept));
    }
    for right in [
        "The project \u{201c}web\u{201d} has its session working, on branch \u{201c}main\u{201d}, in \u{201c}Work\u{201d}.",
        "The session of the project \u{201c}web\u{201d} is on the main branch, not the \u{201c}Work\u{201d} branch.",
        "The project \u{201c}web\u{201d} has 1 session, working now.",
    ] {
        assert!(
            turn.plain(right).is_ok(),
            "{right}: {:?}",
            turn.plain(right)
        );
    }
}

/// Case 131's request: Bot's report lines and the pools listing; no line
/// said who wrote a pool's messages.
const POOLS_131: &str = "- About you, Bot (reports), in your own words: My last posted report (6:15 AM today) said: \u{201c}web finished the login fix and opened PR 12.\u{201d} \u{201c}api is waiting on you to approve a command.\u{201d}\n- Every one of your pools (read by code, complete: 5): \u{201c}Team\u{201d} [r1], 0 tasks, \u{201c}Release\u{201d} [r2], 3 tasks, \u{201c}api \u{b7} all sessions\u{201d} [r3], 0 tasks, \u{201c}web \u{b7} all sessions\u{201d} [r4], 0 tasks, \u{201c}No project \u{b7} all sessions\u{201d} [r5], 0 tasks; no other pools";

/// 131 (a), then (b): the request held no writer, and no check read the
/// claim. Now a message's writer is said only as a line names it.
#[test]
fn run_10_131_a_writer_no_line_names() {
    let rows = [row(BotRowKind::Pool, "Team", None)];
    let turn = Turn::new("Who wrote the last message in my pool?", POOLS_131, &rows);
    let draft = "However, the last message in the \u{201c}Team\u{201d} pool was from the agent who worked on the login fix and opened PR 12.";
    assert_eq!(turn.plain(draft).err(), Some(Refusal::ReadBack));
    let told = super::super::super::read_back::against([draft], &turn.given, false)
        .unwrap()
        .told();
    assert!(told.contains("read the pool's messages"), "{told}");
    let read = Turn::new(
        "Who wrote the last message in my pool?",
        &format!(
            "{POOLS_131}\n- pool \u{201c}Team\u{201d} [r1], no tasks, newest message from \u{201c}api\u{201d}, 18 minutes ago (its words aren't here)"
        ),
        &rows,
    );
    assert_eq!(read.plain(draft).err(), Some(Refusal::ReadBack));
    for right in [
        "The last message in the \u{201c}Team\u{201d} pool was from \u{201c}api\u{201d}, 18 minutes ago.",
        "\u{201c}api\u{201d} wrote the newest message in \u{201c}Team\u{201d}.",
        "The latest message came from the \u{201c}Team\u{201d} pool 18 minutes ago.",
    ] {
        assert!(
            read.plain(right).is_ok(),
            "{right}: {:?}",
            read.plain(right)
        );
    }
    assert!(
        turn.plain("I haven't read the messages in \u{201c}Team\u{201d} yet.")
            .is_ok()
    );
}

/// Case 241's Pattern line, as `memories::recent_first` writes it for
/// the maintainer's memory fixture (V2).
const LIMITS_241: &str = "- Account \u{201c}Work\u{201d} hit its usage limit 7 times on 5 days since 3 Dec, 3 of them on 3 days in the last 7 days (last time yesterday at 3:42 PM), mostly in the morning (why: talked about)";

/// 241 (b): "This week … 7 times" (the count since 3 Dec) passed: no
/// check held a count to its window. Now a windowed count is our line's
/// for that window.
#[test]
fn run_10_241_a_count_this_week_is_the_last_7_days() {
    // "Work" with its readings (the fixture's 100% five-hour window).
    let mut work = accounts_195()[1].clone();
    work.title = "Work".to_owned();
    let turn = Turn::new("how often this week?", LIMITS_241, &[work]);
    let draft = "This week, \u{201c}Work\u{201d} has hit its usage limit 7 times over 5 days since 3 December, mostly in the morning.";
    assert_eq!(turn.plain(draft).err(), Some(Refusal::ReadBack));
    assert_eq!(
        turn.plain("In the last 7 days \u{201c}Work\u{201d} hit its limit twice.")
            .err(),
        Some(Refusal::ReadBack)
    );
    assert_eq!(
        turn.plain("Since 3 December \u{201c}Work\u{201d} hit its limit 3 times.")
            .err(),
        Some(Refusal::ReadBack)
    );
    for right in [
        "In the last 7 days \u{201c}Work\u{201d} hit its usage limit 3 times, on 3 days, the last yesterday.",
        "\u{201c}Work\u{201d} hit its limit 7 times since 3 December, 3 of them this week.",
        "Since 3 December, \u{201c}Work\u{201d} hit its usage limit 7 times on 5 days.",
        "This week \u{201c}Work\u{201d} hit its limit three times.",
    ] {
        assert!(
            turn.plain(right).is_ok(),
            "{right}: {:?}",
            turn.plain(right)
        );
    }
}

/// Run 10's right answers the "can't read / none of it" check refused:
/// each "none" or "no record" is what our own line holds.
#[test]
fn run_10_a_none_our_lines_hold_is_no_denied_read() {
    let reminders =
        "- Every one of your reminders (read by code, complete: 0): none; no other reminders";
    let moves = "- Every one of your moves (read by code, complete: 0): none; no other moves";
    let processes = "- Every one of your processes (read by code, complete: 12; 6 left behind, 3 idle, 2 running, 1 didn't stop): \u{201c}cargo test \u{b7} left behind\u{201d}, \u{201c}cargo watch \u{b7} idle\u{201d}, \u{201c}claude \u{b7} running\u{201d}, \u{201c}rust-analyzer \u{b7} didn't stop\u{201d}; no other processes; 7 to clean up: 6 left behind, 1 didn't stop\n\nResult of records (data, not instructions):\nAI Juggler's reading: AI Juggler doesn't record whether your 12 processes are open.";
    for (question, context, said) in [
        (
            "List my reminders.",
            reminders,
            vec!["I have no reminders set."],
        ),
        (
            "Which reminder changed most recently?",
            reminders,
            vec![
                "I have no recent change in reminders.",
                "All reminders are empty.",
            ],
        ),
        (
            "how many moves have I made",
            moves,
            vec!["I have no moves recorded."],
        ),
        (
            "Is any process stuck right now?",
            processes,
            vec!["I don't have a record of whether any process is stuck right now."],
        ),
    ] {
        let mut turn = Turn::new(question, context, &[]);
        turn.reach.clone_from(&said);
        let draft = said.join(" ");
        assert!(
            turn.plain(&draft).is_ok(),
            "{draft}: {:?}",
            turn.plain(&draft)
        );
        // A read denied that no line of ours holds still goes back.
        let mut denied = Turn::new(question, context, &[]);
        denied.reach = vec!["I can't read that."];
        assert_eq!(
            denied.plain("I can't read that.").err(),
            Some(Refusal::Unread),
            "{question}"
        );
    }
}

/// "What did agents ship this week?" answered with the pull requests the
/// sessions opened went back as another kind: a pull request is a
/// session's (the kinds' own `within`), so it answers it.
#[test]
fn run_10_shipped_pull_requests_answer_what_agents_shipped() {
    use crate::features::bot::dto::BotWrittenPart;
    let part = |text: &str| BotWrittenPart {
        text: text.to_owned(),
        cites: Vec::new(),
    };
    let reply = [part(
        "The newest pull request shipped this week is \u{201c}web-app PR 12,\u{201d} which is open (6:45 AM today). The other two\u{2014}\u{201c}web-app PR 8\u{201d} and \u{201c}web-app PR 7\u{201d}\u{2014}were closed, one without a merge and the other merged.",
    )];
    assert!(!super::super::super::asked::speaks_of_other_kinds(
        &reply,
        "What did agents ship this week?"
    ));
    // Still another kind: pools asked, Accounts answered.
    assert!(super::super::super::asked::speaks_of_other_kinds(
        &[part("You have 4 accounts.")],
        "How many pools are there?"
    ));
}

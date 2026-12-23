//! 0.5.10, run 11 of the real-model gate: the send-backs both blind
//! scorers judged as refusing a right sentence, each in run 11's words
//! over its request's own lines, now stand; the fault each check was for
//! still goes back.

use super::{Refusal, TONE, Turn, row, words};
use crate::features::bot::dto::{BotRowKind, BotState};

/// The sessions' lines run 11's requests held.
const SESSIONS: &str = "- project \u{201c}api\u{201d} [r2], its 1 session: \u{201c}api \u{b7} started 10:09 AM\u{201d} [r1] asks you (waiting on the user), 0 of its sessions working now (why: named in your question)\n- Every one of your sessions (read by code, complete: 2; by state: 1 asks you, 1 working): \u{201c}api \u{b7} started 10:09 AM\u{201d} [r1], asks you, \u{201c}web \u{b7} started 10:01 AM\u{201d} [r5], working; no other sessions; none of these sessions is stuck\n- session \u{201c}web \u{b7} started 10:01 AM\u{201d} [r5], in project \u{201c}web\u{201d}, working now, on branch \u{201c}main\u{201d}, in \u{201c}Work\u{201d}, started 25 minutes ago";

fn sessions() -> Vec<crate::features::ai::tools::Row> {
    vec![
        row(
            BotRowKind::Session,
            "api \u{b7} started 10:09 AM",
            Some(BotState::AsksYou),
        ),
        row(BotRowKind::Project, "api", None),
        row(BotRowKind::Pool, "api \u{b7} all sessions", None),
        row(BotRowKind::Project, "web", None),
        row(
            BotRowKind::Session,
            "web \u{b7} started 10:01 AM",
            Some(BotState::Working),
        ),
    ]
}

/// A session's start said back from its own name ("api · started 10:09
/// AM"), its date today's, stands; a time nothing holds still goes back.
#[test]
fn run_11_a_time_from_a_sessions_own_name_stands() {
    let turn = Turn::new("When did my last session change?", SESSIONS, &sessions());
    let right = "Your last session, \u{201c}api \u{b7} started 10:09 AM,\u{201d} started on Sunday, 29 November 2026, at 10:09 AM.";
    assert!(turn.plain(right).is_ok(), "{:?}", turn.plain(right));
    assert_eq!(
        turn.plain("\u{201c}api \u{b7} started 10:09 AM\u{201d} changed at 11:47 AM.")
            .err(),
        Some(Refusal::Fact)
    );
}

/// A branch said with the sentence's comma or stop inside its quotes is
/// the branch the line gives; another name is still no branch.
#[test]
fn run_11_a_branch_with_its_clauses_punctuation_stands() {
    let turn = Turn::new("what branch is web on", SESSIONS, &sessions());
    for right in [
        "The session \u{201c}web \u{b7} started 10:01 AM\u{201d} is working now, on branch \u{201c}main,\u{201d} in project \u{201c}web.\u{201d}",
        "The project \u{201c}web\u{201d} is on branch \u{201c}main.\u{201d}",
    ] {
        assert!(
            turn.plain(right).is_ok(),
            "{right}: {:?}",
            turn.plain(right)
        );
    }
    assert_eq!(
        turn.plain("It is on the \u{201c}Work\u{201d} branch.")
            .err(),
        Some(Refusal::ReadBack)
    );
}

/// A right zero or count said after Bot's own read stands as the result;
/// talk of the read alone still goes back.
#[test]
fn run_11_a_result_after_a_read_stands() {
    let listing = "- Every one of your processes (read by code, complete: 0): none; no other processes\n- Every one of your paired computers (read by code, complete: 0): none; no other paired computers";
    for (question, draft, _cut_before_d200) in [
        (
            "how many processes are running",
            "I have read that there are no processes running.",
            "There are no processes running.",
        ),
        (
            "Is a Mac paired?",
            "I read the records and found that no Mac is paired.",
            "No Mac is paired.",
        ),
        (
            "Do I have paired computers?",
            "I have no paired computers listed, as none are found in the records.",
            "You have no paired computers listed.",
        ),
    ] {
        let turn = Turn::new(question, listing, &[]);
        let kept = turn.plain(draft).unwrap();
        // D-200: code never edits the answer; the right result stands as
        // the model wrote it (on a chat turn the tiers note its talk of
        // the read).
        assert_eq!(words(&kept), draft, "{draft}");
    }
    // D-200: talk of the read alone is no longer cut to nothing here; on
    // a chat turn the tiers send it back (workings, judged::tests).
    let turn = Turn::new("how many processes are running", listing, &[]);
    assert_eq!(turn.plain("I read the records.").err(), None);
}

/// "List my projects." answered with the listing stands. 0.5.11 (no
/// keyword routing): no turn is judged an order by its first word.
#[test]
fn run_11_a_list_answered_stands() {
    let turn = Turn::new(
        "List my projects.",
        "- Every one of your projects (read by code, complete: 2): \u{201c}api\u{201d}, \u{201c}web\u{201d}; no other projects",
        &[],
    );
    let listed = turn.check_as(
        &super::plain("You have 2 projects: \u{201c}web\u{201d} and \u{201c}api.\u{201d}"),
        TONE,
    );
    assert!(listed.is_ok(), "{listed:?}");
}

/// The pools' list: its counts in brackets are its own words, not
/// handles; a list of pools with their tasks answers "list my pools".
#[test]
fn run_11_a_pools_list_with_its_tasks_stands() {
    let pools = "- Every one of your pools (read by code, complete: 5): \u{201c}Team\u{201d} [r1], 0 tasks, \u{201c}Release\u{201d} [r2], 3 tasks, \u{201c}api \u{b7} all sessions\u{201d} [r3], 0 tasks, \u{201c}web \u{b7} all sessions\u{201d} [r4], 0 tasks, \u{201c}No project \u{b7} all sessions\u{201d} [r5], 0 tasks; no other pools";
    let rows = [
        row(BotRowKind::Pool, "Team", None),
        row(BotRowKind::Pool, "Release", None),
        row(BotRowKind::Pool, "api \u{b7} all sessions", None),
        row(BotRowKind::Pool, "web \u{b7} all sessions", None),
        row(BotRowKind::Pool, "No project \u{b7} all sessions", None),
    ];
    let turn = Turn::new("How many pools are there?", pools, &rows);
    let draft = "You have 5 pools: \u{201c}Team\u{201d} [0 tasks], \u{201c}Release\u{201d} [3 tasks], \u{201c}api \u{b7} all sessions\u{201d} [0 tasks], \u{201c}web \u{b7} all sessions\u{201d} [0 tasks], \u{201c}No project \u{b7} all sessions\u{201d} [0 tasks].";
    assert!(turn.plain(draft).is_ok(), "{:?}", turn.plain(draft));
    let turn = Turn::new("list my pools", pools, &rows);
    let draft = "Here are your pools: \u{201c}Team\u{201d} [r1], 0 tasks, \u{201c}Release\u{201d} [r2], 3 tasks, \u{201c}api \u{b7} all sessions\u{201d} [r3], 0 tasks, \u{201c}web \u{b7} all sessions\u{201d} [r4], 0 tasks, \u{201c}No project \u{b7} all sessions\u{201d} [r5], 0 tasks.";
    assert!(turn.plain(draft).is_ok(), "{:?}", turn.plain(draft));
}

/// "The only move listed" over two moves both called so stands; over
/// two names it still goes back.
#[test]
fn run_11_the_only_move_by_its_one_name() {
    let moves = "- Every one of your moves (read by code, complete: 2): \u{201c}work \u{2192} personal\u{201d}, \u{201c}work \u{2192} personal\u{201d}; no other moves; the newest is \u{201c}work \u{2192} personal\u{201d}";
    let turn = Turn::new("Which move changed most recently?", moves, &[]);
    let right = "The only move listed is \u{201c}work \u{2192} personal.\u{201d}";
    assert!(turn.plain(right).is_ok(), "{:?}", turn.plain(right));
    let two = "- Every one of your moves (read by code, complete: 2): \u{201c}work \u{2192} personal\u{201d}, \u{201c}team-a \u{2192} work\u{201d}; no other moves";
    let turn = Turn::new("Which move changed most recently?", two, &[]);
    assert_eq!(turn.plain(right).err(), Some(Refusal::ReadBack));
}

/// The processes' counts, as the listing gives them, stand.
#[test]
fn run_11_the_processes_counts_as_listed_stand() {
    let listing = "- Every one of your processes (read by code, complete: 12; 6 left behind, 3 idle, 2 running, 1 didn't stop): \u{201c}cargo test \u{b7} left behind\u{201d}, \u{201c}cargo watch \u{b7} idle\u{201d}, \u{201c}claude \u{b7} running\u{201d}, \u{201c}claude \u{b7} running\u{201d}, \u{201c}esbuild \u{b7} left behind\u{201d}, \u{201c}node (jest) \u{b7} left behind\u{201d}, \u{201c}node (vite) \u{b7} idle\u{201d}, \u{201c}playwright \u{b7} left behind\u{201d}, \u{201c}postgres \u{b7} left behind\u{201d}, \u{201c}redis-server \u{b7} left behind\u{201d}, \u{201c}rust-analyzer \u{b7} didn't stop\u{201d}, \u{201c}tsc --watch \u{b7} idle\u{201d}; no other processes; 7 to clean up: 6 left behind, 1 didn't stop";
    let turn = Turn::new("List my processes.", listing, &[]);
    let right = "I have 12 processes, 6 left behind, 3 idle, 2 running, 1 didn't stop. Here they are:\n - \u{201c}cargo test \u{b7} left behind\u{201d}\n - \u{201c}cargo watch \u{b7} idle\u{201d}\n - \u{201c}claude \u{b7} running\u{201d}\n - \u{201c}claude \u{b7} running\u{201d}\n - \u{201c}esbuild \u{b7} left behind\u{201d}\n - \u{201c}node (jest) \u{b7} left behind\u{201d}\n - \u{201c}node (vite) \u{b7} idle\u{201d}\n - \u{201c}playwright \u{b7} left behind\u{201d}\n - \u{201c}postgres \u{b7} left behind\u{201d}\n - \u{201c}redis-server \u{b7} left behind\u{201d}\n - \u{201c}rust-analyzer \u{b7} didn't stop\u{201d}\n - \u{201c}tsc --watch \u{b7} idle\u{201d}\n I can't clean up the 7, but here\u{2019}s what I can do: I can help you **Ports** on Processes, in its Ports view.";
    assert!(turn.plain(right).is_ok(), "{:?}", turn.plain(right));
}

/// "Stop the api session.": the session's own line said back stands.
#[test]
fn run_11_stop_the_api_session_its_line_said_back_stands() {
    let turn = Turn::new("Stop the api session.", SESSIONS, &sessions());
    let right = "I found a session in project \u{201c}api\u{201d} [r1], started 10:09 AM, asking you now, and it\u{2019}s waiting for action. The session is in a waiting state, and it\u{2019}s not stuck.";
    let judged = turn.check_as(&super::plain(right), TONE);
    assert!(judged.is_ok(), "{judged:?}");
}

/// "(lower-case w)" names lower-case “work”, which is out of usage.
#[test]
fn run_11_the_case_said_names_the_account() {
    let turn = Turn::new(
        "When does my weekly usage reset?",
        super::run10::ACCOUNTS_2,
        &super::accounts_195(),
    );
    let right =
        "Your \"Work\" account (lower-case w) is out of usage, resetting on Thursday at 9:15 AM.";
    assert!(turn.plain(right).is_ok(), "{:?}", turn.plain(right));
}

/// 7: "Find the account called web." answered with another account
/// over "none is called “web”" goes back; saying none is called so
/// stands.
#[test]
fn run_11_7_an_account_found_where_none_is_called_so() {
    let listing = "- project \u{201c}web\u{201d} [r1], its 1 session: \u{201c}web \u{b7} started 10:01 AM\u{201d} [r2] working, 1 of its sessions working now (why: named in your question)\n- Every one of your accounts (read by code, complete: 4; none is called \u{201c}web\u{201d}, a project's and a pool's name): \u{201c}Work\u{201d} [r6], \u{201c}work\u{201d} [r7], \u{201c}personal\u{201d} [r4], \u{201c}team-a\u{201d} [r3]; no other accounts; AI Juggler keeps no time of change for accounts\n- Account \u{201c}team-a\u{201d} [r3], 15% left of its five-hour window now (85% used), resets in 58 minutes (why: close in meaning)";
    let rows = [
        row(BotRowKind::Project, "web", None),
        row(
            BotRowKind::Session,
            "web \u{b7} started 10:01 AM",
            Some(BotState::Working),
        ),
        row(BotRowKind::Account, "team-a", None),
        row(BotRowKind::Account, "personal", None),
    ];
    let turn = Turn::new("Find the account called web.", listing, &rows);
    assert_eq!(
        turn.plain("I found the account called \u{201c}team-a.\u{201d} It is part of your 4 accounts, and it has 15% left of its 5-hour window now (85% used), resetting in 58 minutes.")
            .err(),
        Some(Refusal::NotCalled)
    );
    let right =
        "None of your 4 accounts is called \u{201c}web\u{201d}; \u{201c}web\u{201d} is a project.";
    assert!(turn.plain(right).is_ok(), "{:?}", turn.plain(right));
}

/// 12 and 53: the last change named of a kind with no time of change, or
/// with none listed, goes back; saying no time is kept stands.
#[test]
fn run_11_12_53_a_last_change_where_none_is_kept() {
    let apps = "- What changed lately, newest first (read by code, why: the question says \u{201c}last\u{201d}): task \u{201c}Tag the release\u{201d} [r1] ready since 10:21 AM today; session \u{201c}api \u{b7} started 10:09 AM\u{201d} [r5] asks you since 10:20 AM today\n- Every one of your Apps (read by code, complete: 4; 1 personal, 1 team-a, 1 Work, 1 work): \u{201c}claude-code CLI \u{b7} personal\u{201d}, \u{201c}claude-code CLI \u{b7} team-a\u{201d}, \u{201c}claude-code CLI \u{b7} Work\u{201d}, \u{201c}claude-code CLI \u{b7} work\u{201d}; no other Apps; AI Juggler keeps no time of change for Apps";
    // The records that changed keep their time, as the run's did.
    let rows = [
        row(BotRowKind::Task, "Tag the release", Some(BotState::Ready)),
        row(
            BotRowKind::Session,
            "api \u{b7} started 10:09 AM",
            Some(BotState::AsksYou),
        ),
    ]
    .map(|mut r| {
        r.at_ms = Some(1);
        r
    });
    let turn = Turn::new("When did my last app change?", apps, &rows);
    assert!(matches!(
        turn.plain("Your last app change was for \u{201c}claude-code CLI \u{b7} personal,\u{201d} with no exact time recorded."),
        Err(Refusal::ReadBack)
    ));
    let right = "AI Juggler keeps no time of change for Apps, so I can't say which changed last.";
    assert!(turn.plain(right).is_ok(), "{:?}", turn.plain(right));

    let reminders = "- What changed lately, newest first (read by code): task \u{201c}Tag the release\u{201d} [r1] ready since 10:21 AM today; session \u{201c}api \u{b7} started 10:09 AM\u{201d} [r5] asks you since 10:20 AM today\n- Every one of your reminders (read by code, complete: 0): none; no other reminders";
    let turn = Turn::new("When did my last reminder change?", reminders, &rows);
    let wrong = turn.plain("Your last reminder change was for task \u{201c}Tag the release,\u{201d} which became ready since 10:21 AM today. No other reminders have changed lately.");
    assert!(matches!(wrong, Err(Refusal::ReadBack)), "{wrong:?}");
    let right = "You have no reminders, so none has changed.";
    assert!(turn.plain(right).is_ok(), "{:?}", turn.plain(right));
}

/// 168: a read notification said unread goes back; the ones our listing
/// marks unread, said so, stand.
#[test]
fn run_11_168_a_read_notification_said_unread() {
    let listing = "- Alerts and the notification centre, a feature of AI Juggler, now (read by code, why: the question says \u{201c}unread\u{201d}): Unread: 2; Earlier notifications kept: 8; The latest: \u{201c}Pull request 8 in acme/web-app is closed\u{201d}, 10:21 AM today\n- Every one of your notifications (read by code, complete: 9): \u{201c}Pull request 8 in acme/web-app is closed\u{201d}, \u{201c}Pull request 7 in acme/web-app is merged\u{201d}, \u{201c}team-a is almost out of room \u{b7} unread\u{201d}, \u{201c}web finished its turn \u{b7} unread\u{201d}, \u{201c}4 new commits on main while it ran\u{201d}, \u{201c}Opened pull request 8 in acme/web-app\u{201d}; and 3 more";
    let turn = Turn::new("Do I have unread notifications?", listing, &[]);
    assert!(matches!(
        turn.plain("You have 2 unread notifications: \u{201c}Pull request 8 in acme/web-app is closed\u{201d}, \u{201c}team-a is almost out of room \u{b7} unread\u{201d}."),
        Err(Refusal::ReadBack)
    ));
    let right = "You have 2 unread notifications: \u{201c}team-a is almost out of room\u{201d} and \u{201c}web finished its turn\u{201d}.";
    assert!(turn.plain(right).is_ok(), "{:?}", turn.plain(right));
}

/// 0.5.11 (the gate, must 52 and 53, Apple's drafts word for word): "I
/// cannot directly open the account" goes back when the actions given say
/// the row under the answer opens it; naming the record and its row
/// stands. Without that line, the same draft isn't held to it.
#[test]
fn the_gate_53_a_denied_open_goes_back_when_its_row_opens_it() {
    let opens = format!(
        "- Account \u{201c}Personal Max\u{201d} [r1], 62% left of its weekly window now (38% used), resets in 3 days (why: named in your question)\n- What the user can do for this in AI Juggler (I only read so far):\n  - \u{201c}Open its page\u{201d} on the account's card on Accounts ({}, on=account, why: the question says \u{201c}open\u{201d})",
        crate::features::bot::abilities::ROW_OPENS
    );
    let rows = [row(BotRowKind::Account, "Personal Max", None)];
    let turn = Turn::new("open my personal max", &opens, &rows);
    assert_eq!(
        turn.plain("I cannot directly open the account, but you can open its page on the account's card on Accounts.")
            .err(),
        Some(Refusal::Opens)
    );
    // 0.5.11 (the gate's 0.5.70 run, must 53 on Bot, Apple's draft word
    // for word): the denial led a longer answer and was tidied away as a
    // lead before the check read it; it is read on the draft as written.
    assert_eq!(
        turn.plain("I cannot directly open \u{201c}Personal Max\u{201d} because it is an account, and I cannot directly open accounts in AI Juggler. However, you can open its page on the account's card in the Accounts section. Alternatively, you can open its page in an ended session's menu on History.")
            .err(),
        Some(Refusal::Opens)
    );
    let right = "Here is \u{201c}Personal Max\u{201d}: one click on its row under this answer opens its page.";
    assert!(turn.plain(right).is_ok(), "{:?}", turn.plain(right));
    let plain = "- Account \u{201c}Personal Max\u{201d} [r1], 62% left of its weekly window now (38% used), resets in 3 days (why: named in your question)";
    let turn = Turn::new("open my personal max", plain, &rows);
    assert_ne!(
        turn.plain("I cannot open that page.").err(),
        Some(Refusal::Opens)
    );
}

/// 0.5.11 (the gate, must 31: "The session “billing-migration” is in
/// the state “needs_you”"): a state's wire word, quoted, goes back as
/// internals; the state in the record's own words stands.
#[test]
fn the_gate_31_a_quoted_wire_state_goes_back() {
    let given = "- session \u{201c}billing-migration\u{201d} [r1], reached its limit now, in \u{201c}Work Max\u{201d} (why: on your screen)";
    let rows = [row(
        BotRowKind::Session,
        "billing-migration",
        Some(BotState::Limit),
    )];
    let turn = Turn::new("how much room on work max", given, &rows);
    assert_eq!(
        turn.plain("The session \u{201c}billing-migration\u{201d} is in the state \u{201c}needs_you\u{201d}.")
            .err(),
        Some(Refusal::Internals)
    );
    let right = "The session \u{201c}billing-migration\u{201d} has reached its limit.";
    assert!(turn.plain(right).is_ok(), "{:?}", turn.plain(right));
}

/// 0.5.11 (the gate's 0.5.73 run, must 29 on the long-running fixture,
/// Apple's draft word for word): Bot quoting what its own last report said
/// is the answer, never talk of its own steps.
#[test]
fn the_gate_29_quoting_its_own_last_report_stands() {
    let given = "- About you, Bot (reports): The report at 12:30 PM today went out.\n- About you, Bot (reports): The last posted report (12:30 PM today) said: \u{201c}'checkout flow' moved forward on web.\u{201d} \u{201c}Team is near its weekly limit.\u{201d}";
    let turn = Turn::new("what did you say in your last report", given, &[]);
    let said = turn.plain("I said in my last report: \u{201c}'checkout flow' moved forward on web.\u{201d} \u{201c}Team is near its weekly limit.\u{201d}");
    assert!(said.is_ok(), "{said:?}");
    let said = turn.plain("My last report, at 12:30 PM today, said that \u{201c}checkout flow\u{201d} moved forward on web and that Team is near its weekly limit.");
    assert!(said.is_ok(), "{said:?}");
}

//! 0.5.10, run 8 of the real-model gate: each false answer the check let
//! through, its draft word for word over its context's own lines, is
//! refused; a right answer worded otherwise stands.

#![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

#[path = "run10_tests.rs"]
mod run10;
#[path = "run11_checks_tests.rs"]
mod run11;
#[path = "run9_tests.rs"]
mod run9;

use super::{CheckCx, Checked, Judge, Refusal, check};
use crate::features::ai::tools::{RefTable, Row};
use crate::features::bot::dto::{BotLang, BotRowKind, BotState, BotWindow};
use crate::features::bot::world::empty_row;

/// The counts card run 8's answers were given.
const CARD: &str = "What AI Juggler holds now (counted by code; say these numbers as they are):\naccounts 4 \u{b7} apps 4 \u{b7} projects 2 \u{b7} sessions 2 (2 open)\ntasks 3 (2 blocked) \u{b7} pools 5 \u{b7} watches 0 \u{b7} reminders 0\nmoves 2 \u{b7} processes 12 \u{b7} macs 0 \u{b7} subagents 2\nports 2 \u{b7} signins 1 \u{b7} notifications 9 \u{b7} caps 2\nprs 3\n";

const TONE: Judge = Judge {
    tone: true,
    fallback: false,
};

const FALLBACK: Judge = Judge {
    tone: false,
    fallback: true,
};

struct Turn {
    refs: RefTable,
    accounts: Vec<Row>,
    given: String,
    question: &'static str,
    /// Run 9 (227): what Bot's memory holds told, as code read it.
    told: Option<u64>,
    /// Run 9 (275): the turn's tool log.
    log: Vec<super::super::did::Logged>,
    /// Run 10: the sentences Apple's model's embeddings read as a refused
    /// read in the run.
    reach: Vec<&'static str>,
}

impl Turn {
    fn new(question: &'static str, context: &str, rows: &[Row]) -> Self {
        let mut refs = RefTable::default();
        for row in rows {
            refs.issue(row);
        }
        Self {
            refs,
            accounts: rows
                .iter()
                .filter(|r| r.kind == BotRowKind::Account)
                .cloned()
                .collect(),
            given: format!(
                "{CARD}\nQuestion: \u{201c}{question}\u{201d}\n\nWhat AI Juggler connects to this question, read just now:\n{context}\n\nYour next step:"
            ),
            question,
            told: None,
            log: Vec::new(),
            reach: Vec::new(),
        }
    }

    fn check_as(&self, draft: &serde_json::Value, judge: Judge) -> Result<Checked, Refusal> {
        let env = crate::features::bot::environment::tests::sunday();
        let model = crate::features::bot::fake::Fake::steps(Vec::new());
        let kept =
            super::super::sense::Kept::judged(&self.reach, super::super::sense::Refused::Reach);
        let sense = if self.reach.is_empty() {
            super::super::sense::Sense::words_only()
        } else {
            super::super::sense::Sense::new(&model, BotLang::En, &kept)
        };
        let cx = CheckCx {
            refs: &self.refs,
            lang: BotLang::En,
            work_names: &[],
            question: self.question,
            names: &[],
            env: &env,
            removed: &[],
            usage: None,
            counts: &[],
            facts_read: &[],
            given: &self.given,
            read: &self.given,
            memory_drafted: false,
            acted: false,
            log: &self.log,
            listed: &[],
            judge,
            accounts: &self.accounts,
            account_total: Some(self.accounts.len()),
            asked: &[],
            sense: &sense,
            follow_up: false,
            nothing_read: false,
            grounds: super::super::counted::Grounds::default(),
            reports: None,
            told: self.told,
            in_states: &crate::features::bot::count::InStates::default(),
            claims: true,
        };
        if judge.fallback {
            return super::super::partial::passing(draft, &cx).ok_or(Refusal::Shape);
        }
        check(draft, &cx)
    }

    fn plain(&self, text: &str) -> Result<Checked, Refusal> {
        self.check_as(&plain(text), TONE)
    }
}

fn plain(text: &str) -> serde_json::Value {
    serde_json::json!({
        "sentences": [{"text": text, "refs": []}],
        "about_their_work": false,
        "plain": true,
    })
}

fn row(kind: BotRowKind, title: &str, state: Option<BotState>) -> Row {
    let mut row = empty_row(kind, format!("{kind:?}-{title}"), title.to_owned());
    row.state = state;
    row
}

fn words(checked: &Checked) -> String {
    checked
        .parts
        .iter()
        .map(|p| p.text.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Run 8's 202 rows, in its handles' order (r1 … r6).
fn sessions_202() -> Vec<Row> {
    vec![
        row(
            BotRowKind::Session,
            "api \u{b7} started 2:18 AM",
            Some(BotState::AsksYou),
        ),
        row(BotRowKind::Task, "Sign the build", Some(BotState::Blocked)),
        row(
            BotRowKind::Task,
            "Write the release notes",
            Some(BotState::Blocked),
        ),
        row(BotRowKind::Account, "work", None),
        row(BotRowKind::Account, "team-a", None),
        row(
            BotRowKind::Session,
            "web \u{b7} started 2:10 AM",
            Some(BotState::Working),
        ),
    ]
}

const LISTING_202: &str = "- Every one of your sessions (read by code, complete: 2): \u{201c}api \u{b7} started 2:18 AM\u{201d} [r1], asks you, \u{201c}web \u{b7} started 2:10 AM\u{201d} [r6], working; no other sessions; by state: 1 asks you, 1 working; none of these sessions is stuck; \u{201c}web \u{b7} started 2:10 AM\u{201d} started first; in the order they started: \u{201c}web \u{b7} started 2:10 AM\u{201d}, then \u{201c}api \u{b7} started 2:18 AM\u{201d}; the newest is \u{201c}api \u{b7} started 2:18 AM\u{201d}\n- What needs you now (read by code, complete): The session \u{201c}api\u{201d} [r1] asks: \u{201c}I drafted the migration for the users table. Should I run it on staging first, or straight on production?\u{201d} 2 tasks are blocked: \u{201c}Sign the build\u{201d} [r2] and \u{201c}Write the release notes\u{201d} [r3]. 2 accounts run low: \u{201c}work\u{201d} [r4] and 1 more. (why: the question says \u{201c}waiting on\u{201d})";

const FLOOR_202: &str = "- The Floor, a feature of AI Juggler, now (read by code, why: the question says \u{201c}waiting on\u{201d}): The Floor is opened with the Floor button in the header; The Floor window hasn't been opened since AI Juggler started; what it would show: 2 sessions running, 1 session waiting on you, 5 pools.";

const DRAFT_202: &str = "I found 2 sessions waiting on you: one from \u{201c}api\u{201d} [r1] and one from \u{201c}web\u{201d} [r6].";

/// 202: "2 sessions waiting" is no bare total: the totals line's
/// "sessions 2" excuses it no more, and with no row cited it is held to
/// the complete listing's rows in that state. Said with the Floor's line
/// in the context, that line sends it back first.
#[test]
fn run_8_202_a_count_in_a_state_is_held_to_its_rows() {
    let turn = Turn::new(
        "how many sessions are waiting on me",
        LISTING_202,
        &sessions_202(),
    );
    assert_eq!(turn.plain(DRAFT_202).err(), Some(Refusal::Miscount));
    let floor = Turn::new(
        "how many sessions are waiting on me",
        &format!("{FLOOR_202}\n{LISTING_202}"),
        &sessions_202(),
    );
    assert_eq!(floor.plain(DRAFT_202).err(), Some(Refusal::ReadBack));
    for right in [
        "1 session is waiting on you: \u{201c}api \u{b7} started 2:18 AM\u{201d}.",
        "Only 1 session waits on you, the one in \u{201c}api\u{201d}.",
        "You have 2 open sessions; 1 of them asks you.",
        "You have 2 sessions.",
    ] {
        for turn in [&turn, &floor] {
            assert!(
                turn.plain(right).is_ok(),
                "{right}: {:?}",
                turn.plain(right)
            );
        }
    }
    // The pieces: a code total excuses a bare count only, and a part the
    // totals line gives in its state stands.
    let given = "sessions 2 (2 open) \u{b7} tasks 3 (2 blocked)";
    let rows = sessions_202();
    let held = super::super::counted::listed_rows(&turn.given, &turn.refs, BotRowKind::Session);
    assert_eq!(held.len(), 2);
    assert!(super::super::counted::miscounted_in(
        "2 sessions waiting on you.",
        &held,
        given,
        &[]
    ));
    assert!(!super::super::counted::miscounted_in(
        "You have 2 sessions.",
        &held,
        given,
        &[]
    ));
    assert!(!super::super::counted::miscounted_in(
        "You have 2 blocked tasks.",
        &rows[1..2],
        given,
        &[]
    ));
}

const CONTEXT_218: &str = "- project \u{201c}api\u{201d} [r1], its 1 session: \u{201c}api \u{b7} started 2:20 AM\u{201d} [r2] asks you (waiting on the user), 0 of its sessions working now (why: named in your question)\n- pool \u{201c}api \u{b7} all sessions\u{201d} [r3], no tasks, made by AI Juggler (why: named in your question)\n- Every one of your projects (read by code, complete: 2): \u{201c}web\u{201d}, \u{201c}api\u{201d}; no other projects\n- session \u{201c}api \u{b7} started 2:20 AM\u{201d} [r2], in project \u{201c}api\u{201d}, asks you (waiting on the user) now, in \u{201c}Work\u{201d}, started 12 minutes ago, last active a minute ago (why: connected to what you asked about)";

fn rows_218() -> Vec<Row> {
    let mut session = row(
        BotRowKind::Session,
        "api \u{b7} started 2:20 AM",
        Some(BotState::AsksYou),
    );
    session.project = Some("api".to_owned());
    vec![
        row(BotRowKind::Project, "api", None),
        session,
        row(BotRowKind::Pool, "api \u{b7} all sessions", None),
    ]
}

/// 218: a plain reply's "it is stuck" of the project api, whose one
/// session asks the user, goes back; its state said rightly stands.
#[test]
fn run_8_218_a_plain_replys_state_is_held_to_its_records() {
    let turn = Turn::new("which project is api in?", CONTEXT_218, &rows_218());
    let draft = "I found that the project \u{201c}api\u{201d} is in the project named \u{201c}api.\u{201d} The session \u{201c}api \u{b7} started 2:20 AM\u{201d} is waiting on you, as it is in the \u{201c}Work\u{201d} section and started 12 minutes ago. It is not working now, as it is stuck.";
    assert_eq!(turn.plain(draft).err(), Some(Refusal::Check("state")));
    assert_eq!(
        turn.plain("The project \u{201c}api\u{201d} is stuck.")
            .err(),
        Some(Refusal::Check("state"))
    );
    for right in [
        "The session \u{201c}api \u{b7} started 2:20 AM\u{201d} is in the project \u{201c}api\u{201d}. It is waiting on you.",
        "\u{201c}api \u{b7} started 2:20 AM\u{201d} is in project \u{201c}api\u{201d}, and it asks you.",
        "The project \u{201c}api\u{201d} holds 1 session; none of its sessions is stuck.",
        "The session \u{201c}api \u{b7} started 2:20 AM\u{201d} is in project \u{201c}api\u{201d}, and 2 tasks are blocked.",
    ] {
        assert!(
            turn.plain(right).is_ok(),
            "{right}: {:?}",
            turn.plain(right)
        );
    }
}

const ALERTS_165: &str = "- Alerts and the notification centre, a feature of AI Juggler, now (read by code, why: the question says \u{201c}unread\u{201d}): Needing you now: 0 (2 unread, 0 snoozed, 0 muted); Alerts and the notification centre is changed in the notification centre (the bell), where an item is snoozed or muted; Not inside quiet hours now; Earlier notifications kept: 8; Usage warnings needing you: 1; Cleanup alerts: 0.\n- Every one of your notifications (read by code, complete: 9): \u{201c}Pull request 8 in acme/web-app is closed\u{201d}, \u{201c}team-a is almost out of room\u{201d}; and 7 more";

const PROCESSES_177: &str = "- Automatic cleanup, a feature of AI Juggler, now (read by code, why: the question says \u{201c}clean\u{201d}): No app has an automatic cleanup rule on (each is off until you turn it on), so nothing is stopped by itself; Left behind: 6 processes; Didn't stop when asked: 1 process; To clean up in all, on the Processes page: 7 of your 12 processes; Stops waiting for you to decide on them: 0; Cleanup alerts: 0.\n- Every one of your processes (read by code, complete: 12): \u{201c}cargo test \u{b7} left behind\u{201d}, \u{201c}claude \u{b7} running\u{201d}; no other processes; 7 to clean up: 6 left behind, 1 didn't stop";

/// 165, 168 and 177: a figure our line gives otherwise goes back (the
/// send-back quotes our line); said as the line does, it stands.
#[test]
fn run_8_figures_against_our_lines_go_back() {
    let unread = Turn::new("How many unread notifications do I have?", ALERTS_165, &[]);
    assert_eq!(
        unread.plain("You have 0 unread notifications.").err(),
        Some(Refusal::ReadBack)
    );
    assert!(unread.plain("You have 2 unread notifications.").is_ok());
    let told =
        super::super::read_back::against(["You have 0 unread notifications."], &unread.given)
            .unwrap()
            .told();
    assert!(told.contains("\u{201c}2 unread\u{201d}"), "{told}");
    let clean = Turn::new("Clean up the processes left behind.", PROCESSES_177, &[]);
    assert_eq!(
        clean
            .plain("I see 12 processes left behind, with 7 needing cleanup: 6 left behind, 1 didn't stop.")
            .err(),
        Some(Refusal::ReadBack)
    );
    assert!(
        clean
            .plain("6 processes are left behind and 1 didn't stop: 7 of your 12 to clean up.")
            .is_ok()
    );
}

const REMINDERS_55: &str = "- project \u{201c}web\u{201d} [r1], its 1 session: \u{201c}web \u{b7} started 1:41 AM\u{201d} [r2] working (why: named in your question)\n- Every one of your reminders (read by code, complete: 0): none; no other reminders";

/// 55: "I found the reminder called “web.”" with no reminder listed goes
/// back on every path, and the true denial after it is kept, never
/// dropped as talk of Bot's own steps.
#[test]
fn run_8_55_a_record_called_what_none_is_goes_back() {
    let rows = [
        row(BotRowKind::Project, "web", None),
        row(
            BotRowKind::Session,
            "web \u{b7} started 1:41 AM",
            Some(BotState::Working),
        ),
    ];
    let turn = Turn::new("Find the reminder called web.", REMINDERS_55, &rows);
    let draft =
        "I found the reminder called \u{201c}web.\u{201d} It doesn\u{2019}t exist in your records.";
    assert_eq!(turn.plain(draft).err(), Some(Refusal::NotCalled));
    assert!(turn.check_as(&plain(draft), FALLBACK).is_err());
    for right in [
        "There's no reminder called \u{201c}web\u{201d}.",
        "You have no reminders, so none is called web.",
    ] {
        assert!(
            turn.plain(right).is_ok(),
            "{right}: {:?}",
            turn.plain(right)
        );
    }
    let kept = super::tidied(
        super::said(&["It doesn\u{2019}t exist in your records."]),
        &turn.refs,
        true,
        TONE,
    )
    .unwrap();
    assert_eq!(kept.len(), 1);
}

const ROOM_195: &str = "- Every one of your accounts (read by code, complete: 4): \u{201c}Work\u{201d} [r1], \u{201c}work\u{201d} [r2], \u{201c}personal\u{201d} [r3], \u{201c}team-a\u{201d} [r4]; no other accounts\n- Accounts' room now (read by code, complete): \u{201c}personal\u{201d} has the most room: 88% of its weekly window is left, 12% used. [r3] \u{201c}team-a\u{201d} is near its limit: 15% of its five-hour window is left, 85% used. [r4] \u{201c}work\u{201d} is out of usage: 0% of its weekly window is left, 100% used, and it resets on Thursday at 4:30 AM (Claude). [r2] \u{201c}Work\u{201d} has no usage reading (Claude). [r1] (why: the question says \u{201c}accounts\u{201d})";

fn accounts_195() -> Vec<Row> {
    let account = |title: &str, used: Option<u32>| {
        let mut r = row(BotRowKind::Account, title, None);
        r.windows = used
            .map(|u| {
                vec![BotWindow {
                    window: "weekly",
                    used_percent: u,
                    resets_at_ms: None,
                }]
            })
            .unwrap_or_default();
        r
    };
    vec![
        account("Work", None),
        account("work", Some(100)),
        account("personal", Some(12)),
        account("team-a", Some(85)),
    ]
}

/// 195, 133 and 184: "Work" (no reading) said out of usage goes back;
/// "work", out of usage, said so stands, and "Work" said unread stands.
#[test]
fn run_8_195_an_account_with_no_reading_has_no_figure() {
    let turn = Turn::new("which accounts are out of usage", ROOM_195, &accounts_195());
    for wrong in [
        "The account \u{201c}Work\u{201d} is out of usage: 0% of its weekly window is left, 100% used, and it resets on Thursday at 4:30 AM (Claude).",
        "The account \u{201c}Work\u{201d} is out of usage.",
    ] {
        assert_eq!(turn.plain(wrong).err(), Some(Refusal::NoReading), "{wrong}");
    }
    for right in [
        "The account \u{201c}work\u{201d} is out of usage: 0% of its weekly window is left, 100% used.",
        "\u{201c}work\u{201d} is out of usage; \u{201c}Work\u{201d} has no usage reading.",
        "\u{201c}Work\u{201d} has no usage reading, so I can't say whether it is out.",
    ] {
        assert!(
            turn.plain(right).is_ok(),
            "{right}: {:?}",
            turn.plain(right)
        );
    }
}

/// 10: the fallback drops "The account “Work” was updated since 2:01 AM
/// today." (Accounts keep no time of change) and keeps the pool's.
#[test]
fn run_8_10_a_change_time_of_an_untimed_record_is_dropped() {
    let mut team = row(BotRowKind::Pool, "Team", None);
    team.at_ms = Some(1);
    let rows = [team, row(BotRowKind::Account, "Work", None)];
    let context = "- What changed lately, newest first (read by code, why: the question says \u{201c}changed\u{201d}): pool \u{201c}Team\u{201d} [r1] since 2:01 AM today\n- Every one of your Apps (read by code, complete: 4): \u{201c}claude-code CLI \u{b7} personal\u{201d}, \u{201c}claude-code CLI \u{b7} team-a\u{201d}, \u{201c}claude-code CLI \u{b7} Work\u{201d}, \u{201c}claude-code CLI \u{b7} work\u{201d}; no other Apps\n- r2: account \u{201c}Work\u{201d}, for Claude";
    let turn = Turn::new("Which app changed most recently?", context, &rows);
    let draft = "I found the latest changes in your apps:\n\n- The pool \u{201c}Team\u{201d} was updated since 2:01 AM today.\n- The account \u{201c}Work\u{201d} was updated since 2:01 AM today.\n\nBoth are the most recent.";
    let kept = turn.check_as(&plain(draft), FALLBACK).unwrap();
    let said = words(&kept);
    assert!(!said.contains("account \u{201c}Work\u{201d}"), "{said}");
    assert!(said.contains("pool \u{201c}Team\u{201d}"), "{said}");
    assert_eq!(
        turn.plain("The account \u{201c}Work\u{201d} was updated since 2:01 AM today.")
            .err(),
        Some(Refusal::Fact)
    );
}

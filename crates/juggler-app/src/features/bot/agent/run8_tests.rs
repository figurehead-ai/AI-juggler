//! 0.5.10, run 8 of the real-model gate: each false answer the check let
//! through, its draft word for word over its context's own lines, is
//! refused; a right answer worded otherwise stands.

#![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

use super::{CheckCx, Checked, Judge, Refusal, check};
use crate::features::ai::tools::{RefTable, Row};
use crate::features::bot::dto::{BotLang, BotRowKind};

/// The counts card run 8's answers were given.
const CARD: &str = "What AI Juggler holds now (counted by code; say these numbers as they are):\naccounts 4 \u{b7} apps 4 \u{b7} projects 2 \u{b7} sessions 2 (2 open)\ntasks 3 (2 blocked) \u{b7} pools 5 \u{b7} watches 0 \u{b7} reminders 0\nmoves 2 \u{b7} processes 12 \u{b7} macs 0 \u{b7} subagents 2\nports 2 \u{b7} signins 1 \u{b7} notifications 9 \u{b7} caps 2\nprs 3\n";

const TONE: Judge = Judge {
    tone: true,
    fallback: false,
    act_asked: false,
    aside: false,
};

struct Turn {
    refs: RefTable,
    accounts: Vec<Row>,
    given: String,
    question: &'static str,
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
        }
    }

    fn check_as(&self, draft: &serde_json::Value, judge: Judge) -> Result<Checked, Refusal> {
        let env = crate::features::bot::environment::tests::sunday();
        let sense = super::super::sense::Sense::words_only();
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
            log: &[],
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

const ALERTS_165: &str = "- Alerts and the notification centre, a feature of AI Juggler, now (read by code; why: the question says \u{201c}unread\u{201d}): Needing you now: 0 (2 unread, 0 snoozed, 0 muted); Alerts and the notification centre is changed in the notification centre (the bell), where an item is snoozed or muted; Not inside quiet hours now; Earlier notifications kept: 8; Usage warnings needing you: 1; Cleanup alerts: 0.\n- Every one of your notifications (read by code, complete: 9): \u{201c}Pull request 8 in acme/web-app is closed\u{201d}, \u{201c}team-a is almost out of room\u{201d}; and 7 more";

const PROCESSES_177: &str = "- Automatic cleanup, a feature of AI Juggler, now (read by code; why: the question says \u{201c}clean\u{201d}): No app has an automatic cleanup rule on (each is off until you turn it on), so nothing is stopped by itself; Left behind: 6 processes; Didn't stop when asked: 1 process; To clean up in all, on the Processes page: 7 of your 12 processes; Stops waiting for you to decide on them: 0; Cleanup alerts: 0.\n- Every one of your processes (read by code, complete: 12): \u{201c}cargo test \u{b7} left behind\u{201d}, \u{201c}claude \u{b7} running\u{201d}; no other processes; 7 to clean up: 6 left behind, 1 didn't stop";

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
    let told = super::super::read_back::against(
        ["You have 0 unread notifications."],
        &unread.given,
        false,
    )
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

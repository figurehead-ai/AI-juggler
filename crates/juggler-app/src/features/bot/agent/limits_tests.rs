//! A chat turn's two time limits ([`super::limits`]): the gathering limit
//! (25 s from the send) and the 60 s bar. Each turn here starts late (the
//! send's own reads, `RunCx::waited_ms`), and its steps report their time
//! (`Fake::step_ms`): every turn ends under the bar, or after its one
//! try, and the log says which limit acted.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]

use super::tests::{ask_waited, goal};
use super::{Outcome, RunEnd};
use crate::features::bot::debug_log::{self, run_file};
use crate::features::bot::dto::BotLang;
use crate::features::bot::fake::{Fake, ScriptStep};

/// A draft saying `text`.
fn says(text: &str) -> ScriptStep {
    ScriptStep::answer(&[(text, &[])], false)
}

/// A draft the checks always refuse (a quoted name no line holds).
fn refused() -> ScriptStep {
    says("\u{201c}codex\u{201d} is out.")
}

/// `question` asked `waited_ms` after its send, on `fake`, and the
/// turn's notes in the debug log, by kind.
fn asked(question: &str, fake: &Fake, waited_ms: u64) -> (RunEnd, Vec<serde_json::Value>) {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("bot-debug.jsonl");
    run_file::set(Some(file.clone()));
    let end = {
        let _recording = debug_log::begin(dir.path(), true, || serde_json::json!({}));
        ask_waited(&goal(question), fake, waited_ms)
    };
    run_file::set(None);
    let notes = std::fs::read_to_string(&file)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    (end, notes)
}

/// The notes of `kind`.
fn of_kind<'n>(notes: &'n [serde_json::Value], kind: &str) -> Vec<&'n serde_json::Value> {
    notes.iter().filter(|n| n["kind"] == kind).collect()
}

/// What the answer shown says.
fn shown(end: &RunEnd) -> String {
    match &end.outcome {
        Outcome::Answered(checked) => checked
            .parts
            .iter()
            .map(|p| p.text.as_str())
            .collect::<Vec<_>>()
            .join(" "),
        other => panic!("not answered: {other:?}"),
    }
}

/// A turn that starts 30 s after its send: the gathering limit has passed,
/// so the slow parts are left out (logged), and every step it takes ends
/// under the bar.
#[test]
fn a_thirty_second_start_ends_under_the_bar() {
    let mut fake = Fake::steps(vec![refused(), refused(), refused(), refused()]);
    fake.step_ms = 9_000;
    let (end, notes) = asked("what's open?", &fake, 30_000);
    assert!(end.used.ms < 60_000, "{} ms", end.used.ms);
    let left = of_kind(&notes, "left_out");
    assert!(
        left.iter().any(|n| n["data"]["by"] == "gather_limit"),
        "{notes:#?}"
    );
    // 30 + 9 = 39 s, a redraft to 48 s; the 40 s wall then forces the
    // last step, which fits under the bar (12 s left), ending at 57 s.
    assert_eq!(fake.calls.get(), 3, "{:#?}", end.steps);
    let reached = of_kind(&notes, "budget_reached");
    assert_eq!(reached.len(), 1, "{reached:#?}");
    assert_eq!(reached[0]["data"]["reached"], "Wall");
    assert!(of_kind(&notes, "over_bar").is_empty(), "{notes:#?}");
}

/// The reviewer's fourth condition: a turn that starts 55 s after its send
/// still gets its one try (past the bar, logged `over_bar`), and no step
/// after it.
#[test]
fn a_fifty_five_second_start_still_gets_one_try() {
    let mut fake = Fake::steps(vec![refused(), says("You have 2 sessions.")]);
    fake.step_ms = 9_000;
    let (end, notes) = asked("what's open?", &fake, 55_000);
    assert_eq!(fake.calls.get(), 1, "{:#?}", end.steps);
    let over = of_kind(&notes, "over_bar");
    assert_eq!(over.len(), 1, "{notes:#?}");
    assert_eq!(over[0]["data"]["steps"], 1);
    // The wall had passed before the step; the forced step is that try,
    // and nothing follows it.
    let reached = of_kind(&notes, "budget_reached");
    assert_eq!(reached.len(), 1, "{reached:#?}");
    assert_eq!(reached[0]["data"]["reached"], "Wall");
}

/// A 35 s context and slow, refused steps: the redraft that couldn't end
/// under the bar isn't run; the turn ends at once on what it has.
#[test]
fn a_redraft_runs_only_if_it_ends_under_the_bar() {
    let mut fake = Fake::steps(vec![refused(), refused(), refused()]);
    fake.step_ms = 14_000;
    let (end, notes) = asked("what's open?", &fake, 35_000);
    // 35 + 14 = 49 s; another 14 s step would end at 63 s.
    assert_eq!(fake.calls.get(), 1, "{:#?}", end.steps);
    assert!(end.used.ms < 60_000, "{} ms", end.used.ms);
    let reached = of_kind(&notes, "budget_reached");
    let bar: Vec<_> = reached
        .iter()
        .filter(|n| n["data"]["reached"] == "bar")
        .collect();
    assert!(!bar.is_empty(), "{notes:#?}");
    assert_eq!(bar[0]["data"]["estimate_ms"], 14_000);
    assert!(of_kind(&notes, "over_bar").is_empty(), "{notes:#?}");
}

/// The reviewer's third condition: pull requests cut by the gathering
/// limit are told to the model as not read, and "you have no PRs" is a
/// false denial, sent back.
#[test]
fn prs_cut_by_the_limit_are_never_answered_none() {
    let fake = Fake::steps(vec![
        says("You have no PRs."),
        says("I haven't read your pull requests yet."),
    ]);
    let (end, notes) = asked("how many PRs do I have?", &fake, 26_000);
    let prompt = &fake.requests.borrow()[0].prompt;
    let unread = prompt
        .lines()
        .find(|l| l.starts_with("not read yet: "))
        .unwrap_or_else(|| panic!("{prompt}"));
    assert!(unread.split(", ").any(|k| k.ends_with("prs")), "{unread}");
    assert_eq!(fake.calls.get(), 2, "{:#?}", end.steps);
    assert_eq!(shown(&end), "I haven't read your pull requests yet.");
    assert!(
        of_kind(&notes, "left_out")
            .iter()
            .any(|n| n["data"]["items"][0]["part"] == "prs"),
        "{notes:#?}"
    );
}

/// The denial reader: a none said of an unread kind, never its not being
/// read, nor a kind that was read.
#[test]
fn a_none_of_an_unread_kind_is_a_denial() {
    use super::counted::{denies_unread, kind_bit};
    use crate::features::ai::kinds::Kind;
    let prs = kind_bit(Kind::Pr);
    for denial in [
        "You have no PRs.",
        "There are 0 open pull requests.",
        "You don't have any PRs right now.",
        "PRs: none.",
    ] {
        assert!(denies_unread(denial, prs, BotLang::En), "{denial}");
    }
    for fine in [
        "I haven't read your pull requests yet.",
        "Your PRs aren't read yet; ask again in a moment.",
        "You have no sessions open.",
    ] {
        assert!(!denies_unread(fine, prs, BotLang::En), "{fine}");
    }
    assert!(!denies_unread("You have no PRs.", 0, BotLang::En));
    // Another kind, by its own names in the pack, and in German.
    let watches = kind_bit(Kind::Watch);
    assert!(denies_unread(
        "You have no watches set.",
        watches,
        BotLang::En
    ));
    assert!(!denies_unread("You have no watches set.", prs, BotLang::En));
    assert!(!denies_unread(
        "I haven't read your watches yet.",
        watches,
        BotLang::En
    ));
    let reminders = kind_bit(Kind::Reminder);
    for denial in [
        "Du hast keine Pull Requests.",
        "Es gibt 0 offene Pull Requests.",
    ] {
        assert!(denies_unread(denial, prs, BotLang::De), "{denial}");
    }
    assert!(denies_unread(
        "Du hast keine Erinnerungen.",
        reminders,
        BotLang::De
    ));
    assert!(denies_unread(
        "Erinnerungen: keine.",
        reminders,
        BotLang::De
    ));
    assert!(!denies_unread(
        "Deine Erinnerungen habe ich noch nicht gelesen.",
        reminders,
        BotLang::De
    ));
}

/// An embedding ends by the gathering limit, and none is asked past it.
#[test]
fn an_embedding_ends_by_the_gathering_limit() {
    use crate::features::bot::model::{embed_stop, embeds_by};
    let now = std::time::Instant::now();
    {
        let _by = embeds_by(Some(now));
        assert!(embed_stop().is_err());
    }
    {
        let by = now + std::time::Duration::from_millis(200);
        let _by = embeds_by(Some(by));
        assert!(embed_stop().unwrap().deadline() <= by);
    }
    assert!(embed_stop().unwrap().deadline() > now + std::time::Duration::from_millis(200));
}

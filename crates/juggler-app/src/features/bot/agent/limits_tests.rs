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

use super::tests::{ask_waited_in, goal};
use super::{Outcome, RunEnd};
use crate::features::bot::debug_log::{self, run_file};
use crate::features::bot::dto::BotLang;
use crate::features::bot::fake::{Fake, ScriptStep};
use crate::features::bot::tools::tests::Fixture;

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
    asked_in(&Fixture::new(), question, fake, waited_ms)
}

/// As [`asked`], over `fixture`.
fn asked_in(
    fixture: &Fixture,
    question: &str,
    fake: &Fake,
    waited_ms: u64,
) -> (RunEnd, Vec<serde_json::Value>) {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("bot-debug.jsonl");
    run_file::set(Some(file.clone()));
    let end = {
        let _recording = debug_log::begin(dir.path(), true, || serde_json::json!({}));
        ask_waited_in(fixture, &goal(question), fake, waited_ms)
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
    // The reviewer's four (2026-12-23): the none must be the kind's own,
    // and a clause about reading says it wasn't read.
    for fine in [
        "I haven't read any of your PRs yet.",
        "No, your PRs haven't been read yet.",
        "You have no watches, PRs not read yet.",
        "You have no watches and your PRs aren't read yet.",
    ] {
        assert!(!denies_unread(fine, prs, BotLang::En), "{fine}");
    }
    assert!(!denies_unread(
        "Ich habe noch keine Pull Requests gelesen.",
        prs,
        BotLang::De
    ));
    // Their real denials beside them.
    for denial in [
        "You don't have any PRs.",
        "No PRs are open.",
        "You have no watches and no PRs.",
        "Your PRs: none.",
    ] {
        assert!(denies_unread(denial, prs, BotLang::En), "{denial}");
    }
    // The reviewer's second pass (2026-12-23): seeing, finding and showing
    // never excuse a none, nor a reading verb behind "to" after the noun;
    // a list's none reaches every kind it names.
    for denial in [
        "I don't see any PRs.",
        "I found no PRs.",
        "There are no PRs to show.",
        "You have no PRs to check.",
        "You have no watches, reminders or PRs.",
        "No sessions, tasks or open PRs.",
    ] {
        assert!(denies_unread(denial, prs, BotLang::En), "{denial}");
    }
    for denial in [
        "Ich finde keine Pull Requests.",
        "Du hast keine Erinnerungen oder Pull Requests.",
    ] {
        assert!(denies_unread(denial, prs, BotLang::De), "{denial}");
    }
    for fine in [
        "I haven't checked any of your PRs yet.",
        "I haven't been able to load any PRs yet.",
    ] {
        assert!(!denies_unread(fine, prs, BotLang::En), "{fine}");
    }
    // The reviewer (2026-12-23): a list's none never reaches a kind given
    // a count or a quantity ("3 PRs", "some PRs", "two PRs").
    for fine in [
        "You have no watches, 3 PRs.",
        "You have no tasks but some PRs.",
        "No reminders, two PRs.",
    ] {
        assert!(!denies_unread(fine, prs, BotLang::En), "{fine}");
    }
    let tasks = kind_bit(Kind::Task);
    assert!(denies_unread(
        "Du hast keine Erinnerungen oder offenen Aufgaben.",
        tasks,
        BotLang::De
    ));
    for fine in [
        "Du hast keine Erinnerungen, 3 Aufgaben.",
        "Du hast keine Erinnerungen, aber einige Aufgaben.",
        "Keine Erinnerungen, zwei Aufgaben.",
    ] {
        assert!(!denies_unread(fine, tasks, BotLang::De), "{fine}");
    }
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

/// The reviewer (2026-12-23): a kind the card left unread and the model
/// then counts in full is a kind read: "You have no PRs." after a count of
/// 0 is a fact, and ships.
#[test]
fn a_kind_counted_after_the_card_may_be_none() {
    let fixture = Fixture::new();
    fixture
        .listed_empty
        .store(true, std::sync::atomic::Ordering::Relaxed);
    let fake = Fake::steps(vec![
        ScriptStep::call(
            "records",
            serde_json::json!({"action": "count", "kind": "prs"}),
        ),
        says("You have no PRs."),
    ]);
    let (end, _) = asked_in(&fixture, "how many PRs do I have?", &fake, 26_000);
    let prompt = &fake.requests.borrow()[0].prompt;
    assert!(prompt.contains("not read yet: "), "{prompt}");
    assert_eq!(shown(&end), "You have no PRs.", "{:#?}", end.steps);
}

/// The reviewer's first condition (2026-12-23): past the gathering limit
/// a kind whose last listing was quick is still read; only the one known
/// slow (or never timed) is left out.
#[test]
fn past_the_limit_only_the_slow_kind_is_left_out() {
    use crate::features::ai::kinds::KINDS;
    use crate::features::bot::tools::count::listing_took;
    for spec in KINDS {
        listing_took(spec.key, if spec.key == "prs" { 5_700 } else { 1 });
    }
    let fake = Fake::steps(vec![says("You have 2 sessions.")]);
    let (_, notes) = asked("how many PRs do I have?", &fake, 26_000);
    let prompt = &fake.requests.borrow()[0].prompt;
    let unread: Vec<&str> = prompt
        .lines()
        .filter(|l| l.starts_with("not read yet: "))
        .collect();
    assert_eq!(unread, ["not read yet: prs"], "{prompt}");
    let left: Vec<_> = of_kind(&notes, "left_out")
        .into_iter()
        .filter(|n| n["data"]["by"] == "gather_limit")
        .map(|n| n["data"]["items"][0]["part"].as_str().unwrap().to_owned())
        .filter(|p| KINDS.iter().any(|s| s.key == p))
        .collect();
    assert_eq!(left, ["prs"], "{notes:#?}");
}

/// The reviewer (2026-12-23): a count narrowed by a state is no read of
/// the whole kind: after a 0 of stuck processes, "You have no processes."
/// still denies what wasn't read.
#[test]
fn a_filtered_count_leaves_the_kind_unread() {
    crate::features::bot::tools::count::forget_listings();
    let fixture = Fixture::new();
    fixture
        .listed_empty
        .store(true, std::sync::atomic::Ordering::Relaxed);
    let fake = Fake::steps(vec![
        ScriptStep::call(
            "records",
            serde_json::json!({"action": "count", "kind": "processes", "state": "stuck"}),
        ),
        says("You have no processes."),
        says("None of your processes is stuck."),
    ]);
    let (end, _) = asked_in(&fixture, "how many processes are running?", &fake, 26_000);
    assert_eq!(
        shown(&end),
        "None of your processes is stuck.",
        "{:#?}",
        end.steps
    );
}

/// The reviewer (2026-12-23): a kind the card couldn't read is unread too.
#[test]
fn a_kind_the_card_couldnt_read_is_never_none() {
    // The plain fixture's listings fail: "prs couldn't read".
    let fake = Fake::steps(vec![
        says("You have no PRs."),
        says("I couldn't read your pull requests just now."),
    ]);
    let (end, _) = asked("how many PRs do I have?", &fake, 0);
    let prompt = &fake.requests.borrow()[0].prompt;
    assert!(prompt.contains("prs couldn't read"), "{prompt}");
    assert_eq!(
        shown(&end),
        "I couldn't read your pull requests just now.",
        "{:#?}",
        end.steps
    );
}

/// The coordinator (2026-12-23): kinds never timed are timed off the turn,
/// one at a time, so a later turn past the limit reads the quick ones; the
/// timer gives way the moment another question starts.
#[test]
fn untimed_kinds_are_timed_off_the_turn_and_give_way() {
    use crate::features::bot::tools::count::{forget_listings, time_untimed, untimed};
    forget_listings();
    let fixture = Fixture::new();
    let all = untimed().len();
    assert!(all > 1);
    // Another question starts after the first kind: it stops there.
    let asked_now = std::cell::Cell::new(false);
    let timed = time_untimed(&fixture, &|| {
        let now = asked_now.get();
        asked_now.set(true);
        now
    });
    assert_eq!(timed, 1);
    assert_eq!(untimed().len(), all - 1);
    // Left to run, it times the rest, and a turn past the limit then
    // reads every one (each quick here).
    assert_eq!(time_untimed(&fixture, &|| false), all - 1);
    assert!(untimed().is_empty());
    let fake = Fake::steps(vec![says("You have 2 sessions.")]);
    let (_, _) = asked_in(&fixture, "what's open?", &fake, 26_000);
    let prompt = &fake.requests.borrow()[0].prompt;
    assert!(!prompt.contains("not read yet"), "{prompt}");
}

/// The reviewer (2026-12-23): one listing timer in the whole app. While
/// one is inside a listing, a second start does nothing and that kind is
/// listed once; after it ends, a new start runs.
#[test]
fn one_listing_timer_runs_at_a_time() {
    use crate::features::bot::count::Of;
    use crate::features::bot::tools::count::{OneTimer, time_off_turn};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    static TIMER: OneTimer = OneTimer::new();
    let prs_listed = Arc::new(AtomicUsize::new(0));
    let let_go = Arc::new(AtomicBool::new(false));
    // A fixture whose PR listing holds until let go.
    let held = |listed: Arc<AtomicUsize>, let_go: Arc<AtomicBool>| {
        move || Fixture {
            on_listed: Some(Arc::new(move |of| {
                if of == Of::Prs {
                    listed.fetch_add(1, Ordering::SeqCst);
                    while !let_go.load(Ordering::SeqCst) {
                        std::thread::sleep(std::time::Duration::from_millis(5));
                    }
                }
            })),
            ..Fixture::new()
        }
    };
    let waited = |done: &dyn Fn() -> bool| {
        let start = std::time::Instant::now();
        while !done() {
            assert!(start.elapsed().as_secs() < 20, "timed out");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    };
    assert!(time_off_turn(
        &TIMER,
        held(Arc::clone(&prs_listed), Arc::clone(&let_go)),
        || false
    ));
    waited(&|| prs_listed.load(Ordering::SeqCst) == 1);
    // Inside the PR listing: a second start does nothing.
    assert!(!time_off_turn(
        &TIMER,
        held(Arc::clone(&prs_listed), Arc::clone(&let_go)),
        || false
    ));
    let_go.store(true, Ordering::SeqCst);
    waited(&|| !TIMER.running());
    assert_eq!(prs_listed.load(Ordering::SeqCst), 1, "PRs listed once");
    // After it ends, a new start runs (its own thread's kinds, untimed).
    assert!(time_off_turn(
        &TIMER,
        held(Arc::clone(&prs_listed), Arc::clone(&let_go)),
        || false
    ));
    waited(&|| !TIMER.running());
    assert_eq!(prs_listed.load(Ordering::SeqCst), 2);
}

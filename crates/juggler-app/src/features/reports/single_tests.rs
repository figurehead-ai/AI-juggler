#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use jiff::tz::TimeZone;
use juggler_core::storage::Storage;

use super::*;
use crate::features::ai::memory::RedactionSecrets;
use crate::features::bot::dto::{BotRowKind, BotState};
use crate::features::bot::fake::Fake;
use crate::features::bot::world::tests_support::row;
use crate::features::digest::rollup::DigestInfo;
use crate::features::digest::scheduler::{Due, Trigger};
use crate::features::reports::check::Scope;
use crate::features::reports::writer::{Written, write};

const HOUR: i64 = 3_600_000;
const DAY: i64 = 100 * 24 * HOUR;

/// A session row and its window's outcome: `state` as the rollup words
/// it, the need new in this window.
fn session(name: &str, state: &str, project: &str) -> (Row, Outcome) {
    let bot = match state {
        "finished" => BotState::Finished,
        "asks" => BotState::AsksYou,
        "failed" => BotState::Failed,
        _ => BotState::Working,
    };
    let mut r = row(BotRowKind::Session, name, Some(bot));
    r.project_id = Some(project.to_owned());
    r.project = Some(project.to_owned());
    let outcome = Outcome {
        id: name.to_owned(),
        name: name.to_owned(),
        project: Some(project.to_owned()),
        state: state.to_owned(),
        need_new: matches!(state, "asks" | "failed"),
        turns: Some(2),
        ..Outcome::default()
    };
    (r, outcome)
}

fn seed(items: Vec<(Row, Outcome)>, cared: Vec<String>) -> Seed {
    let (rows, outcomes): (Vec<Row>, Vec<Outcome>) = items.into_iter().unzip();
    Seed {
        due: Due {
            start_ms: DAY + 9 * HOUR,
            end_ms: DAY + 13 * HOUR,
            agents: rows.iter().map(|r| r.id.clone()).collect(),
            trigger: Trigger::Progress,
            important: Vec::new(),
            long: false,
        },
        rollup: DigestInfo::default(),
        rows,
        scope: Scope::default(),
        more_on_failures: false,
        sentences: 3,
        prefs_lines: vec!["Reports only about web-app".to_owned()],
        cared,
        dislikes: Vec::new(),
        openers: Vec::new(),
        digest_subject: None,
        folders: std::collections::HashMap::new(),
        outcomes,
        before: Vec::new(),
        progress: std::collections::HashMap::new(),
    }
}

fn write_one(storage: &Storage, drafter: &SingleShot<'_>, seed: &Seed, id: &str) -> Written {
    write(
        storage,
        drafter,
        seed,
        &TimeZone::UTC,
        &RedactionSecrets,
        id,
        DAY + 13 * HOUR,
    )
    .unwrap()
}

/// The records are the window's news only, a failure first, then the
/// cared-about project's, at most eight; what only went on working is
/// never one.
#[test]
fn the_records_are_news_led_by_needs_then_the_cared_about_project() {
    let mut items: Vec<(Row, Outcome)> = (0..10)
        .map(|i| session(&format!("docs-{i}"), "finished", "docs"))
        .collect();
    items.push(session("web-login", "finished", "web-app"));
    items.push(session("api-fix", "failed", "api"));
    items.push(session("api-busy", "working", "api"));
    let seed = seed(items, vec!["web-app".to_owned()]);
    let picked = records(&seed);
    assert_eq!(picked.len(), RECORDS_MAX);
    assert_eq!(picked[0].1.title, "api-fix", "a failure leads");
    assert_eq!(
        picked[1].1.title, "web-login",
        "then the project the user follows"
    );
    assert!(
        picked.iter().all(|(_, r)| r.title != "api-busy"),
        "working is no news"
    );
    assert_eq!(seed.still_working(), 1);
}

/// One call a draft, in the report's lane, within lanes 3 and 4's output
/// cap; the model's own words for what finished and with what result are
/// shown when they check out; what only went on working is one
/// code-written line, never handed to the model.
#[test]
fn one_call_writes_a_checked_cited_report_of_outcomes() {
    let storage = Storage::open_in_memory().unwrap();
    let (api, mut done) = session("api", "finished", "api");
    done.passed = Some(212);
    let items = vec![(api, done), session("web", "working", "web-app")];
    let fake = Fake::with(Box::new(|_| {
        Ok(r#"{"sentences":[{"text":"All 212 tests pass on “api” in “api”, which is finished.","records":[1]}]}"#.to_owned())
    }));
    let drafter = SingleShot::new(&fake, Lane::Background);
    // Today's sentences opened every other way: this line begins with its
    // tests ("All 212 tests"), as the model's sentence does.
    let mut s = seed(items, Vec::new());
    s.openers = ["_ finished", "_ in", "in _", "on _"]
        .map(str::to_owned)
        .to_vec();
    let written = write(
        &storage,
        &drafter,
        &s,
        &TimeZone::UTC,
        &RedactionSecrets,
        "r1",
        DAY + 13 * HOUR,
    )
    .unwrap();
    assert_eq!(written, Written::Posted("r1".into()));
    assert_eq!(fake.calls.get(), 1);
    assert_eq!(*fake.lanes.borrow(), [Some(Lane::Background)]);
    let request = &fake.requests.borrow()[0];
    assert!(request.max_tokens <= BG_OUTPUT_MAX);
    // The model gets the line's facts, never code's sentence.
    assert!(
        request
            .prompt
            .contains(r#""outcome": "finished", "tests": "all 212 tests passing""#),
        "{}",
        request.prompt
    );
    assert!(
        !request.prompt.contains("finished, with"),
        "{}",
        request.prompt
    );
    assert!(
        !request.prompt.contains("\u{201c}web\u{201d}"),
        "working stays out"
    );
    // The preferences are applied by code (the scope, the order), never
    // handed to the model as lines it could echo.
    assert!(!request.instructions.contains("Reports only about web-app"));
    assert!(request.instructions.contains("your own way"));
    let kept = storage.bot_reports().get("r1").unwrap().unwrap();
    assert!(
        kept.sentences.contains("All 212 tests pass"),
        "{}",
        kept.sentences
    );
    // The model is kept by its id; the expansion shows its name (D-172;
    // 0.5.7: one form in the column).
    assert_eq!(kept.engine.as_deref(), Some("apple-on-device"));
    assert!(kept.cites.contains("\"finished\""), "{}", kept.cites);
    assert!(
        kept.needs.contains("\"working\"") && kept.needs.contains("\"count\":1"),
        "{}",
        kept.needs
    );
}

/// D-172: a sentence of the model's that doesn't check out (an outcome
/// its record doesn't hold) falls back to its draft line, that sentence
/// alone; the report still posts, from one call.
#[test]
fn a_sentence_that_fails_falls_back_to_its_draft_line() {
    let storage = Storage::open_in_memory().unwrap();
    let fake = Fake::with(Box::new(|_| {
        Ok(r#"{"sentences":[{"text":"“api” failed in record 1.","records":[1]},{"text":"“web” in “web-app” has closed a task.","records":[2]}]}"#.to_owned())
    }));
    let drafter = SingleShot::new(&fake, Lane::Attention);
    let (web, mut closed) = session("web", "working", "web-app");
    closed.task = Some(crate::features::observe::TaskState::Done);
    let items = vec![session("api", "finished", "api"), (web, closed)];
    // An Important report: short, one sentence a record.
    let mut s = seed(items, Vec::new());
    s.due.trigger = Trigger::Important;
    let written = write_one(&storage, &drafter, &s, "r2");
    assert_eq!(written, Written::Posted("r2".into()));
    assert_eq!(fake.calls.get(), 1);
    let kept = storage.bot_reports().get("r2").unwrap().unwrap();
    let said: Vec<crate::features::reports::writer::ReportSentence> =
        serde_json::from_str(&kept.sentences).unwrap();
    let texts: Vec<&str> = said.iter().map(|s| s.text.as_str()).collect();
    assert_eq!(
        texts,
        [
            "In \u{201c}api\u{201d}, \u{201c}api\u{201d} finished.",
            "\u{201c}web\u{201d} in \u{201c}web-app\u{201d} has closed a task."
        ]
    );
}

/// Nothing new, no report: a window where everything only went on
/// working, or where every record is as the last report told it, posts
/// nothing and calls no model.
#[test]
fn nothing_new_posts_nothing() {
    let storage = Storage::open_in_memory().unwrap();
    let fake = Fake::with(Box::new(|_| {
        Ok(r#"{"sentences":[{"text":"“api” in “api” finished.","records":[1]}]}"#.to_owned())
    }));
    let drafter = SingleShot::new(&fake, Lane::Background);
    let working = vec![session("web", "working", "web-app")];
    assert_eq!(
        write_one(&storage, &drafter, &seed(working, Vec::new()), "r3"),
        Written::Nothing
    );
    assert_eq!(fake.calls.get(), 0);
    assert!(storage.bot_reports().get("r3").unwrap().is_none());
    let finished = seed(vec![session("api", "finished", "api")], Vec::new());
    assert_eq!(
        write_one(&storage, &drafter, &finished, "r4"),
        Written::Posted("r4".into())
    );
    // The same record in the same state, with nothing new since.
    assert_eq!(
        write_one(&storage, &drafter, &finished, "r5"),
        Written::Nothing
    );
    assert_eq!(fake.calls.get(), 1);
}

/// A time of day's report: its outline written two lines a call, kept in
/// the outline's order, one sentence a line, whatever order the model
/// gave them in.
#[test]
fn a_full_report_keeps_the_outline_order() {
    let storage = Storage::open_in_memory().unwrap();
    let (api, mut done) = session("api", "finished", "api");
    done.passed = Some(212);
    let (web, mut closed) = session("web", "working", "web-app");
    closed.task = Some(crate::features::observe::TaskState::Done);
    let mut s = seed(vec![(api, done), (web, closed)], Vec::new());
    s.due.trigger = Trigger::Scheduled;
    let news = records(&s);
    let lines = crate::features::reports::outline::outline(&s, &news, &TimeZone::UTC);
    assert_eq!(lines.len(), 3, "{lines:?}");
    // Every call answers with all three lines, the last first.
    let answer = serde_json::json!({ "sentences": lines
        .iter()
        .rev()
        .chain(lines.first())
        .map(|line| serde_json::json!({ "text": line.text, "records": line.cites }))
        .collect::<Vec<_>>() })
    .to_string();
    let fake = Fake::with(Box::new(move |_| Ok(answer.clone())));
    let drafter = SingleShot::new(&fake, Lane::Background).in_zone(TimeZone::UTC);
    assert_eq!(
        write_one(&storage, &drafter, &s, "r6"),
        Written::Posted("r6".into())
    );
    assert_eq!(fake.calls.get(), 2, "two lines a call");
    let kept = storage.bot_reports().get("r6").unwrap().unwrap();
    let said: Vec<crate::features::reports::writer::ReportSentence> =
        serde_json::from_str(&kept.sentences).unwrap();
    let texts: Vec<&str> = said.iter().map(|s| s.text.as_str()).collect();
    let expected: Vec<&str> = lines.iter().map(|l| l.text.as_str()).collect();
    assert_eq!(texts, expected);

    assert!(
        texts[0].starts_with("Since 9:00 AM, 2 sessions moved forward"),
        "{}",
        texts[0]
    );
}

/// A time of day's report, outlined: the opening's totals across the
/// Apps, a line a project, the runway line, each line passing the
/// report's check as it stands. An Important event's stays short.
#[test]
fn a_scheduled_report_has_its_totals_projects_and_runway() {
    use crate::features::reports::check::{Rules, sentence_ok};
    use crate::features::reports::outline::{full, outline};
    let on = |(mut r, mut o): (Row, Outcome), account: &str| {
        r.app_label = Some(account.to_owned());
        o.account = Some(account.to_owned());
        o.files = Some(2);
        (r, o)
    };
    let (a, mut parser) = on(session("parser", "finished", "api"), "Work Max");
    parser.passed = Some(148);
    let (b, mut cart) = on(session("cart", "working", "api"), "Work Max");
    cart.restarted = true;
    let (c, mut login) = on(session("login", "working", "web-app"), "Personal");
    login.task = Some(crate::features::observe::TaskState::Done);
    let (d, hooks) = on(session("hooks", "limit", "api"), "Personal");
    let mut s = seed(
        vec![(a, parser), (b, cart), (c, login), (d, hooks)],
        Vec::new(),
    );
    s.rollup.lines = vec![crate::features::digest::rollup::DigestLineInfo {
        session_id: "hooks".into(),
        name: "hooks".into(),
        level: 2,
        state: "limit".into(),
        ..Default::default()
    }];
    s.due.trigger = Trigger::Scheduled;
    assert!(full(&s));
    let news = records(&s);
    let lines = outline(&s, &news, &TimeZone::UTC);
    let texts: Vec<&str> = lines.iter().map(|l| l.text.as_str()).collect();
    // Tests and files only where they are the news: the finish's, never
    // the routine closed task's or the restart's.
    assert_eq!(
        texts,
        [
            "Since 9:00 AM, 3 sessions moved forward across \u{201c}Work Max\u{201d} and \u{201c}Personal\u{201d}: 1 finished, 1 closed a task and 1 restarted after a crash, while 1 needs you.",
            "In \u{201c}api\u{201d}, \u{201c}parser\u{201d} finished, with all 148 tests passing and 2 files changed, and \u{201c}cart\u{201d} restarted after a crash.",
            "\u{201c}login\u{201d} in \u{201c}web-app\u{201d} closed a task.",
            "\u{201c}Personal\u{201d} is out of usage: \u{201c}hooks\u{201d} reached its usage limit.",
        ]
    );
    let zone = TimeZone::UTC;
    let rules = Rules {
        window: (s.due.start_ms, s.due.end_ms),
        zone: &zone,
        scope: &s.scope,
        failure_first: false,
        secrets: &RedactionSecrets,
        outcomes: &s.outcomes,
        needs: s.needs().len(),
        measured: &[],
    };
    for line in &lines {
        let rows = line
            .cites
            .iter()
            .map(|n| news[usize::try_from(*n).unwrap() - 1].1.clone())
            .collect();
        let sentence = crate::features::reports::check::Sentence {
            text: line.text.clone(),
            rows,
        };
        assert_eq!(sentence_ok(&sentence, &rules), Ok(()), "{}", line.text);
    }
    // The user skips usage posts: no runway line (the Account out still
    // leads as its needs line).
    s.dislikes = vec!["usage".to_owned()];
    assert_eq!(outline(&s, &records(&s), &TimeZone::UTC).len(), 3);
    s.due.trigger = Trigger::Important;
    assert!(!full(&s));
}

/// 2026-12-04: a session that needs the user is told in its state beside
/// whatever else it did; tests and files only where they are the news.
#[test]
fn each_line_says_the_state_and_the_results_that_matter() {
    use crate::features::observe::TaskState;
    let one = |state: &str, need_new: bool| Outcome {
        id: "a".into(),
        name: "parser".into(),
        project: Some("api".into()),
        state: state.into(),
        need_new,
        passed: Some(148),
        files: Some(12),
        ..Outcome::default()
    };
    // A failure: what failed, never the last passing run.
    assert_eq!(
        one("failed", true).clause().unwrap(),
        "stopped with an error"
    );
    let mut failing = one("failed", true);
    failing.failed = Some(3);
    assert_eq!(
        failing.clause().unwrap(),
        "stopped with an error, with 3 of 151 tests failing"
    );
    // Told before, and a task closed since: both, the state now.
    let mut closed = one("failed", false);
    closed.task = Some(TaskState::Done);
    assert_eq!(
        closed.clause().unwrap(),
        "closed a task and is now stopped with an error"
    );
    let mut asks = one("asks", false);
    asks.task = Some(TaskState::Done);
    assert_eq!(
        asks.clause().unwrap(),
        "closed a task and is now waiting on your answer"
    );
    // A routine closed task: no tests, no files.
    let mut routine = one("working", false);
    routine.task = Some(TaskState::Done);
    assert_eq!(routine.clause().unwrap(), "closed a task");
    // A finish: its results are the news.
    assert_eq!(
        one("finished", false).clause().unwrap(),
        "finished, with all 148 tests passing and 12 files changed"
    );
    // A need told before and nothing else new: no line.
    assert_eq!(one("asks", false).clause(), None);
}

/// 2026-12-04: the model's sentence that tells a failed session's closed
/// task without its failure fails the check and falls back to code's.
#[test]
fn a_need_told_as_progress_alone_falls_back() {
    let storage = Storage::open_in_memory().unwrap();
    let fake = Fake::with(Box::new(|_| {
        Ok(r#"{"sentences":[{"text":"“api” in “api” closed a task.","records":[1]}]}"#.to_owned())
    }));
    let drafter = SingleShot::new(&fake, Lane::Attention);
    let (api, mut failed) = session("api", "failed", "api");
    failed.need_new = false;
    failed.task = Some(crate::features::observe::TaskState::Done);
    let mut s = seed(vec![(api, failed)], Vec::new());
    s.due.trigger = Trigger::Important;
    assert_eq!(
        write_one(&storage, &drafter, &s, "r7"),
        Written::Posted("r7".into())
    );
    let kept = storage.bot_reports().get("r7").unwrap().unwrap();
    assert!(
        kept.sentences
            .contains("closed a task and is now stopped with an error"),
        "{}",
        kept.sentences
    );
}

/// 0.5.7 (found on Dev): a two-line report told two asks and left out a
/// session that had got stuck. Stopped work leads (failed, then stuck,
/// then at its limit), and the most urgent need is always told, even past
/// the length asked: it takes the last line's place.
#[test]
fn a_stuck_session_outranks_an_ask_and_the_most_urgent_need_is_always_told() {
    let stuck = |name: &str| {
        let (mut r, mut o) = session(name, "working", "books");
        r.state = Some(BotState::Stuck);
        o.state = "stuck".to_owned();
        o.need_new = true;
        (r, o)
    };
    let mut s = seed(
        vec![
            session("handover", "asks", "aij"),
            session("aws", "asks", "booknyx"),
            stuck("membership"),
        ],
        Vec::new(),
    );
    s.sentences = 2;
    s.due.trigger = Trigger::Important;
    let news = records(&s);
    assert_eq!(news[0].1.title, "membership", "stuck leads the asks");
    let told = lines(&s, &news, &TimeZone::UTC);
    assert_eq!(told.len(), 2);
    assert_eq!(told[0].cites, [1], "the stuck session is told");
    assert!(told[0].text.contains("stuck"), "{}", told[0].text);

    let mut s = seed(
        vec![
            session("api", "finished", "api"),
            session("web", "finished", "web"),
            session("handover", "asks", "aij"),
        ],
        Vec::new(),
    );
    s.sentences = 2;
    s.due.trigger = Trigger::Returned;
    let news = records(&s);
    let told: Vec<u32> = lines(&s, &news, &TimeZone::UTC)
        .iter()
        .flat_map(|line| line.cites.clone())
        .collect();
    let ask = 1 + u32::try_from(news.iter().position(|(o, _)| o.state == "asks").unwrap()).unwrap();
    assert_eq!(told.len(), 2);
    assert!(told.contains(&ask), "the one need is told: {told:?}");
}

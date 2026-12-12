#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use std::cell::RefCell;

use jiff::tz::TimeZone;
use juggler_core::storage::Storage;

use super::*;
use crate::features::ai::memory::RedactionSecrets;
use crate::features::ai::tools::Row;
use crate::features::bot::dto::BotRowKind;
use crate::features::bot::dto::BotState;
use crate::features::bot::world::tests_support::row;
use crate::features::digest::rollup::{DigestInfo, DigestLineInfo};
use crate::features::digest::scheduler::{Due, Trigger};
use crate::features::reports::check::{Scope, Sentence};

const HOUR: i64 = 3_600_000;
const DAY: i64 = 100 * 24 * HOUR;

/// A drafter that gives its drafts in turn and keeps what it was told.
struct Scripted {
    drafts: RefCell<Vec<Drafted>>,
    told: RefCell<Vec<Option<String>>>,
}

impl Scripted {
    fn new(drafts: Vec<Drafted>) -> Self {
        Self {
            drafts: RefCell::new(drafts),
            told: RefCell::new(Vec::new()),
        }
    }
}

impl Drafter for Scripted {
    fn draft(&self, _seed: &Seed, told: Option<&str>) -> Drafted {
        self.told.borrow_mut().push(told.map(str::to_owned));
        let mut drafts = self.drafts.borrow_mut();
        if drafts.is_empty() {
            Drafted::Failed("engine")
        } else {
            drafts.remove(0)
        }
    }
}

fn session(name: &str, state: BotState) -> Row {
    let mut r = row(BotRowKind::Session, name, Some(state));
    r.project_id = Some(name.to_owned());
    r
}

fn seed(scope: Scope) -> Seed {
    Seed {
        rollup: DigestInfo {
            start_ms: DAY + 9 * HOUR,
            end_ms: DAY + 13 * HOUR,
            lines: vec![DigestLineInfo {
                session_id: "web-app".into(),
                name: "web-app".into(),
                level: 2,
                state: "asks".into(),
                at_ms: DAY + 12 * HOUR,
                ..DigestLineInfo::default()
            }],
            ..DigestInfo::default()
        },
        scope,
        ..Seed::plain(
            Due {
                start_ms: DAY + 9 * HOUR,
                end_ms: DAY + 13 * HOUR,
                agents: vec!["api".into(), "web-app".into(), "docs".into()],
                trigger: Trigger::Scheduled,
                important: Vec::new(),
                long: false,
            },
            vec![
                session("api", BotState::Finished),
                session("web-app", BotState::AsksYou),
                session("docs", BotState::Finished),
            ],
            Vec::new(),
            std::collections::HashMap::new(),
        )
    }
}

/// A progress report's seed: `api` and `docs` each finished, after two
/// turns.
fn progress_seed() -> Seed {
    use crate::features::reports::outcome::Outcome;
    let mut s = seed(Scope::default());
    s.due.trigger = Trigger::Progress;
    s.outcomes = ["api", "docs"]
        .iter()
        .map(|name| Outcome {
            id: (*name).to_owned(),
            name: (*name).to_owned(),
            project: Some((*name).to_owned()),
            state: "finished".to_owned(),
            turns: Some(2),
            ..Outcome::default()
        })
        .collect();
    s
}

fn draft(sentences: &[(&str, &[Row])]) -> Drafted {
    Drafted::Draft(Draft {
        sentences: sentences
            .iter()
            .map(|(text, rows)| Sentence {
                text: (*text).to_owned(),
                rows: rows.to_vec(),
            })
            .collect(),
        records_checked: 3,
        model: Some("apple-on-device".into()),
        has_agent_words: false,
        job_id: None,
        unchecked: 0,
        fallbacks: Vec::new(),
    })
}

fn write_with(storage: &Storage, drafter: &Scripted, seed: &Seed, id: &str) -> Written {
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

/// §5.3, `a_report_is_never_shown_unchecked`: a draft whose sentences
/// fail the check twice is refused; nothing of its words is kept, the
/// feed shows the gap line in its place, and the retry was told why in
/// plain words.
#[test]
fn a_report_is_never_shown_unchecked() {
    let storage = Storage::open_in_memory().unwrap();
    let s = seed(Scope::default());
    let api = s.rows[0].clone();
    let acting = draft(&[("I restarted api for you.", std::slice::from_ref(&api))]);
    let drafter = Scripted::new(vec![acting.clone(), acting]);
    let written = write_with(&storage, &drafter, &s, "r1");
    assert_eq!(written, Written::Refused("r1".into(), "check"));
    let told = drafter.told.borrow();
    assert_eq!(told.len(), 2, "retried once");
    assert!(told[0].is_none());
    assert!(
        told[1]
            .as_deref()
            .unwrap()
            .contains("never that anyone did")
    );
    let row = storage.bot_reports().get("r1").unwrap().unwrap();
    assert_eq!(row.state, "refused");
    assert_eq!(row.refusal.as_deref(), Some("check"));
    assert_eq!(
        (
            row.sentences.as_str(),
            row.needs.as_str(),
            row.cites.as_str()
        ),
        ("[]", "[]", "[]")
    );
    let page = storage
        .bot_reports()
        .page(None, DAY + 14 * HOUR, 10)
        .unwrap();
    assert_eq!(page.len(), 1, "the gap line stands in its place");
    let log = storage.ai_log().read(None, 0, 10).unwrap();
    assert!(log.iter().any(|e| e.verb == "refused"), "logged with codes");
}

/// D-182 for reports (item 1, the real engine on Dev: two drafts dropped
/// for `no_refs` and `claim`, and only the gap line came): when the
/// model's drafts don't check out but the window has news, code's own
/// lines are posted, each citing its record, with no model named. The
/// retry was still asked first.
#[test]
fn a_window_with_news_posts_codes_lines_when_the_models_drafts_fail() {
    let storage = Storage::open_in_memory().unwrap();
    let s = progress_seed();
    let api = s.rows[0].clone();
    let acting = draft(&[("I restarted api for you.", std::slice::from_ref(&api))]);
    let drafter = Scripted::new(vec![acting.clone(), acting]);
    assert_eq!(
        write_with(&storage, &drafter, &s, "r5"),
        Written::Posted("r5".into())
    );
    assert_eq!(
        drafter.told.borrow().len(),
        2,
        "the model was asked again first"
    );
    let row = storage.bot_reports().get("r5").unwrap().unwrap();
    assert_eq!(row.state, "posted");
    assert_eq!(row.engine, None, "code's words name no model");
    let sentences: Vec<ReportSentence> = serde_json::from_str(&row.sentences).unwrap();
    assert!(!sentences.is_empty());
    assert!(
        sentences.iter().all(|s| !s.cites.is_empty()),
        "each cites its record"
    );
    assert!(sentences.iter().all(|s| !s.text.contains("restarted")));
    let log = storage.ai_log().read(None, 0, 10).unwrap();
    assert!(log.iter().any(|e| e.verb == "posted"));
}

/// A draft that fails, then passes on its retry, is posted with its
/// code-written needs lines, its sentences and their cites.
#[test]
fn a_report_that_passes_on_its_retry_is_posted_with_its_needs_and_cites() {
    let storage = Storage::open_in_memory().unwrap();
    let s = seed(Scope::default());
    let (api, docs) = (s.rows[0].clone(), s.rows[2].clone());
    let drafter = Scripted::new(vec![
        draft(&[("Everything is fine.", &[])]),
        draft(&[(
            "api and docs finished their test fixes this morning.",
            &[api, docs],
        )]),
    ]);
    assert_eq!(
        write_with(&storage, &drafter, &s, "r2"),
        Written::Posted("r2".into())
    );
    let row = storage.bot_reports().get("r2").unwrap().unwrap();
    assert_eq!(row.state, "posted");
    let needs: Vec<NeedLine> = serde_json::from_str(&row.needs).unwrap();
    assert_eq!(needs.len(), 1);
    assert_eq!(
        (needs[0].key.as_str(), needs[0].session_id.as_str()),
        ("asks", "web-app")
    );
    let sentences: Vec<ReportSentence> = serde_json::from_str(&row.sentences).unwrap();
    assert_eq!(sentences[0].cites, [0, 1]);
    let cites: Vec<ReportCite> = serde_json::from_str(&row.cites).unwrap();
    assert_eq!(
        cites.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(),
        ["api", "docs"]
    );
    assert_eq!(row.records_checked, 3);
    assert_eq!(row.trigger, "scheduled");
}

/// The engine failing is a refusal too: no partial report.
#[test]
fn an_engine_failure_posts_nothing() {
    let storage = Storage::open_in_memory().unwrap();
    let drafter = Scripted::new(vec![Drafted::Failed("engine")]);
    assert_eq!(
        write_with(&storage, &drafter, &seed(Scope::default()), "r3"),
        Written::Refused("r3".into(), "engine")
    );
}

/// "Only web-app" (§6.1): a sentence about docs is dropped, and the needs
/// lines hold only what is in scope.
#[test]
fn a_scope_preference_holds_in_the_sentences_and_the_needs() {
    let storage = Storage::open_in_memory().unwrap();
    let s = seed(Scope {
        only: vec!["web-app".into()],
        skip: Vec::new(),
    });
    let (web, docs) = (s.rows[1].clone(), s.rows[2].clone());
    let drafter = Scripted::new(vec![draft(&[
        (
            "web-app is waiting on your answer.",
            std::slice::from_ref(&web),
        ),
        ("docs finished.", std::slice::from_ref(&docs)),
    ])]);
    assert_eq!(
        write_with(&storage, &drafter, &s, "r4"),
        Written::Posted("r4".into())
    );
    let row = storage.bot_reports().get("r4").unwrap().unwrap();
    assert!(!row.sentences.contains("docs") && !row.cites.contains("docs"));
    let mut out_of_scope = seed(Scope {
        only: vec!["api".into()],
        skip: Vec::new(),
    });
    out_of_scope.rollup.lines[0].session_id = "web-app".into();
    assert!(
        out_of_scope.needs().is_empty(),
        "web-app's need is outside 'only api'"
    );
}

/// 0.5.7 (found on Dev): "“Desktop Jive GUI” looks stuck" was told at
/// 7:35 and again at 7:50, as only the newest report's items counted as
/// told. Every report posted in the last two hours counts.
#[test]
fn what_any_recent_report_told_counts_as_told() {
    use juggler_core::storage::memory::reports::{NewReport, PostedReport};
    let storage = Storage::open_in_memory().unwrap();
    let now = DAY + 8 * HOUR;
    let topic = storage.chat().reports_topic(0).unwrap();
    let post = |id: &str, end: i64, cites: &str| {
        storage
            .bot_reports()
            .insert_writing(&NewReport {
                id,
                conversation_id: &topic,
                trigger: "important",
                trigger_ids: "[]",
                window_start_ms: end - 300_000,
                window_end_ms: end,
                prompt_version: 1,
                now_ms: end,
                ..NewReport::default()
            })
            .unwrap();
        storage
            .bot_reports()
            .post(
                id,
                &PostedReport {
                    needs: "[]",
                    sentences: r#"[{"text":"x.","cites":[0]}]"#,
                    cites,
                    now_ms: end,
                    ..PostedReport::default()
                },
            )
            .unwrap();
    };
    post(
        "old",
        now - 3 * HOUR,
        r#"[{"kind":"session","id":"docs","name":"docs","state":"finished"}]"#,
    );
    post(
        "earlier",
        now - 25 * 60_000,
        r#"[{"kind":"session","id":"jive-gui","name":"jive-gui","state":"stuck"}]"#,
    );
    post(
        "newest",
        now - 10 * 60_000,
        r#"[{"kind":"session","id":"jive-cli","name":"jive-cli","state":"stuck"}]"#,
    );
    let told = previous(&storage, now).unwrap();
    assert!(told.contains(&("jive-gui".to_owned(), "stuck".to_owned())));
    assert!(told.contains(&("jive-cli".to_owned(), "stuck".to_owned())));
    assert!(
        !told.iter().any(|(id, _)| id == "docs"),
        "older than two hours: {told:?}"
    );
}

/// 0.5.9 (the report-day gate: Rosa's German report was posted in code's
/// English lines): for a reader who doesn't read English, a sentence the
/// check drops is drafted again with its reasons before code's English
/// line takes its place; an English reader's falls back at once.
#[test]
fn another_readers_dropped_sentence_is_drafted_again_first() {
    let storage = Storage::open_in_memory().unwrap();
    let mut s = progress_seed();
    s.reader.lang = crate::features::bot::dto::BotLang::De;
    let api = s.rows[0].clone();
    let with_fallback = |text: &str| {
        let Drafted::Draft(mut d) = draft(&[(text, std::slice::from_ref(&api))]) else {
            unreachable!()
        };
        d.fallbacks = vec![Sentence {
            text: "\u{201c}api\u{201d} finished.".into(),
            rows: vec![api.clone()],
        }];
        Drafted::Draft(d)
    };
    let drafter = Scripted::new(vec![
        with_fallback("\u{201e}api\u{201c} ist \u{201e}fertig\u{201c}."),
        with_fallback("\u{201e}api\u{201c} ist fertig."),
    ]);
    write_with(&storage, &drafter, &s, "r-de");
    assert_eq!(
        drafter.told.borrow().len(),
        2,
        "drafted again, not posted in English"
    );
    let row = storage.bot_reports().get("r-de").unwrap().unwrap();
    assert!(row.sentences.contains("ist fertig"), "{}", row.sentences);

    let s = progress_seed();
    let drafter = Scripted::new(vec![with_fallback(
        "\u{201c}api\u{201d} is \u{201c}done\u{201d}.",
    )]);
    write_with(&storage, &drafter, &s, "r-en");
    assert_eq!(
        drafter.told.borrow().len(),
        1,
        "an English reader falls back at once"
    );
}

/// A dropped sentence's fallback only adds a record no kept sentence
/// already tells: code's line for one record is never posted twice.
#[test]
fn a_fallback_never_tells_a_record_twice() {
    let storage = Storage::open_in_memory().unwrap();
    let s = progress_seed();
    let api = s.rows[0].clone();
    let Drafted::Draft(mut d) = draft(&[
        (
            "\u{201c}api\u{201d} is \u{201c}done\u{201d}.",
            std::slice::from_ref(&api),
        ),
        (
            "\u{201c}api\u{201d} finished after 2 turns.",
            std::slice::from_ref(&api),
        ),
    ]) else {
        unreachable!()
    };
    d.fallbacks = vec![
        Sentence {
            text: "\u{201c}api\u{201d} finished.".into(),
            rows: vec![api.clone()],
        },
        Sentence {
            text: "\u{201c}api\u{201d} finished after 2 turns.".into(),
            rows: vec![api.clone()],
        },
    ];
    let drafter = Scripted::new(vec![Drafted::Draft(d)]);
    write_with(&storage, &drafter, &s, "r-once");
    let row = storage.bot_reports().get("r-once").unwrap().unwrap();
    assert_eq!(
        row.sentences.matches("\u{201c}api\u{201d}").count(),
        1,
        "{}",
        row.sentences
    );
}

/// NA1 (the night-away lab, 2026-12-12): a session with no title of its
/// own is named in the sentences by its outcome's name ("shop · started
/// 2:05 AM"), not its row's title, so its fallback was posted beside the
/// decision that already told it: "At “shop”, “shop · started …” stopped
/// with an error." then "“shop · started …” stopped with an error in
/// “shop”." A record told by its outcome's name is told.
#[test]
fn a_fallback_never_tells_an_untitled_session_twice() {
    let storage = Storage::open_in_memory().unwrap();
    let mut s = progress_seed();
    let named = "api \u{b7} started 2:05 AM";
    s.outcomes[0].name = named.to_owned();
    s.rows[0].title = "Untitled session".to_owned();
    let api = s.rows[0].clone();
    let Drafted::Draft(mut d) = draft(&[
        (
            "\u{201c}api\u{201d} is \u{201c}done\u{201d}.",
            std::slice::from_ref(&api),
        ),
        (
            &format!("\u{201c}{named}\u{201d} finished."),
            std::slice::from_ref(&api),
        ),
    ]) else {
        unreachable!()
    };
    d.fallbacks = vec![
        Sentence {
            text: format!("In \u{201c}api\u{201d}, \u{201c}{named}\u{201d} finished."),
            rows: vec![api.clone()],
        },
        Sentence {
            text: format!("\u{201c}{named}\u{201d} finished."),
            rows: vec![api.clone()],
        },
    ];
    let drafter = Scripted::new(vec![Drafted::Draft(d)]);
    write_with(&storage, &drafter, &s, "r-untitled");
    let row = storage.bot_reports().get("r-untitled").unwrap().unwrap();
    assert_eq!(row.state, "posted");
    assert_eq!(row.sentences.matches(named).count(), 1, "{}", row.sentences);
}

/// NA1: code's line for a dropped sentence never tells a need a kept
/// decision already tells: by record id, whatever its words.
#[test]
fn a_fallback_never_retells_a_need_its_decision_told() {
    let storage = Storage::open_in_memory().unwrap();
    let mut s = progress_seed();
    // Its session is untitled, and the kept decision names only its
    // project: no name check can see it was told.
    let named = "api \u{b7} started 2:05 AM";
    s.outcomes[0].state = "failed".to_owned();
    s.outcomes[0].need_new = true;
    s.outcomes[0].name = named.to_owned();
    s.rows[0].title = "Untitled session".to_owned();
    let api = s.rows[0].clone();
    let Drafted::Draft(mut d) = draft(&[
        // Refused: a quoted name no record has.
        (
            "\u{201c}nowhere\u{201d} is held up.",
            std::slice::from_ref(&api),
        ),
        (
            "In \u{201c}api\u{201d}, the session stopped with an error.",
            std::slice::from_ref(&api),
        ),
    ]) else {
        unreachable!()
    };
    d.fallbacks = vec![
        Sentence {
            text: format!("\u{201c}{named}\u{201d} stopped with an error."),
            rows: vec![api.clone()],
        },
        Sentence {
            text: "In \u{201c}api\u{201d}, the session stopped with an error.".to_owned(),
            rows: vec![api.clone()],
        },
    ];
    let drafter = Scripted::new(vec![Drafted::Draft(d)]);
    write_with(&storage, &drafter, &s, "r-need-once");
    let row = storage.bot_reports().get("r-need-once").unwrap().unwrap();
    assert_eq!(row.state, "posted");
    assert_eq!(
        row.sentences.matches("stopped with an error").count(),
        1,
        "{}",
        row.sentences
    );
}

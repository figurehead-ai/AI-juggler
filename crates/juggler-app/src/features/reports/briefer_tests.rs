#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]

use super::*;
use crate::features::reports::groups::{Progress, Verdict};
use crate::features::reports::writer::{Written, write};
use crate::features::{
    ai::{memory::RedactionSecrets, run::AiFailure},
    bot::{dto::BotState, fake::Fake},
    digest::scheduler::{Due, Trigger},
};
use jiff::tz::TimeZone;
use juggler_core::storage::Storage;

const HOUR: i64 = 3_600_000;
const DAY: i64 = 100 * 24 * HOUR;

use super::super::briefing::tests::{docs_site, session, shop_api};

/// The design's evening (§2, example A, the fixture world): `shop-api`
/// with a session asking, `docs-site` measured at 12 of 14 tasks with a
/// task closed in the window.
fn evening() -> Seed {
    // `shop-api` asking, `docs-site`'s closed task (not a need here).
    let (mut outcomes, _): (Vec<Outcome>, Vec<Row>) =
        shop_api().into_iter().chain(docs_site()).unzip();
    if let Some(closed) = outcomes.get_mut(1) {
        closed.need_new = false;
    }
    let mut progress = std::collections::HashMap::new();
    progress.insert(
        "p:docs-site".to_owned(),
        Progress {
            done: 12,
            total: 14,
            source: "tasks".into(),
        },
    );
    Seed::plain(
        Due {
            start_ms: DAY + 15 * HOUR,
            end_ms: DAY + 20 * HOUR,
            agents: vec!["Drop payments table".into(), "Search page".into()],
            trigger: Trigger::Progress,
            important: Vec::new(),
            long: false,
        },
        vec![
            session("Drop payments table", BotState::AsksYou, "shop-api"),
            session("Search page", BotState::Idle, "docs-site"),
        ],
        outcomes,
        progress,
    )
}

/// A model that briefs each project from its facts, as a careful one
/// would: the shop waits on the user, the docs are measured.
fn careful(request: &crate::features::ai::engine::Request) -> Result<String, AiFailure> {
    let answer = if request.prompt.contains("“shop-api”") {
        serde_json::json!({
            "verdict": "waiting_on_you",
            "progress": "“shop-api” is waiting on your answer before “Drop payments table” goes on.",
            "decisions": ["“Drop payments table” asks you a question about the old payments table."],
            "records": [1]
        })
    } else {
        serde_json::json!({
            "verdict": "moving",
            "progress": "“Search page” closed a task in “docs-site”, and 12 of its 14 tasks are done.",
            "decisions": [],
            "records": [1]
        })
    };
    Ok(answer.to_string())
}

/// The evening (both projects) as `fake` briefs it, in UTC.
fn evening_said(fake: &Fake) -> Vec<String> {
    sentences_of(
        &Briefer::new(fake, Lane::Background)
            .in_zone(TimeZone::UTC)
            .draft(&evening(), None),
    )
}

fn sentences_of(drafted: &Drafted) -> Vec<String> {
    match drafted {
        Drafted::Draft(draft) => draft.sentences.iter().map(|s| s.text.clone()).collect(),
        Drafted::Failed(code) => panic!("failed: {code}"),
    }
}

/// §7 step 5: each project is briefed on its own facts, in code's rank
/// (what needs the user first), and the report posts through the real
/// check with the measured figure kept.
#[test]
fn each_project_is_briefed_on_its_own_facts() {
    let fake = Fake::with(Box::new(careful));
    let briefer = Briefer::new(&fake, Lane::Background).in_zone(TimeZone::UTC);
    let seed = evening();
    let said = sentences_of(&briefer.draft(&seed, None));
    // The shop's wait is told once, by its decision (NA1).
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(
        said[0].starts_with("“Drop payments table”"),
        "needs first: {said:?}"
    );
    assert!(said[1].contains("12 of its 14"), "{said:?}");
    assert_eq!(fake.calls.get(), 2, "one call a project");
    let routes = briefer.routes.borrow().clone();
    assert_eq!(
        routes,
        vec![
            ("shop-api".to_owned(), "model"),
            ("docs-site".to_owned(), "model")
        ]
    );

    let storage = Storage::open_in_memory().unwrap();
    let fake = Fake::with(Box::new(careful));
    let briefer = Briefer::new(&fake, Lane::Background).in_zone(TimeZone::UTC);
    let written = write(
        &storage,
        &briefer,
        &seed,
        &TimeZone::UTC,
        &RedactionSecrets,
        "r1",
        DAY + 20 * HOUR,
    )
    .unwrap();
    assert_eq!(written, Written::Posted("r1".into()));
    let row = storage.bot_reports().get("r1").unwrap().unwrap();
    assert!(row.sentences.contains("12 of its 14"), "{}", row.sentences);
    assert!(row.groups.contains("\"done\":12"), "{}", row.groups);
}

/// §8: a briefing that hides a need as progress, or invents a figure, is
/// told what missed and asked once more; still wrong, the group gets
/// code's own line for its record.
#[test]
fn a_briefing_that_misses_is_retried_then_code_writes_it() {
    let fake = Fake::with(Box::new(|request| {
        let answer = if request.prompt.contains("“shop-api”") {
            serde_json::json!({"verdict": "moving", "progress": "“shop-api” is moving along.", "decisions": [], "records": [1]})
        } else {
            serde_json::json!({"verdict": "moving", "progress": "“docs-site” is about 4% done.", "decisions": [], "records": [1]})
        };
        Ok(answer.to_string())
    }));
    let briefer = Briefer::new(&fake, Lane::Background).in_zone(TimeZone::UTC);
    let said = sentences_of(&briefer.draft(&evening(), None));
    assert_eq!(fake.calls.get(), 4, "each project asked twice");
    let requests = fake.requests.borrow();
    assert!(
        requests[1].prompt.contains("the project is waiting on you"),
        "{}",
        requests[1].prompt
    );
    assert!(
        requests[3].prompt.contains("12 of 14 (86%)"),
        "{}",
        requests[3].prompt
    );
    // Code's lines: shop-api's need; docs-site's measured figure, then
    // its closed task (0.5.9: a measured project's figure is never lost).
    assert_eq!(said.len(), 3, "{said:?}");
    assert_eq!(
        said[1],
        "\u{201c}docs-site\u{201d} has 12 of its 14 tasks done (86%)."
    );
    assert!(
        said.iter()
            .all(|s| !s.contains("4%") && !s.contains("moving along"))
    );
    let routes = briefer.routes.borrow().clone();
    assert!(
        routes.iter().all(|(_, route)| *route == "code"),
        "{routes:?}"
    );
}

/// The north star: the loop briefs first; what it gives is used when it
/// holds to the project, and a loop sentence citing another project's
/// record goes to the structured call instead.
#[test]
fn the_loop_briefs_first_when_it_holds() {
    let fake = Fake::with(Box::new(careful));
    let looper = |project: &Project<'_>| {
        let (outcome, row) = project.records[0].clone();
        // 0.5.10: a loop sentence tells a fact of its record (rule 11).
        let did = outcome
            .did()
            .or_else(|| outcome.need_words(false).map(str::to_owned))
            .unwrap_or_default();
        let text = format!(
            "“{}” is where the loop says it is: “{}” {did}.",
            project.name(),
            row.title
        );
        let mut rows = vec![row];
        if project.name() == "docs-site" {
            rows.push(session("Elsewhere", BotState::Finished, "shop-api"));
        }
        Some(Draft {
            sentences: vec![Sentence { text, rows }],
            ..Draft::default()
        })
    };
    let briefer = Briefer::new(&fake, Lane::Background)
        .in_zone(TimeZone::UTC)
        .with_loop(&looper);
    let said = sentences_of(&briefer.draft(&evening(), None));
    assert_eq!(
        said[0],
        "“shop-api” is where the loop says it is: “Drop payments table” is waiting on your answer."
    );
    let routes = briefer.routes.borrow().clone();
    assert_eq!(
        routes,
        vec![
            ("shop-api".to_owned(), "loop"),
            ("docs-site".to_owned(), "model")
        ]
    );
    assert_eq!(
        fake.calls.get(),
        1,
        "only docs-site needed the structured call"
    );
}

/// An engine that fails gives no draft (the writer refuses with
/// `engine`); a window with no news gives an empty one.
#[test]
fn an_engine_failure_is_no_draft() {
    let fake = Fake::with(Box::new(|_| Err(AiFailure::HelperDidntStart)));
    let briefer = Briefer::new(&fake, Lane::Background);
    assert!(matches!(
        briefer.draft(&evening(), None),
        Drafted::Failed("engine")
    ));
    let mut quiet = evening();
    quiet.outcomes.clear();
    assert!(matches!(
        briefer.draft(&quiet, None),
        Drafted::Draft(d) if d.sentences.is_empty()
    ));
}

/// The project line of a briefing's prompt, as JSON.
fn project_line(request: &crate::features::ai::engine::Request) -> serde_json::Value {
    let line = request
        .prompt
        .lines()
        .find(|l| l.contains("\"project\""))
        .unwrap();
    serde_json::from_str(line).unwrap()
}

/// The briefing a model gives that tells each project's resolved state
/// back with its evidence in the facts' own words: its first record's
/// outcome, and each waiting session's.
fn echoing(
    request: &crate::features::ai::engine::Request,
    turn: &std::cell::Cell<usize>,
) -> Result<String, AiFailure> {
    let head = project_line(request);
    let project = head["project"].as_str().unwrap();
    let stands = head["as it stands"].as_str().unwrap();
    let verdict = [
        Verdict::WaitingOnYou,
        Verdict::Stuck,
        Verdict::Moving,
        Verdict::Done,
        Verdict::Quiet,
    ]
    .into_iter()
    .find(|v| crate::features::reports::briefing::stands(*v) == stands)
    .unwrap();
    let records: Vec<serde_json::Value> = request
        .prompt
        .lines()
        .filter(|l| l.contains("\"record\": "))
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let told = |r: &serde_json::Value| {
        format!(
            "{} {}.",
            r["session"].as_str().unwrap_or_default(),
            r["outcome"]
                .as_str()
                .or_else(|| r["waits on the user"].as_str())
                .unwrap_or_default()
        )
    };
    // Its evidence: up to two records' outcomes.
    let first = records
        .iter()
        .take(2)
        .map(|r| told(r).trim_end_matches('.').to_owned())
        .collect::<Vec<_>>()
        .join(", and ");
    // It begins the way the day has used least, as the request asks.
    let avoid = request
        .prompt
        .lines()
        .find(|l| l.contains("already often begin"))
        .unwrap_or("");
    let first = first.trim_end_matches('.');
    // It begins the way the day has used least, as the request asks,
    // turning through its forms.
    let fresh = |text: &String| {
        !avoid.contains(&format!(
            "\"{}\"",
            crate::features::reports::outcome::opener(text)
        ))
    };
    let pick = |forms: Vec<String>| {
        let n = turn.get();
        turn.set(n + 1);
        let len = forms.len();
        (0..len)
            .map(|i| forms[(n + i) % len].clone())
            .find(|f| fresh(f))
            .unwrap_or_else(|| forms[n % len].clone())
    };
    let progress = pick(vec![
        format!("{project} is {stands}, and {first}."),
        format!("In {project}, {first}, so it is {stands}."),
        format!("For {project}, {first}, and it is {stands}."),
        format!("{first}, so {project} is {stands}."),
        format!("Over at {project}, {first}, and it is {stands}."),
    ]);
    let decisions: Vec<String> = records
        .iter()
        .filter(|r| r["waits on the user"].is_string())
        .take(2)
        .map(|r| {
            let said = told(r);
            let said = said.trim_end_matches('.');
            pick(vec![
                format!("{said}."),
                format!("At {project}, {said}."),
                format!("Still in {project}, {said}."),
            ])
        })
        .collect();
    Ok(serde_json::json!({
        "verdict": verdict,
        "progress": progress,
        "decisions": decisions,
        "records": (1..=records.len()).collect::<Vec<_>>(),
    })
    .to_string())
}

/// §7 step 3's fleet replay: the synthetic day briefed per project.
/// Briefings that miss every time (a need told as moving, a figure from
/// nowhere) are each asked twice and then written by code, and the day
/// still holds: every written report posted, no cite outside its own
/// report, the day's rules (no need told without its state, nothing
/// repeated). Briefings that tell each project as it stands are the
/// model's.
#[test]
fn the_day_briefed_per_project_holds() {
    use crate::features::reports::fleet::{Day, cites_outside, gate, replay};
    let careless = Fake::with(Box::new(|_| {
        Ok(serde_json::json!({
            "verdict": "moving",
            "progress": "Everything is about 50% done.",
            "decisions": [],
            "records": [1],
        })
        .to_string())
    }));
    let storage = Storage::open_in_memory().unwrap();
    let briefer = Briefer::new(&careless, Lane::Background).in_zone(TimeZone::UTC);
    let made = replay(&storage, &briefer, &Day::default());
    let written: Vec<_> = made
        .iter()
        .filter(|m| m.written != Written::Nothing)
        .collect();
    assert!(!written.is_empty());
    assert!(
        written
            .iter()
            .all(|m| matches!(m.written, Written::Posted(_))),
        "{:?}",
        written.iter().map(|m| &m.written).collect::<Vec<_>>()
    );
    assert!(cites_outside(&storage, &made).is_empty());
    assert_eq!(gate(&storage, &made), Vec::<String>::new());
    assert_eq!(careless.calls.get() % 2, 0, "each group asked twice");

    let turn = std::cell::Cell::new(0);
    let fake = Fake::with(Box::new(move |r| echoing(r, &turn)));
    let storage = Storage::open_in_memory().unwrap();
    let briefer = Briefer::new(&fake, Lane::Background).in_zone(TimeZone::UTC);
    let made = replay(&storage, &briefer, &Day::default());
    assert!(cites_outside(&storage, &made).is_empty());
    let posted = made
        .iter()
        .filter(|m| matches!(m.written, Written::Posted(_)))
        .count();
    assert!(posted > 0);
    assert_eq!(gate(&storage, &made), Vec::<String>::new());
    // The model wrote them: each posted report names its engine.
    let by_model = made
        .iter()
        .filter(|m| matches!(m.written, Written::Posted(_)))
        .filter(|m| {
            storage
                .bot_reports()
                .get(&m.id)
                .unwrap()
                .unwrap()
                .engine
                .is_some()
        })
        .count();
    assert_eq!(by_model, posted, "{by_model} of {posted} by the model");
}

/// 0.5.9 (the report-day gate: "12 of 14 tasks done" was lost with the
/// brief that never named the session that closed a task): a brief that
/// holds to everything but its evidence is kept, and code's own line for
/// the session it left out follows it.
#[test]
fn a_brief_that_leaves_out_its_evidence_gets_codes_line() {
    let fake = Fake::with(Box::new(|request| {
        let answer = if request.prompt.contains("“shop-api”") {
            serde_json::json!({
                "verdict": "waiting_on_you",
                "progress": "“shop-api” is waiting on your answer before “Drop payments table” goes on.",
                "left": "none",
                "decisions": ["“Drop payments table” asks you a question about the old payments table."],
                "records": [1]
            })
        } else {
            serde_json::json!({
                "verdict": "moving",
                "progress": "“docs-site” is moving, with 12 of its 14 tasks done.",
                "left": "none",
                "decisions": [],
                "records": [1]
            })
        };
        Ok(answer.to_string())
    }));
    let said = evening_said(&fake);
    let docs: Vec<&String> = said.iter().filter(|s| s.contains("docs-site")).collect();
    assert!(docs.iter().any(|s| s.contains("12 of its 14")), "{said:?}");
    assert!(
        docs.iter().any(|s| s.contains("“Search page”")),
        "code's line names the session that closed a task: {said:?}"
    );
}

/// 0.5.9 (the report-day gate: Rosa's German report fell back to code's
/// English lines): a German reader's code lines are German, names as
/// written in German quotation marks.
#[test]
fn a_german_readers_code_lines_are_german() {
    let fake = Fake::with(Box::new(|_| Ok("not the shape".to_owned())));
    let briefer = Briefer::new(&fake, Lane::Background).in_zone(TimeZone::UTC);
    let mut seed = evening();
    seed.reader.lang = crate::features::bot::dto::BotLang::De;
    let said = sentences_of(&briefer.draft(&seed, None));
    assert!(
        said.contains(&"\u{201e}Drop payments table\u{201c} in \u{201e}shop-api\u{201c} wartet auf deine Antwort.".to_owned()),
        "{said:?}"
    );
    assert!(
        said.contains(
            &"\u{201e}Search page\u{201c} in \u{201e}docs-site\u{201c} hat eine Aufgabe erledigt."
                .to_owned()
        ),
        "{said:?}"
    );
}

/// 0.5.10 (AJ-E3878 step 6, Apple's loop recorded): the loop's answer is
/// a plain reply, its sentences cited by the records they name; one that
/// names only the project cites the project's records, a straight-quoted
/// name gets its curly quotes, and the agent's question, quoted as
/// written, is posted with its session.
#[test]
fn the_loops_plain_reply_briefs_the_project() {
    use crate::features::reports::report_day::{Variant, id_of, seed};
    let day = seed(Variant::Plain);
    let rows = day.rows.clone();
    let row = |name: &str| rows.iter().find(|r| r.id == id_of(name)).unwrap().clone();
    let looper = |project: &Project<'_>| {
        let sentences = match project.name().as_str() {
            "tidewater-booking" => vec![
                Sentence {
                    text: "\"tidewater-booking\" is waiting on you: \"calendar-sync\" stopped at a 403 from Google Calendar.".to_owned(),
                    rows: Vec::new(),
                },
                Sentence {
                    text: format!(
                        "\u{201c}calendar-sync\u{201d} asks: \u{201c}{}\u{201d}",
                        crate::features::reports::report_day::QUESTION
                    ),
                    rows: vec![row("calendar-sync")],
                },
            ],
            "tidewater-admin" => vec![Sentence {
                text: "You have 12 measured tasks done for \"tidewater-admin\", and \"export-bookings\" closed a task.".to_owned(),
                rows: vec![row("export-bookings")],
            }],
            _ => vec![Sentence {
                text: "\u{201c}fernleaf-shop\u{201d} is moving, the fact that it moves shows progress.".to_owned(),
                rows: Vec::new(),
            }],
        };
        Some(Draft {
            sentences,
            ..Draft::default()
        })
    };
    let fake = Fake::with(Box::new(careful));
    let briefer = Briefer::new(&fake, Lane::Background)
        .in_zone(TimeZone::UTC)
        .with_loop(&looper);
    let storage = Storage::open_in_memory().unwrap();
    let written = write(
        &storage,
        &briefer,
        &day,
        &TimeZone::UTC,
        &RedactionSecrets,
        "loop-plain",
        crate::features::reports::report_day::END,
    )
    .unwrap();
    assert!(matches!(written, Written::Posted(_)), "{written:?}");
    let row = storage.bot_reports().get("loop-plain").unwrap().unwrap();
    let said: Vec<String> = serde_json::from_str::<serde_json::Value>(&row.sentences)
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["text"].as_str().unwrap().to_owned())
        .collect();
    let routes = briefer.routes.borrow().clone();
    assert_eq!(
        routes[0],
        ("tidewater-booking".to_owned(), "loop"),
        "{routes:?} {said:?}"
    );
    assert!(
        said.iter().any(|s| s.contains("service account")),
        "the question: {said:?}"
    );
    assert!(
        said.iter().any(|s| s.contains("12 of its 14")),
        "the measured line leads: {said:?}"
    );
    assert!(
        said.iter().all(|s| !s.contains("the fact that")),
        "no filler: {said:?}"
    );
    assert!(
        said.iter().all(|s| !s.contains('"')),
        "curly names: {said:?}"
    );
}

/// 0.5.10 (the blind scorers, Rosa's report day): the loop told the
/// agent's note on its own ("The agent notes … with the checkout page's
/// images left"), and it must reach the report.
#[test]
fn the_loops_note_sentence_reaches_the_report() {
    use crate::features::reports::report_day::{Variant, seed};
    let day = seed(Variant::Plain);
    let looper = |project: &Project<'_>| {
        // The loop hands its answer over sentence by sentence.
        let texts: &[&str] = match project.name().as_str() {
            "fernleaf-shop" => &[
                "\u{201c}fernleaf-shop\u{201d} is moving, with \u{201c}lazy-images\u{201d} having its pull request merged.",
                "\u{201c}discount-codes\u{201d} is still open.",
                "The agent notes lazy loading for the product grid and gallery, with the checkout page's images left, and nothing blocks them.",
            ],
            "tidewater-admin" => &[
                "\u{201c}tidewater-admin\u{201d} is moving with 12 of 14 tasks done, and \u{201c}export-bookings\u{201d} closed a task.",
            ],
            _ => &["The session \u{201c}calendar-sync\u{201d} is waiting on your answer."],
        };
        Some(Draft {
            sentences: texts
                .iter()
                .map(|text| Sentence {
                    text: (*text).to_owned(),
                    rows: Vec::new(),
                })
                .collect(),
            ..Draft::default()
        })
    };
    let fake = Fake::with(Box::new(careful));
    let briefer = Briefer::new(&fake, Lane::Background)
        .in_zone(TimeZone::UTC)
        .with_loop(&looper);
    let storage = Storage::open_in_memory().unwrap();
    let written = write(
        &storage,
        &briefer,
        &day,
        &TimeZone::UTC,
        &RedactionSecrets,
        "loop-note",
        crate::features::reports::report_day::END,
    )
    .unwrap();
    let row = storage.bot_reports().get("loop-note").unwrap().unwrap();
    let said: Vec<String> = serde_json::from_str::<serde_json::Value>(&row.sentences)
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["text"].as_str().unwrap().to_owned())
        .collect();
    let routes = briefer.routes.borrow().clone();
    assert!(
        said.iter()
            .any(|s| s.contains("checkout page's images left")),
        "{written:?} {routes:?} {said:?}"
    );
}

/// 0.5.10 (the blind scorers, Rosa's German report): what her agent's
/// note says is left comes from the model's structured `left`, in the
/// reader's language, whether or not the loop told it; nothing reads its
/// words.
#[test]
fn the_notes_left_reaches_a_german_report_from_the_structured_field() {
    use crate::features::reports::report_day::{Variant, seed};
    let day = seed(Variant::German);
    let looper = |project: &Project<'_>| {
        let texts: &[&str] = match project.name().as_str() {
            "fernleaf-shop" => &[
                "\u{201e}lazy-images\u{201c} in \u{201e}fernleaf-shop\u{201c} hat einen gemergten Pull Request.",
            ],
            "tidewater-admin" => &[
                "\u{201e}export-bookings\u{201c} in \u{201e}tidewater-admin\u{201c} hat eine Aufgabe erledigt.",
            ],
            _ => &["\u{201e}calendar-sync\u{201c} wartet auf deine Antwort."],
        };
        Some(Draft {
            sentences: texts
                .iter()
                .map(|text| Sentence {
                    text: (*text).to_owned(),
                    rows: Vec::new(),
                })
                .collect(),
            ..Draft::default()
        })
    };
    let structured = |request: &crate::features::ai::engine::Request| {
        let answer = if request.prompt.contains("fernleaf-shop") {
            serde_json::json!({
                "verdict": "moving",
                "progress": "\u{201e}fernleaf-shop\u{201c} kommt voran.",
                "left": "Laut seinem Agenten fehlen noch die Bilder der Checkout-Seite.",
                "decisions": [],
                "records": [1]
            })
        } else {
            serde_json::json!({"verdict": "moving", "progress": "", "left": "none", "decisions": [], "records": []})
        };
        Ok::<String, AiFailure>(answer.to_string())
    };
    let fake = Fake::with(Box::new(structured));
    let briefer = Briefer::new(&fake, Lane::Background)
        .in_zone(TimeZone::UTC)
        .with_loop(&looper);
    let storage = Storage::open_in_memory().unwrap();
    let written = write(
        &storage,
        &briefer,
        &day,
        &TimeZone::UTC,
        &RedactionSecrets,
        "loop-left-de",
        crate::features::reports::report_day::END,
    )
    .unwrap();
    let row = storage.bot_reports().get("loop-left-de").unwrap().unwrap();
    let said: Vec<String> = serde_json::from_str::<serde_json::Value>(&row.sentences)
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["text"].as_str().unwrap().to_owned())
        .collect();
    let routes = briefer.routes.borrow().clone();
    assert!(
        said.iter().any(|s| s.contains("Checkout-Seite")),
        "{written:?} {routes:?} {said:?}"
    );
    assert!(
        routes
            .iter()
            .any(|(p, r)| p == "fernleaf-shop" && *r == "loop"),
        "{routes:?}"
    );
}

/// 0.5.10 (Rosa's German report on Apple's model): the first draft told
/// the note's "left" and it passed; two other sentences were dropped, so
/// the report was drafted again, and the structured call told the "left"
/// in words no fact of the note holds ("Warenkorbseite"). The checked one
/// is kept.
#[test]
fn a_report_drafted_again_keeps_the_notes_left() {
    use crate::features::reports::report_day::{Variant, seed};
    let day = seed(Variant::German);
    let looper = |project: &Project<'_>| {
        let texts: &[&str] = match project.name().as_str() {
            "fernleaf-shop" => &[
                "\u{201e}lazy-images\u{201c} in \u{201e}fernleaf-shop\u{201c} hat einen gemergten Pull Request.",
            ],
            // Apple's own, each dropped by the report's check (a task
            // closed told as the session ended; a state quoted as a name).
            "tidewater-admin" => &[
                "\u{201c}tidewater-admin\u{201d} ist in dem Projekt bewegt, mit 12 von 14 Aufgaben abgeschlossen (86%)\u{2014}das zeigt die Aufzeichnung \u{201e}r1\u{201c}. Die Sitzung \u{201e}export-bookings\u{201c} ist beendet.",
            ],
            _ => &[
                "\u{201e}tidewater-booking\u{201c} steht \u{201e}waiting on you\u{201c}; gemessene Fortschritte: keine. \u{201e}calendar-sync\u{201c} wartet auf deine Antwort, da \u{201e}Google Calendar returns 403 for the shared calendar. Should I switch to a service account, or ask the owner to re-share it?\u{201c}",
            ],
        };
        Some(Draft {
            sentences: texts
                .iter()
                .map(|text| Sentence {
                    text: (*text).to_owned(),
                    rows: Vec::new(),
                })
                .collect(),
            ..Draft::default()
        })
    };
    let asked = std::rc::Rc::new(std::cell::Cell::new(0_u32));
    let counted = std::rc::Rc::clone(&asked);
    let structured = move |request: &crate::features::ai::engine::Request| {
        let answer = if request.prompt.contains("fernleaf-shop") {
            counted.set(counted.get() + 1);
            let left = if counted.get() == 1 {
                "Seine Agentin sagt, dass die Bilder auf der Checkout-Seite noch \u{fc}brig sind."
            } else {
                "Sein Agent sagt, dass die Bilder f\u{fc}r die Warenkorbseite noch offen sind."
            };
            serde_json::json!({
                "verdict": "moving",
                "progress": "\u{201e}lazy-images\u{201c} in \u{201e}fernleaf-shop\u{201c} hat einen gemergten Pull Request.",
                "left": left,
                "decisions": [],
                "records": [1]
            })
        } else {
            serde_json::json!({"verdict": "moving", "progress": "", "left": "none", "decisions": [], "records": []})
        };
        Ok::<String, AiFailure>(answer.to_string())
    };
    let fake = Fake::with(Box::new(structured));
    // A briefer per draft, as the runtime's drafter builds them; what it
    // checked is kept by the drafter.
    struct PerDraft<'a> {
        fake: &'a Fake,
        looper: &'a Looper<'a>,
        lefts: Lefts,
    }
    impl Drafter for PerDraft<'_> {
        fn draft(&self, seed: &Seed, told: Option<&str>) -> Drafted {
            Briefer::new(self.fake, Lane::Background)
                .in_zone(TimeZone::UTC)
                .with_loop(self.looper)
                .keeping(&self.lefts)
                .draft(seed, told)
        }
    }
    let drafter = PerDraft {
        fake: &fake,
        looper: &looper,
        lefts: Lefts::default(),
    };
    let storage = Storage::open_in_memory().unwrap();
    let written = write(
        &storage,
        &drafter,
        &day,
        &TimeZone::UTC,
        &RedactionSecrets,
        "loop-left-de-again",
        crate::features::reports::report_day::END,
    )
    .unwrap();
    let row = storage
        .bot_reports()
        .get("loop-left-de-again")
        .unwrap()
        .unwrap();
    let said: Vec<String> = serde_json::from_str::<serde_json::Value>(&row.sentences)
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["text"].as_str().unwrap().to_owned())
        .collect();
    assert!(asked.get() >= 2, "drafted again: {}", asked.get());
    assert!(
        said.iter().any(|s| s.contains("Checkout-Seite")),
        "{written:?} {said:?}"
    );
    assert!(
        !said.iter().any(|s| s.contains("Warenkorbseite")),
        "{said:?}"
    );
}

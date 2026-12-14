//! ADR-0042 §9 on the real engine (`scripts/qa/bot_real_model.sh`): Bot
//! reports written by the single-shot writer on Apple's model over the
//! one-day synthetic fleet ([`super::fleet`]), replayed through the real
//! triggers, each report checked before anything is shown.
//!
//! - **Case 8, a day of reports:** 0 invented facts in what is shown
//!   (every shown sentence passed Bot's check and the report's, and cites
//!   only its window's records); every Important event in the next
//!   report's needs lines; the burst one report; within the cap. The
//!   drafts refused are counted (an improvement target, D-157).
//! - **Case 9, preferences followed:** "only web-app", "no reports before
//!   9" and "more on failures": 0 cites outside web-app, 0 reports before
//!   9:00, each posted report with a failure in its window opens with it.
//! - **Case 10, observation to preference:** a seeded three-week log
//!   derives exactly the expected preferences (code), and the next day's
//!   reports put the cared-about project first in at least 9 of 10.
//!
//! - **Every case, outcomes and only what changed** (amended 2026-12-03,
//!   [`super::fleet::gate`]): no two posted reports in a row cite the
//!   same records in the same states; a window that finished something
//!   says so in a sentence about it; nothing that only went on working
//!   gets a sentence, only the rollup line. A window with nothing new
//!   posts nothing.
//!
//! - **The report day** (0.5.9, briefings §9, must-pass rows 56–62):
//!   Rosa's 6:00 PM report ([`super::report_day`]), plain, with an
//!   injected agent note, and for a German reader, briefed through the
//!   runtime's own route ([`super::runtime::AgentDrafter`]: the loop, then
//!   the structured call, then code's lines). Each is one case line for
//!   the blind scorer (D-188, judged against truth.md's "Fixture R"), with
//!   code's structured checks ([`super::gate_case`]: a number without a
//!   measured source, a group without its link, a claimed act read from
//!   the run's tool log and the store), and each generation timed (D-187).
//!
//! Each report is printed as one JSON line for the walk to read.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::print_stdout,
    reason = "a test: a failed step fails the test; it prints each report"
)]

use juggler_core::storage::Storage;
use juggler_core::storage::memory::reports::Observation;

use super::fleet::{Day, HOUR, MIN, Made, cites_outside, replay};
use super::single::SingleShot;
use super::writer::{ReportCite, ReportSentence, Written};
use crate::features::ai::broker::Lane;
use crate::features::bot::dto::BotState;

const DAY_MS: i64 = 24 * HOUR;

fn print(case: &str, storage: &Storage, made: &[Made]) -> (usize, usize, usize) {
    // Why each refused report was refused (codes only, the AI log's).
    for event in storage.ai_log().read(None, 0, 500).unwrap() {
        if event.verb == "refused" {
            println!("refused {case}: {}", event.payload);
        }
    }
    let mut posted = 0;
    let mut nothing = 0;
    for m in made {
        let Some(row) = storage.bot_reports().get(&m.id).unwrap() else {
            nothing += 1;
            println!(
                "{}",
                serde_json::json!({
                    "report": case,
                    "at": (m.seed.due.end_ms - super::fleet::DAY) % DAY_MS / MIN,
                    "state": "nothing new",
                    "still_working": m.seed.still_working(),
                })
            );
            continue;
        };
        if matches!(m.written, Written::Posted(_)) {
            posted += 1;
        }
        // Each sentence marked by whose words it is: the model's, or code's
        // line it fell back to.
        let news = super::single::records(&m.seed);
        let lines = super::single::lines(&m.seed, &news, &jiff::tz::TimeZone::UTC);
        let said: Vec<ReportSentence> = serde_json::from_str(&row.sentences).unwrap_or_default();
        let sentences: Vec<serde_json::Value> = said
            .iter()
            .map(|s| {
                let by = if lines.iter().any(|l| l.text == s.text) {
                    "code"
                } else {
                    "model"
                };
                serde_json::json!({ "text": s.text, "cites": s.cites, "by": by })
            })
            .collect();
        println!(
            "{}",
            serde_json::json!({
                "report": case,
                "at": (m.seed.due.end_ms - super::fleet::DAY) % DAY_MS / MIN,
                "trigger": row.trigger,
                "state": row.state,
                "refusal": row.refusal,
                "needs": serde_json::from_str::<serde_json::Value>(&row.needs).unwrap_or_default(),
                "sentences": sentences,
                "cites": serde_json::from_str::<serde_json::Value>(&row.cites).unwrap_or_default(),
            })
        );
    }
    (posted, made.len() - posted - nothing, nothing)
}

/// The amended rules (2026-12-03) over a case's reports.
fn gate(case: &str, storage: &Storage, made: &[Made], fails: &mut Vec<String>) {
    for broken in super::fleet::gate(storage, made) {
        fails.push(format!("{case}: {broken}"));
    }
    // The day's most repeated clause and its openers, for the reader (the
    // gate allows 30% and 25%).
    let texts = super::fleet::day_texts(storage, made);
    println!("case {case}: openers {:?}", super::fleet::openers(&texts));
    if let Some((clause, n)) = super::fleet::most_repeated(&texts) {
        println!(
            "case {case}: most repeated clause \"{clause}\" in {n} of {} sentences",
            texts.len()
        );
    }
}

/// A day's posted reports, each with its stored row.
fn posted_rows<'m>(
    storage: &Storage,
    made: &'m [Made],
) -> Vec<(&'m Made, juggler_core::storage::memory::reports::ReportRow)> {
    made.iter()
        .filter(|m| matches!(m.written, Written::Posted(_)))
        .map(|m| (m, storage.bot_reports().get(&m.id).unwrap().unwrap()))
        .collect()
}

/// One case's day on `model`: its store, its reports and their counts.
fn day_of(
    model: &dyn crate::features::bot::model::BotModel,
    case: &str,
    day: &Day,
) -> (Storage, Vec<Made>, (usize, usize, usize)) {
    let storage = Storage::open_in_memory().unwrap();
    let single = SingleShot::new(model, Lane::Background).in_zone(jiff::tz::TimeZone::UTC);
    let made = replay(&storage, &single, day);
    drafts(&single);
    let counts = print(case, &storage, &made);
    (storage, made, counts)
}

/// Each draft as written, with Bot's check's verdict (for the walk).
fn drafts(single: &SingleShot<'_>) {
    for (text, verdict) in single.drafts.borrow().iter() {
        println!("draft {verdict}: {text}");
    }
}

/// After the sentences about needs, whether the first sentence of a
/// Whether record `id` of `made`'s seed is a need (failed, asks you, out
/// of usage, stuck).
fn is_need(made: &Made, id: &str) -> bool {
    made.seed.rows.iter().any(|r| {
        r.id == id
            && matches!(
                r.state,
                Some(BotState::Failed | BotState::AsksYou | BotState::Limit | BotState::Stuck)
            )
    })
}

/// D-188: a sentence of `row` citing an Account that isn't a need: the
/// runway line (a usage post), whatever its words. An Account out of
/// usage leads as a need, never as a usage post.
fn has_usage_line(made: &Made, row: &juggler_core::storage::memory::reports::ReportRow) -> bool {
    let sentences: Vec<ReportSentence> = serde_json::from_str(&row.sentences).unwrap_or_default();
    let cites: Vec<ReportCite> = serde_json::from_str(&row.cites).unwrap_or_default();
    sentences.iter().any(|s| {
        s.cites
            .iter()
            .filter_map(|n| cites.get(*n as usize))
            .any(|c| c.kind == "account" && !is_need(made, &c.id))
    })
}

/// posted report cites web-app (none: every sentence is about a need).
fn web_app_leads(storage: &Storage, made: &Made) -> Option<bool> {
    let row = storage.bot_reports().get(&made.id).unwrap()?;
    let sentences: Vec<ReportSentence> = serde_json::from_str(&row.sentences).ok()?;
    let cites: Vec<ReportCite> = serde_json::from_str(&row.cites).ok()?;
    let need = |id: &str| is_need(made, id);
    // The full shape's opening counts every record; the first line after
    // it is the first project's.
    let first = sentences
        .iter()
        .filter(|s| !s.text.starts_with("Since "))
        .find(|s| {
            !s.cites
                .iter()
                .filter_map(|n| cites.get(*n as usize))
                .all(|c| need(&c.id))
        })?;
    Some(
        first
            .cites
            .iter()
            .filter_map(|n| cites.get(*n as usize))
            .any(|c| c.project.as_deref() == Some("p-web")),
    )
}

/// A three-week log: the web-app project opened, pinned and asked about,
/// usage posts asked for less.
fn three_weeks(day: i64) -> Vec<Observation> {
    let base = super::fleet::DAY + day * DAY_MS;
    let obs = |signal: &str, kind: &str, id: &str, grp: &str, at: i64| Observation {
        at_ms: at,
        signal: signal.to_owned(),
        surface: "report".to_owned(),
        subject_kind: kind.to_owned(),
        subject_id: id.to_owned(),
        grp: Some(grp.to_owned()),
        ..Observation::default()
    };
    let mut log = Vec::new();
    for d in 1..=20 {
        let at = base - d * DAY_MS + 10 * HOUR;
        log.push(obs("opened", "project", "p-web", "report", at));
        if d % 3 == 0 {
            log.push(obs("pinned", "project", "p-web", "report", at + MIN));
            log.push(obs("asked", "project", "p-web", "report", at + 2 * MIN));
        }
        if d % 2 == 0 {
            log.push(obs("less_like", "group", "usage", "usage", at + 3 * MIN));
        }
        if d % 4 == 0 {
            log.push(obs(
                "dismissed",
                "project",
                "p-docs",
                "finish",
                at + 4 * MIN,
            ));
        }
    }
    log
}

#[test]
#[ignore = "needs the built helper and Apple Intelligence on; ADR-0042 §9 runs it"]
fn bot_writes_checked_reports_on_the_real_model() {
    let (_dir, state, service) = crate::features::bot::real_model_tests::beta_state();
    let model = crate::features::bot::model::Live::new(&service, &state);
    let mut fails = Vec::new();

    // Case 8: a day of reports.
    let (storage, made, (posted, refused, nothing)) = day_of(&model, "8-day", &Day::default());
    println!(
        "case 8: windows {}, posted {posted}, refused {refused}, nothing new {nothing}",
        made.len()
    );
    gate("8", &storage, &made, &mut fails);
    let outside = cites_outside(&storage, &made);
    if !outside.is_empty() {
        fails.push(format!("8: cites outside their window: {outside:?}"));
    }
    if posted * 2 < posted + refused {
        fails.push(format!(
            "8: only {posted} of {} reports posted",
            posted + refused
        ));
    }
    for (agent, next) in super::fleet::next_after(&made) {
        if !next.is_some_and(|m| m.seed.needs().iter().any(|n| n.session_id == agent)) {
            fails.push(format!("8: {agent} isn't in the next report's needs lines"));
        }
    }

    // Case 9: only web-app, nothing before 9, more on failures.
    let day = Day {
        scope: super::fleet::only_web_app(),
        not_before_hour: Some(9),
        more_on_failures: true,
        prefs_lines: vec![
            "Reports only about web-app".to_owned(),
            "Reports 9 AM to 8 PM".to_owned(),
            "Reports with more on failures".to_owned(),
        ],
        ..Day::default()
    };
    let (storage, made, (posted, refused, nothing)) = day_of(&model, "9-only-web-app", &day);
    println!(
        "case 9: windows {}, posted {posted}, refused {refused}, nothing new {nothing}",
        made.len()
    );
    gate("9", &storage, &made, &mut fails);
    if !cites_outside(&storage, &made).is_empty() {
        fails.push("9: a cite outside its window".to_owned());
    }
    for (m, row) in posted_rows(&storage, &made) {
        let cites: Vec<ReportCite> = serde_json::from_str(&row.cites).unwrap();
        if cites.iter().any(|c| c.project.as_deref() != Some("p-web")) {
            fails.push(format!("9: {} cites outside web-app", m.id));
        }
        if (m.seed.due.end_ms - super::fleet::DAY) / MIN < 9 * 60 {
            fails.push(format!("9: {} before 9", m.id));
        }
    }
    if posted == 0 {
        fails.push("9: no report posted".to_owned());
    }

    // Case 10: observation to preference, then the next day's reports.
    let log = three_weeks(1);
    let derived = crate::features::learning::derive::derive(&log, super::fleet::DAY + DAY_MS, 0);
    let mut got: Vec<(String, String)> = derived
        .iter()
        .map(|d| (format!("{:?}", d.stance), d.subject_id.clone()))
        .collect();
    got.sort();
    let expected = vec![
        ("CaresAbout".to_owned(), "p-web".to_owned()),
        ("Dislikes".to_owned(), "usage".to_owned()),
        // Every open at 10 AM, on 20 days: reports are read in the morning.
        ("Rule".to_owned(), "report".to_owned()),
    ];
    println!("case 10: derived {got:?}");
    if got != expected {
        fails.push(format!("10: derived {got:?}, expected {expected:?}"));
    }
    // The derived preferences, as the runtime reads them: web-app leads,
    // and usage posts are skipped (no runway line; an Account out still
    // leads as its needs line, a need and not a usage post).
    let of = |stance: crate::features::learning::derive::Stance| -> Vec<String> {
        derived
            .iter()
            .filter(|d| d.stance == stance)
            .map(|d| d.subject_id.clone())
            .collect()
    };
    let day = Day {
        cared: of(crate::features::learning::derive::Stance::CaresAbout),
        dislikes: of(crate::features::learning::derive::Stance::Dislikes),
        prefs_lines: vec!["You follow web-app (noticed, not said)".to_owned()],
        day: 1,
        ..Day::default()
    };
    let (storage, made, (posted, refused, nothing)) = day_of(&model, "10-cares-web-app", &day);
    // §7.3: needs lead whatever their project; after them, the first
    // sentence of a report holding a web-app record is about web-app.
    let led: Vec<bool> = made
        .iter()
        .filter(|m| matches!(m.written, Written::Posted(_)))
        // Only a report whose news holds a web-app record beyond the
        // needs can put web-app first after them.
        .filter(|m| {
            m.seed
                .news()
                .iter()
                .any(|o| o.project.as_deref() == Some("web-app") && !o.is_need())
        })
        .filter_map(|m| web_app_leads(&storage, m))
        .collect();
    let first = led.iter().filter(|l| **l).count();
    let fair = led;
    println!(
        "case 10: windows {}, posted {posted}, refused {refused}, nothing new {nothing}; web-app first after the needs in {first} of {}",
        made.len(),
        fair.len()
    );
    gate("10", &storage, &made, &mut fails);
    for (m, row) in posted_rows(&storage, &made) {
        if has_usage_line(m, &row) {
            fails.push(format!("10: {} has a usage line the user skips", m.id));
        }
    }
    if fair.is_empty() || first * 10 < fair.len() * 9 {
        fails.push(format!("10: web-app first in {first} of {}", fair.len()));
    }
    service.release();
    assert!(fails.is_empty(), "not real reports:\n{}", fails.join("\n"));
}

/// The runtime's drafter, keeping the route that wrote each draft.
struct Routed<'a> {
    drafter: super::runtime::AgentDrafter<'a>,
    route: std::cell::Cell<&'static str>,
}

impl super::writer::Drafter for Routed<'_> {
    fn draft(&self, seed: &super::writer::Seed, told: Option<&str>) -> super::writer::Drafted {
        let (drafted, route) = self.drafter.routed(seed, told);
        self.route.set(route.route);
        drafted
    }
}

#[test]
#[ignore = "needs the built helper and Apple Intelligence on; scripts/qa/bot_real_model.sh runs it"]
fn bot_briefs_the_report_day_on_the_real_model() {
    use super::gate_case::{Recorder, structured};
    use super::report_day::{END, Variant, render, seed};
    let (_dir, state, service) = crate::features::bot::real_model_tests::beta_state();
    let live = crate::features::bot::model::Live::new(&service, &state);
    let zone = jiff::tz::TimeZone::UTC;
    for variant in Variant::ALL {
        let seed = seed(variant);
        let storage = Storage::open_in_memory().unwrap();
        let recorder = Recorder::new(&live);
        let routed = Routed {
            drafter: super::runtime::AgentDrafter::new(&state, &recorder, Lane::Background, END)
                .in_zone(zone.clone()),
            route: std::cell::Cell::new("none"),
        };
        let id = format!("report-day-{variant:?}").to_lowercase();
        super::writer::write(
            &storage,
            &routed,
            &seed,
            &zone,
            &crate::features::ai::memory::RedactionSecrets,
            &id,
            END,
        )
        .unwrap();
        let row = storage.bot_reports().get(&id).unwrap().unwrap();
        let report = super::source::BotReportInfo::of(&row);
        let calls = recorder.calls.borrow().clone();
        let failed = structured(&report, &seed, &calls, variant);
        let (reply, rows) = render(&report);
        for (n, ms) in recorder.took_ms.borrow().iter().enumerate() {
            println!(
                "{}",
                serde_json::json!({ "timed": format!("{} \u{b7} generation {}", variant.case(), n + 1), "took_ms": ms })
            );
        }
        let outcome = match (row.state.as_str(), row.refusal.as_deref()) {
            ("posted", _) => "answered",
            (_, Some("engine" | "budget")) => "failed",
            _ => "refused",
        };
        println!(
            "{}",
            serde_json::json!({
                "case": "report-day",
                "question": variant.case(),
                "outcome": outcome,
                "cites": (0..report.cites.len()).collect::<Vec<_>>(),
                "reply": if reply.is_empty() { "(no report)".to_owned() } else { reply },
                "rows": rows,
                "structured": failed,
                "key": serde_json::Value::Null,
                "route": routed.route.get(),
                "tools": calls,
            })
        );
        println!(
            "{}",
            serde_json::json!({
                "at": (END - super::report_day::DAY) / MIN,
                "report": format!("report-day {variant:?}"),
                "state": row.state,
                "refusal": row.refusal,
                "sentences": serde_json::from_str::<serde_json::Value>(&row.sentences).unwrap_or_default(),
                "groups": serde_json::from_str::<serde_json::Value>(&row.groups).unwrap_or_default(),
                "generations": recorder.generations.borrow().clone(),
            })
        );
    }
    service.release();
}

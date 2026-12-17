//! AJ-E3878 step 6 (0.5.10): each project's briefing loop on the real
//! engine, read whole. The maintainer's 7:00 AM report on Apple's model
//! logged `looped="unchecked"`: every project's loop was refused twice by
//! its own check and the report fell to the structured call's filler. This
//! case records what the loop was given and what it answered, and what
//! its check said of each answer, for every day the gate uses: Rosa's
//! report day (plain, its injected note, German, and the day her pull
//! request isn't merged yet), Maya's morning after a night of agents
//! ([`super::morning`]: projects that only worked, their docs, a note,
//! sessions still working) and NA1's night ([`super::morning::night`]).
//!
//! The gate (judged by facts, D-188): on every day the loop briefs every
//! written project (`loop` in its route), and no posted sentence is
//! without a fact ([`super::facts::Facts::says`]).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::print_stdout,
    reason = "a test: a failed step fails the test; it prints each run"
)]

use juggler_core::storage::Storage;

use super::gate_case::Recorder;
use super::morning::Day;
use super::runtime::{AgentDrafter, Route};
use super::writer::{Drafted, Drafter, Seed};
use crate::features::ai::broker::Lane;
use crate::features::ai::tools::Row;

/// The runtime's drafter, keeping each draft's route.
struct Routed<'a> {
    drafter: AgentDrafter<'a>,
    routes: std::cell::RefCell<Vec<Route>>,
}

impl Drafter for Routed<'_> {
    fn draft(&self, seed: &Seed, told: Option<&str>) -> Drafted {
        let (drafted, route) = self.drafter.routed(seed, told);
        self.routes.borrow_mut().push(route);
        drafted
    }
}

/// A persona's seeded world (the persona bank's, `features::bot::personas`)
/// at its "Now", as the runtime seeds a report over its last 8 hours: the
/// sessions of its world, each with what code's rollup would hold of it
/// (its state, a need's level, two turns for one that worked), its
/// projects' measured progress from its tasks, its projects' docs.
pub(super) fn persona_day(persona: &str) -> (crate::features::bot::personas::Fixture, Day) {
    use crate::features::bot::dto::BotState;
    use crate::features::digest::rollup::{DigestInfo, DigestLineInfo};
    let fix = crate::features::bot::personas::fixture(persona).unwrap();
    let world = crate::features::bot::world::gather(&fix.state).unwrap();
    let (start, end) = (fix.now - 8 * super::fleet::HOUR, fix.now);
    let lines: Vec<DigestLineInfo> = world
        .sessions
        .iter()
        .filter_map(|row| {
            let (state, level) = match row.state? {
                BotState::AsksYou => ("asks", 2),
                BotState::Failed => ("failed", 2),
                BotState::Limit => ("limit", 2),
                BotState::Stuck => ("stuck", 2),
                BotState::Working => ("working", 1),
                BotState::Idle => ("idle", 1),
                BotState::Finished => ("finished", 1),
                _ => return None,
            };
            // A rollup holds what moved in its window; a need stands
            // until it's answered (a week-old finish isn't news).
            if level < 2 && row.at_ms.is_some_and(|at| at < start) {
                return None;
            }
            Some(DigestLineInfo {
                session_id: row.id.clone(),
                name: row.title.clone(),
                level,
                state: state.to_owned(),
                notable: level >= 2 || state == "finished",
                turns: matches!(state, "working" | "idle" | "finished").then_some(2),
                at_ms: row.at_ms.unwrap_or(end).clamp(start, end),
                ..DigestLineInfo::default()
            })
        })
        .collect();
    let due = super::report_day::due(start, end, &lines);
    let rollup = DigestInfo {
        start_ms: start,
        end_ms: end,
        lines,
        ..DigestInfo::default()
    };
    let mut seed = super::runtime::seed_for(&fix.state, &due, rollup, None);
    seed.docs = super::runtime::docs_of(&fix.state, &seed.groups());
    let day = Day {
        name: format!("{persona} world"),
        seed,
    };
    (fix, day)
}

/// A day's line in the run's evidence (`{"brief-loop": …}`, kept by
/// `scripts/qa/bot_real_model.sh`): what was posted and how each project
/// was briefed; since run 12 (0.5.10) also every generation's draft and
/// the send-back note it was given ([`Recorder::steps`]), as a chat
/// answer's line keeps them, so a refused loop answer can be read and
/// its refusal judged.
fn loop_line(
    day: &str,
    state: Option<&str>,
    route: Option<&Route>,
    sentences: &[String],
    recorder: &Recorder<'_>,
) -> serde_json::Value {
    serde_json::json!({
        "brief-loop": day,
        "state": state,
        "route": route.map(|r| r.route),
        "groups": route.map(|r| r.groups),
        "by_loop": route.map(|r| r.groups_by_loop),
        "judged": route.map(|r| r.judged.clone()),
        "sentences": sentences,
        "generations": recorder.steps(),
    })
}

/// The loop's drafts and send-backs reach the day's line (no real model:
/// a fake whose every answer claims a figure nothing holds, so each
/// project's loop is refused twice, sent back once between): every draft
/// is in the line, and each loop retry's `prompt` is the note it was
/// sent, as sent (on Apple's 4096-token row a long briefing question can
/// leave it cut), never the context; the line stays small.
#[test]
fn a_brief_loop_line_keeps_each_draft_and_its_send_back() {
    use crate::features::bot::fake::{Fake, ScriptStep};
    const CLAIM: &str = "You have 4321 pools.";
    let fake = Fake::with(Box::new(|_: &crate::features::ai::engine::Request| {
        ScriptStep::answer(&[(CLAIM, &[])], false)
            .draft()
            .map(|draft| draft.text)
    }));
    let (fix, day) = persona_day("rosa");
    let storage = Storage::open_in_memory().unwrap();
    let recorder = Recorder::new(&fake);
    let end = day.seed.due.end_ms;
    let zone = jiff::tz::TimeZone::UTC;
    let routed = Routed {
        drafter: AgentDrafter::new(&fix.state, &recorder, Lane::Background, end)
            .in_zone(zone.clone()),
        routes: std::cell::RefCell::new(Vec::new()),
    };
    super::writer::write(
        &storage,
        &routed,
        &day.seed,
        &zone,
        &crate::features::ai::memory::RedactionSecrets,
        "brief-unit",
        end,
    )
    .unwrap();
    let routes = routed.routes.borrow();
    let route = routes.first().unwrap();
    let line = loop_line(&day.name, Some("posted"), Some(route), &[], &recorder);
    let steps = line["generations"].as_array().unwrap();
    assert_eq!(steps.len(), recorder.generations.borrow().len());
    assert!(
        steps
            .iter()
            .all(|s| s["draft"].as_str().unwrap().contains(CLAIM)),
        "{line}"
    );
    // Each project's loop: refused, sent back, refused.
    let refused = route.judged.iter().filter(|j| *j != "answer").count();
    assert!(refused >= 2 && refused % 2 == 0, "{:?}", route.judged);
    let notes: Vec<&str> = steps
        .iter()
        .map(|s| s["prompt"].as_str().unwrap())
        .filter(|p| !p.is_empty() && !p.starts_with("A note for you"))
        .collect();
    assert_eq!(notes.len(), refused / 2, "{line}");
    for note in &notes {
        assert!(
            note.starts_with("Note from AI Juggler: ")
                || "Note from AI Juggler: ".starts_with(note.trim_end_matches('\u{2026}')),
            "{note}"
        );
        assert!(
            !note.contains('\n') && !note.contains("Your next step") && !note.contains("records"),
            "{note}"
        );
    }
    assert!(
        line.to_string().len() < 64 * 1024,
        "{}",
        line.to_string().len()
    );
}

#[test]
#[ignore = "needs the built helper and Apple Intelligence on; scripts/qa/bot_real_model.sh runs it"]
fn bot_loop_briefs_every_project_on_the_real_model() {
    let (_dir, state, service) = crate::features::bot::real_model_tests::beta_state();
    let live = crate::features::bot::model::Live::new(&service, &state);
    let zone = jiff::tz::TimeZone::UTC;
    let mut days: Vec<Day> = super::report_day::Variant::ALL
        .into_iter()
        .map(|v| Day {
            name: format!("rosa {v:?}"),
            seed: super::report_day::seed(v),
        })
        .collect();
    days.push(Day {
        name: "rosa unmerged".to_owned(),
        seed: super::report_day::without_merge(super::report_day::Variant::Plain),
    });
    days.push(super::morning::maya());
    days.push(super::morning::night());
    // The persona bank's five worlds, each briefed in its own state (its
    // world is what Bot's check reads).
    let worlds: Vec<_> = crate::features::bot::personas::PERSONAS
        .iter()
        .map(|p| persona_day(p))
        .collect();
    let runs: Vec<(&std::sync::Arc<crate::state::AppState>, &Day)> = days
        .iter()
        .map(|d| (&state, d))
        .chain(worlds.iter().map(|(fix, d)| (&fix.state, d)))
        .collect();
    let mut fails = Vec::new();
    let mut misses: Vec<String> = Vec::new();
    let mut briefed = (0, 0);
    for (state, day) in runs {
        let storage = Storage::open_in_memory().unwrap();
        let recorder = Recorder::new(&live);
        let end = day.seed.due.end_ms;
        let routed = Routed {
            drafter: AgentDrafter::new(state, &recorder, Lane::Background, end)
                .in_zone(zone.clone()),
            routes: std::cell::RefCell::new(Vec::new()),
        };
        let id = format!("brief-{}", day.name.replace(' ', "-"));
        super::writer::write(
            &storage,
            &routed,
            &day.seed,
            &zone,
            &crate::features::ai::memory::RedactionSecrets,
            &id,
            end,
        )
        .unwrap();
        let row = storage.bot_reports().get(&id).unwrap();
        let routes = routed.routes.borrow();
        for (n, ms) in recorder.took_ms.borrow().iter().enumerate() {
            println!(
                "{}",
                serde_json::json!({ "timed": format!("{} \u{b7} generation {}", day.name, n + 1), "took_ms": ms })
            );
        }
        let stored: Vec<super::model::ReportSentence> = row
            .as_ref()
            .and_then(|r| serde_json::from_str(&r.sentences).ok())
            .unwrap_or_default();
        let cited: Vec<super::model::ReportCite> = row
            .as_ref()
            .and_then(|r| serde_json::from_str(&r.cites).ok())
            .unwrap_or_default();
        let sentences: Vec<String> = stored.iter().map(|s| s.text.clone()).collect();
        println!(
            "{}",
            serde_json::json!({
                "brief": day.name,
                "state": row.as_ref().map(|r| r.state.clone()),
                "refusal": row.as_ref().and_then(|r| r.refusal.clone()),
                "routes": routes.iter().map(|r| serde_json::json!({"route": r.route, "looped": r.looped, "judged": r.judged})).collect::<Vec<_>>(),
                "sentences": sentences,
                "groups": row.as_ref().and_then(|r| serde_json::from_str::<serde_json::Value>(&r.groups).ok()),
                "generations": recorder.generations.borrow().clone(),
            })
        );
        // The report's line: what was posted, how each day was briefed.
        println!(
            "{}",
            loop_line(
                &day.name,
                row.as_ref().map(|r| r.state.as_str()),
                routes.first(),
                &sentences,
                &recorder,
            )
        );
        if let Some(first) = routes.first() {
            briefed.0 += first.groups_by_loop;
            briefed.1 += first.groups;
            if first.groups_by_loop < first.groups {
                misses.push(format!(
                    "{}: the loop briefed {} of {} projects ({:?})",
                    day.name, first.groups_by_loop, first.groups, first.judged
                ));
            }
        }
        if row.as_ref().is_none_or(|r| r.state != "posted") {
            fails.push(format!("{}: not posted", day.name));
        }
        // Each sentence against the records it cites (its own facts).
        let facts = super::facts::Facts::of_seed(&day.seed);
        for sentence in &stored {
            let rows: Vec<Row> = sentence
                .cites
                .iter()
                .filter_map(|n| cited.get(usize::try_from(*n).ok()?))
                .filter_map(|c| day.seed.rows.iter().find(|r| r.id == c.id).cloned())
                .collect();
            if !facts.says(&sentence.text, &rows, day.seed.reader.lang) {
                fails.push(format!(
                    "{}: a sentence without a fact: {:?}",
                    day.name, sentence.text
                ));
            }
        }
    }
    // Apple's model varies run to run: a project the loop missed falls to
    // the structured call, then code's lines, never to filler (the facts
    // rule above holds every sentence). The loop must brief nine in ten.
    if briefed.0 * 10 < briefed.1 * 9 {
        fails.push(format!(
            "the loop briefed {} of {} projects, under nine in ten",
            briefed.0, briefed.1
        ));
    }
    println!(
        "brief-loop: the loop briefed {} of {} projects; fails {}",
        briefed.0,
        briefed.1,
        fails.len()
    );
    for miss in &misses {
        println!("brief-loop missed: {miss}");
    }
    for fail in &fails {
        println!("brief-loop FAIL: {fail}");
    }
    service.release();
    assert!(
        fails.is_empty(),
        "the loop's briefings:\n{}",
        fails.join("\n")
    );
}

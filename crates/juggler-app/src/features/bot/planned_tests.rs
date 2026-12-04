//! ADR-0040's amendment "code-planned": code's plan for each kind of
//! question (no model), and the planned path end to end on the fake
//! engine: the steps run and kept with the turn, the model writing.
#![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

use super::*;
use crate::features::ai::tools::RefKind;

fn plan_of(question: &str) -> Option<Plan> {
    plan(
        question,
        &crate::features::bot::question::read(question),
        &[],
    )
}

fn tools(question: &str) -> Vec<&'static str> {
    plan_of(question)
        .map(|p| p.calls.iter().map(|c| c.tool).collect())
        .unwrap_or_default()
}

/// A question about no records runs no step (D-148's general path).
#[test]
fn a_general_question_runs_no_step() {
    assert!(plan_of("what is 3+5").is_none());
    assert!(plan_of("flurble wibbit quantum toaster?").is_none());
}

/// Each question type reads what answers it: a count, a list of a kind
/// with no rows of its own as its count, a how-to from the guide, usage
/// from the Accounts' reading, the settings, now and this computer.
#[test]
fn each_question_type_reads_what_answers_it() {
    assert_eq!(tools("How many pools are there?"), ["count"]);
    let list = plan_of("List my watches.").unwrap();
    assert_eq!(list.calls[0].tool, "count");
    assert!(list.as_count);
    let how = plan_of("How do I add a watch?").unwrap();
    assert!(how.how_to);
    assert_eq!(
        how.calls.iter().map(|c| c.tool).collect::<Vec<_>>(),
        ["guide"]
    );
    assert_eq!(tools("Which accounts are out of usage?"), ["account_usage"]);
    assert_eq!(
        tools("What are my quiet hours settings?")[0],
        "settings_read"
    );
    assert_eq!(tools("what are my sessions"), ["search_records"]);
    assert_eq!(tools("what time is it"), ["clock_env", "machine_status"]);
    // About this computer, not a count of paired Macs.
    assert_eq!(
        tools("how much memory does this Mac have"),
        ["clock_env", "machine_status"]
    );
    assert!(!plan_of("how busy is my Mac").unwrap().as_count);
    assert_eq!(
        tools("Who wrote the last message in my pool?")[..2],
        ["search_records", "pool_messages"]
    );
}

/// J22's follow-up: the kinds read beyond the records are counted, an
/// area's figures read by `status_read` (never a count of what it names),
/// which model does which job by the settings' `ai` area, and a request
/// to act reads nothing.
#[test]
fn the_newer_kinds_and_areas_read_what_answers_them() {
    for (question, of) in [
        ("How many subagents are running?", "subagents"),
        ("Which apps need a sign-in?", "signins"),
        ("List my monthly caps.", "caps"),
        ("How many pull requests are there?", "prs"),
        ("How many ports are in use?", "ports"),
        ("How many notifications do I have?", "notifications"),
    ] {
        let planned = plan_of(question).unwrap();
        assert_eq!(planned.calls[0].tool, "count", "{question}");
        assert_eq!(planned.calls[0].args["of"], of, "{question}");
    }
    for (question, area) in [
        ("How much of my monthly cap is left?", "cost"),
        ("What's on the Floor right now?", "floor"),
        ("How many processes are left behind?", "cleanup"),
        ("How many commits did agents make this week?", "shipped"),
        ("Are there any alerts?", "alerts"),
        (
            "How many unread notifications do I have?",
            "notification_centre",
        ),
        ("How much space do my backups take?", "backups"),
    ] {
        let planned = plan_of(question).unwrap();
        assert_eq!(tools(question), ["status_read"], "{question}");
        assert_eq!(planned.calls[0].args["area"], area, "{question}");
        assert!(planned.from_reads && !planned.as_count, "{question}");
    }
    let features = plan_of("Which AI features are on?").unwrap();
    assert_eq!(features.calls[0].tool, "settings_read");
    let models = plan_of("Which model writes my summaries?").unwrap();
    assert_eq!(models.calls[0].tool, "settings_read");
    assert_eq!(models.calls[0].args["area"], "ai");
    assert!(plan_of("Which model are you?").is_none_or(|p| p.calls.is_empty()));
}

/// A chip is read by its kind's own tool.
#[test]
fn a_chip_is_read_by_its_kinds_tool() {
    let post = Issued {
        kind: RefKind::FeedItem,
        id: "n:12".to_owned(),
        name: "web finished".to_owned(),
    };
    let planned = plan(
        "what happened here?",
        &crate::features::bot::question::read("what happened here?"),
        &[post],
    )
    .unwrap();
    assert_eq!(planned.calls[0].tool, "feed_item");
    assert_eq!(planned.calls[0].args["ref"], "@1");
}

/// The capability matrix: every cell has a plan (none is left to the
/// general path), and none runs more than the step cap.
#[test]
fn every_capability_cell_has_a_plan() {
    for cell in crate::features::bot::matrix::cells() {
        let planned = plan_of(&cell.question);
        assert!(planned.is_some(), "{} has no plan", cell.question);
        assert!(planned.unwrap().calls.len() <= STEPS_MAX);
    }
}

/// End to end on the fake engine: a planned model's question runs code's
/// steps, the turn shows the run ("Looked at" from it) and keeps it; a
/// general question runs none.
#[test]
fn a_planned_question_runs_codes_steps_and_keeps_the_run() {
    crate::features::bot::run_turn::force_loop();
    let (dir, state) = crate::features::bot::tests::state();
    crate::features::bot::tests::seed_session_at(
        &state,
        dir.path(),
        ("s-web", "web", "main"),
        None,
    );
    let input = |q: &str| crate::features::bot::dto::BotAskInput {
        question: q.to_owned(),
        scope: None,
        again: None,
        refs: Vec::new(),
    };
    let fake = crate::features::bot::fake::Fake::new().planned();
    let turn =
        crate::features::bot::commands::bot_ask_with(&state, &input("what are my sessions"), &fake)
            .unwrap();
    assert_eq!(turn.looked.reach, "run", "{turn:?}");
    let run = turn.looked.run.clone().unwrap();
    let storage = state.storage.lock().unwrap();
    let steps = storage.bot_jobs().steps(&run, 0, 100).unwrap();
    assert_eq!(
        steps
            .iter()
            .filter_map(|s| s.tool.as_deref())
            .collect::<Vec<_>>(),
        ["search_records"]
    );
    drop(storage);
    let general =
        crate::features::bot::commands::bot_ask_with(&state, &input("what is 3+5"), &fake).unwrap();
    assert_ne!(general.looked.reach, "run");
}

/// The matrix's run: a question about what exists is answered, never
/// drafted as a watch; a request to be told still may be.
#[test]
fn a_question_about_what_exists_is_never_a_draft() {
    for asked in [
        "List my watches.",
        "Which watch changed most recently?",
        "Find the reminder called web.",
        "How do I add a watch?",
    ] {
        assert!(asks_about(asked), "{asked}");
    }
    assert!(!asks_about("Tell me when api finishes"));
    assert!(!asks_about("watch api for failures"));
}

/// A guide section reaches the writer as plain words: no bold, code or
/// heading marks, a link's words kept.
#[test]
fn a_guide_section_is_plain_words() {
    assert_eq!(
        plain("## Pools\n**New pool** (`⌘N`), see [Pools](pools.md#make)."),
        "Pools\nNew pool (⌘N), see Pools."
    );
}

/// The amendment's point 2: the model may pick only from the records in
/// play's own reads, at most two, anything else ignored; a question about
/// what sessions did reads each one's turns.
#[test]
fn picks_stay_inside_the_narrowed_set() {
    let mut refs = RefTable::with_chips(vec![Issued {
        kind: RefKind::Session,
        id: "s-web".to_owned(),
        name: "web".to_owned(),
    }]);
    assert_eq!(pick_set(&refs), ["get_record", "session_turns"]);
    let pool = crate::features::bot::world::empty_row(
        crate::features::bot::dto::BotRowKind::Pool,
        "p1".to_owned(),
        "Team".to_owned(),
    );
    refs.issue(&pool);
    assert!(pick_set(&refs).contains(&"pool_messages"));
    // A pick outside the set (a count of everything) is ignored.
    let fake = crate::features::bot::fake::Fake::with(Box::new(|_| {
        Ok(r#"{"calls":[{"name":"count","arguments":{"of":"sessions"}},{"name":"session_turns","arguments":{"ref":"@1","last":3}},{"name":"get_record","arguments":{"ref":"r1"}},{"name":"tasks","arguments":{}}]}"#.to_owned())
    }));
    let stop = crate::features::bot::tools::tests::stop();
    let picked = picks(&fake, "and what did it change?", &refs, &stop);
    assert_eq!(
        picked.iter().map(|c| c.tool).collect::<Vec<_>>(),
        ["session_turns", "get_record"]
    );
    assert_eq!(
        tools("summarize what my sessions did today"),
        ["search_records", "session_turns", "session_turns"]
    );
}

/// ADR-0042 §6.2, planned: a report preference in the user's words is
/// drafted by code for the card; a question about reports reads them.
#[test]
fn a_report_preference_is_drafted_by_code() {
    let short = plan_of("Keep my reports short.").unwrap();
    assert_eq!(short.calls[0].tool, "draft_report_prefs");
    assert_eq!(short.calls[0].args["value"], "short");
    assert!(short.from_reads);
    assert_eq!(
        plan_of("More on failures in my reports").unwrap().calls[0].args["value"],
        "more failures"
    );
    assert_eq!(tools("What did the last report say?"), ["report_prefs"]);
}

/// Item 1 of the coordinator's 2026-12-03 round: a summary that finds more
/// sessions than a turn reads offers the background job; on a code-planned
/// model the job runs as planned slices (each session read, a few per
/// slice, each kept as a step), and the model writes the result at the end,
/// posted to the topic.
#[test]
fn a_planned_job_reads_each_session_in_slices_then_writes() {
    crate::features::bot::run_turn::force_loop();
    let (dir, state) = crate::features::bot::tests::state();
    let _ = state
        .schedules
        .install(crate::features::schedule::handlers());
    for (id, name) in [
        ("s-a", "api"),
        ("s-b", "web"),
        ("s-c", "docs"),
        ("s-d", "ops"),
    ] {
        crate::features::bot::tests::seed_session_at(&state, dir.path(), (id, name, "main"), None);
    }
    let fake = crate::features::bot::fake::Fake::new().planned();
    let turn = asked_planned(&state, "summarize what my sessions did", &fake);
    assert_eq!(
        turn.card,
        Some(crate::features::bot::dto::BotCard::BackgroundJob),
        "{turn:?}"
    );
    let id = crate::features::bot::background::start_on(
        &state,
        &turn.id,
        Some("apple-on-device".to_owned()),
    )
    .unwrap();
    let now = state.notifier.clock().now;
    let job = |state: &crate::state::AppState| {
        state
            .storage
            .lock()
            .unwrap()
            .bot_jobs()
            .get(&id)
            .unwrap()
            .unwrap()
    };
    crate::features::bot::background::slice(&state, &id, &fake, now).unwrap();
    assert_eq!(job(&state).state, "running", "more to read: the next slice");
    for _ in 0..4 {
        if job(&state).ended_ms.is_some() {
            break;
        }
        crate::features::bot::background::slice(&state, &id, &fake, now).unwrap();
    }
    let done = job(&state);
    assert_eq!(done.outcome.as_deref(), Some("answered"), "{done:?}");
    let steps = state
        .storage
        .lock()
        .unwrap()
        .bot_jobs()
        .steps(&id, 0, 100)
        .unwrap();
    let read_each = steps
        .iter()
        .filter(|s| s.tool.as_deref() == Some("session_turns"))
        .count();
    assert_eq!(
        read_each, 4,
        "each session found, not the turn's two: {steps:?}"
    );
    assert!(steps.iter().all(|s| s.kind == "tool"), "code's reads only");
    assert!(
        done.turn_id.is_some_and(|t| t != turn.id),
        "the result is its own turn"
    );
}

/// The coordinator's 2026-12-03 round, item 3: a report preference drafted
/// from the user's words is answered by code's calm sentence to the user,
/// with the card; the model doesn't reword it.
#[test]
fn a_drafted_report_card_is_said_to_you() {
    crate::features::bot::run_turn::force_loop();
    let (_dir, state) = crate::features::bot::tests::state();
    let fake = crate::features::bot::fake::Fake::new().planned();
    let turn = asked_planned(&state, "Keep my reports short.", &fake);
    let labels = match &turn.card {
        Some(crate::features::bot::dto::BotCard::ReportPrefs { labels, .. }) => labels.clone(),
        _ => Vec::new(),
    };
    assert!(!labels.is_empty(), "no card: {turn:?}");
    assert_eq!(
        turn.general.as_ref().map(|g| g.text.as_str()),
        Some(crate::features::bot::report_card::said(&labels).as_str())
    );
    assert!(
        turn.general
            .unwrap()
            .text
            .starts_with("Here's the change, \u{201c}"),
        "spoken to you"
    );
}

/// `question` asked through the planned path on `fake`, with no chip.
fn asked_planned(
    state: &std::sync::Arc<crate::state::AppState>,
    question: &str,
    fake: &crate::features::bot::fake::Fake,
) -> crate::features::bot::dto::BotTurnInfo {
    let input = crate::features::bot::dto::BotAskInput {
        question: question.to_owned(),
        scope: None,
        again: None,
        refs: Vec::new(),
    };
    crate::features::bot::commands::bot_ask_with(state, &input, fake).unwrap()
}

/// J22's second read: a report choice the plan doesn't draft is code's
/// sentence; a question about reports, or a choice it drafts, isn't.
#[test]
fn a_report_choice_bot_cannot_draft_says_so() {
    use super::report_choice_not_drafted;
    use crate::features::bot::dto::BotLang;
    let said = report_choice_not_drafted(
        "Only web-app in my reports, and no reports before 9.",
        BotLang::En,
    )
    .unwrap();
    assert!(said.starts_with(
        "Bot can't draft \u{201c}Only web-app in my reports, and no reports before 9\u{201d} as a report choice yet."
    ));
    assert!(report_choice_not_drafted("Keep my reports short.", BotLang::En).is_none());
    assert!(report_choice_not_drafted("What did the last report say?", BotLang::En).is_none());
    assert!(report_choice_not_drafted("How do Bot reports work", BotLang::En).is_none());
    assert!(report_choice_not_drafted("Nur web-app in meinen Berichten.", BotLang::De).is_some());
}

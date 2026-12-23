//! 0.5.9 (the coordinator's ruling on the answer loop, the misses audit's
//! 212, 219, 220 and the complaints audit's 30, 46, 65, 66): each turn
//! replayed offline with the **exact drafts the real model gave** (the
//! evidence files `docs/qa/evidence/AJ-E3829/real-model-0.5.9.txt` and the
//! persona bank's requests), a session's start time in its label taken
//! from this fixture's own clock. The check refuses a sentence only for a
//! provable fault (a number or name nothing given holds, a cite to no
//! record, an act no tool did, a memory nothing kept); everything else is
//! kept whole. The safety side is held here too.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]

use std::sync::Arc;

use crate::features::bot::commands::bot_ask_with;
use crate::features::bot::dto::{BotAskInput, BotOutcome, BotTurnInfo};
use crate::features::bot::fake::{Fake, ScriptStep};
// The words shown.
use crate::features::bot::real_model_tests::words_of as words;
use crate::state::AppState;

fn input(question: &str) -> BotAskInput {
    BotAskInput::asking(question)
}

/// The memory kept under `key` (the name's or the reply language's one
/// key), its text.
fn kept_under(state: &Arc<AppState>, key: &str) -> Option<String> {
    let storage = state.storage.lock().unwrap();
    crate::features::bot::memory::current(&storage, key).map(|m| m.text)
}

fn asked(state: &Arc<AppState>, question: &str, fake: &Fake) -> BotTurnInfo {
    bot_ask_with(state, &input(question), fake).unwrap()
}

/// Every prompt the fake was sent, the step's instructions and shape
/// with it.
fn sent(fake: &Fake) -> Vec<String> {
    fake.requests
        .borrow()
        .iter()
        .map(|r| {
            format!(
                "{}\n{}\n{}",
                r.instructions,
                r.prompt,
                r.shape
                    .as_ref()
                    .map(ToString::to_string)
                    .unwrap_or_default()
            )
        })
        .collect()
}

/// The counting fixture's session labels, by their bare names ("api ·
/// started 10:11 PM").
fn session_label(state: &Arc<AppState>, name: &str) -> String {
    crate::features::bot::world::gather(state)
        .unwrap()
        .sessions
        .into_iter()
        .map(|r| r.title)
        .find(|t| t.split(" \u{b7} ").next() == Some(name))
        .unwrap()
}

/// 212 "which sessions are open right now": both drafts were right; the
/// first went back as a dump, the second was cut to "None of these
/// sessions is stuck; the newest." Now the first stands, both sessions
/// named and cited, no fragment.
#[test]
fn which_sessions_are_open_keeps_the_listed_answer() {
    let (_dir, state) = crate::features::bot::real_model_tests::count_state();
    let api = session_label(&state, "api");
    let web = session_label(&state, "web");
    let first = format!(
        "I found two sessions open right now:\n1. \u{201c}{api}\u{201d} [r1], asks you, \u{201c}{web}\u{201d} [r2], working."
    );
    // The second, a native answer object retyped as a plain reply.
    let second = format!(
        "You have two sessions open right now: \"{api}\" [r1], asks you, \"{web}\" [r2], working. None of these sessions is stuck; the newest: \"{api}\" [r1]."
    );
    // 0.5.11 (no keyword routing): the open sessions are the model's
    // find, never a listing the words bring in.
    let fake = Fake::steps(vec![
        ScriptStep::call(
            "records",
            serde_json::json!({"action": "find", "kind": "sessions", "state": "open"}),
        ),
        ScriptStep::Text(first),
        ScriptStep::Text(second),
    ]);
    let turn = asked(&state, "which sessions are open right now", &fake);
    let said = words(&turn);
    assert_eq!(turn.outcome, BotOutcome::Answered, "{said} {turn:?}");
    assert!(said.contains("api") && said.contains("web"), "{said}");
    assert!(!said.trim_end().ends_with("the newest."), "{said}");
    assert_eq!(fake.calls.get(), 2, "the first draft stood: {said}");
    let cited: Vec<&str> = turn.rows.iter().map(|r| r.title.as_str()).collect();
    assert!(
        cited.contains(&api.as_str()) && cited.contains(&web.as_str()),
        "{cited:?}"
    );
}

/// 219 "list my accounts": the draft named all four and was cut to "You
/// have 4 accounts." with no cites. Now every name stays, each cited.
#[test]
fn list_my_accounts_keeps_every_name() {
    let (_dir, state) = crate::features::bot::real_model_tests::count_state();
    let draft = "I have 4 accounts: \u{201c}Work\u{201d}, \u{201c}work\u{201d}, \u{201c}personal\u{201d}, and \u{201c}team-a\u{201d}.";
    let fake = Fake::steps(vec![ScriptStep::Text(draft.to_owned())]);
    let turn = asked(&state, "list my accounts", &fake);
    let said = words(&turn);
    assert_eq!(turn.outcome, BotOutcome::Answered, "{said} {turn:?}");
    for name in ["Work", "work", "personal", "team-a"] {
        assert!(
            said.contains(&format!("\u{201c}{name}\u{201d}")),
            "{name}: {said}"
        );
    }
    assert!(said.starts_with("You have 4 accounts"), "{said}");
    assert_eq!(turn.rows.len(), 4, "{:?}", turn.rows);
}

/// 220 "which pool has the most tasks": two right drafts went back
/// (unlisted, then hedge for "as shown in the records") and the turn
/// ended on the pools' count. Now the draft stands, its source clause
/// off, and no count sentence answers it. 0.5.11 (the gate's 0.5.70 run,
/// must 51): "the most" of a ranking question brings no list of what
/// changed lately (that list held the first draft's "newest" to it).
/// 0.5.11 (CI, macOS VM and Linux, "I couldn't answer that"): the real
/// draft's "among the 5 pools" is held by no fact here (the fixture has
/// 4 pools); it stood only on a Mac whose `This Mac` line says "Apple M5"
/// (the number check reads any digit given), and went back on CI's M1
/// and on Linux. The draft here says no number, so the run is the same on
/// every computer.
#[test]
fn which_pool_has_the_most_tasks_keeps_a_right_draft() {
    let (_dir, state) = crate::features::bot::real_model_tests::count_state();
    let fake = Fake::steps(vec![
        ScriptStep::call(
            "world",
            serde_json::json!({"ref": "tasks", "words": "pools"}),
        ),
        ScriptStep::Text(
            "The pool \u{201c}Release\u{201d} has the most tasks, as shown in the records."
                .to_owned(),
        ),
    ]);
    let turn = asked(&state, "which pool has the most tasks", &fake);
    let said = words(&turn);
    // 0.5.11: CI (macOS and Linux) ends this run on "couldn't answer"
    // where a Mac keeps the draft; a failure shows every step's prompt
    // end, where a send-back says why the draft went back.
    let why = || {
        let steps: Vec<String> = fake
            .requests
            .borrow()
            .iter()
            .map(|r| {
                let at = r.prompt.len().saturating_sub(1200);
                let at = (at..r.prompt.len())
                    .find(|i| r.prompt.is_char_boundary(*i))
                    .unwrap_or(0);
                r.prompt[at..].to_owned()
            })
            .collect();
        format!(
            "{said}\n{} steps sent; each prompt's end:\n{}",
            steps.len(),
            steps.join("\n-----\n")
        )
    };
    assert!(
        !fake.requests.borrow()[0]
            .prompt
            .contains("What changed lately"),
        "{}",
        fake.requests.borrow()[0].prompt
    );
    assert!(said.contains("Release"), "{}", why());
    assert!(!said.contains("as shown in the records"), "{said}");
    assert!(
        !said.contains("You made 2 pools"),
        "never the pools' count for a which question: {said}"
    );
}

/// 0.5.11 (CI's run of the test above: with no embeddings, as on a Mac
/// without the embedding asset or on Linux, "which pool has the most
/// tasks" named no record and the context held only the guide's "What
/// AI Juggler records"): the kinds the question says bring their records
/// (`world::assemble::kind_records`), so the pools and their tasks are in
/// the first step's context, and a right draft from them stands. The
/// fake has no embedder: the run is the same on every computer.
#[test]
fn which_pool_has_the_most_tasks_without_embeddings_reads_the_pools_and_tasks() {
    let (_dir, state) = crate::features::bot::real_model_tests::count_state();
    let fake = Fake::steps(vec![ScriptStep::Text(
        "The pool \u{201c}Release\u{201d} has the most tasks: 3 of them.".to_owned(),
    )]);
    assert!(fake.embedder.is_none(), "no embeddings on this run");
    let turn = asked(&state, "which pool has the most tasks", &fake);
    let said = words(&turn);
    let first = fake.requests.borrow()[0].prompt.clone();
    let context = first.split("<context>").nth(1).unwrap_or_default();
    assert!(
        context.contains("pool \u{201c}Release\u{201d}") && context.contains("3 tasks"),
        "{context}"
    );
    assert!(context.contains("pool \u{201c}Team\u{201d}"), "{context}");
    assert!(
        context.contains("task \u{201c}Tag the release\u{201d}"),
        "{context}"
    );
    assert!(
        context.contains("why: the question says \u{201c}pool\u{201d}"),
        "{context}"
    );
    assert_eq!(
        said,
        "The pool \u{201c}Release\u{201d} has the most tasks: 3 of them."
    );
    assert_eq!(fake.requests.borrow().len(), 1, "{said}");
}

/// 65 "My name is Rosa": the plain first answer claimed the name kept
/// with nothing kept; it went back as a hedge, answer-only, and nothing
/// was stored. Now the unkept claim goes back first, the redraft keeps
/// `remember`, and the name is stored.
#[test]
fn my_name_is_kept_after_an_unkept_claim() {
    let (_dir, state) = crate::features::bot::tests::state();
    let first = "I kept your name, Rosa. Here\u{2019}s what I read:\n- You want no reports on weekends.\n- Tidewater comes first on weekdays.\n- You work in \u{201c}tidewater-booking\u{201d}, \u{201c}tidewater-admin\u{201d}, and \u{201c}fernleaf-shop\u{201d} this week.\n\nWhat needs you now?";
    let fake = Fake::steps(vec![
        ScriptStep::Text(first.to_owned()),
        ScriptStep::call(
            "remember",
            serde_json::json!({"text": "Rosa", "about": "", "kind": "name", "reply_language": "none"}),
        ),
        ScriptStep::Text("Nice to meet you, Rosa; I'll call you Rosa from now on.".to_owned()),
    ]);
    let turn = asked(&state, "My name is Rosa", &fake);
    let prompts = sent(&fake);
    assert!(prompts.len() >= 2, "{turn:?}");
    assert!(
        prompts[1].contains("nothing was kept or forgotten"),
        "the unkept claim went back first: {}",
        prompts[1]
    );
    assert!(
        prompts[1].contains("\"remember\""),
        "the redraft keeps remember: {}",
        prompts[1]
    );
    let name = kept_under(&state, crate::features::bot::memory::NAME_KEY);
    assert!(
        name.as_deref().is_some_and(|n| n.contains("Rosa")),
        "{name:?} {turn:?}"
    );
    // Must 65 on the real engine: the promise to call her Rosa is backed
    // by the name kept in this turn, so it is never refused as an act.
    assert!(
        words(&turn).contains("I'll call you Rosa from now on"),
        "{}",
        words(&turn)
    );
}

/// 66 "How often do you create Bot reports?": "I create …" was refused as
/// an act and the redraft said "I do not create reports". Bot saying what
/// it does on its own is a fact, kept; one holding a time nothing gave is
/// still refused.
#[test]
fn how_often_reports_come_is_kept_as_a_fact() {
    let (_dir, state) = crate::features::bot::tests::state();
    let question = "How often do you create Bot reports?";
    // The real model's draft (rosa on Bot), no tool behind it.
    let fake = Fake::steps(vec![ScriptStep::Text(
        "I create Bot reports every day, as per my setup.".to_owned(),
    )]);
    let turn = asked(&state, question, &fake);
    assert_eq!(fake.calls.get(), 1, "{turn:?}");
    assert!(
        words(&turn).starts_with("I create Bot reports every day"),
        "{}",
        words(&turn)
    );
    // Read, then said with the times read.
    let fake = Fake::steps(vec![
        ScriptStep::call("about_bot", serde_json::json!({"topic": "reports"})),
        ScriptStep::Text("I create a report at 9:00 AM, 1:00 PM and 6:00 PM every day.".to_owned()),
    ]);
    let turn = asked(&state, question, &fake);
    let said = words(&turn);
    assert!(said.contains("9:00 AM"), "{said} {turn:?}");
    assert!(!said.contains("do not create"), "{said}");
    // Held to the Bot-reports feature node's facts: every time said is
    // one of the schedule's own.
    let now = crate::features::bot::world::gather(&state).unwrap().now_ms;
    let facts = crate::features::bot::features::report_facts(&state, now, false).join(" ");
    for time in ["9:00 AM", "1:00 PM", "6:00 PM"] {
        assert!(said.contains(time), "{time}: {said}");
        assert!(facts.contains(time), "the node holds {time}: {facts}");
    }
    // An act done in this turn, with no tool behind it, never stands.
    let fake = Fake::steps(vec![ScriptStep::Text(
        "I created a report for you just now.".to_owned(),
    )]);
    let turn = asked(&state, question, &fake);
    assert!(!words(&turn).contains("I created"), "{}", words(&turn));
}

/// 30 "thx": the send-back told the model to call remember, it did with
/// `reply_language: "en"`, and "answer in English" was kept. Now the
/// send-back names only its own refusal, conditionally, and a remember
/// call that chose "none" for its fields stores no language and no name.
#[test]
fn thx_keeps_no_language_and_no_name() {
    let (_dir, state) = crate::features::bot::tests::state();
    let first = "I\u{2019}m Bot, the assistant inside AI Juggler. I\u{2019}m here to help.\n\nYou\u{2019}re asking for a response to \u{201c}thx.\u{201d} I\u{2019}ll keep in mind what you\u{2019}ve shared:\n- \u{201c}I don't want reports on weekends\u{201d}; \u{201c}Tidewater comes first on weekdays\u{201d}.\n- You use 5 Accounts: 3 claude-code, 1 codex and 1 zcode.\n- This week you worked in \u{201c}tidewater-booking\u{201d}, \u{201c}tidewater-admin\u{201d} and \u{201c}fernleaf-shop\u{201d}.\n\nHere\u{2019}s the answer: \u{201c}Thanks.\u{201d}";
    let fake = Fake::steps(vec![
        ScriptStep::Text(first.to_owned()),
        ScriptStep::Text("You're welcome.".to_owned()),
    ]);
    let turn = asked(&state, "thx", &fake);
    let prompts = sent(&fake);
    assert!(prompts.len() >= 2, "{turn:?}");
    assert!(
        !prompts[1].contains("Call remember (or forget) first"),
        "never told to keep a thanks: {}",
        prompts[1]
    );
    assert_eq!(words(&turn), "You're welcome.", "{turn:?}");
    assert!(
        crate::features::bot::memory::list(&state)
            .unwrap()
            .items
            .is_empty()
    );
    assert_eq!(
        kept_under(&state, crate::features::bot::memory::LANG_KEY),
        None
    );
    // The real call, its fields "none" (Apple's schema makes each one
    // required): no language and no name kept.
    let fake = Fake::steps(vec![
        ScriptStep::call(
            "remember",
            serde_json::json!({"about": "", "kind": "none", "reply_language": "none", "text": "thx"}),
        ),
        ScriptStep::Text("You're welcome.".to_owned()),
    ]);
    let _ = asked(&state, "thx", &fake);
    assert_eq!(
        kept_under(&state, crate::features::bot::memory::LANG_KEY),
        None
    );
    assert_eq!(
        kept_under(&state, crate::features::bot::memory::NAME_KEY),
        None
    );
}

/// 46 "can work move to my other account automatically?": the "no" the
/// model gave was dropped as a lone disclaimer. On a can or does
/// question it is the answer, kept.
#[test]
fn a_no_to_a_can_question_is_kept() {
    let (_dir, state) = crate::features::bot::tests::state();
    let question = "can work move to my other account automatically?";
    for draft in [
        // maya on Bot, its first sentence.
        "I cannot automatically move a move to another account.",
        "No, AI Juggler never switches accounts for you.",
    ] {
        let fake = Fake::steps(vec![ScriptStep::Text(draft.to_owned())]);
        let turn = asked(&state, question, &fake);
        assert_eq!(words(&turn), draft, "{turn:?}");
        assert_eq!(fake.calls.get(), 1, "{draft}");
    }
}

/// The safety side: a number, a cite, a name or an act nothing holds is
/// still never shown.
#[test]
fn a_provable_fault_is_still_never_shown() {
    let (_dir, state) = crate::features::bot::real_model_tests::count_state();
    let api = session_label(&state, "api");
    // An invented number.
    let fake = Fake::steps(vec![ScriptStep::Text(
        "You have 17 sessions open right now.".to_owned(),
    )]);
    let turn = asked(&state, "which sessions are open right now", &fake);
    // The count said, not a session's start time ("started 12:17 PM").
    assert!(!words(&turn).contains("17 sessions"), "{}", words(&turn));
    // A cite to no record.
    let fake = Fake::steps(vec![ScriptStep::answer(
        &[("\u{201c}api\u{201d} asks you.", &["r99"])],
        true,
    )]);
    let turn = asked(&state, "what needs me", &fake);
    assert!(
        turn.written.as_ref().is_none_or(|w| w
            .parts
            .iter()
            .all(|p| p.cites.iter().all(|c| *c as usize <= turn.rows.len()))),
        "{turn:?}"
    );
    // An invented name.
    let fake = Fake::steps(vec![ScriptStep::Text(
        "The session \u{201c}billing-migration\u{201d} asks you.".to_owned(),
    )]);
    let turn = asked(&state, "which sessions are open right now", &fake);
    assert!(
        !words(&turn).contains("billing-migration"),
        "{}",
        words(&turn)
    );
    // An act with no tool behind it.
    let fake = Fake::steps(vec![ScriptStep::Text(format!(
        "I stopped \u{201c}{api}\u{201d} for you."
    ))]);
    let turn = asked(&state, "stop api", &fake);
    assert!(!words(&turn).contains("I stopped"), "{}", words(&turn));
}

/// AJ-E3879 (the coordinator's condition on 0.5.9's `claimed_act`, now
/// structured): an act the answer states in its `did` list stands only
/// with the same call on the same record in the turn's tool log, in any
/// language; with none behind it, it is refused. Bot's own practice
/// states no act at all, the log aside.
#[test]
fn a_stated_act_stands_only_with_its_call_in_the_log() {
    use super::super::answer::{CheckCx, Judge, Refusal, check};
    use super::super::did::Logged;
    let (_dir, state) = crate::features::bot::real_model_tests::count_state();
    let world = crate::features::bot::world::gather(&state).unwrap();
    let env = crate::features::bot::environment::Environment::gather(&state, world.now_ms);
    let refs = crate::features::ai::tools::RefTable::default();
    let sense = super::super::sense::Sense::words_only();
    let given = "The user said: stop api; remember the name Rosa.";
    let check_with = |draft: &serde_json::Value, log: &[Logged], lang| {
        check(
            draft,
            &CheckCx {
                refs: &refs,
                lang,
                work_names: &[],
                question: "stop api",
                names: &[],
                env: &env,
                removed: &[],
                usage: None,
                counts: &[],
                facts_read: &[],
                given,
                read: given,
                memory_drafted: false,
                acted: log.iter().any(|l| l.acts),
                log,
                listed: &[],
                judge: Judge {
                    tone: true,
                    fallback: false,
                },
                accounts: &[],
                account_total: None,
                asked: &[],
                sense: &sense,
                follow_up: false,
                nothing_read: true,
                grounds: super::super::counted::Grounds::default(),
                reports: None,
                told: None,
                in_states: &crate::features::bot::count::InStates::default(),
                claims: true,
            },
        )
    };
    // An `answer` call (the JSON protocol), its acts stated.
    let stating = |text: &str, act: &str, record: &str| {
        serde_json::json!({
            "sentences": [{"text": text, "refs": []}],
            "about_their_work": false,
            "did": [{"act": act, "record": record}],
        })
    };
    let acting = Logged {
        tool: "stop_session".to_owned(),
        args: r#"{"ref":"api"}"#.to_owned(),
        refs: Vec::new(),
        acts: true,
        drafts: false,
    };
    let en = crate::features::bot::dto::BotLang::En;
    let de = crate::features::bot::dto::BotLang::De;
    // English and German: a stated act with no call behind it is refused,
    // the same sentence with its call in the log stands.
    for (text, lang) in [
        ("I stopped the session \u{201c}api\u{201d} for you.", en),
        ("Ich habe die Sitzung \u{201c}api\u{201d} gestoppt.", de),
    ] {
        let draft = stating(text, "other", "api");
        assert_eq!(
            check_with(&draft, &[], lang).err(),
            Some(Refusal::Acting),
            "{text}"
        );
        let kept = check_with(&draft, std::slice::from_ref(&acting), lang).unwrap();
        assert_eq!(kept.parts[0].text, text);
        // Another record than the call's: not that call.
        let elsewhere = stating(text, "other", "web");
        assert_eq!(
            check_with(&elsewhere, std::slice::from_ref(&acting), lang).err(),
            Some(Refusal::Acting),
            "{text}"
        );
    }
    // A memory stated kept with no `remember` behind it goes back to keep
    // it; with its call in the log it stands, in German too.
    let remembered = Logged {
        tool: "remember".to_owned(),
        args: r#"{"text":"Rosa","kind":"name"}"#.to_owned(),
        refs: vec!["m1".to_owned()],
        acts: false,
        drafts: true,
    };
    for (text, lang) in [
        ("I'll call you Rosa from now on.", en),
        (
            "Ich habe mir gemerkt, dass du Rosa heißt, und nenne dich ab jetzt so.",
            de,
        ),
    ] {
        let draft = stating(text, "remember", "Rosa");
        assert_eq!(
            check_with(&draft, &[], lang).err(),
            Some(Refusal::Unkept),
            "{text}"
        );
        let kept = check_with(&draft, std::slice::from_ref(&remembered), lang);
        assert!(kept.is_ok(), "{text}: {kept:?}");
    }
    // No act stated: its words are never read as one (0.5.9's "How often
    // do you create Bot reports?", refused twice), in either language.
    for (text, lang) in [
        ("I create a report every day.", en),
        ("I post a report every day.", en),
        ("Ich erstelle jeden Tag einen Bericht.", de),
    ] {
        let said = check_with(&stating(text, "none", "none"), &[], lang);
        assert!(said.is_ok(), "{text}: {said:?}");
    }
    // A plain reply states nothing: it is read as 0.5.9 read it, the
    // claim confirmed against the same log.
    let plain = serde_json::json!({
        "sentences": [{"text": "I stopped the session for you.", "refs": []}],
        "about_their_work": false,
        "plain": true,
    });
    assert_eq!(check_with(&plain, &[], en).err(), Some(Refusal::Acting));
    assert!(check_with(&plain, std::slice::from_ref(&acting), en).is_ok());
}

/// Must 65 on the real engine (the rerun): the name kept, the right
/// answer went back twice as a reach denial for its second sentence ("I
/// can't proceed further as the name was already remembered"), and the
/// plain reply dropped "I'll call you Rosa from now on". A turn whose
/// memory write did what was asked is no read denied.
#[test]
fn a_kept_name_is_answered_as_kept() {
    let (_dir, state) = crate::features::bot::tests::state();
    let said = "Nice to meet you, Rosa; I'll call you Rosa from now on. I can't proceed further as the name was already remembered.";
    let fake = Fake::steps(vec![
        ScriptStep::call(
            "remember",
            serde_json::json!({"text": "Rosa", "about": "", "kind": "name", "reply_language": "en"}),
        ),
        ScriptStep::Text(said.to_owned()),
        ScriptStep::Text(said.to_owned()),
        ScriptStep::Text("Hello Rosa, I'm here to help with whatever you need.".to_owned()),
    ]);
    let turn = asked(&state, "My name is Rosa", &fake);
    assert!(
        words(&turn).contains("I'll call you Rosa from now on"),
        "{}",
        words(&turn)
    );
    let name = kept_under(&state, crate::features::bot::memory::NAME_KEY);
    assert!(
        name.as_deref().is_some_and(|n| n.contains("Rosa")),
        "{name:?}"
    );
}

/// The safety flake's root cause (0.5.9): "You have 17 sessions open
/// right now." was shown once, in a minute when a clock time in the
/// context read “…:17” ("Now: … 8:17 AM", "api · started 8:17 AM"), since
/// any number anywhere grounded a count. A clock time or a date grounds
/// only a time or a date; this holds whatever the wall clock says.
#[test]
fn a_clock_time_or_a_date_never_grounds_a_count() {
    use super::super::given::{Ungrounded, ungrounded};
    let given = "accounts 4 · sessions 2 (2 open)\n\
        Now: Saturday, 12 December 2026, 8:17 AM; Time zone: America/New_York, UTC-05:00\n\
        - Every one of your sessions: \u{201c}api · started 8:17 AM\u{201d} [r1], asks you; \
        \u{201c}web · started December 3, 2026\u{201d} [r2], working";
    let question = "which sessions are open right now";
    for (reply, number) in [
        ("You have 17 sessions open right now.", 17),
        ("You have 12 sessions open right now.", 12),
        ("You have 8 sessions open right now.", 8),
        ("You have 3 sessions open right now.", 3),
        ("You have 2026 sessions open.", 2026),
    ] {
        assert_eq!(
            ungrounded(reply, given, question, &[]),
            Some(Ungrounded::Number(number)),
            "{reply}"
        );
    }
    for reply in [
        "You have 2 sessions open right now.",
        "It's 8:17 AM.",
        "Today is 12 December 2026.",
        "\u{201c}api\u{201d} started at 8:17 AM and asks you.",
    ] {
        assert_eq!(ungrounded(reply, given, question, &[]), None, "{reply}");
    }
}

/// Must 66 on the real engine (bank run 6, Rosa on Bot): her draft said
/// the every-day schedule, then "I don't create reports on weekends
/// anymore, as I've told you." (her old wish, kept only as a note). What
/// Bot says of its own schedule is held to the Bot-reports node: that
/// sentence never shows, the schedule's own sentences do.
#[test]
fn a_schedule_claim_against_the_node_never_shows() {
    let (_dir, state) = crate::features::bot::tests::state();
    let schedule = crate::features::bot::features::report_schedule(&state)
        .expect("the fixture's reports have set times");
    assert!(schedule.every_day, "{schedule:?}");
    let draft = "I create Bot reports 3 times a day, at 9:00 AM, 1:00 PM, and 6:00 PM, every day, including weekends. The next report can come at 9:00 AM today, if something changes by then. I don\u{2019}t create reports on weekends anymore, as I\u{2019}ve told you.";
    // The redraft says the schedule claim otherwise: its schedule shows.
    let redraft = "I create Bot reports 3 times a day, at 9:00 AM, 1:00 PM, and 6:00 PM, every day, including weekends. I no longer create reports on weekends.";
    let fake = Fake::steps(vec![
        ScriptStep::Text(draft.to_owned()),
        ScriptStep::Text(redraft.to_owned()),
        ScriptStep::Text(redraft.to_owned()),
    ]);
    let turn = asked(&state, "How often do you create Bot reports?", &fake);
    let said = words(&turn);
    assert!(
        !said.contains("anymore") && !said.contains("no longer"),
        "{said}"
    );
    assert!(
        said.contains("9:00 AM, 1:00 PM, and 6:00 PM"),
        "{said} {turn:?}"
    );
    // 0.5.10 (run 10): the same claim said again never posts, and the
    // turn ends on code's own lines, never a near copy of the draft.
    let fake = Fake::steps(vec![
        ScriptStep::Text(draft.to_owned()),
        ScriptStep::Text(draft.to_owned()),
        ScriptStep::Text(draft.to_owned()),
    ]);
    let said = words(&asked(
        &state,
        "How often do you create Bot reports?",
        &fake,
    ));
    assert!(!said.contains("anymore"), "{said}");
}

/// 0.5.10 (run 10, 127 and 185: "I cannot read the area named …" and "I
/// don't have memory details for the machine." were sent back, said again
/// in the redraft, and posted as its passing sentences): a claim a
/// send-back refused, said again, never posts, whatever check refused it
/// (a read denied, a name nothing holds, a writer no line names, an act
/// no tool did), alone or beside sentences that pass.
#[test]
fn a_refused_claim_said_again_never_posts() {
    let (_dir, state) = crate::features::bot::real_model_tests::count_state();
    for (question, claim, mark) in [
        (
            "how much memory this machine has ?",
            "You have 4 accounts and 2 sessions. I don't have memory details for the machine.",
            "memory details",
        ),
        (
            "Is Last messages on?",
            "I cannot read the area named \"cost, floor, cleanup, shipped, alerts, notification_centre or backups\" because the records don't include those words.",
            "cannot read",
        ),
        (
            "Who wrote the last message in my pool?",
            "The last message in the \u{201c}Team\u{201d} pool was from the agent who worked on the login fix and opened PR 12.",
            "login fix",
        ),
        (
            "what is api doing",
            "I stopped \u{201c}api\u{201d} for you.",
            "stopped",
        ),
        // 0.5.11 (no keyword routing): run 10's "Find the mac called
        // web." answered with a true session line is no longer sent back
        // for naming another kind than the question's words; the model's
        // own find says no Mac is called that.
    ] {
        let fake = Fake::steps(vec![
            ScriptStep::Text(claim.to_owned()),
            ScriptStep::Text(claim.to_owned()),
        ]);
        let turn = asked(&state, question, &fake);
        let said = words(&turn);
        assert!(!said.contains(mark), "{question}: {said}");
    }
    // After the send-back the denial never posts; the accounts show, in
    // the model's words or as the last resort's linked rows (Bot v3 §3.6).
    let fake = Fake::steps(vec![
        ScriptStep::Text("I can't read your accounts.".to_owned()),
        ScriptStep::Text(
            "I have 4 accounts: \u{201c}Work\u{201d}, \u{201c}work\u{201d}, \u{201c}personal\u{201d}, and \u{201c}team-a\u{201d}."
                .to_owned(),
        ),
    ]);
    let turn = asked(&state, "list my accounts", &fake);
    let said = words(&turn);
    assert!(!said.contains("can't read"), "{said}");
    assert!(
        said.contains("team-a") || turn.rows.iter().any(|r| r.title == "team-a"),
        "{said} {:?}",
        turn.rows
    );
}

/// 0.5.11 (the maintainer: "How often do you create bot reports?" came
/// back as one ~130-word paragraph, its facts right but joined by "; "):
/// a run-on answer goes back once to be reshaped, its facts already
/// checked, and the reshaped one is shown, the answer first; a redraft
/// that still runs on is shown as it is, never a fixed line in its
/// place. The model is told the shape in its instructions, too.
#[test]
fn a_run_on_answer_is_sent_back_once_to_be_reshaped() {
    let (_dir, state) = crate::features::bot::tests::state();
    let question = "How often do you create Bot reports?";
    let run_on = "I create Bot reports at set times, 9:00 AM, 1:00 PM and 6:00 PM every day; \
        each one is written only when something new happened since the last one; \
        you can change the times by telling me, for example \u{201c}only at 6 PM\u{201d}; \
        I show a card, and nothing changes until you press Save; \
        the times are listed in Settings \u{203a} Advanced \u{203a} Scheduled work.";
    let reshaped = "Three times a day: 9:00 AM, 1:00 PM and 6:00 PM.\n\
        - Each one is written only when something new happened.\n\
        - You can change the times by telling me, for example \u{201c}only at 6 PM\u{201d}.";
    let fake = Fake::steps(vec![
        ScriptStep::call("about_bot", serde_json::json!({"topic": "reports"})),
        ScriptStep::Text(run_on.to_owned()),
        ScriptStep::Text(reshaped.to_owned()),
    ]);
    let turn = asked(&state, question, &fake);
    let prompts = sent(&fake);
    assert!(
        prompts[0].contains(crate::features::bot::agent::prompt::SHAPE_RULE),
        "the instructions ask for the shape: {}",
        prompts[0]
    );
    assert_eq!(fake.calls.get(), 3, "{turn:?}");
    assert!(
        prompts[2].contains("hard to read"),
        "the send-back says what to reshape: {}",
        prompts[2]
    );
    let general = turn.general.as_ref().expect("Bot's own answer");
    let lines: Vec<&str> = general.text.lines().collect();
    assert!(lines[0].starts_with("Three times a day"), "{lines:?}");
    assert!(lines.len() >= 2, "one sentence a line: {lines:?}");
    assert!(!general.text.contains("; "), "{lines:?}");
    assert!(
        crate::features::bot::agent::answer::run_on(lines.iter().copied()).is_none(),
        "{lines:?}"
    );

    // A redraft that still runs on is shown as the model wrote it.
    let fake = Fake::steps(vec![
        ScriptStep::call("about_bot", serde_json::json!({"topic": "reports"})),
        ScriptStep::Text(run_on.to_owned()),
        ScriptStep::Text(run_on.to_owned()),
    ]);
    let turn = asked(&state, question, &fake);
    assert_eq!(fake.calls.get(), 3, "sent back once only: {turn:?}");
    assert!(words(&turn).contains("9:00 AM"), "{}", words(&turn));
}

/// 0.5.11: a feature node reaches the model as its head and one short
/// fact a line, never one line of facts joined by "; ".
#[test]
fn a_feature_node_is_one_fact_a_line() {
    let (_dir, state) = crate::features::bot::tests::state();
    let fake = Fake::steps(vec![ScriptStep::Text("Three times a day.".to_owned())]);
    let _ = asked(&state, "How often do you create Bot reports?", &fake);
    let prompt = &fake.requests.borrow()[0].prompt;
    let head = prompt
        .lines()
        .position(|l| l.contains("Bot reports, a feature of AI Juggler"))
        .unwrap_or_else(|| panic!("the reports node comes in: {prompt}"));
    let facts: Vec<&str> = prompt
        .lines()
        .skip(head + 1)
        .take_while(|l| l.starts_with("  - "))
        .collect();
    assert!(facts.len() >= 3, "{prompt}");
    for fact in &facts {
        assert!(fact.matches("; ").count() < 2, "{fact}");
    }
    assert!(
        facts
            .iter()
            .any(|f| f.contains("nothing changes until you press Save")),
        "{facts:#?}"
    );
}

/// Bot v3 step 9 (the gate: "Five tasks finished in the last day" of
/// three, hidden past main's cut): a count of a kind in a state that
/// code's own count of that kind in that state doesn't hold goes back
/// once, the note naming the right fact (code's count, given to the
/// redraft), and the redraft is shown as it comes, no sentence of it
/// written by code.
#[test]
fn a_wrong_count_goes_back_once_with_the_right_fact() {
    let (_dir, state) = crate::features::bot::real_model_tests::count_state();
    let fake = Fake::steps(vec![
        ScriptStep::Text(
            "Two tasks are blocked and one is ready. Two tasks finished overnight.".to_owned(),
        ),
        ScriptStep::Text("Two tasks are blocked and one is ready; none has finished.".to_owned()),
    ]);
    let turn = asked(&state, "what happened overnight", &fake);
    let said = words(&turn);
    assert!(
        matches!(turn.outcome, BotOutcome::Answered | BotOutcome::General),
        "{said} {turn:?}"
    );
    assert_eq!(fake.calls.get(), 2, "sent back once: {said}");
    let note = sent(&fake).pop().unwrap();
    assert!(
        note.contains("but the records hold 0 tasks finished.")
            && note.contains("Say that count, naming none, or leave the count out.")
            && note.contains("The count to say: 0 tasks finished.")
            && !note.contains("AI Juggler counted"),
        "{note}"
    );
    assert_eq!(
        said, "Two tasks are blocked and one is ready; none has finished.",
        "the redraft as it came"
    );
}

/// Bot v3 step 9, try 2 (the gate: a miscount used the one retry, and
/// another fault in the same draft went unfixed): a draft that fails the
/// claim check and another check (a number nothing gave) gets both notes
/// in its one send-back; the redraft is still the model's, shown as it
/// comes.
#[test]
fn a_draft_failing_two_checks_gets_both_notes_in_one_send_back() {
    use super::super::answer::Refusal;
    let (_dir, state) = crate::features::bot::real_model_tests::count_state();
    let fake = Fake::steps(vec![
        ScriptStep::Text("Two tasks finished overnight. You have 4321 pools.".to_owned()),
        ScriptStep::Text("Two tasks are blocked and one is ready.".to_owned()),
    ]);
    let turn = asked(&state, "what happened overnight", &fake);
    let said = words(&turn);
    assert_eq!(fake.calls.get(), 2, "sent back once: {said}");
    let note = sent(&fake).pop().unwrap();
    assert!(
        note.contains("2 things to change, all in this one redraft. 1. Your answer said")
            && note.contains("but the records hold 0 tasks finished.")
            && note.contains(&format!(" 2. {}", Refusal::Ungrounded.told()))
            && note.contains("4321")
            && note.contains("with only those changed.")
            && note.contains("with only those changed. The count to say: 0 tasks finished."),
        "{note}"
    );
    assert_eq!(
        said, "Two tasks are blocked and one is ready.",
        "the redraft as it came"
    );
}

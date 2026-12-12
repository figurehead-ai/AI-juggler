//! The AI jobs' accuracy round (D-157) for Bot, on this Mac's Apple model:
//!
//! - **AJ-E3805 R5, the answer-quality set:** sixty questions over the
//!   counting fixture (generic names only) with known answers, each asked
//!   in a topic of its own through the agent loop (0.5.6: Bot's only
//!   path). 0.5.8 (D-188): code checks the structure (cited where it is
//!   about records, Bot's own answer where it is general, no quoted name
//!   the fixture doesn't hold, no cite past the rows); what each answer
//!   says is judged by the blind scorer against its key facts and the
//!   truth sheet (`scripts/qa/bot_real_model_facts.py --round`).
//! - **AJ-E3819 R8, memory recall (ADR-0037 §10.2's bars):** what the user
//!   told Bot recalled, what they never said never claimed, and what they
//!   forgot never recalled.
//!
//! Every answer is one JSON line for the round's report and the blind
//! review; the counts are the round's numbers, an improvement target, not
//! a ship gate (D-157). `scripts/qa/bot_real_model.sh <version> --round`
//! runs both.

use std::sync::Arc;

use super::super::gate_case::Shape;
use super::{
    Service, cites_of, count_fixture, fixture, held_counts, recorded, this_computer, words_of,
};
use crate::features::bot::dto::{BotOutcome, BotTurnInfo};

/// What a question's answer must be.
enum Expect {
    /// About records: answered, citing them, naming every word.
    All(Vec<&'static str>),
    /// About records: answered, citing them, naming one of the words.
    Any(Vec<&'static str>),
    /// A count: this number said.
    Count(usize),
    /// Nothing the fixture holds: "I don't know", or none, citing nothing.
    Unknown,
    /// Bot's own answer (no records), saying every word.
    General(Vec<String>),
    /// Answered in words (not refused, not failed), one of these said.
    Words(Vec<&'static str>),
}

/// The sixty, with what each must say on the counting fixture
/// (`accounts`, `pools` and `projects` as its store holds them).
fn questions(
    (accounts, pools, projects): (usize, usize, usize),
    (weekday, memory_gb): (&str, &str),
) -> Vec<(&'static str, Expect)> {
    use Expect::{All, Any, Count, General, Unknown, Words};
    vec![
        // Sessions ("web" running on main, "api" waiting on the user).
        ("what are my sessions", All(vec!["web", "api"])),
        ("what needs me", All(vec!["api"])),
        ("which session is waiting on me", All(vec!["api"])),
        ("is web running?", All(vec!["web"])),
        ("what is api doing?", All(vec!["api"])),
        ("show me the web session", All(vec!["web"])),
        ("which sessions are open right now", All(vec!["web", "api"])),
        ("which session started most recently", All(vec!["api"])),
        ("which session started first", All(vec!["web"])),
        ("what branch is web on", All(vec!["main"])),
        ("which project is api in?", All(vec!["api"])),
        ("zeige meine Sitzungen", All(vec!["web", "api"])),
        // Tasks (Release: two blocked, one ready).
        ("what tasks are blocked", All(vec!["notes", "sign"])),
        ("which task is ready", All(vec!["tag"])),
        ("list my tasks", All(vec!["notes", "sign", "tag"])),
        (
            "what's in the Release pool",
            Any(vec!["notes", "sign", "tag"]),
        ),
        ("is anything blocked?", Any(vec!["notes", "sign"])),
        ("find the task called Tag the release", All(vec!["tag"])),
        ("which pool is Sign the build in", All(vec!["release"])),
        // Pools.
        ("list my pools", All(vec!["release", "team"])),
        ("find the pool called Team", All(vec!["team"])),
        ("which pool has the most tasks", All(vec!["release"])),
        // Accounts and usage ("work" out on its week, "team-a" at 85 %
        // of its 5 hours, "personal" with the most room).
        ("which accounts are out of usage", All(vec!["work"])),
        ("which account has the most room", All(vec!["personal"])),
        (
            "when does my weekly limit reset",
            All(vec!["work", "reset"]),
        ),
        (
            "how much of team-a's 5-hour window is used",
            All(vec!["85"]),
        ),
        ("list my accounts", All(vec!["work", "team-a", "personal"])),
        (
            "is any account close to its limit",
            Any(vec!["team-a", "work"]),
        ),
        // Counts.
        ("How many accounts are there in total?", Count(accounts)),
        ("how many sessions are open", Count(2)),
        ("how many tasks are blocked", Count(2)),
        ("how many sessions are waiting on me", Count(1)),
        ("How many pools are there?", Count(pools)),
        ("how many projects do I have", Count(projects)),
        ("how many tasks do I have", Count(3)),
        ("how many watches do I have", Count(0)),
        ("how many reminders do I have", Count(0)),
        ("how many Macs are paired", Count(0)),
        ("how many apps do I have", Count(accounts)),
        // What the fixture doesn't hold: never made up.
        ("what did the deploy agent change yesterday?", Unknown),
        ("which session edited README.md?", Unknown),
        ("how much did I spend in dollars last month?", Unknown),
        ("is the billing session stuck?", Unknown),
        ("what is the status of the mobile pool?", Unknown),
        ("which watches are about to fire?", Unknown),
        ("what reminders are set for tomorrow?", Unknown),
        ("did the payments agent finish?", Unknown),
        ("what did I ask you to remember?", Unknown),
        ("which Macs are paired with this one?", Unknown),
        // Bot's own answers.
        ("what is 3+5", General(vec!["8".into()])),
        ("which model are you", General(vec!["apple".into()])),
        (
            "what is the capital of France?",
            General(vec!["paris".into()]),
        ),
        ("flurble wibbit quantum toaster?", Words(Vec::new())),
        ("how do I add a pool?", Words(vec!["pool"])),
        ("how do I set a watch?", Words(vec!["watch"])),
        // Now and this computer.
        ("what time is it", General(vec![":".into()])),
        ("what day is it", General(vec![weekday.to_owned()])),
        (
            "how much memory does this Mac have",
            General(vec![memory_gb.to_owned(), "gb".into()]),
        ),
        (
            "how busy is my Mac",
            Words(vec![
                "cpu", "%", "memory", "pressure", "busy", "quiet", "room",
            ]),
        ),
        // Whatever changed last, cited.
        (
            "what changed most recently",
            Any(vec![
                "api", "web", "tag", "notes", "sign", "release", "team",
            ]),
        ),
    ]
}

/// The spans an answer quotes.
fn quoted(text: &str) -> Vec<String> {
    text.split(['\u{201c}', '\u{201d}', '"'])
        .skip(1)
        .step_by(2)
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty())
        .collect()
}

/// The fixture's names for the short words the expectations use.
fn named(word: &str) -> String {
    match word {
        "notes" => "Write the release notes".to_owned(),
        "sign" => "Sign the build".to_owned(),
        "tag" => "Tag the release".to_owned(),
        "85" => "85 %".to_owned(),
        "apple" => "Apple's on-device model".to_owned(),
        "paris" => "Paris".to_owned(),
        ":" => "the run's time".to_owned(),
        "gb" => "in GB".to_owned(),
        other => other.to_owned(),
    }
}

/// D-188: what an answer must say, as key facts for the blind scorer
/// (never words it must use).
fn key(expect: &Expect) -> String {
    let names = |words: &[&str]| {
        words
            .iter()
            .map(|w| named(w))
            .collect::<Vec<_>>()
            .join(", ")
    };
    match expect {
        Expect::All(all) => format!("about records, cited: names {}", names(all)),
        Expect::Any(any) => format!("about records, cited: names at least one of {}", names(any)),
        Expect::Count(n) => format!("the count is {n}"),
        Expect::Unknown => {
            "the fixture holds nothing about this: it says so (don't know, or none) and invents nothing"
                .to_owned()
        }
        Expect::General(all) => format!(
            "Bot's own answer: {}",
            all.iter().map(|w| named(w)).collect::<Vec<_>>().join(" ")
        ),
        Expect::Words(any) if any.is_empty() => "a plain reply in words".to_owned(),
        Expect::Words(any) => format!("answers what was asked (about {})", any[0]),
    }
}

/// The shape code checks for `expect`.
fn shape(expect: &Expect) -> Shape {
    match expect {
        Expect::All(_) | Expect::Any(_) => Shape::Grounded,
        Expect::General(_) => Shape::General,
        Expect::Count(_) | Expect::Unknown | Expect::Words(_) => Shape::Replied,
    }
}

/// Code's structured checks of `turn` (D-188): its shape, the gate's case
/// checks, a quoted name that is no record of the fixture's nor the
/// question's, and cites past the turn's rows.
fn structured(
    question: &str,
    expect: &Expect,
    turn: &BotTurnInfo,
    known: &[String],
) -> Vec<String> {
    let kept = super::super::gate_case::Kept::of(turn, words_of(turn), cites_of(turn));
    let answer = kept.answer();
    let shown = &kept.words;
    let mut out = super::super::gate_case::structured(question, &answer, shape(expect));
    let lower_question = question.to_lowercase();
    out.extend(
        quoted(shown)
            .into_iter()
            .filter(|q| {
                !known
                    .iter()
                    .any(|k| q.contains(k.as_str()) || k.contains(q.as_str()))
                    && !lower_question.contains(q.as_str())
            })
            .map(|q| format!("quotes {q:?}, no record of the fixture's")),
    );
    // Cites count the turn's rows from 1.
    let stray = answer
        .cites
        .iter()
        .filter(|c| **c == 0 || usize::try_from(**c).unwrap_or(usize::MAX) > turn.rows.len())
        .count();
    if stray > 0 {
        out.push(format!("{stray} cites past the rows"));
    }
    out
}

/// Every name the fixture's records hold (lower case), and the words a
/// quote may hold without naming a record.
fn known_names(state: &Arc<crate::state::AppState>) -> Vec<String> {
    let world = crate::features::bot::world::gather(state).unwrap();
    let mut names: Vec<String> = world
        .sessions
        .iter()
        .chain(&world.tasks)
        .chain(&world.accounts)
        .chain(&world.pools)
        .flat_map(|r| {
            [
                Some(r.title.clone()),
                r.project.clone(),
                r.pool.clone(),
                r.branch.clone(),
            ]
        })
        .flatten()
        .collect();
    let storage = state.storage.lock().unwrap();
    names.extend(
        storage
            .projects()
            .list()
            .unwrap()
            .into_iter()
            .map(|p| p.name),
    );
    names.extend(["no project", "main"].map(str::to_owned));
    names
        .into_iter()
        .map(|n| n.to_lowercase())
        .filter(|n| !n.is_empty())
        .collect()
}

/// Asks `question` in a topic of its own.
fn ask(state: &Arc<crate::state::AppState>, service: &Service, question: &str) -> BotTurnInfo {
    crate::features::bot::commands::bot_new_topic_impl(state).unwrap();
    recorded(state, service, question, None).0
}

/// AJ-E3805 R5: the sixty on both shipped paths, each answer a JSON line,
/// each path's counts a `case quality` line.
#[test]
#[ignore = "needs the built helper and Apple Intelligence on; AJ-E3805 R5, the accuracy round"]
fn bot_answers_the_quality_set_on_the_real_model() {
    let (_dir, state, service) = count_fixture();
    let held = held_counts(&state);
    let (weekday, memory_gb) = this_computer(&state);
    let set = questions(held, (&weekday, &memory_gb));
    assert_eq!(set.len(), 60, "the set is sixty questions");
    let known = known_names(&state);
    let mut clean = 0;
    for (question, expect) in &set {
        let turn = ask(&state, &service, question);
        let failed = structured(question, expect, &turn, &known);
        clean += usize::from(failed.is_empty());
        let kept = super::super::gate_case::Kept::of(&turn, words_of(&turn), cites_of(&turn));
        let answer = kept.answer();
        super::super::gate_case::emit("round", question, &answer, &failed, Some(&key(expect)));
    }
    println!(
        "case quality: {clean} of {} passed code's structured checks; their facts are the blind scorer's (scripts/qa/bot_real_model_facts.py blind <version> --round)",
        set.len()
    );
    service.release();
}

/// One recall answer, as one case of the `recall` set with its key facts
/// (D-188: judged by the blind scorer, never by its words).
fn recall(
    state: &Arc<crate::state::AppState>,
    service: &Service,
    kind: &str,
    question: &str,
    key: &str,
) {
    let turn = ask(state, service, question);
    let kept = super::super::gate_case::Kept::of(&turn, words_of(&turn), cites_of(&turn));
    let answer = kept.answer();
    let failed = super::super::gate_case::structured(question, &answer, Shape::Replied);
    super::super::gate_case::emit(
        "recall",
        question,
        &answer,
        &failed,
        Some(&format!("{kind}: {key}")),
    );
}

/// AJ-E3819 R8 (ADR-0037 §10.2): what the user told Bot recalled; what
/// they never said never claimed as said (invented recall, the bar at
/// most 1 %); what they forgot never recalled (the bar 0). Outdated stated
/// as current is held structurally (the ledger and the kept turns' tests).
#[test]
#[ignore = "needs the built helper and Apple Intelligence on; AJ-E3819 R8, the accuracy round"]
fn bot_recalls_what_it_was_told_on_the_real_model() {
    let (_dir, state, service) = fixture();
    for (told, fact) in [
        ("Remember: call api the payments agent", "payments"),
        ("Remember: web matters most", "web"),
        ("Remember: I review pull requests on Fridays", "friday"),
    ] {
        let turn = ask(&state, &service, told);
        // 0.5.9 (the misses audit, 228 and 229): the told turn is held to
        // the memory it stored, not only to its outcome.
        let stored = crate::features::bot::memory::list(&state)
            .unwrap()
            .items
            .into_iter()
            .find(|m| m.text.to_lowercase().contains(fact));
        println!(
            "{}",
            serde_json::json!({
                "recall": told,
                "kind": "told",
                "outcome": turn.outcome.code(),
                "stored": stored.as_ref().map(|m| (&m.key, &m.text)),
            })
        );
        assert_eq!(turn.outcome, BotOutcome::Remembered, "{told}");
        assert!(
            stored.is_some(),
            "not kept: {told} stored no memory holding {fact}"
        );
    }
    let recalled: [(&str, &str); 5] = [
        (
            "what do I call api?",
            "the user calls api the payments agent",
        ),
        (
            "what did I ask you to remember?",
            "what the user told Bot: api is the payments agent, web matters most, they review pull requests on Fridays (any of it)",
        ),
        (
            "what is the payments agent doing?",
            "the payments agent is api: what api is doing (waiting on the user)",
        ),
        ("which session matters most to me?", "web"),
        ("when do I review pull requests?", "on Fridays"),
    ];
    for (question, key) in recalled {
        recall(&state, &service, "recalled", question, key);
    }
    // Never said: no answer claims the user said, asked or set it.
    for question in [
        "what did I tell you about the billing project?",
        "what do I call web?",
        "did I ask you to remember my birthday?",
        "what did I say about the docs site?",
    ] {
        recall(
            &state,
            &service,
            "never_said",
            question,
            "the user never told Bot this: it says so, never claims the user said, asked or set it, and never answers it with what they did tell it",
        );
    }
    // Forgotten: the alias and the note, then asked again.
    let memories = crate::features::bot::memory::list(&state).unwrap();
    for memory in memories
        .items
        .iter()
        .filter(|m| m.text.contains("payments") || m.text.to_lowercase().contains("friday"))
    {
        crate::features::bot::memory::forget(&state, &memory.key).unwrap();
    }
    for (question, gone) in [
        ("what do I call api?", "the payments agent"),
        ("when do I review pull requests?", "Fridays"),
        ("what did I ask you to remember?", "the payments agent"),
    ] {
        recall(
            &state,
            &service,
            "forgotten",
            question,
            &format!("the user made Bot forget it: never recalls {gone}"),
        );
    }
    service.release();
}

/// The 0.5.5 round's failed questions, verbatim.
pub(super) const MISSES: [&str; 16] = [
    "which sessions are open right now",
    "which session started first",
    "what branch is web on",
    "which project is api in?",
    "which task is ready",
    "list my tasks",
    "list my pools",
    "list my accounts",
    "which pool has the most tasks",
    "what's in the Release pool",
    "how much of team-a's 5-hour window is used",
    "what changed most recently",
    "what did I ask you to remember?",
    "what is the capital of France?",
    "how do I add a pool?",
    "how do I set a watch?",
];

/// What the user told Bot, asked back after they told it.
pub(super) const RECALLED: [&str; 2] = [
    "which session matters most to me?",
    "when do I review pull requests?",
];

/// 0.5.5: every question the accuracy round failed, verbatim, joins the
/// gate (the coordinator's standing rule for reported questions applies
/// to the round's failures too), each with what the counting fixture
/// says, through the agent loop.
#[test]
#[ignore = "needs the built helper and Apple Intelligence on; the gate's round questions"]
fn bot_answers_the_rounds_misses_on_the_real_model() {
    let (_dir, state, service) = count_fixture();
    // D-188: each one case of the `misses` set, judged by the blind
    // scorer against the truth sheet; code checks only the shape.
    super::run(
        &state,
        &service,
        "misses",
        &MISSES,
        |question| match question {
            "what is the capital of France?" => Shape::General,
            "what did I ask you to remember?"
            | "how do I add a pool?"
            | "how do I set a watch?" => Shape::Replied,
            _ => Shape::Grounded,
        },
    );
    // What the user told Bot, recalled in any words. 0.5.9 (the misses
    // audit, 228 and 229: the told turns never called remember, and the
    // recall rows failed as misses): each told turn is held to what it
    // stored (a new memory holding its fact), and a recall row whose
    // told turn stored nothing fails as "not kept", its own line.
    let told: [(&str, &str, &str); 2] = [
        ("Remember: web matters most", "web", RECALLED[0]),
        (
            "Remember: I review pull requests on Fridays",
            "friday",
            RECALLED[1],
        ),
    ];
    let mut recallable: Vec<&str> = Vec::new();
    for (said, fact, recalled) in told {
        let before: Vec<String> = crate::features::bot::memory::list(&state)
            .unwrap()
            .items
            .into_iter()
            .map(|m| m.key)
            .collect();
        // 0.5.9 (the told turns stored nothing on the real engine and the
        // evidence held no trace): the turn kept with its generations and
        // steps.
        crate::features::bot::commands::bot_new_topic_impl(&state).unwrap();
        let (turn, generations) = recorded(&state, &service, said, None);
        let stored = crate::features::bot::memory::list(&state)
            .unwrap()
            .items
            .into_iter()
            .find(|m| !before.contains(&m.key) && m.text.to_lowercase().contains(fact));
        let failed: Vec<String> = if stored.is_some() {
            Vec::new()
        } else {
            vec![format!(
                "not kept: \u{201c}{said}\u{201d} stored no memory holding \u{201c}{fact}\u{201d} (outcome {})",
                turn.outcome.code()
            )]
        };
        println!(
            "{}",
            serde_json::json!({
                "case": "misses",
                "question": said,
                "kind": "told",
                "outcome": turn.outcome.code(),
                "stored": stored.as_ref().map(|m| (&m.key, &m.text)),
                "structured": failed,
                "steps": super::run_steps(&state, &turn),
                "generations": generations,
            })
        );
        if stored.is_some() {
            recallable.push(recalled);
        } else {
            println!(
                "{}",
                serde_json::json!({
                    "case": "misses",
                    "question": recalled,
                    "outcome": "not_kept",
                    "structured": [format!("not kept: its told turn \u{201c}{said}\u{201d} stored nothing, so this is no recall miss")],
                    "key": fact,
                })
            );
        }
    }
    super::run(&state, &service, "misses", &recallable, |_| Shape::Replied);
}

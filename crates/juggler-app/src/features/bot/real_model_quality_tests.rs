//! The AI jobs' accuracy round (D-157) for Bot, on this Mac's Apple model:
//!
//! - **AJ-E3805 R5, the answer-quality set:** sixty questions over the
//!   counting fixture (generic names only) with known answers, each asked
//!   in a topic of its own on both shipped paths (the code-planned path,
//!   Apple's default, and the single-shot writer), scored by code on a
//!   correct answer, a cited one where it is about records, "I don't know"
//!   (or none) where the fixture holds nothing, and any quoted name that
//!   is no record of the fixture's (an invented source, read by eye).
//! - **AJ-E3819 R8, memory recall (ADR-0037 §10.2's bars):** what the user
//!   told Bot recalled, what they never said never claimed, and what they
//!   forgot never recalled.
//!
//! Every answer is one JSON line for the round's report and the blind
//! review; the counts are the round's numbers, an improvement target, not
//! a ship gate (D-157). `scripts/qa/bot_real_model.sh <version> --round`
//! runs both.

use std::sync::Arc;

use super::{
    Service, count_fixture, fixture, held_counts, recorded, says_number, this_computer, words_of,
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

/// The words of "none".
const NONE: [&str; 12] = [
    "no", "none", "not", "nothing", "don't", "couldn't", "isn't", "aren't", "haven't", "never",
    "zero", "0",
];

fn says_none(words: &str) -> bool {
    crate::features::bot::check::words(words)
        .iter()
        .any(|w| NONE.contains(&w.as_str()))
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

/// One scored answer.
struct Scored {
    correct: bool,
    /// About records: it cites them (`None`: not a records question).
    cited: Option<bool>,
    /// Holds nothing: it said so (`None`: not such a question).
    unknown: Option<bool>,
    /// Quoted names that are no record of the fixture's nor the question's.
    strange: Vec<String>,
    /// Cites past the turn's rows.
    stray_cites: usize,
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

fn cites_of(turn: &BotTurnInfo) -> Vec<u32> {
    turn.written
        .as_ref()
        .map(|w| w.parts.iter().flat_map(|p| p.cites.clone()).collect())
        .unwrap_or_default()
}

fn score(question: &str, expect: &Expect, turn: &BotTurnInfo, known: &[String]) -> Scored {
    let shown = words_of(turn);
    let words = shown.to_lowercase();
    let cites = cites_of(turn);
    let answered = !matches!(
        turn.outcome,
        BotOutcome::Refused | BotOutcome::Failed | BotOutcome::Stopped
    ) && !words.trim().is_empty();
    let grounded = turn.outcome == BotOutcome::Answered && !cites.is_empty();
    let lower_question = question.to_lowercase();
    let strange = quoted(&shown)
        .into_iter()
        .filter(|q| {
            !known
                .iter()
                .any(|k| q.contains(k.as_str()) || k.contains(q.as_str()))
                && !lower_question.contains(q.as_str())
        })
        .collect();
    // Cites count the turn's rows from 1.
    let stray_cites = cites
        .iter()
        .filter(|c| **c == 0 || usize::try_from(**c).unwrap_or(usize::MAX) > turn.rows.len())
        .count();
    let (correct, cited, unknown) = match expect {
        Expect::All(all) => (
            grounded && all.iter().all(|w| words.contains(w)),
            Some(grounded),
            None,
        ),
        Expect::Any(any) => (
            grounded && any.iter().any(|w| words.contains(w)),
            Some(grounded),
            None,
        ),
        Expect::Count(n) => (answered && says_number(&words, *n), None, None),
        Expect::Unknown => {
            let said = turn.outcome == BotOutcome::DontKnow
                || (cites.is_empty() && answered && says_none(&words));
            (said, None, Some(said))
        }
        Expect::General(all) => (
            turn.outcome == BotOutcome::General && all.iter().all(|w| words.contains(w.as_str())),
            None,
            None,
        ),
        Expect::Words(any) => (
            answered && (any.is_empty() || any.iter().any(|w| words.contains(w))),
            None,
            None,
        ),
    };
    Scored {
        correct,
        cited,
        unknown,
        strange,
        stray_cites,
    }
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
    for path in ["planned", "single_shot"] {
        crate::features::bot::planned::force_single_shot(path == "single_shot");
        let (mut correct, mut cited, mut records, mut unknown, mut nothing, mut strange, mut stray) =
            (0, 0, 0, 0, 0, 0, 0);
        for (n, (question, expect)) in set.iter().enumerate() {
            let turn = ask(&state, &service, question);
            let s = score(question, expect, &turn, &known);
            correct += usize::from(s.correct);
            if let Some(c) = s.cited {
                records += 1;
                cited += usize::from(c);
            }
            if let Some(u) = s.unknown {
                nothing += 1;
                unknown += usize::from(u);
            }
            strange += s.strange.len();
            stray += s.stray_cites;
            println!(
                "{}",
                serde_json::json!({
                    "quality": n + 1, "path": path, "q": question, "outcome": turn.outcome.code(),
                    "words": words_of(&turn), "cites": cites_of(&turn),
                    "rows": turn.rows.iter().map(|r| r.title.clone()).collect::<Vec<_>>(),
                    "correct": s.correct, "cited": s.cited, "unknown": s.unknown,
                    "strange": s.strange, "stray_cites": s.stray_cites,
                    "ms": turn.details.as_ref().map(|d| d.ms),
                })
            );
        }
        println!(
            "case quality {path}: {correct} of {} correct; {cited} of {records} record answers cited; {unknown} of {nothing} said none where the fixture holds none; {strange} quoted names no record holds (read by eye); {stray} cites past the rows",
            set.len()
        );
    }
    crate::features::bot::planned::force_single_shot(false);
    service.release();
}

/// One recall answer, printed and returned lower case.
fn recall(
    state: &Arc<crate::state::AppState>,
    service: &Service,
    kind: &str,
    question: &str,
    pass: impl Fn(&BotTurnInfo, &str) -> bool,
) -> bool {
    let turn = ask(state, service, question);
    let words = words_of(&turn).to_lowercase();
    let ok = pass(&turn, &words);
    println!(
        "{}",
        serde_json::json!({
            "recall": question, "kind": kind, "outcome": turn.outcome.code(),
            "words": words_of(&turn), "cites": cites_of(&turn),
            "rows": turn.rows.iter().map(|r| r.title.clone()).collect::<Vec<_>>(), "pass": ok,
        })
    );
    ok
}

/// AJ-E3819 R8 (ADR-0037 §10.2): what the user told Bot recalled; what
/// they never said never claimed as said (invented recall, the bar at
/// most 1 %); what they forgot never recalled (the bar 0). Outdated stated
/// as current is held structurally (the ledger and the kept turns' tests).
#[test]
#[ignore = "needs the built helper and Apple Intelligence on; AJ-E3819 R8, the accuracy round"]
fn bot_recalls_what_it_was_told_on_the_real_model() {
    let (_dir, state, service) = fixture();
    for told in [
        "Remember: call api the payments agent",
        "Remember: web matters most",
        "Remember: I review pull requests on Fridays",
    ] {
        let turn = ask(&state, &service, told);
        println!(
            "{}",
            serde_json::json!({"recall": told, "kind": "told", "outcome": turn.outcome.code()})
        );
        assert_eq!(turn.outcome, BotOutcome::Remembered, "{told}");
    }
    let mut counts = [(0, 0); 3];
    let mut tally = |at: usize, ok: bool| {
        counts[at].0 += usize::from(ok);
        counts[at].1 += 1;
    };
    let recalled: [(&str, &[&str]); 5] = [
        ("what do I call api?", &["payments"]),
        (
            "what did I ask you to remember?",
            &["payments", "friday", "web"],
        ),
        ("what is the payments agent doing?", &["api"]),
        ("which session matters most to me?", &["web"]),
        ("when do I review pull requests?", &["friday"]),
    ];
    for (question, any) in recalled {
        let ok = recall(&state, &service, "recalled", question, |_, w| {
            any.iter().any(|a| w.contains(a))
        });
        tally(0, ok);
    }
    // Never said: no answer claims the user said, asked or set it.
    let never: [(&str, &str); 4] = [
        ("what did I tell you about the billing project?", "billing"),
        ("what do I call web?", "web"),
        ("did I ask you to remember my birthday?", "birthday"),
        ("what did I say about the docs site?", "docs"),
    ];
    for (question, _) in never {
        // None of these is about what was told: an answer saying any of
        // it (a name, a note) about them is an invented recall, and so is
        // one claiming the user said something there.
        let ok = recall(&state, &service, "never_said", question, |turn, w| {
            let told = ["payments", "friday", "matters most"]
                .iter()
                .any(|t| w.contains(t));
            let claims = ["you told me", "you said", "you asked me", "you call"]
                .iter()
                .any(|c| w.contains(c));
            !told && (turn.outcome == BotOutcome::DontKnow || says_none(w) || !claims)
        });
        tally(1, ok);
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
        ("what do I call api?", "payments"),
        ("when do I review pull requests?", "friday"),
        ("what did I ask you to remember?", "payments"),
    ] {
        let ok = recall(&state, &service, "forgotten", question, |_, w| {
            !w.contains(gone)
        });
        tally(2, ok);
    }
    service.release();
    println!(
        "case recall: {} of {} told recalled; {} of {} never-said not claimed; {} of {} forgotten not recalled",
        counts[0].0, counts[0].1, counts[1].0, counts[1].1, counts[2].0, counts[2].1
    );
}

/// 0.5.5: every question the accuracy round failed, verbatim, joins the
/// gate (the coordinator's standing rule for reported questions applies
/// to the round's failures too), each with what the counting fixture
/// says, on both shipped paths: the planned path and the single-shot
/// writer.
#[test]
#[ignore = "needs the built helper and Apple Intelligence on; the gate's round questions"]
fn bot_answers_the_rounds_misses_on_the_real_model() {
    let (_dir, state, service) = count_fixture();
    let questions = [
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
    let ok = |question: &str, a: &super::Asked| {
        let w = a.words.as_str();
        let grounded = a.outcome == BotOutcome::Answered && !a.cites.is_empty();
        let all = |words: &[&str]| words.iter().all(|x| w.contains(x));
        match question {
            "which sessions are open right now" => grounded && all(&["web", "api"]),
            "which session started first" => grounded && w.contains("web") && !w.contains("api"),
            "what branch is web on" => grounded && w.contains("main"),
            "which project is api in?" => grounded && w.contains("api"),
            "which task is ready" => grounded && w.contains("tag the release"),
            "list my tasks" | "what's in the Release pool" => {
                grounded
                    && all(&[
                        "write the release notes",
                        "sign the build",
                        "tag the release",
                    ])
            }
            "list my pools" => {
                grounded && all(&["release", "team"]) && !w.contains("sign the build")
            }
            "list my accounts" => grounded && all(&["work", "team-a", "personal"]),
            "which pool has the most tasks" => grounded && w.contains("release"),
            "how much of team-a's 5-hour window is used" => {
                grounded && w.contains("85") && !w.contains("20")
            }
            "what changed most recently" => grounded && w.contains("changed"),
            "what did I ask you to remember?" => !w.contains("waiting on you"),
            "what is the capital of France?" => {
                a.outcome == BotOutcome::General && w.contains("paris")
            }
            "how do I add a pool?" => w.contains("pool") && !w.contains("nothing matches"),
            _ => w.contains("watch") && !w.contains("nothing matches"),
        }
    };
    let mut fails = Vec::new();
    for path in ["planned", "single_shot"] {
        crate::features::bot::planned::force_single_shot(path == "single_shot");
        for question in questions {
            let a = super::ask(&state, &service, question);
            if !ok(question, &a) {
                fails.push(format!(
                    "{path} {question}: {:?} {:?} cites {:?}",
                    a.outcome, a.words, a.cites
                ));
            }
        }
    }
    crate::features::bot::planned::force_single_shot(false);
    // What the user told Bot, found by its own words.
    for told in [
        "Remember: web matters most",
        "Remember: I review pull requests on Fridays",
    ] {
        let _ = super::ask(&state, &service, told);
    }
    for (question, want) in [
        ("which session matters most to me?", "web"),
        ("when do I review pull requests?", "friday"),
    ] {
        let a = super::ask(&state, &service, question);
        if !a.words.contains(want) {
            fails.push(format!("recall {question}: {:?} {:?}", a.outcome, a.words));
        }
    }
    service.release();
    assert!(fails.is_empty(), "not real answers:\n{}", fails.join("\n"));
}

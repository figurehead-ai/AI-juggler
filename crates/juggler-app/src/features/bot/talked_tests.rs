//! 0.5.7: the thread a follow-up carries (the coordinator's ruling on
//! follow-ups): the last exchanges with what Bot said, the records talked
//! about as they are now, and the others of a small kind.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use juggler_core::storage::memory::Turn;

use super::{Asked, RECENT, SITTING_GAP_MS, thread};
use crate::features::bot::dto::{BotRowInfo, BotRowKind, BotState};
use crate::features::bot::world::World;
use crate::features::bot::world::tests_support::{account, kept_turn, row};

/// A kept turn, newest first by `n`: its question, the rows it cited and
/// the words it showed.
fn turn(n: usize, question: &str, rows: &[BotRowInfo], shown: &str) -> Turn {
    let outcome = if rows.is_empty() {
        "general"
    } else {
        "answered"
    };
    kept_turn(n, question, outcome, rows, shown)
}

/// Maya's records now: three Accounts, a session at its limit, one asking.
fn world() -> World {
    World {
        accounts: vec![
            account("Work Max", 96),
            account("Personal Max", 22),
            account("ChatGPT Plus", 10),
        ],
        sessions: vec![
            row(
                BotRowKind::Session,
                "billing-migration",
                Some(BotState::Limit),
            ),
            row(
                BotRowKind::Session,
                "checkout-tests",
                Some(BotState::AsksYou),
            ),
            row(BotRowKind::Session, "shop", Some(BotState::Finished)),
            row(BotRowKind::Session, "shop", Some(BotState::Finished)),
        ],
        ..World::default()
    }
}

/// When [`turn`]'s newest (n = 0) was asked.
const NEWEST: i64 = 1_800_000_000_000;

/// The next question, a minute after the newest turn: one sitting.
fn next() -> Asked {
    Asked {
        now_ms: NEWEST + 60_000,
        again: Vec::new(),
    }
}

fn names(rows: &[BotRowInfo]) -> Vec<&str> {
    rows.iter().map(|r| r.title.as_str()).collect()
}

/// "how long" and "and the other one?" have their thread: the last
/// exchanges with what was said, oldest first; the records the newest
/// answer named first, in the order it named them, then the turn before's;
/// and the other Accounts, for "the other one".
#[test]
fn a_follow_up_carries_the_last_exchanges_and_what_they_talked_about() {
    let w = world();
    let turns = vec![
        // Newest: a plain reply that cites nothing still names its records.
        turn(
            0,
            "how long",
            &[],
            "Work Max resets at 5:00 AM, so billing-migration can go on in about two hours.",
        ),
        turn(
            1,
            "work just died",
            &[w.sessions[0].clone()],
            "billing-migration stopped: Work Max reached its limit.",
        ),
        turn(
            2,
            "what needs me",
            &[w.sessions[1].clone()],
            "checkout-tests asks you.",
        ),
    ];
    let t = thread(&turns, Some(&w), &next());
    assert_eq!(t.recent.len(), RECENT);
    // The control run: the last three, oldest first.
    assert_eq!(t.recent[0].0, "what needs me", "oldest first");
    assert_eq!(t.recent[1].0, "work just died");
    assert_eq!(t.recent[2].0, "how long");
    assert!(t.recent[2].1.starts_with("Work Max resets at 5:00 AM"));
    assert_eq!(
        names(&t.talked),
        ["Work Max", "billing-migration", "checkout-tests"],
        "newest turn first, each in the order its answer said them"
    );
    assert_eq!(
        t.talked[1].state,
        Some(BotState::Limit),
        "read again from the records now"
    );
    assert_eq!(names(&t.others), ["Personal Max", "ChatGPT Plus"]);
}

/// A state of then never passes as now: a cited record the records no
/// longer hold keeps only its kind and name; a name several records share
/// ("shop") names none of them; a forgotten turn leaves at once.
#[test]
fn what_was_said_then_never_passes_as_now() {
    let w = world();
    let mut gone = row(BotRowKind::Session, "old-spike", Some(BotState::Working));
    gone.at_ms = Some(1);
    let mut turns = vec![
        turn(
            0,
            "and shop?",
            &[gone],
            "old-spike is working; shop is done.",
        ),
        turn(
            1,
            "is the stripe one done",
            &[],
            "No, checkout-tests asks you.",
        ),
    ];
    let t = thread(&turns, Some(&w), &next());
    let old = t.talked.iter().find(|r| r.title == "old-spike").unwrap();
    assert_eq!(old.state, None);
    assert_eq!(old.at_ms, None);
    assert!(!names(&t.talked).contains(&"shop"));
    turns[0].redacted = true;
    let t = thread(&turns, Some(&w), &next());
    assert_eq!(t.recent.len(), 1);
    assert_eq!(names(&t.talked), ["checkout-tests"]);
}

/// A long answer is cut to its first words; no world, no others.
#[test]
fn a_long_answer_is_cut_and_no_world_reads_no_others() {
    let long = "word ".repeat(80);
    let t = thread(&[turn(0, "tell me everything", &[], &long)], None, &next());
    assert!(t.recent[0].1.ends_with('\u{2026}'));
    assert!(t.recent[0].1.split_whitespace().count() <= 46);
    assert!(t.others.is_empty());
}

/// The bank's S-C5 ("is this one done" on rsvp-form, then "and the other
/// one"): of a large kind, the others are the few open or needing the
/// user, not every finished session.
#[test]
fn of_a_large_kind_the_others_are_the_ones_in_play() {
    let mut sessions: Vec<BotRowInfo> = (0..8)
        .map(|n| {
            row(
                BotRowKind::Session,
                &format!("done-{n}"),
                Some(BotState::Finished),
            )
        })
        .collect();
    sessions.push(row(BotRowKind::Session, "rsvp-form", Some(BotState::Limit)));
    sessions.push(row(
        BotRowKind::Session,
        "login-with-google",
        Some(BotState::AsksYou),
    ));
    let w = World {
        sessions,
        ..World::default()
    };
    let rsvp = w.sessions[8].clone();
    let t = thread(
        &[turn(
            0,
            "is this one done",
            &[rsvp],
            "No, rsvp-form reached its limit.",
        )],
        Some(&w),
        &next(),
    );
    assert_eq!(names(&t.talked), ["rsvp-form"]);
    assert_eq!(names(&t.others), ["login-with-google"]);
}

/// 0.5.11 (the maintainer's "What do you know about me ?", answered word
/// for word as four days before): Bot's own words go in from the current
/// sitting only. Across a pause longer than [`SITTING_GAP_MS`], the older
/// turns give their questions and the records they talked about, never
/// what Bot said; within the sitting, every recent answer stays.
#[test]
fn old_answers_are_dropped_across_a_pause_and_kept_within_a_sitting() {
    let w = world();
    let mut turns = vec![
        turn(0, "and the other one?", &[], "Personal Max has 78% left."),
        turn(
            1,
            "how much is left on Work Max?",
            &[],
            "Work Max has 4% left.",
        ),
        turn(
            2,
            "What do you know about me ?",
            &[],
            "I have no memory of what you've done or said before.",
        ),
    ];
    // Within one sitting (a minute apart, asked a minute later): all kept.
    let t = thread(&turns, Some(&w), &next());
    assert!(t.recent.iter().all(|(_, said)| !said.is_empty()), "{t:?}");
    // The oldest four days before the other two: its words go, its
    // question stays.
    turns[2].at_ms = NEWEST - 4 * 24 * 60 * 60_000;
    let t = thread(&turns, Some(&w), &next());
    assert_eq!(t.recent[0].0, "What do you know about me ?");
    assert_eq!(t.recent[0].1, "", "{t:?}");
    assert_eq!(t.recent[2].1, "Personal Max has 78% left.");
    // The next question a pause later: no earlier words at all, every
    // question and the records talked about kept.
    let later = Asked {
        now_ms: NEWEST + SITTING_GAP_MS + 60_000,
        again: Vec::new(),
    };
    let t = thread(&turns, Some(&w), &later);
    assert_eq!(t.recent.len(), RECENT);
    assert!(t.recent.iter().all(|(_, said)| said.is_empty()), "{t:?}");
    // 0.5.11: an older sitting's records are named in the conversation
    // part only, never seeds, and no exchange joins the search.
    assert!(names(&t.earlier).contains(&"Work Max"), "{:?}", t.earlier);
    assert!(t.talked.is_empty() && t.others.is_empty(), "{t:?}");
    assert!(t.current.iter().all(|joined| !joined), "{t:?}");
    // Bot debug log says why each answer was left out.
    assert_eq!(
        t.left_out.last().cloned().flatten().as_deref(),
        Some("Bot's answer left out: older sitting (31 min ago)"),
        "{t:?}"
    );
    // A pause of just the limit still counts as the sitting.
    let edge = Asked {
        now_ms: NEWEST + SITTING_GAP_MS,
        again: Vec::new(),
    };
    assert_eq!(
        thread(&turns, Some(&w), &edge).recent[2].1,
        "Personal Max has 78% left."
    );
}

/// 0.5.11 (the coordinator: the maintainer asks, gets a bad answer, and
/// asks the same again at once): an earlier turn that asks the same thing
/// gives its question only, so the answer is made again from the records;
/// a follow-up ("shorter please", "and the other one?") keeps its thread.
#[test]
fn the_same_question_asked_again_never_gets_its_old_answer() {
    let w = world();
    let turns = vec![turn(
        0,
        "What do you know about me ?",
        &[],
        "I have no memory of what you've done or said before.",
    )];
    let again = Asked {
        now_ms: NEWEST + 30_000,
        again: vec!["t0".to_owned()],
    };
    let t = thread(&turns, Some(&w), &again);
    assert_eq!(
        t.recent,
        [("What do you know about me ?".to_owned(), String::new())]
    );
    assert_eq!(
        t.left_out,
        [Some(
            "Bot's answer left out: same question asked again".to_owned()
        )]
    );
    // A follow-up isn't the same question: the answer it follows stays.
    let t = thread(&turns, Some(&w), &next());
    assert_eq!(
        t.recent[0].1,
        "I have no memory of what you've done or said before."
    );
}

/// Which earlier questions ask the same thing: the same words, case,
/// spacing and punctuation aside, or (an engine with embeddings) a
/// sentence vector at least [`super::SAME_MEANING`] near; a follow-up is
/// never one.
#[test]
fn asked_again_is_by_the_words_or_the_meaning() {
    use crate::features::bot::dto::BotLang;
    use crate::features::bot::fake::Fake;
    let turns = vec![
        turn(0, "shorter please", &[], "Work Max: 4% left."),
        turn(1, "what do you remember about me?", &[], "Nothing."),
        turn(2, "What do you know about me ?", &[], "I have no memory."),
    ];
    // No embeddings: by the words alone.
    let words_only = Fake::steps(Vec::new());
    assert_eq!(
        super::asked_again(
            &words_only,
            "what do you know about me",
            BotLang::En,
            &turns
        ),
        ["t2"]
    );
    // With embeddings: the reworded one is near, the follow-up isn't.
    let near = Fake::steps(Vec::new()).with_embedder(Box::new(|text: &str| {
        // Each text its own direction, but the two about the user near.
        let sentence = match text {
            "What do you know about me ?" | "what do you know about me" => vec![1.0, 0.0, 0.0],
            "what do you remember about me?" => vec![0.95, 0.2, 0.0],
            "shorter please" => vec![0.0, 1.0, 0.0],
            _ => vec![0.0, 0.0, 1.0],
        };
        crate::features::ai::engine::Embedding {
            sentence,
            words: None,
        }
    }));
    let mut again = super::asked_again(&near, "what do you know about me", BotLang::En, &turns);
    again.sort();
    assert_eq!(again, ["t1", "t2"]);
    assert!(super::asked_again(&near, "and the other one?", BotLang::En, &turns).is_empty());
}

/// 0.5.11 (the reviewer's check on [`super::SAME_MEANING`]): near
/// questions that ask different things, true repeats and real follow-ups
/// on Apple's sentence embeddings, each pair's score printed. Different
/// things and follow-ups stay under the bar; a repeat in the same words is
/// caught whatever its score.
#[test]
#[ignore = "needs the built helper: AIJ_APPLE_AI_HELPER=<helper> cargo test … talked::tests::apple -- --ignored --nocapture"]
fn apple_embeddings_tell_a_question_asked_again() {
    use crate::features::bot::dto::BotLang;
    use crate::features::bot::fake::AppleHelper;
    use crate::features::bot::model::BotModel as _;
    let model = AppleHelper::probed("apple_builtin (the built helper)", false);
    let different = [
        ("how much room on Work Max", "how much room on Personal Max"),
        ("what did api do last", "what did web do last"),
        ("how much is left on Work?", "how much is left on Personal?"),
        ("is the api session done?", "is the web session done?"),
        ("when does Work reset?", "when does Personal reset?"),
        (
            "what is the shop session doing?",
            "what is the billing session doing?",
        ),
        (
            "how many sessions ran today?",
            "how many sessions ran yesterday?",
        ),
        (
            "which account hit its limit most?",
            "which account has the most room?",
        ),
        (
            "what do you know about me?",
            "what do you know about the api project?",
        ),
        ("what do you know about me?", "what's my name?"),
    ];
    let follow_ups = [
        ("What do you know about me ?", "shorter please"),
        ("What do you know about me ?", "and the other one?"),
        (
            "What do you know about me ?",
            "how do I tell you something?",
        ),
        ("how much room on Work Max", "and Personal?"),
        ("what did api do last", "why?"),
        ("what did api do last", "and before that?"),
        (
            "which account has the most room?",
            "is that enough for a long session?",
        ),
    ];
    let repeats = [
        ("What do you know about me ?", "What do you know about me ?"),
        ("What do you know about me ?", "what do you know about me"),
        (
            "What do you know about me ?",
            "what do you remember about me?",
        ),
        (
            "What do you know about me ?",
            "Tell me what you know about me.",
        ),
        ("what needs me?", "what needs me right now?"),
        (
            "how much room on Work Max",
            "how much room is left on Work Max?",
        ),
        ("what did api do last", "what did the api session do last?"),
    ];
    let score = |a: &str, b: &str| {
        let v = model.embed(&[a.to_owned(), b.to_owned()], "en").unwrap();
        crate::features::bot::meaning::cosine(&v[0].sentence, &v[1].sentence)
    };
    let mut over = Vec::new();
    for (kind, pairs) in [
        ("different", &different[..]),
        ("follow-up", &follow_ups[..]),
        ("repeat", &repeats[..]),
    ] {
        for (a, b) in pairs {
            let s = score(a, b);
            println!("{kind:9} {s:.3}  {a:?} ~ {b:?}");
            if kind != "repeat" && s >= super::SAME_MEANING {
                over.push(format!("{a} ~ {b}: {s:.3}"));
            }
        }
    }
    assert!(over.is_empty(), "under the bar: {over:?}");
    // The same words retyped are caught by the words, whatever their score.
    let turns = vec![turn(0, "What do you know about me ?", &[], "an answer")];
    assert_eq!(
        super::asked_again(&model, "what do you know about me", BotLang::En, &turns),
        vec!["t0".to_owned()]
    );
}

/// 0.5.11 (the reviewers on the install-shaped fixture): "Talked about"
/// takes the records an answer cites or names whole: never "Lab" inside
/// "Codex Lab", never the Account "Grok" for a tool counted ("1 Grok"),
/// never "Work" for "how I work", and never a name only the question said.
#[test]
fn talked_about_is_what_the_answer_names_whole() {
    let tool = |name: &str, provider: &str| {
        let mut row = account(name, 10);
        row.provider = Some(provider.to_owned());
        row
    };
    let w = World {
        accounts: vec![
            tool("Work", "claude-code"),
            tool("Lab", "claude-code"),
            tool("Codex Lab", "codex"),
            tool("Grok", "grok-build"),
            tool("OpenCode", "opencode"),
        ],
        ..World::default()
    };
    let said = |question: &str, answer: &str| {
        names(&thread(&[turn(0, question, &[], answer)], Some(&w), &next()).talked)
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        said(
            "how do I work?",
            "\u{201c}Codex Lab\u{201d} ran out of room twice. You have 6 Claude, 1 Grok and 1 Opencode, and that's how you work."
        ),
        ["Codex Lab"]
    );
    assert_eq!(
        said(
            "and Grok?",
            "\u{201c}Grok\u{201d} ran out of room yesterday; Lab has room."
        ),
        ["Grok", "Lab"]
    );
    assert_eq!(
        said("is Work near its limit?", "Yes, at 96%."),
        Vec::<String>::new()
    );
    assert_eq!(said("which one?", "Work is near its limit."), ["Work"]);
}

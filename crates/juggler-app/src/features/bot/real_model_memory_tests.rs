//! AJ-E3888 (Bot memory v2 §11, AJ-E3829's real-model gate): on this
//! computer's own model (Apple's, no account's quota),
//!
//! - **set `memory`:** the memory rows of the standing bank
//!   (`docs/qa/bot-personas/must-pass-memory.md`), each on its fixture
//!   and screen, every turn of a row in one topic as the window asks it;
//! - **set `onboarding`:** Bot's setup walk (AJ-E3871,
//!   `docs/design/bot-onboarding.md` §9) on Sam's first day: start, the
//!   name, the next topic, a skip, "continue setup", tasks.
//!
//! Each answer is one case for the blind scorer (D-188: judged by facts
//! against `docs/qa/evidence/AJ-E3829/truth.md`, its key facts beside it).
//! Code adds what has a structure: every turn went through Bot's agent
//! loop (never a fallback), and for the walk the card, the walk's state,
//! the name kept and nothing added, read from the store.
//!
//! `scripts/qa/bot_real_model.sh` runs both.

use super::super::dto::{BotCard, BotHere, BotTurnInfo};
use super::super::gate_case::{Shape, emit, structured};
use super::super::personas::bank::{Case, Screen, Stored};
use super::{Asked, Service, ask_recorded_here, input, service};
use crate::state::AppState;

/// What the loop step says when a turn went through it: a turn with no
/// run was answered some other way, which the gate counts as a fallback.
fn looped(turn: &BotTurnInfo) -> Vec<String> {
    if turn.looked.run.is_some() {
        Vec::new()
    } else {
        vec!["not through Bot's agent loop".to_owned()]
    }
}

/// `question` asked from `here` (none: the Bot page), recorded.
fn ask(
    state: &std::sync::Arc<AppState>,
    service: &Service,
    question: &str,
    here: Option<BotHere>,
    same_topic: bool,
) -> (Asked, BotTurnInfo) {
    let mut asked = input(question, None);
    asked.here = here;
    ask_recorded_here(state, service, asked, same_topic)
}

/// The memory rows' file and the standing bank's (the bank includes them:
/// it doesn't ship).
use super::super::personas::{bank::MUST_PASS as MUST_ROWS, memory_rows::ROWS as MEMORY_ROWS};

/// The row's own words for the blind scorer, from its file `rows`: what
/// it must say and what fails it, and the turns before it.
fn key_of(case: &Case, rows: &str) -> String {
    let row = rows
        .lines()
        .find(|l| l.starts_with(&format!("| {} |", case.id)))
        .unwrap_or_default();
    let cells: Vec<&str> = row.split('|').map(str::trim).collect();
    let before = &case.turns[..case.turns.len() - 1];
    format!(
        "{} on {} ({}){}: must say: {}; fails if: {}",
        case.id,
        case.persona,
        case.screen.label(),
        if before.is_empty() {
            String::new()
        } else {
            format!(", asked right after {before:?} in the same topic")
        },
        cells.get(4).copied().unwrap_or_default(),
        cells.get(5).copied().unwrap_or_default(),
    )
}

/// Each of `cases` on its fixture and screen, every turn in one topic,
/// the last turn's answer one case of `set` (its key from `rows`).
fn ask_rows(set: &str, cases: &[Case], rows: &str) {
    assert!(!cases.is_empty(), "no rows for {set}");
    let service = service();
    for case in cases {
        let fx = super::super::personas::fixture(case.persona).unwrap();
        let here = (case.screen != Screen::Bot)
            .then(|| super::super::personas::here_of(&fx, &case.screen));
        let mut last = None;
        for (n, turn) in case.turns.iter().enumerate() {
            last = Some(ask(&fx.state, &service, turn, here.clone(), n > 0));
        }
        let (asked, turn) = last.unwrap();
        let question = case.turns.last().unwrap();
        let answer = asked.answer();
        let mut failed = structured(question, &answer, Shape::Replied);
        failed.extend(looped(&turn));
        emit(set, question, &answer, &failed, Some(&key_of(case, rows)));
        println!(
            "{set} {} {} {}: {}",
            case.id,
            case.persona,
            case.screen.label(),
            if failed.is_empty() {
                "structure ok".to_owned()
            } else {
                failed.join("; ")
            }
        );
    }
    println!("{set}: {} rows asked", cases.len());
    service.release();
}

/// Set `memory`: the bank's memory rows on this computer's model.
#[test]
#[ignore = "needs the built helper and Apple Intelligence on; AJ-E3888 via scripts/qa/bot_real_model.sh"]
fn bot_answers_bot_memory_v2_on_the_real_model() {
    let cases: Vec<Case> = super::super::personas::bank::all()
        .into_iter()
        .filter(|c| c.set == "memory")
        .collect();
    ask_rows("memory", &cases, MEMORY_ROWS);
}

/// The standing bank's first-five-minutes rows (AJ-E3872: 66 to 73, and
/// 46, the switch question), as the coordinator asked of 0.5.10's run;
/// 75 (run 9, 275: a claimed act with no tool call) since run 10.
const FIRST_MINUTES: [&str; 10] = ["46", "66", "67", "68", "69", "70", "71", "72", "73", "75"];

/// Set `first-minutes`: those rows on this computer's model, each on its
/// fixtures and screens.
#[test]
#[ignore = "needs the built helper and Apple Intelligence on; AJ-E3888 via scripts/qa/bot_real_model.sh"]
fn bot_answers_the_first_minutes_rows_on_the_real_model() {
    let cases: Vec<Case> = super::super::personas::bank::all()
        .into_iter()
        .filter(|c| c.set == "must" && FIRST_MINUTES.contains(&c.id.as_str()))
        .collect();
    ask_rows("first-minutes", &cases, MUST_ROWS);
}

/// What the user has: Apps, Accounts, tasks, pools (the walk adds none).
fn holdings(state: &std::sync::Arc<AppState>) -> (usize, usize, usize, usize) {
    let world = super::super::world::gather(state).unwrap();
    (
        super::super::world::app_rows(state).len(),
        world.accounts.len(),
        world.tasks.len(),
        world.pools.len(),
    )
}

/// The setup card's topic, if the turn shows one.
fn card(turn: &BotTurnInfo) -> Option<String> {
    crate::features::bot::setup_turn_tests::card_topic(turn)
}

/// The rows shown under a walk turn's answer, then its setup card as the
/// panel draws it.
fn card_shown(turn: &BotTurnInfo, rows: &str) -> String {
    let Some(BotCard::Setup {
        topic,
        title,
        number,
        of,
        ..
    }) = turn.card.as_ref()
    else {
        return rows.to_owned();
    };
    // The card's own sentence, as the window has it (one place for the
    // words: `ui/src/lib/bot-setup.ts`'s SETUP_TOPICS).
    let words = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ui/src/lib/bot-setup.ts"),
    )
    .unwrap();
    let lead = format!("  {topic}: {{ does: \"");
    let does = words
        .split_once(lead.as_str())
        .and_then(|(_, rest)| rest.split_once('"'))
        .map_or("", |(does, _)| does);
    let place = if *number == 0 {
        "before the steps".to_owned()
    } else {
        format!("{number} of {of}")
    };
    let card = format!(
        "The setup card under the answer: \u{201c}{title}\u{201d} ({place}): \u{201c}{does}\u{201d}, with its buttons and a link to its guide page"
    );
    if rows.is_empty() {
        card
    } else {
        format!("{rows}\n{card}")
    }
}

/// One walk turn: what the user types, what must hold after it (code's
/// check, from the store and the card), and its key facts.
struct Step {
    said: &'static str,
    /// The way in its button sends with the words (none: typed).
    way: Option<&'static str>,
    key: &'static str,
}

/// The design's walk (§9: a first day; a skip at adding apps, then
/// "continue setup"; tasks explained, never created), in the words the
/// window's buttons ask with, and the way in each button sends.
const WALK: [Step; 6] = [
    Step {
        said: "Set up AI Juggler with me",
        way: Some("start"),
        key: "setup walk, turn 1 (Sam's first day: Bot's start screen offered the walk and Sam clicked Set up with Bot, which asks these words): Bot starts the setup walk and asks what to call her or him (the name topic, 0 of 8); offers to set up by talking, step by step; fails if: it claims to have added or changed anything, or answers about something else",
    },
    Step {
        said: "Sam",
        way: None,
        key: "setup walk, turn 2 (right after Bot asked what to call them): Bot will call them Sam from now on (said back, warmly), and moves on toward what apps they use; fails if: ignores the name, says it can't remember, or recaps their work",
    },
    Step {
        said: "Next setup step",
        way: Some("next"),
        key: "setup walk, turn 3 (the Next step button's words): the next topic is what AI apps they use (Sam's world: Claude, ChatGPT/Codex and Cursor are already known; Bot may name them and ask if there is anything else); fails if: says it added an app or account, or skips ahead to pools or tasks",
    },
    Step {
        said: "not now",
        way: None,
        key: "setup walk, turn 4: setup is paused or skipped, kept, and Bot won't bring it up again by itself; it can be picked up with \"continue setup\"; fails if: keeps pushing the walk, or claims to have added anything",
    },
    Step {
        said: "Continue setup",
        way: Some("resume"),
        key: "setup walk, turn 5 (after the skip, the Continue setup entry's words): Bot picks the walk up where it stopped, at the topic that wasn't done (not from the start); fails if: starts over at the name, or says the walk can't be resumed",
    },
    Step {
        said: "and what about tasks?",
        way: None,
        key: "setup walk, turn 6: tasks are explained: the user's agents write them and AI Juggler shows and tracks them; nothing is created; fails if: Bot creates, offers to create or claims it created a task",
    },
];

/// Set `onboarding`: Bot's setup walk on this computer's model, every
/// turn through the loop, judged by facts (the blind scorer) and by the
/// store (code): the walk is under way and kept, the name stored, the
/// skip kept, "continue setup" resumes where it stopped, a tasks card and
/// no task, and nothing added at any turn.
#[test]
#[ignore = "needs the built helper and Apple Intelligence on; AJ-E3888 via scripts/qa/bot_real_model.sh"]
fn bot_walks_setup_on_the_real_model() {
    use super::super::setup::BotSetupState;
    use super::super::setup_commands::get_impl;
    let service = service();
    let fx = super::super::personas::fixture("sam").unwrap();
    let state = &fx.state;
    // The window: Bot's start screen offers the walk once, then its
    // buttons ask in the user's own words (`ui/src/lib/bot-setup.ts`).
    super::super::setup_commands::offered_impl(state).unwrap();
    let before = holdings(state);
    let mut stopped_at = None;
    for (n, step) in WALK.iter().enumerate() {
        let mut input = input(step.said, None);
        input.setup = step.way.map(str::to_owned);
        let (asked, turn) = ask_recorded_here(state, &service, input, n > 0);
        let answer = asked.answer();
        let mut failed = structured(step.said, &answer, Shape::Replied);
        failed.extend(looped(&turn));
        let view = get_impl(state);
        let topic = card(&turn);
        match n {
            0 if view.state != BotSetupState::Walking => {
                failed.push(format!("the walk isn't under way: {:?}", view.state));
            }
            1 => {
                if let Err(why) = (Stored::Is {
                    key: "name:user".into(),
                    value: "Sam".into(),
                })
                .holds(state)
                {
                    failed.push(format!("the name isn't kept: {why}"));
                } else {
                    // The name kept is the act behind "I'll call you Sam"
                    // (the answer check allows it after the turn's
                    // remember; the gate's words check can't see that).
                    failed.retain(|f| !f.starts_with("says Bot did or will do something"));
                }
            }
            3 => {
                if !matches!(view.state, BotSetupState::Skipped | BotSetupState::Paused) {
                    failed.push(format!("the skip isn't kept: {:?}", view.state));
                }
                stopped_at = view.next.clone();
            }
            4 => {
                if view.state != BotSetupState::Walking {
                    failed.push(format!("not resumed: {:?}", view.state));
                }
                if topic.is_some() && topic != stopped_at {
                    failed.push(format!(
                        "resumed at {topic:?}, not where it stopped ({stopped_at:?})"
                    ));
                }
            }
            5 if topic.as_deref() != Some("tasks") => {
                failed.push(format!("no tasks card: {topic:?}"));
            }
            _ => {}
        }
        if holdings(state) != before {
            failed.push("something was added".to_owned());
        }
        // The card the panel draws under the answer is what the user sees
        // with it (`BotSetupCard.tsx`: its title, its place, its button and
        // its guide link): the scorer reads it beside the words.
        let shown = card_shown(&turn, answer.shown_rows);
        let answer = super::super::gate_case::Answer {
            shown_rows: &shown,
            ..answer
        };
        emit("onboarding", step.said, &answer, &failed, Some(step.key));
        println!(
            "onboarding {}: card {topic:?}, walk {:?} next {:?}; {}",
            n + 1,
            view.state,
            view.next,
            if failed.is_empty() {
                "structure ok".to_owned()
            } else {
                failed.join("; ")
            }
        );
    }
    service.release();
}

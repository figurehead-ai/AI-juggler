//! Bot v3 §3.6 (0.5.11, item 7): after two refused drafts, a turn about
//! the user ends on what the request held of them, linked under the
//! neutral lead line: the habits Bot noticed first, then this week's
//! projects, each in the request's order, by the node keys their lines
//! carry; a sum or a thanks ends on the one fixed line, however much the
//! request held.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]

use std::sync::Arc;

use super::super::budget::RunKind;
use super::super::{Goal, NoSink, Outcome, RunCx, RunEnd, run};
use crate::features::ai::engine::Embedding;
use crate::features::ai::tools::ToolError;
use crate::features::ai::tools::reads::{FeedAsk, FeedWindow, PoolBrief, Reads};
use crate::features::ai::tools::registry::register_all;
use crate::features::bot::dto::{BotLang, BotRowInfo, BotRowKind};
use crate::features::bot::environment::{ClockEnv, MachineStatus};
use crate::features::bot::fake::{Fake, ScriptStep};
use crate::features::bot::keyed::Keyed;
use crate::features::bot::tools::tests::{Fixture, NOW, stop};
use crate::features::bot::world::{World, empty_row};
use crate::features::feed::dto::FeedItemInfo;

const ABOUT_ME: &str = "What's your picture of me?";
const SUM: &str = "3+5";
const THANKS: &str = "thx";
const NEEDS: &str = "What needs me?";

/// What the user told Bot, as its memory's key.
const TOLD: &str = "memory:told-short-answers";

/// A fake embedding: the about-me turn beside the user lines, the sum and
/// the thanks beside the aside lines, the work and app lines apart.
fn user_or_aside(text: &str) -> Embedding {
    use super::super::sense::{APP, ASIDE, USER, WORK};
    let mut v = vec![0.0_f32; 64];
    let at = if text == ABOUT_ME
        || USER.lines.contains(&text)
        || text == super::super::sense::USER_SECTION.label
    {
        0
    } else if [SUM, THANKS].contains(&text) || ASIDE.lines.contains(&text) {
        1
    } else if WORK.lines.contains(&text) {
        2
    } else if APP.lines.contains(&text) {
        3
    } else {
        4 + text.bytes().map(usize::from).sum::<usize>() % 60
    };
    if let Some(x) = v.get_mut(at) {
        *x = 1.0;
    }
    Embedding {
        sentence: v,
        words: None,
    }
}

/// Six habits Bot noticed, with their Pattern keys, on the card, and this
/// week's two projects, with their nodes; the rows each key opens.
struct Knows {
    base: Fixture,
    card: Vec<Keyed>,
    rows: Vec<BotRowInfo>,
    asked: std::sync::Mutex<Vec<Vec<String>>>,
}

fn habit(n: usize) -> String {
    format!("pattern:action_observed:user:me:observed:project:p{n}:-:opened")
}

fn project(id: &str) -> String {
    format!("project:{id}")
}

impl Knows {
    fn new() -> Self {
        let mut card: Vec<Keyed> = vec![
            Keyed::new(
                "- You told Bot: \u{201c}I like short answers\u{201d} (2 days ago).",
                vec![TOLD.to_owned()],
            ),
            "- Running now: 1 session: \u{201c}api\u{201d}.".into(),
            Keyed::new(
                "- The projects you worked in most this week: project \u{201c}web\u{201d} (7 sessions) and project \u{201c}api\u{201d} (6 sessions).",
                vec![project("web"), project("api")],
            ),
            "- You have 2 accounts: 2 Claude.".into(),
        ];
        let mut rows = vec![
            BotRowInfo {
                memory_key: Some(TOLD.to_owned()),
                ..empty_row(
                    BotRowKind::Memory,
                    TOLD.to_owned(),
                    "You like short answers".to_owned(),
                )
            },
            empty_row(BotRowKind::Project, "web".into(), "web".into()),
            empty_row(BotRowKind::Project, "api".into(), "api".into()),
        ];
        for n in 1..=6 {
            card.push(Keyed::new(
                format!("- Your own acts, as Bot noticed them: You opened project \u{201c}p{n}\u{201d} {n} times."),
                vec![habit(n)],
            ));
            rows.push(BotRowInfo {
                memory_key: Some(habit(n)),
                noticed: true,
                ..empty_row(
                    BotRowKind::Memory,
                    habit(n),
                    format!("You opened project \u{201c}p{n}\u{201d} {n} times"),
                )
            });
        }
        Self {
            base: Fixture::new(),
            card,
            rows,
            asked: std::sync::Mutex::new(Vec::new()),
        }
    }
}

impl Reads for Knows {
    fn world(&self) -> Result<Arc<World>, ToolError> {
        self.base.world()
    }

    fn feed_item(&self, id: &str) -> Result<Option<FeedItemInfo>, ToolError> {
        self.base.feed_item(id)
    }

    fn feed_window(&self, ask: &FeedAsk) -> Result<FeedWindow, ToolError> {
        self.base.feed_window(ask)
    }

    fn pools(&self) -> Result<Vec<PoolBrief>, ToolError> {
        self.base.pools()
    }

    fn clock(&self) -> ClockEnv {
        self.base.clock()
    }

    fn machine(&self) -> MachineStatus {
        self.base.machine()
    }

    fn user_card(&self, _on_device: bool) -> Vec<Keyed> {
        self.card.clone()
    }

    fn node_rows(&self, nodes: &[String]) -> Vec<BotRowInfo> {
        self.asked.lock().unwrap().push(nodes.to_vec());
        nodes
            .iter()
            .filter_map(|key| {
                self.rows
                    .iter()
                    .find(|row| row.memory_key.as_deref() == Some(key) || project(&row.id) == *key)
                    .cloned()
            })
            .collect()
    }
}

/// Two drafts each refused for an act Bot never did.
fn refused_twice() -> Fake {
    Fake::steps(vec![
        ScriptStep::Text("I stopped \u{201c}api\u{201d} for you.".to_owned()),
        ScriptStep::Text("I stopped \u{201c}api\u{201d} for you.".to_owned()),
    ])
    .with_embedder(Box::new(user_or_aside))
}

fn ask(reads: &Knows, question: &str) -> RunEnd {
    let registry = register_all().unwrap();
    let stop = stop();
    let cx = RunCx {
        reads,
        registry: &registry,
        kind: RunKind::Turn,
        lane: None,
        on_device: true,
        last_messages: true,
        now_ms: NOW,
        stop: &stop,
        user_words: &[],
        drafts: true,
        budget: None,
    };
    let goal = Goal {
        question: question.to_owned(),
        lang: BotLang::En,
        ..Goal::default()
    };
    run(&cx, &goal, &refused_twice(), &mut NoSink)
}

/// The last resort of a turn about the user: the lead line over the
/// habits the card named (the first five, in its order), then this
/// week's projects (in its order); never a sentence of code's about
/// them, and the request said the card's text only.
#[test]
fn the_last_resort_links_what_the_request_held_of_the_user_in_its_order() {
    let reads = Knows::new();
    let end = ask(&reads, ABOUT_ME);
    let Outcome::Answered(checked) = &end.outcome else {
        panic!("{:?}", end.outcome)
    };
    let said: Vec<&str> = checked.parts.iter().map(|p| p.text.as_str()).collect();
    assert_eq!(said, [super::super::resort::lead(BotLang::En)]);
    let linked: Vec<(BotRowKind, &str)> = checked
        .rows
        .iter()
        .map(|row| (row.kind, row.id.as_str()))
        .collect();
    let habits: Vec<String> = (1..=5).map(habit).collect();
    let mut want: Vec<(BotRowKind, &str)> = vec![(BotRowKind::Memory, TOLD)];
    want.extend(habits.iter().map(|key| (BotRowKind::Memory, key.as_str())));
    want.extend([(BotRowKind::Project, "web"), (BotRowKind::Project, "api")]);
    assert_eq!(
        linked, want,
        "what was told, then the habits, then the projects, each in order"
    );
    // Short: the screen shows the first five rows, the rest behind "Show
    // all"; never more than the last resort's most.
    assert!(
        checked.rows.len() <= super::FOUND_MAX,
        "{}",
        checked.rows.len()
    );
    assert!(
        !checked.rows.iter().any(|r| r.id == habit(6)),
        "the sixth habit is past the habits' most"
    );
    // Each habit row says something by itself and opens on Bot's memory.
    for row in checked
        .rows
        .iter()
        .filter(|r| r.kind == BotRowKind::Memory && r.id != TOLD)
    {
        assert!(row.title.contains("times"), "{}", row.title);
        assert_eq!(row.memory_key.as_deref(), Some(row.id.as_str()));
        assert!(row.noticed);
    }
    assert_eq!(
        end.steps.last().map(|s| s.outcome.as_str()),
        Some("answer_known")
    );
}

/// Point 4: a sum or a thanks bears on nothing the request held, however
/// much the card names: no list, the one fixed line, and no node read.
#[test]
fn small_talk_and_a_sum_end_with_no_list() {
    for question in [SUM, THANKS] {
        let reads = Knows::new();
        let end = ask(&reads, question);
        let Outcome::Answered(checked) = &end.outcome else {
            panic!("{question}: {:?}", end.outcome)
        };
        assert!(checked.rows.is_empty(), "{question}: {:?}", checked.rows);
        let said: Vec<&str> = checked.parts.iter().map(|p| p.text.as_str()).collect();
        assert_eq!(
            said,
            [super::super::resort::unanswered(BotLang::En)],
            "{question}"
        );
        assert!(
            reads.asked.lock().unwrap().is_empty(),
            "{question}: no node read"
        );
    }
}

/// Step 1 first: what the question's own seeds found (what needs the
/// user, seeded whole) is linked, never the user's records, whatever the
/// request held of them.
#[test]
fn what_the_questions_own_seeds_found_comes_first() {
    let reads = Knows::new();
    let end = ask(&reads, NEEDS);
    let Outcome::Answered(checked) = &end.outcome else {
        panic!("{:?}", end.outcome)
    };
    assert!(!checked.rows.is_empty(), "{:?}", end.steps);
    assert!(
        checked.rows.iter().all(|r| r.kind != BotRowKind::Memory),
        "{:?}",
        checked.rows
    );
    assert!(reads.asked.lock().unwrap().is_empty(), "no user node read");
    assert_eq!(
        end.steps.last().map(|s| s.outcome.as_str()),
        Some("answer_found")
    );
}

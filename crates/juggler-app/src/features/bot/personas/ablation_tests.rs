//! 0.5.10 (AJ-E3886, Bot memory v2 §13's gate): the world model's smart
//! context with and without each of its pieces, on the persona bank's
//! fixtures, judged by facts: does the context Bot reasons over carry the
//! fact the answer needs? No model: the context is what the pipeline
//! owns (`weak-model-fix-is-our-pipeline`).
//!
//! Each piece is proven live by the probes it alone carries: the keyword
//! and phrase index over the graph (a name said by one of its words),
//! the declared links (an Account's sessions, a pool's members), the
//! topic's earlier turns (a follow-up to a question several turns back),
//! and the reasoning questions (asked of the records the question named,
//! on every engine); and (AJ-E3888, Bot memory v2 §11) the Patterns that
//! count what happened (an Account's limit hits) and the States that hold
//! what is so (a project's usual Account, said by the user). With every
//! piece on, every probe holds, on this computer's engine too.
//!
//! `--no-capture` prints the table (the evidence's).

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use crate::features::ai::tools::reads::{Reads as _, SmartAsk};
use crate::features::ai::world::ablation::{Piece, set_off};
use crate::features::bot::dto::BotRowKind;
use crate::features::bot::tools::app_reads::AppReads;

/// One probe: the question, the piece that alone carries its fact, and
/// the fact: any of these words in a line (a record's own line where the
/// words name it: `session “…”`, never a passing mention in another
/// record's line).
struct Probe {
    id: &'static str,
    question: &'static str,
    piece: Piece,
    /// Any one of them carries the fact.
    facts: &'static [&'static str],
}

/// Devon's (`docs/qa/bot-personas/devon.md`): Team A, Team B and ChatGPT
/// Business; Release 3.2's four sessions and six tasks.
const PROBES: &[Probe] = &[
    Probe {
        id: "L1",
        question: "what is running on Team B?",
        piece: Piece::Links,
        facts: &["session “retry-backoff”", "session “tf-cleanup”"],
    },
    Probe {
        id: "L2",
        question: "who is working in Release 3.2?",
        piece: Piece::Links,
        facts: &[
            "session “login-flow”",
            "session “rate-limit-mw”",
            "session “dark-mode-tokens”",
            "session “e2e-flake”",
        ],
    },
    Probe {
        id: "I1",
        question: "how are the tokens coming along?",
        piece: Piece::Index,
        facts: &["session “dark-mode-tokens”"],
    },
    Probe {
        id: "I2",
        question: "is anything holding up the refresh work?",
        piece: Piece::Index,
        facts: &["session refresh"],
    },
    Probe {
        id: "I3",
        question: "what's left before the release?",
        piece: Piece::Index,
        facts: &["Release 3.2"],
    },
    Probe {
        id: "T1",
        question: "and the one I asked you to keep an eye on?",
        piece: Piece::Topic,
        facts: &["retry-backoff"],
    },
    Probe {
        id: "Q1",
        question: "is login-flow still waiting on me?",
        piece: Piece::Questions,
        facts: &["login-flow"],
    },
    Probe {
        id: "Q2",
        question: "can Team A take on e2e-flake again?",
        piece: Piece::Questions,
        facts: &["Team A", "e2e-flake"],
    },
    Probe {
        id: "P1",
        question: "has Team A hit its limit lately?",
        piece: Piece::Patterns,
        facts: &["\u{201c}Team A\u{201d} hit its usage limit"],
    },
    Probe {
        id: "S1",
        question: "which account does billing-svc usually run on?",
        piece: Piece::States,
        facts: &["usually runs on Account \u{201c}Team B\u{201d}"],
    },
];

const PIECES: [Piece; 6] = [
    Piece::Index,
    Piece::Links,
    Piece::Topic,
    Piece::Questions,
    Piece::Patterns,
    Piece::States,
];

/// Devon's fixture with `off` left out (set before it is built: the
/// sync writes the index and the links), synced, and a conversation
/// whose first turn asked about retry-backoff, three turns back. Team A
/// hit its limit 3 times on 2 days (counted by an upkeep pass), and
/// Devon said billing-svc usually runs on Team B.
fn devon(off: &[Piece]) -> (super::Fixture, String, Vec<(String, String)>) {
    set_off(off);
    let fx = super::fixture("devon").unwrap();
    let world = crate::features::bot::world::gather(&fx.state).unwrap();
    while crate::features::ai::world::maintain::sync_entities(&fx.state, &world, &|| false) > 0 {}
    for ago in [
        2 * super::DAY,
        2 * super::DAY - super::HOUR,
        5 * super::HOUR,
    ] {
        super::maintainer::limit_hit(&fx.state, "devon-team-a", fx.now - ago);
    }
    crate::features::ai::world::maintain::pass_over(&fx.state, &|| false, &|| Some(world.clone()));
    let team_b = world.accounts.iter().find(|a| a.title == "Team B").unwrap();
    let billing = world
        .projects
        .iter()
        .find(|p| p.name == "billing-svc")
        .unwrap();
    super::maintainer::said_usual(&fx.state, &billing.id, &team_b.id, fx.now - super::DAY);
    let retry = fx.sessions["retry-backoff"].clone();
    let storage = fx.state.storage.lock().unwrap();
    let topic = storage
        .chat()
        .new_topic(fx.now - 30 * super::MIN)
        .unwrap()
        .id;
    let mut recent = Vec::new();
    for (n, (question, shown)) in [
        (
            "keep an eye on retry-backoff for me",
            "I'll watch retry-backoff.",
        ),
        ("what time is it in Lisbon", "It's 9:05 there."),
        ("thanks", "You're welcome."),
        ("ok", "Anything else?"),
    ]
    .into_iter()
    .enumerate()
    {
        let at = fx.now - (20 - i64::try_from(n).unwrap() * 5) * super::MIN;
        let turn = storage
            .chat()
            .append_in(
                &topic,
                &juggler_core::storage::memory::NewTurn {
                    at_ms: at,
                    question,
                    outcome: "rows",
                    shown: Some(shown),
                    cites: "[]",
                    entities: "{}",
                    has_agent_words: false,
                },
            )
            .unwrap();
        let about: Vec<(BotRowKind, String)> = if n == 0 {
            vec![(BotRowKind::Session, retry.clone())]
        } else {
            Vec::new()
        };
        fx.state
            .world
            .write(
                &fx.state,
                &storage,
                &crate::features::ai::world::link::turn_batch(&turn.id, &topic, &about, at),
                at,
            )
            .unwrap();
        if n >= 2 {
            recent.push((question.to_owned(), shown.to_owned()));
        }
    }
    drop(storage);
    (fx, topic, recent)
}

/// Whether the smart context for `probe` carries its fact: in a fact line
/// (a question's fact in a check).
fn carried(
    fx: &super::Fixture,
    topic: &str,
    recent: &[(String, String)],
    probe: &Probe,
    on_device: bool,
) -> bool {
    let reads = AppReads::new(&fx.state, fx.now).in_topic(Some(topic), recent);
    let lines = reads
        .smart_context(&SmartAsk::of(probe.question, on_device, None))
        .unwrap();
    let checks = crate::features::ai::world::questions::asked_questions(&lines);
    let facts: Vec<&String> = lines
        .iter()
        .filter(|l| !l.starts_with("Check for yourself"))
        .collect();
    probe.facts.iter().any(|fact| {
        if probe.piece == Piece::Questions {
            checks.iter().any(|q| q.contains(fact))
        } else {
            facts.iter().any(|l| l.contains(fact))
        }
    })
}

#[test]
fn each_piece_of_smart_context_carries_facts_the_others_dont() {
    let configs: Vec<(&str, Vec<Piece>)> = std::iter::once(("all on", Vec::new()))
        .chain(PIECES.iter().map(|p| {
            (
                match p {
                    Piece::Index => "index off",
                    Piece::Links => "links off",
                    Piece::Topic => "topic off",
                    Piece::Questions => "questions off",
                    Piece::Patterns => "patterns off",
                    Piece::States => "states off",
                },
                vec![*p],
            )
        }))
        .chain(std::iter::once(("every piece off", PIECES.to_vec())))
        .collect();
    let mut table =
        String::from("| Config | Engine | Carried | Probes missed |\n|---|---|---|---|\n");
    // (config, on_device) → the probes carried.
    let mut results: Vec<(&str, Vec<Piece>, bool, Vec<&'static str>)> = Vec::new();
    for (name, off) in &configs {
        let (fx, topic, recent) = devon(off);
        for on_device in [false, true] {
            let held: Vec<&'static str> = PROBES
                .iter()
                .filter(|p| carried(&fx, &topic, &recent, p, on_device))
                .map(|p| p.id)
                .collect();
            let missed: Vec<&str> = PROBES
                .iter()
                .map(|p| p.id)
                .filter(|id| !held.contains(id))
                .collect();
            table.push_str(&format!(
                "| {name} | {} | {}/{} | {} |\n",
                if on_device { "this computer" } else { "other" },
                held.len(),
                PROBES.len(),
                if missed.is_empty() {
                    "none".to_owned()
                } else {
                    missed.join(", ")
                },
            ));
            results.push((name, off.clone(), on_device, held));
        }
        set_off(&[]);
    }
    println!("{table}");
    for (name, off, on_device, held) in &results {
        if off.is_empty() {
            // Every probe holds with every piece on, on either engine.
            assert_eq!(held.len(), PROBES.len(), "{name} ({on_device}):\n{table}");
            continue;
        }
        // Each piece left out loses facts only it carries (its own probes),
        // and never adds one.
        let own: Vec<&str> = PROBES
            .iter()
            .filter(|p| off.contains(&p.piece))
            .map(|p| p.id)
            .collect();
        assert!(
            own.iter().any(|id| !held.contains(id)),
            "{name} ({on_device}) lost none of its own:\n{table}"
        );
    }
}

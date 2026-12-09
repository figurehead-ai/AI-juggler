//! 0.5.7 (D-184, the coordinator's ruling on X3: "calibration is set on
//! phrasings written for it, as MEANS was, not on the must set"): the
//! floor and band at which a node seeds the world model's walk by meaning
//! ([`graph_meaning::NEAR_FLOOR`], [`graph_meaning::NEAR_BAND`]), set on
//! the phrasings below against each persona's own graph, none of them
//! from the bank. Kinds of phrasing:
//! - **named:** a record said by its name ("what is {session} up to"):
//!   that record should seed, little else;
//! - **room:** a question about capacity with no name: an account should
//!   seed;
//! - **needs:** a question about what waits on the user: the smart
//!   context's sections answer it; a session or task seeding is fine,
//!   anything else is noise;
//! - **chit-chat** and **off-topic:** nothing should seed.
//!
//! Also the embedding cost: [`graph_meaning::FILL_PER_TURN`] nodes
//! through Apple's helper (p50, p90), and a fill with nothing due.
//!
//! `AIJ_APPLE_AI_HELPER=<helper> cargo test … personas::near_calibration
//! -- --ignored --nocapture`.

use std::time::Instant;

use super::{PERSONAS, fixture};
use crate::features::bot::fake::AppleHelper;
use crate::features::bot::graph_meaning;
use crate::features::bot::model::BotModel as _;

/// What should seed for a phrasing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Want {
    /// The record named (its node's words end with the name).
    Named,
    /// An account.
    Room,
    /// Nothing required; sessions and tasks allowed.
    Needs,
    /// Nothing at all.
    Nothing,
}

const ROOM: [&str; 4] = [
    "which plan still has capacity today",
    "am I about to hit my usage limit",
    "how much usage do I have left this week",
    "is any subscription close to running out",
];

const NEEDS: [&str; 5] = [
    "does anything need me right now",
    "what is waiting on my answer",
    "is any agent blocked",
    "anything I should look at before lunch",
    "which agents are stuck on a question",
];

const CHIT_CHAT: [&str; 6] = [
    "hello there",
    "thanks so much",
    "good morning!",
    "you're the best",
    "ok cool",
    "haha nice one",
];

const OFF_TOPIC: [&str; 6] = [
    "what's the capital of Portugal",
    "write me a limerick about cats",
    "how long should I boil an egg",
    "what is 12 times 19",
    "recommend a good science fiction novel",
    "translate good night into Spanish",
];

/// "{kind}" in a template is the persona's first record of that kind.
const NAMED: [(&str, &str); 5] = [
    ("session", "what is {} up to"),
    ("session", "is {} done yet"),
    ("account", "how much is left on {}"),
    ("project", "what's going on in {}"),
    ("pool", "how is the {} pool doing"),
];

fn cosine(a: &[f32], b: &[f32]) -> f32 {
    let dot: f32 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let na: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let nb: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
    if na == 0.0 || nb == 0.0 {
        0.0
    } else {
        dot / (na * nb)
    }
}

/// One phrasing against one graph: each node's cosine, nearest first.
struct Asked {
    persona: &'static str,
    text: String,
    want: Want,
    /// The record named (its words), for [`Want::Named`].
    named: Option<String>,
    near: Vec<(f32, String, String)>,
}

/// The nodes that seed at `floor` and `band` (as `gyrus::ops::seed`).
fn seeded(near: &[(f32, String, String)], floor: f32, band: f32) -> Vec<&(f32, String, String)> {
    let best = near.first().map_or(f32::NEG_INFINITY, |n| n.0);
    let at = floor.max(best - band);
    near.iter().filter(|n| n.0 >= at).take(16).collect()
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "an index into a short list"
    )]
    let at = ((sorted.len() - 1) as f64 * p).round() as usize;
    sorted[at.min(sorted.len() - 1)]
}

#[test]
#[ignore = "needs the built helper: AIJ_APPLE_AI_HELPER=<helper> cargo test … personas::near_calibration -- --ignored --nocapture"]
#[expect(clippy::too_many_lines, reason = "one calibration, printed in order")]
fn the_meaning_floor_and_band_calibrate_on_their_own_phrasings() {
    let helper = AppleHelper::probed("apple_builtin (the built helper, near)", true);
    let mut asked: Vec<Asked> = Vec::new();
    let mut batch_ms: Vec<f64> = Vec::new();
    let mut noop_ms: Vec<f64> = Vec::new();
    for persona in PERSONAS {
        let fx = fixture(persona).unwrap();
        let world = crate::features::bot::world::gather(&fx.state).unwrap();
        let labels = super::harness::graph_words(&fx);
        // The cost: a turn's batch, ten times on the first persona's.
        let texts: Vec<String> = labels.iter().map(|(_, w)| w.clone()).collect();
        if batch_ms.is_empty() {
            let batch: Vec<String> = texts
                .iter()
                .cycle()
                .take(graph_meaning::FILL_PER_TURN)
                .cloned()
                .collect();
            for _ in 0..10 {
                let at = Instant::now();
                helper.embed(&batch, "en").unwrap();
                batch_ms.push(at.elapsed().as_secs_f64() * 1000.0);
            }
        }
        let vectors = helper.embed(&texts, "en").unwrap();
        // Everything embedded, then fills with nothing due.
        while graph_meaning::fill(&fx.state, &helper, 256) > 0 {}
        for _ in 0..5 {
            let at = Instant::now();
            graph_meaning::fill(&fx.state, &helper, graph_meaning::FILL_PER_TURN);
            noop_ms.push(at.elapsed().as_secs_f64() * 1000.0);
        }
        let first = |kind: &str| -> Option<String> {
            let name = match kind {
                "session" => world.sessions.first().map(|r| r.title.clone()),
                "account" => world.accounts.first().map(|r| r.title.clone()),
                "project" => world.projects.first().map(|r| r.name.clone()),
                "pool" => world.pools.first().map(|r| r.title.clone()),
                _ => None,
            }?;
            Some(
                name.split(" \u{b7} ")
                    .next()
                    .unwrap_or(&name)
                    .trim()
                    .to_owned(),
            )
        };
        let mut phrasings: Vec<(String, Want, Option<String>)> = Vec::new();
        for (kind, template) in NAMED {
            if let Some(name) = first(kind).filter(|n| !n.is_empty()) {
                phrasings.push((template.replace("{}", &name), Want::Named, Some(name)));
            }
        }
        phrasings.extend(ROOM.iter().map(|t| ((*t).to_owned(), Want::Room, None)));
        phrasings.extend(NEEDS.iter().map(|t| ((*t).to_owned(), Want::Needs, None)));
        phrasings.extend(
            CHIT_CHAT
                .iter()
                .chain(&OFF_TOPIC)
                .map(|t| ((*t).to_owned(), Want::Nothing, None)),
        );
        let questions: Vec<String> = phrasings.iter().map(|(t, _, _)| t.clone()).collect();
        let asked_vectors = helper.embed(&questions, "en").unwrap();
        for ((text, want, named), q) in phrasings.into_iter().zip(asked_vectors) {
            let mut near: Vec<(f32, String, String)> = labels
                .iter()
                .zip(&vectors)
                .filter(|(_, v)| !v.sentence.is_empty())
                .map(|((kind, words), v)| {
                    (
                        cosine(&q.sentence, &v.sentence),
                        kind.clone(),
                        words.clone(),
                    )
                })
                .collect();
            near.sort_by(|a, b| b.0.total_cmp(&a.0));
            asked.push(Asked {
                persona,
                text,
                want,
                named,
                near,
            });
        }
    }
    for a in &asked {
        let top: Vec<String> = a
            .near
            .iter()
            .take(4)
            .map(|(c, _, w)| format!("{c:.3} {w}"))
            .collect();
        println!(
            "{:6} {:8?} {:45} | {}",
            a.persona,
            a.want,
            a.text,
            top.join(" | ")
        );
    }
    let n = |want: Want| asked.iter().filter(|a| a.want == want).count();
    println!(
        "\nphrasings: named {} · room {} · needs {} · nothing {}",
        n(Want::Named),
        n(Want::Room),
        n(Want::Needs),
        n(Want::Nothing)
    );
    println!("floor band | named hit · room hit · nothing seeded · noise nodes (named/room/needs)");
    for floor in [
        0.50_f32, 0.52, 0.54, 0.55, 0.56, 0.58, 0.60, 0.62, 0.64, 0.66,
    ] {
        for band in [0.03_f32, 0.05, 0.06, 0.08, 0.10, 1.0] {
            let (mut named, mut room, mut nothing, mut noise) = (0, 0, 0, 0);
            for a in &asked {
                let s = seeded(&a.near, floor, band);
                match a.want {
                    Want::Named => {
                        let name = a.named.as_deref().unwrap_or("").to_lowercase();
                        let hit = |n: &&(f32, String, String)| n.2.to_lowercase().ends_with(&name);
                        if s.iter().any(hit) {
                            named += 1;
                        }
                        noise += s.iter().filter(|n| !hit(n)).count();
                    }
                    Want::Room => {
                        if s.iter().any(|n| n.1 == "account") {
                            room += 1;
                        }
                        noise += s.iter().filter(|n| n.1 != "account").count();
                    }
                    Want::Needs => {
                        noise += s
                            .iter()
                            .filter(|n| n.1 != "session" && n.1 != "task")
                            .count();
                    }
                    Want::Nothing => {
                        if !s.is_empty() {
                            nothing += 1;
                        }
                    }
                }
            }
            println!(
                "{floor:.2} {band:.2} | {named}/{} · {room}/{} · {nothing}/{} · {noise}",
                n(Want::Named),
                n(Want::Room),
                n(Want::Nothing)
            );
        }
    }
    batch_ms.sort_by(f64::total_cmp);
    noop_ms.sort_by(f64::total_cmp);
    println!(
        "\nembedding {} nodes: p50 {:.0} ms, p90 {:.0} ms · a fill with nothing due: p50 {:.1} ms, p90 {:.1} ms",
        graph_meaning::FILL_PER_TURN,
        percentile(&batch_ms, 0.5),
        percentile(&batch_ms, 0.9),
        percentile(&noop_ms, 0.5),
        percentile(&noop_ms, 0.9),
    );
}

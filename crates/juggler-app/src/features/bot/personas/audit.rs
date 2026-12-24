//! 0.5.7 pipeline audit (the maintainer's direction, 2026-12-07: research
//! smart context, the world model, memory and the harness before calling
//! anything a model limit): for each bank case's turns, what each search
//! found on its own, with no model turn. One JSON line per turn:
//! - **sections:** every smart context section's words score
//!   ([`seed::relevance`]), its meaning margin and clause (Apple's
//!   embeddings), [`seed::MEANS`], and whether it ranked in from here;
//! - **world:** what the world model assembled for the question (each
//!   item's kind, name and why, and its lines);
//! - **smart context:** the lines the model is given before any read;
//! - **memories:** what the user stated that the question's words match.
//!
//! `AIJ_BANK_AUDIT=<file.jsonl>` with the bank's `AIJ_BANK_SET`,
//! `AIJ_BANK_PERSONA` and `AIJ_BANK_ITEMS`, and `AIJ_APPLE_AI_HELPER` for
//! the meanings (without it the words rank alone, said in each line).

use std::io::Write as _;

use super::harness::{here_of, picked};
use super::{FIXTURES, fixture};
use crate::features::ai::tools::reads::Reads as _;
use crate::features::bot::dto::BotLang;
use crate::features::bot::fake::AppleHelper;
use crate::features::bot::seed;
use crate::features::bot::tools::app_reads::AppReads;

#[test]
#[ignore = "an audit: AIJ_BANK_AUDIT=<file.jsonl> [AIJ_APPLE_AI_HELPER=<helper>] cargo test … personas::audit -- --ignored"]
fn the_bank_context_audit() {
    let path = std::env::var_os("AIJ_BANK_AUDIT").expect("AIJ_BANK_AUDIT=<file.jsonl>");
    let mut file = std::fs::File::create(&path).unwrap();
    let helper = std::env::var_os("AIJ_APPLE_AI_HELPER")
        .is_some()
        .then(|| AppleHelper::probed("apple_builtin (the built helper, audit)", true));
    let sections = seed::sections();
    let cases = picked();
    // 0.5.11: every fixture the bank asks on (the gate's too), never only
    // the five personas.
    for persona in FIXTURES {
        for case in cases.iter().filter(|c| c.persona == persona) {
            let fx = fixture(persona).unwrap();
            // The graph's labels embedded as a turn would (all of them
            // here), and kept to list each turn's nearest with cosines.
            let labels: Vec<String> = super::harness::graph_words(&fx)
                .into_iter()
                .map(|(_, words)| words)
                .collect();
            let label_vectors: Vec<(String, Vec<f32>)> = helper
                .as_ref()
                .and_then(|model| {
                    use crate::features::bot::model::BotModel as _;
                    let texts: Vec<String> = labels.clone();
                    model.embed(&texts, "en").ok().map(|e| {
                        texts
                            .into_iter()
                            .zip(e)
                            .map(|(t, e)| (t, e.sentence))
                            .filter(|(_, v)| !v.is_empty())
                            .collect()
                    })
                })
                .unwrap_or_default();
            if let Some(model) = helper.as_ref() {
                while crate::features::bot::graph_meaning::fill(&fx.state, model, 256) > 0 {}
            }
            let here = here_of(&fx, &case.screen);
            let reads = AppReads::new(&fx.state, fx.now);
            let world = reads.world().ok();
            let names = world
                .as_ref()
                .map(|w| crate::features::bot::ready::names_of(&w.accounts))
                .unwrap_or_default();
            for (n, question) in case.turns.iter().enumerate() {
                let meaning = helper.as_ref().and_then(|model| {
                    crate::features::bot::meaning::of(model, &sections, question, BotLang::En)
                });
                let at = seed::Here {
                    screen: Some(here.screen.as_str()),
                    filter: here.filter.as_deref(),
                    holds_selected: false,
                };
                let ranked: Vec<serde_json::Value> = sections
                    .iter()
                    .map(|section| {
                        let words = seed::relevance(section, question);
                        let margin = meaning.as_ref().and_then(|m| m.margin(section.key));
                        let own = if section.key == crate::features::bot::ready::ACCOUNTS.key {
                            names.as_slice()
                        } else {
                            &[]
                        };
                        let seeded =
                            seed::seeded_naming(section, question, at, meaning.as_ref(), own);
                        serde_json::json!({
                            "key": section.key,
                            "words": words.as_ref().map(|m| m.score),
                            "words_why": words.map(|m| m.why.said()),
                            "margin": margin.map(|(m, _)| m),
                            "clause": margin.map(|(_, c)| c.to_owned()),
                            "means": seed::MEANS,
                            "ranked": seeded.is_some(),
                            "why": seeded.map(|w| w.said()),
                        })
                    })
                    .collect();
                let screen_row = here.about.as_ref().map(|about| {
                    let issued = about.issued();
                    crate::features::bot::world::empty_row(
                        issued.kind.row_kind(),
                        issued.id,
                        issued.name,
                    )
                });
                let vector = meaning
                    .as_ref()
                    .and_then(crate::features::bot::meaning::Meaning::vector);
                let walk = |text: &str,
                            screen: Option<&crate::features::bot::dto::BotRowInfo>,
                            vector: Option<&[f32]>| {
                    world.as_ref().map(|w| {
                        crate::features::ai::world::assemble::assemble(
                            &fx.state,
                            &crate::features::ai::world::assemble::Ask {
                                question: text,
                                world: w,
                                rows: &[],
                                screen,
                                vector,
                                topic: None,
                                recent: &[],
                                observed: true,
                                facets: &[],
                                about_user: false,
                                room: 0,
                                skip: &[],
                            },
                        )
                    })
                };
                let names =
                    |c: Option<crate::features::ai::world::assemble::WorldContext>| -> Vec<String> {
                        c.map(|c| {
                            c.items
                                .iter()
                                .map(|i| format!("{} {} ({})", i.kind, i.name, i.why))
                                .collect()
                        })
                        .unwrap_or_default()
                    };
                let by_words = names(walk(question, None, None));
                let by_screen = names(walk("", screen_row.as_ref(), None));
                let by_meaning = names(walk("", None, vector));
                let nearest: Vec<(String, f32)> = vector
                    .map(|q| {
                        let norm =
                            |v: &[f32]| v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-9);
                        let qn = norm(q);
                        let mut all: Vec<(String, f32)> = label_vectors
                            .iter()
                            .filter(|(_, v)| v.len() == q.len())
                            .map(|(l, v)| {
                                let dot: f32 = v.iter().zip(q).map(|(a, b)| a * b).sum();
                                (l.clone(), dot / (norm(v) * qn))
                            })
                            .collect();
                        all.sort_by(|a, b| b.1.total_cmp(&a.1));
                        all.truncate(8);
                        all
                    })
                    .unwrap_or_default();
                let assembled = walk(question, screen_row.as_ref(), vector);
                let items: Vec<serde_json::Value> = assembled
                    .as_ref()
                    .map(|a: &crate::features::ai::world::assemble::WorldContext| {
                        a.items
                            .iter()
                            .map(|i| {
                                serde_json::json!({"kind": i.kind, "name": i.name, "why": i.why, "memory": i.memory})
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                let smart = reads
                    .smart_context(&crate::features::ai::tools::reads::SmartAsk {
                        screen: screen_row.as_ref(),
                        ..crate::features::ai::tools::reads::SmartAsk::of(
                            question,
                            true,
                            meaning.as_ref(),
                        )
                    })
                    .unwrap_or_default();
                let memories: Vec<String> = reads
                    .memories(question)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|r| r.title)
                    .collect();
                let line = serde_json::json!({
                    "case": format!("{} {} \u{b7} {} \u{b7} {}", case.set, case.id, persona, case.screen.label()),
                    "turn": n + 1,
                    "question": question,
                    "screen": here.screen,
                    "filter": here.filter,
                    "about": here.about.as_ref().map(|a| a.name.clone()),
                    "meaning": meaning.is_some(),
                    "sections": ranked,
                    "world_items": items,
                    "world_lines": assembled.map(|a| a.lines).unwrap_or_default(),
                    "world_by_words": by_words,
                    "world_by_screen": by_screen,
                    "world_by_meaning": by_meaning,
                    "nearest": nearest,
                    "graph_labels": labels.len(),
                    "smart_context": smart,
                    "memories": memories,
                });
                writeln!(file, "{line}").unwrap();
            }
        }
    }
}

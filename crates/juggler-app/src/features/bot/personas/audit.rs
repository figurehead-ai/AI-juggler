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
use super::{PERSONAS, fixture};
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
    for persona in PERSONAS {
        for case in cases.iter().filter(|c| c.persona == persona) {
            let fx = fixture(persona).unwrap();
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
                let assembled = world.as_ref().and_then(|w| {
                    crate::features::ai::world::assemble::assemble(
                        &fx.state,
                        &crate::features::ai::world::assemble::Ask {
                            question,
                            world: w,
                            rows: &[],
                            topic: None,
                            recent: &[],
                            observed: true,
                        },
                    )
                    .into()
                });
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
                    .smart_context(question, true, meaning.as_ref())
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
                    "smart_context": smart,
                    "memories": memories,
                });
                writeln!(file, "{line}").unwrap();
            }
        }
    }
}

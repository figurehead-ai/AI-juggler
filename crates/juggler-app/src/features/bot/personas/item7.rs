//! 0.5.11 (item 7, the reviewer's table before approval): where Bot's
//! last resort would end on each turn if both drafts failed, measured on
//! Apple's embeddings with no model turn: every draft is the same refused
//! claim of an act never done ("I stopped “api” for you."), so each turn
//! ends on the last resort, and Bot debug log's `last_resort` note says which step and what it
//! linked. Beside it, the user's rank among every section and feature
//! ([`crate::features::bot::agent::sense::user_or_memory_leads`]) and whether the
//! turn reads as clearly aside, read for every turn.
//!
//! ```text
//! AIJ_ITEM7_OUT=<file.jsonl> AIJ_APPLE_AI_HELPER=<helper> \
//!   [AIJ_ITEM7_TURNS=<id<TAB>question file>] [AIJ_BANK_SET=must,…] \
//!   cargo test … personas::item7 -- --ignored --test-threads=1
//! ```
//!
//! `AIJ_ITEM7_TURNS`: one turn a line; ids `file#n` run in a row on one
//! topic of the install fixture (`install_old…`: its old conversation),
//! any other id alone. Then the bank's cases (`AIJ_BANK_SET`), each on a
//! fresh fixture of its persona and screen. Never commit the output.

use std::io::Write as _;

use super::bank::Screen;
use super::harness::{here_of, picked};
use crate::features::bot::agent::sense;
use crate::features::bot::dto::{BotHere, BotLang};
use crate::features::bot::fake::{AppleHelper, Fake, ScriptStep};

/// A model whose every draft claims an act never done (refused), with
/// Apple's embeddings.
fn refused_on_apple() -> Fake {
    let apple = AppleHelper::probed("apple_builtin (item 7)", true);
    Fake::steps(vec![ScriptStep::Text(
        "I stopped \u{201c}api\u{201d} for you.".to_owned(),
    )])
    .with_embedder(Box::new(move |text: &str| {
        use crate::features::bot::model::BotModel as _;
        apple
            .embed(&[text.to_owned()], "en")
            .ok()
            .and_then(|mut v| v.pop())
            .unwrap_or_default()
    }))
}

/// The three sections or features that weigh most for `question`, with
/// the user section among them as [`sense::user_or_memory_leads`] ranks it.
fn top(model: &Fake, question: &str) -> Vec<(String, f32)> {
    use crate::features::bot::meaning;
    use crate::features::bot::seed::{self, Section};
    let base: Vec<&'static Section> = seed::sections()
        .into_iter()
        .chain(std::iter::once(&*sense::USER_SECTION))
        .collect();
    let Some(mut read) = meaning::of(model, &base, question, BotLang::En) else {
        return Vec::new();
    };
    let features = crate::features::bot::features::sections();
    meaning::join(model, &base, &features, &mut read);
    let mut scored: Vec<(String, f32)> = base
        .iter()
        .chain(&features)
        .map(|s| (s.key.to_owned(), seed::score(s, question, Some(&read))))
        .collect();
    scored.sort_by(|a, b| b.1.total_cmp(&a.1));
    scored.truncate(3);
    scored
}

/// One turn asked on `fx`, its row for the table.
fn measured(
    fx: &super::Fixture,
    model: &Fake,
    here: &BotHere,
    (set, id, question, follow_up): (&str, &str, &str, bool),
) -> serde_json::Value {
    let log = crate::features::bot::debug_log::path(&fx.state.data_dir);
    let _ = crate::features::bot::debug_log::clear(&fx.state.data_dir);
    if !follow_up && fx.persona != super::install::IN_OLD_CONVERSATION {
        crate::features::bot::commands::bot_new_topic_impl(&fx.state).unwrap();
    }
    let mut input = crate::features::bot::real_model_tests::input(question, None);
    input.here = Some(here.clone());
    let turn = crate::features::bot::commands::bot_ask_with(&fx.state, &input, model);
    let lines: Vec<serde_json::Value> = std::fs::read_to_string(&log)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    let of = |kind: &str| {
        lines
            .iter()
            .rev()
            .find(|l| l["kind"] == kind)
            .map(|l| l["data"].clone())
    };
    let (rows, words) = turn.as_ref().map_or((Vec::new(), String::new()), |t| {
        (
            t.rows
                .iter()
                .map(|r| format!("{} {}", r.kind.wire(), r.title))
                .collect(),
            crate::features::bot::real_model_tests::words_of(t),
        )
    });
    serde_json::json!({
        "set": set,
        "id": id,
        "persona": fx.persona,
        "question": question,
        "turn": if follow_up { 2 } else { 1 },
        "lead": sense::user_or_memory_leads(model, question, BotLang::En),
        "top": top(model, question),
        "clearly_aside": sense::clearly_aside(model, question, BotLang::En),
        "resort": of("last_resort"),
        "path": of("final").map(|f| f["path"].clone()),
        "words": words,
        "rows": rows,
        "failed": turn.err().map(|e| e.to_string()),
    })
}

#[test]
#[ignore = "a measurement: AIJ_ITEM7_OUT=<file.jsonl> AIJ_APPLE_AI_HELPER=<helper>"]
fn where_the_last_resort_ends() {
    let Some(out) = std::env::var_os("AIJ_ITEM7_OUT") else {
        return;
    };
    let mut file = std::fs::File::create(out).unwrap();
    let model = refused_on_apple();
    let on = |fx: &super::Fixture| {
        let storage = fx.state.storage.lock().unwrap();
        crate::features::bot::debug_log::set(&storage, true).unwrap();
    };
    let turns: Vec<(String, String)> = std::env::var_os("AIJ_ITEM7_TURNS")
        .map(|path| std::fs::read_to_string(path).unwrap())
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .map(|(id, q)| (id.to_owned(), q.to_owned()))
        .collect();
    let mut at = 0;
    while let Some((id, _)) = turns.get(at) {
        let topic = id.split_once('#').map_or(id.as_str(), |(t, _)| t);
        let persona = if topic.starts_with("install_old") {
            super::install::IN_OLD_CONVERSATION
        } else {
            "install"
        };
        let fx = super::fixture(persona).unwrap();
        on(&fx);
        let here = here_of(&fx, &Screen::Bot);
        let mut n = 0;
        while let Some((id, question)) = turns.get(at) {
            if n > 0 && !id.starts_with(&format!("{topic}#")) {
                break;
            }
            let row = measured(&fx, &model, &here, ("asked", id, question, n > 0));
            writeln!(file, "{row}").unwrap();
            at += 1;
            n += 1;
            if !id.contains('#') {
                break;
            }
        }
    }
    if std::env::var_os("AIJ_BANK_SET").is_some() {
        for case in picked() {
            let fx = super::fixture(case.persona).unwrap();
            on(&fx);
            let here = here_of(&fx, &case.screen);
            for (n, question) in case.turns.iter().enumerate() {
                let id = format!("{} {} \u{b7} {}", case.set, case.id, case.persona);
                let row = measured(&fx, &model, &here, (case.set, &id, question, n > 0));
                writeln!(file, "{row}").unwrap();
            }
        }
    }
}

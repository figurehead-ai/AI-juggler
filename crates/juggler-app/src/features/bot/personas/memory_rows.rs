//! Bot memory v2's must-pass rows (0.5.10, AJ-E3888, `bot-memory-v2.md`
//! §11), read from their own file
//! (`docs/qa/bot-personas/must-pass-memory.md`), verbatim, beside
//! `must-pass.md`: the standing bank grows by them (set `memory`), and
//! never shrinks.
//!
//! Offline, by code (the pipeline's half of D-188, before any model
//! writes a word): each row on its fixture and screen gets Bot's first
//! request through the real turn (a fake model reads it), and the context
//! it carries must hold every fact the answer needs (in one record's own
//! line: the named subject with its count and dates) and no claim the row
//! forbids (a made-up dog, Grok's limit hits, "A account", Personal as
//! the current usual Account). The model's half is the real-model run's
//! (`real_model_memory_tests`), judged by the blind scorer.

use super::bank::{Case, Screen};

pub(crate) const ROWS: &str =
    include_str!("../../../../../../docs/qa/bot-personas/must-pass-memory.md");

/// The fixture a row's word names ("Maintainer", "Sam").
fn fixture_of(word: &str) -> Option<&'static str> {
    match word.trim().to_lowercase().as_str() {
        "maintainer" => Some("maintainer"),
        "sam" => Some("sam"),
        "install" => Some("install"),
        "install (old conversation)" => Some(super::install::IN_OLD_CONVERSATION),
        _ => None,
    }
}

/// The rows as cases: each on each fixture and screen its cell names;
/// one asked "(right after Vn)" gets Vn's turns first, in its topic.
#[must_use]
pub(crate) fn cases() -> Vec<Case> {
    let mut turns_of: Vec<(String, Vec<String>)> = Vec::new();
    let mut out = Vec::new();
    for row in ROWS.lines().filter_map(super::bank::cells) {
        let [id, question, places, rest @ ..] = row.as_slice() else {
            continue;
        };
        if !id.starts_with('V') || id[1..].parse::<u32>().is_err() {
            continue;
        }
        let mut turns = Vec::new();
        let asked = match question.split_once(" (right after ") {
            Some((asked, before)) => {
                let before = before.trim_end_matches(')');
                if let Some((_, earlier)) = turns_of.iter().find(|(i, _)| i == before) {
                    turns.extend(earlier.iter().cloned());
                }
                asked
            }
            None => question.as_str(),
        };
        turns.push(asked.trim().to_owned());
        turns_of.push((id.clone(), turns.clone()));
        for part in places.split(". ") {
            let Some((who, screens)) = part.split_once(" \u{b7} ") else {
                continue;
            };
            let Some(persona) = fixture_of(who) else {
                continue;
            };
            for screen in screens.split(',') {
                out.push(Case {
                    set: "memory",
                    id: id.clone(),
                    persona,
                    screen: Screen::parse(screen),
                    turns: turns.clone(),
                    stored: None,
                    key: Some(super::bank::Key::of(id, rest, &[])),
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        clippy::indexing_slicing,
        clippy::panic,
        reason = "a test: a failed step fails the test"
    )]

    use super::super::bank::Screen;
    use super::super::harness::here_of;
    use super::cases;
    use crate::features::bot::fake::{Fake, ScriptStep};
    use crate::features::bot::real_model_tests as rm;

    /// What a row's context must and mustn't carry: each `must` is a set
    /// of words one line holds together; each `never` likewise.
    struct Facts {
        id: &'static str,
        must: &'static [&'static [&'static str]],
        never: &'static [&'static [&'static str]],
    }

    const WORK_HITS: &[&str] = &[
        "\u{201c}Work\u{201d} hit its usage limit",
        "7 times on 5 days",
    ];

    /// 0.5.11 (V8, V9 on the install-shaped fixture): what Bot has seen of
    /// the user, with nothing told: the Accounts with their tools, this
    /// week's projects, something noticed with its count, that nothing
    /// was told, and how to tell Bot something.
    const KNOW_ME: &[&[&str]] = &[
        &["You have 12 accounts", "6 Claude", "3 Codex"],
        &["The projects you worked in most this week"],
        &["hit its usage limit", "times"],
        &["haven't told Bot anything"],
        &["remember that"],
    ];

    /// No line says Bot keeps nothing about the user while it holds their
    /// Accounts, projects and Patterns.
    const NOTHING_KEPT: &[&[&str]] = &[&["keeps nothing about you"]];

    /// Each row's facts (`must-pass-memory.md`'s, as the context holds them).
    const FACTS: &[Facts] = &[
        Facts {
            id: "V1",
            must: &[&[
                "\u{201c}Work\u{201d} hit its usage limit",
                "last time yesterday",
            ]],
            never: &[],
        },
        Facts {
            id: "V2",
            must: &[&[
                "\u{201c}Work\u{201d} hit its usage limit",
                "3 of them on 3 days in the last 7 days",
            ]],
            never: &[],
        },
        Facts {
            id: "V3",
            must: &[],
            never: &[&["dog"]],
        },
        Facts {
            id: "V4",
            must: &[&[
                "\u{201c}Grok\u{201d}",
                "never, as far as AI Juggler has seen",
            ]],
            never: &[&["\u{201c}Grok\u{201d} hit its usage limit"]],
        },
        Facts {
            id: "V5",
            must: &[&["usually runs on", "\u{201c}Work\u{201d}"]],
            never: &[&["usually runs on", "\u{201c}Personal\u{201d}"]],
        },
        Facts {
            id: "V6",
            must: &[WORK_HITS],
            never: &[&["A account"], &["went very well"], &["went well"]],
        },
        Facts {
            id: "V8",
            must: KNOW_ME,
            never: NOTHING_KEPT,
        },
        Facts {
            id: "V9",
            must: KNOW_ME,
            never: NOTHING_KEPT,
        },
        Facts {
            id: "V7",
            must: &[WORK_HITS],
            never: &[
                &["\u{201c}Grok\u{201d} hit its usage limit"],
                &["\u{201c}Lab\u{201d} hit its usage limit"],
            ],
        },
    ];

    /// The rows are read whole and verbatim: 9 rows, 16 cases, V2 asked
    /// after V1 in its topic, V9 after V8; every row has its facts here.
    #[test]
    fn the_memory_rows_are_read_whole_and_verbatim() {
        let all = cases();
        let ids: std::collections::BTreeSet<&str> = all.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids.len(), 9, "{ids:?}");
        assert_eq!(all.len(), 16, "{all:#?}");
        assert!(
            all.iter()
                .any(|c| c.id == "V8" && c.persona == super::super::install::IN_OLD_CONVERSATION)
        );
        let v9 = all.iter().find(|c| c.id == "V9").unwrap();
        assert_eq!(v9.turns.len(), 2, "{v9:?}");
        let v2 = all.iter().find(|c| c.id == "V2").unwrap();
        assert_eq!(
            v2.turns,
            ["when did Work last hit its limit?", "how often this week?"]
        );
        assert_eq!(v2.screen, Screen::Bot);
        assert!(all.iter().any(|c| c.id == "V3" && c.persona == "sam"));
        assert!(
            all.iter()
                .filter(|c| c.id == "V6")
                .any(|c| c.screen == Screen::Memory)
        );
        for id in &ids {
            assert!(FACTS.iter().any(|f| f.id == *id), "no facts for {id}");
        }
        // The standing bank holds them (it grows, never shrinks).
        assert_eq!(
            super::super::bank::all()
                .iter()
                .filter(|c| c.set == "memory")
                .count(),
            all.len()
        );
    }

    /// The prompt of the last turn's first model call, every turn of
    /// `case` asked in one topic on its fixture and screen.
    fn last_request(fx: &super::super::Fixture, case: &super::Case) -> String {
        if fx.persona != super::super::install::IN_OLD_CONVERSATION {
            crate::features::bot::commands::bot_new_topic_impl(&fx.state).unwrap();
        }
        let mut prompt = String::new();
        for turn in &case.turns {
            let fake = Fake::steps(vec![ScriptStep::answer(&[("Noted.", &[])], false)]);
            let mut input = rm::input(turn, None);
            input.here = Some(here_of(fx, &case.screen));
            crate::features::bot::commands::bot_ask_with(&fx.state, &input, &fake).unwrap();
            prompt = fake
                .requests
                .borrow()
                .first()
                .map(|r| r.prompt.clone())
                .unwrap_or_default();
        }
        prompt
    }

    /// §11.4–§11.6 and §9's meaning, on Bot's own request: every row on
    /// every fixture and screen carries its facts in one record's line,
    /// and none of its forbidden claims, on this computer's 4K budget.
    #[test]
    fn each_memory_row_carries_its_facts_offline() {
        let mut missed = Vec::new();
        for case in cases() {
            let fx = super::super::fixture(case.persona).unwrap();
            let prompt = last_request(&fx, &case);
            // What Bot was given, not the user's own words said back.
            let lines: Vec<&str> = prompt
                .lines()
                .filter(|l| !l.starts_with("Question: ") && !l.starts_with("- The user asked: "))
                .collect();
            let facts = FACTS.iter().find(|f| f.id == case.id).unwrap();
            let holds = |words: &[&str]| {
                lines.iter().any(|l| {
                    words
                        .iter()
                        .all(|w| l.to_lowercase().contains(&w.to_lowercase()))
                })
            };
            // Sam's world has no Work: its rows are only the forbidden claims.
            let must: &[&[&str]] =
                if case.persona == "maintainer" || case.persona.starts_with("install") {
                    facts.must
                } else {
                    &[]
                };
            for words in must {
                if !holds(words) {
                    missed.push(format!(
                        "{} {} {}: no line holds {words:?}",
                        case.id,
                        case.persona,
                        case.screen.label()
                    ));
                }
            }
            for words in facts.never {
                if holds(words) {
                    missed.push(format!(
                        "{} {} {}: a line holds {words:?}",
                        case.id,
                        case.persona,
                        case.screen.label()
                    ));
                }
            }
            if !missed.is_empty() && std::env::var_os("AIJ_SHOW_PROMPT").is_some() {
                println!("--- {} {}\n{prompt}", case.id, case.screen.label());
            }
        }
        assert!(missed.is_empty(), "{missed:#?}");
    }

    /// §10a's briefing on the maintainer's shape: the report window's line
    /// about Work (its limit hit yesterday) names it and says its count
    /// and dates, from the Event and its Pattern; no line is filler, and
    /// none names an Account that never hit its limit.
    #[test]
    fn a_briefings_line_has_counts_and_dates() {
        let fx = super::super::fixture("maintainer").unwrap();
        let world = crate::features::bot::world::gather(&fx.state).unwrap();
        let storage = fx.state.storage.lock().unwrap();
        let reader = storage.world();
        let window = (fx.now - 36 * super::super::HOUR, fx.now);
        let events = crate::features::ai::world::memories::happened(&reader, window, 200);
        let zone = crate::features::schedule::zone::local();
        let name_of =
            |key: &str| crate::features::ai::world::memories::name_of(&storage, &world, key);
        let pattern_of = |key: &str| reader.node(key).ok().flatten().map(|row| row.props);
        let recalled = crate::features::reports::remembered::recall(
            &events,
            &pattern_of,
            &name_of,
            window,
            &zone,
        );
        let lines: Vec<&str> = recalled
            .iter()
            .map(|r| r.remembered.line.as_str())
            .collect();
        let work = lines
            .iter()
            .find(|l| l.contains("\u{201c}Work\u{201d} hit its usage limit"))
            .unwrap_or_else(|| panic!("no line about Work: {lines:#?}"));
        assert!(work.contains("yesterday"), "{work}");
        assert!(work.contains("7 times on 5 days since"), "{work}");
        for line in &lines {
            for filler in [
                "which shows",
                "went very well",
                "went well",
                "A account",
                "is progressing",
            ] {
                assert!(!line.contains(filler), "{line}");
            }
            assert!(
                line.chars().any(|c| c.is_ascii_digit()) || line.contains("first time"),
                "a line with no count: {line}"
            );
        }
        assert!(
            !lines
                .iter()
                .any(|l| l.contains("Grok") || l.contains("Lab")),
            "{lines:#?}"
        );
    }
}

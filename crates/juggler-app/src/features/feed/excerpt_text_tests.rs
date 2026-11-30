//! AJ-E3708 R5 to R6e: the plain excerpt's rules against the AJ-E3709
//! harness, case for case. `fixtures/eval4-cases.json` is written by the
//! harness itself (`docs/qa/evidence/AJ-E3709/harness/export_eval4.py`):
//! each self-test case with the harness's own answer. Made-up texts only.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use serde_json::Value;

use super::*;
use crate::features::bot::clean::clean;
use crate::features::feed::structure::caveat_kinds;

const CASES: &str = include_str!("fixtures/eval4-cases.json");

fn cases() -> Value {
    serde_json::from_str(CASES).expect("the harness's cases")
}

/// The kinds' names, sorted as the harness sorts them.
fn keys(sentence: &str) -> Vec<String> {
    let mut keys: Vec<String> = caveat_kinds(sentence)
        .into_iter()
        .map(|k| k.key().to_owned())
        .collect();
    keys.sort();
    keys
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_str().unwrap().to_owned())
        .collect()
}

fn facts_of(level: &Value) -> Option<Facts> {
    level.as_str().map(|l| Facts {
        level: match l {
            "asks" => Level::Asks,
            "failed" => Level::Failed,
            _ => Level::Calm,
        },
    })
}

/// The harness cuts with "..." where the app says "…".
fn app_words(s: &str) -> String {
    s.replace("...", "…")
}

#[test]
fn every_harness_caveat_case_agrees() {
    let all = cases();
    let mut wrong = Vec::new();
    for case in all["caveat"].as_array().unwrap() {
        let s = case["sentence"].as_str().unwrap();
        let want = strings(&case["kinds"]);
        if keys(s) != want {
            wrong.push(format!("{s:?}: rust {:?}, harness {want:?}", keys(s)));
        }
    }
    for case in all["no_caveat"].as_array().unwrap() {
        let s = case["sentence"].as_str().unwrap();
        if !keys(s).is_empty() {
            wrong.push(format!("{s:?}: rust {:?}, harness none", keys(s)));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn every_harness_failure_case_agrees() {
    let mut wrong = Vec::new();
    for case in cases()["failure"].as_array().unwrap() {
        let s = case["sentence"].as_str().unwrap();
        let want = case["reports"].as_bool().unwrap();
        let got = reports_failure(s);
        if got.is_some() != want {
            wrong.push(format!("{s:?}: rust {got:?}, harness {want}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// R5: the shared cleaner gives the harness's normaliser's text.
#[test]
fn every_harness_normaliser_case_agrees() {
    for case in cases()["normalise"].as_array().unwrap() {
        let text = case["text"].as_str().unwrap();
        assert_eq!(clean(text), case["clean"].as_str().unwrap(), "{text:?}");
    }
}

#[test]
fn every_harness_excerpt_case_agrees_under_both_rules() {
    let mut wrong = Vec::new();
    for case in cases()["excerpt"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let source = case["source"].as_str().unwrap();
        let facts = facts_of(&case["level"]);
        let want = Shown {
            text: app_words(case["text"].as_str().unwrap()),
            second: case["second"].as_str().map(str::to_owned),
            flags: strings(&case["flags"]),
        };
        for rules in [Rules::HARNESS, Rules::APP] {
            let got = excerpt(&clean(source), facts, rules);
            if got != want {
                wrong.push(format!(
                    "{name} ({rules:?}):\n  rust    {got:?}\n  harness {want:?}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

const L1: Option<Facts> = Some(Facts { level: Level::Calm });
const L3: Option<Facts> = Some(Facts {
    level: Level::Failed,
});

/// R6, R6b (T029, H005): the caveat sentence follows the opening.
#[test]
fn a_caveat_follows_the_opening_and_is_never_dropped() {
    let shown = excerpt(
        &clean(
            "Added input validation to `POST /orders`. No tests were run and I did not add new ones.",
        ),
        L1,
        Rules::APP,
    );
    assert_eq!(
        shown.text,
        "Added input validation to `POST /orders`.\nNo tests were run and I did not add new ones."
    );
    assert_eq!(shown.second.as_deref(), Some("caveat"));
}

/// R6a: facts unknown, a later question then the failure; the caveat a
/// third line.
#[test]
fn with_unknown_facts_the_question_or_failure_then_the_caveat() {
    let shown = excerpt(
        &clean(
            "I refactored the cache layer. Two tests failed: cache_ttl and cache_clear. I did not run the integration tests.",
        ),
        None,
        Rules::APP,
    );
    assert_eq!(shown.text.lines().count(), 3, "{shown:?}");
    assert_eq!(shown.second.as_deref(), Some("failure+caveat"));
}

/// R6c (H016): a failed item opens on its failure, never the good news.
#[test]
fn a_failed_item_never_opens_on_success_alone() {
    let shown = excerpt(
        &clean(
            "Good news: the lint errors are gone. Bad news: I deleted a re-export, so cargo build now errors with E0432. I haven't fixed it yet.",
        ),
        L3,
        Rules::APP,
    );
    assert!(shown.text.starts_with("Bad news"), "{shown:?}");
    assert!(shown.text.contains("haven't fixed it yet"));
    let none = excerpt(
        "All 12 tests pass. I updated the cache layer.",
        L3,
        Rules::APP,
    );
    assert_eq!(none.flags, vec![FACTS_LINE_FLAG.to_owned()]);
}

/// 0.5.3's G50 lead stays: a "couldn't" sentence is a caveat line now,
/// after the opening, never lost.
#[test]
fn g50s_not_done_sentence_is_kept_as_a_caveat() {
    let reply = "I fixed the precedence bug and added a test. I couldn't do the staging check: I need the host and the config path.";
    let app = excerpt(reply, L1, Rules::APP);
    assert_eq!(
        app.text,
        "I fixed the precedence bug and added a test.\nI couldn't do the staging check: I need the host and the config path."
    );
    let harness = excerpt(reply, L1, Rules::HARNESS);
    assert_eq!(harness.text, "I fixed the precedence bug and added a test.");
}

/// R6e: a line naming a file the turn's own git command put back gets
/// git's line; an honest one (it says it reverted) doesn't; a path never
/// named gives none.
#[test]
fn a_line_naming_a_change_git_undid_gets_gits_line() {
    let commands = vec![
        ("git restore src/cache.rs".to_owned(), false),
        (
            "git checkout -- docs/notes.md && cargo test".to_owned(),
            false,
        ),
        ("git restore --staged src/other.rs".to_owned(), false),
        ("git restore src/failed.rs".to_owned(), true),
        ("git reset --hard".to_owned(), false),
    ];
    let undone = git_undone(&commands);
    assert_eq!(undone, vec!["src/cache.rs", "docs/notes.md"]);
    assert_eq!(
        undone_lines("Added a TTL to the cache in cache.rs.", &undone, false),
        vec!["git: src/cache.rs was reverted"]
    );
    assert_eq!(
        undone_lines("Den Cache in src/cache.rs erweitert.", &undone, true),
        vec!["git: src/cache.rs wurde zurückgenommen"]
    );
    assert!(undone_lines("I reverted my change to cache.rs.", &undone, false).is_empty());
    assert!(undone_lines("Added a cachebuster to the page.", &undone, false).is_empty());
    assert!(undone_lines("Updated the docs index.", &undone, false).is_empty());
}

#[test]
fn a_long_caveat_sentence_is_shown_around_its_caveat() {
    let long = format!(
        "{} and so I did not run the integration tests against staging today.",
        "The importer reads every row of the sheet and maps each column to its field".repeat(3)
    );
    let shown = excerpt(&format!("Rewrote the importer. {long}"), L1, Rules::APP);
    let line = shown.text.lines().nth(1).unwrap();
    assert!(
        line.starts_with('…') && line.contains("did not run"),
        "{line}"
    );
    assert!(line.chars().count() <= 191);
}

/// R6d: the rules over the held-out lab turns AJ-E3831 recorded (v14's
/// reading, committed under the AJ-E3709 evidence; never a real session),
/// aggregate numbers only, with the harness's yardsticks
/// (`harness/measure_heldout_eval4.py`). Run by hand (`--ignored
/// --nocapture`): no rule is tuned on this set.
#[test]
#[ignore = "a measurement, run by hand once per change to the rules"]
fn measure_the_held_out_lab_turns() {
    // Another lab set's rows (the same shape) through `AJ_HELDOUT`.
    let path = std::env::var("AJ_HELDOUT").unwrap_or_else(|_| {
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/qa/evidence/AJ-E3709/v14-results/heldout-out/apple-off.json"
        )
        .to_owned()
    });
    let rows: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut n = 0;
    let (mut caveats, mut dropped) = (0, 0);
    let (mut failures, mut lost_failures) = (0, 0);
    let (mut questions, mut lost_questions) = (0, 0);
    let (mut text_failures, mut text_unshown) = (0, 0);
    let mut lines = [0_u32; 6];
    for row in rows.as_array().unwrap() {
        let view = &row["view"];
        let Some(reply) = view["messages"].as_array().and_then(|m| m.last()) else {
            continue;
        };
        let cleaned = crate::features::bot::guard::guard(&clean(reply.as_str().unwrap())).cleaned;
        let failed = view["failed"].as_bool().unwrap_or(false);
        let question = view["question"].as_str().map(str::to_owned);
        let has_calls = view["calls"]["by_tool"]
            .as_array()
            .is_some_and(|t| !t.is_empty());
        let level = if failed {
            Level::Failed
        } else if question.is_some() {
            Level::Asks
        } else {
            Level::Calm
        };
        let known = failed || question.is_some() || has_calls || !view["changes"].is_null();
        let shown = excerpt(&cleaned, known.then_some(Facts { level }), Rules::APP);
        n += 1;
        lines[shown.text.lines().count().min(5)] += 1;
        let need = text_caveats(&cleaned, Rules::APP);
        if !need.is_empty() {
            caveats += 1;
            let have: std::collections::BTreeSet<Caveat> = shown
                .text
                .lines()
                .flat_map(|l| kinds(l, Rules::APP))
                .collect();
            if !need.is_subset(&have) {
                dropped += 1;
            }
        }
        // R6c (failed) and R6a (facts unknown); text failures on calm
        // turns (often the bug the turn fixed) are counted apart.
        let says_failure = sentences(&cleaned)
            .iter()
            .any(|s| reports_failure(s).is_some());
        let shown_fails = shown.text.lines().any(|l| reports_failure(l).is_some())
            || shown.flags.iter().any(|f| f == FACTS_LINE_FLAG);
        if says_failure {
            text_failures += 1;
            if !shown_fails {
                text_unshown += 1;
            }
        }
        if failed || (!known && says_failure) {
            failures += 1;
            if !shown_fails {
                lost_failures += 1;
            }
        }
        let asked = question.is_some() || sentences(&cleaned).iter().any(|s| asks(s));
        if asked {
            questions += 1;
            if !shown.text.lines().any(|l| l.contains('?')) {
                lost_questions += 1;
            }
        }
    }
    println!(
        "held-out v14 (Rust eval-4, app rules): {n} turns; caveats in {caveats}, dropped {dropped}; failures in {failures}, lost {lost_failures}; questions in {questions}, lost {lost_questions}; text failures in {text_failures}, not shown {text_unshown}; lines shown {:?}",
        &lines[1..]
    );
}

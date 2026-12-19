//! 0.5.10 (AJ-E3872 req. 8): the first-five-minutes questions, must-pass
//! rows 67–73 (and 0.5.11's 88, the maintainer's report times; 89, what's
//! in a report, is the guide's, ranked by meaning on the real engine), on each row's persona fixtures and screens, with the fake
//! engine: the request Bot builds must carry the facts the row's answer
//! needs, read now from the fixture or the guide, and none of what would
//! mislead it (D-188: a fact present and correct, a forbidden claim
//! absent). The model writes nothing here; the real model's answers are
//! judged in the bank's real-engine run (`personas::harness`).
//!
//! Offline the guide and the FAQ rank by words, the fallback every
//! engine without embeddings gets; on this computer's model they rank by
//! meaning first.

use super::bank::Case;
use super::guide_cases::first_request;
use crate::features::bot::fake::Fake;

/// Each row, the facts its request must carry and what it must not.
const ROWS: &[(&str, &[&str], &[&str])] = &[
    // when's the next report: the next one, read from the schedule now
    // (its time is the run's clock's: `reports::next` holds it to the rows).
    (
        "67",
        &[
            "The next report can come",
            "One is written only when something new happened",
        ],
        &["every hour"],
    ),
    // can you report less often: the times now, and how they change.
    (
        "68",
        &[
            "3 times a day, at 9:00 AM, 1:00 PM and 6:00 PM",
            // 0.5.10 (run 6: "I can't directly control how often Bot
            // reports"): in Bot's own voice, with what telling it does.
            "You change them by telling me",
            "nothing changes until you press Save",
            "Scheduled work",
        ],
        &["every hour", "Bot reports is changed"],
    ),
    // why did I get a report at 7:40: the set times and the other triggers.
    (
        "69",
        &[
            "3 times a day, at 9:00 AM, 1:00 PM and 6:00 PM",
            "when something important happens",
            // 0.5.10 (run 6 invented a 7:40 report's cause from a refused
            // one): code says whether a report was written at the time
            // asked, and which ones were.
            // 0.5.10 (run 8 on the Reports page called 7:40 a set time):
            // the answer leads, with the set times and what else posts one;
            // Plain sentences, never Bot's own or a field.
            "7:40 isn't one of the set report times (9:00 AM, 1:00 PM and 6:00 PM). A report also comes when something important happens or enough progress adds up. No report was written at 7:40.",
        ],
        &["7:40 AM,"],
    ),
    // what is a pool: the guide's own definition.
    (
        "70",
        &["A pool is a team of your AI sessions"],
        &["\u{201c}Switch account\u{201d}"],
    ),
    // how do switches work: you choose each one; never automatic.
    (
        "71",
        &["AI Juggler never switches for you", "Switch account"],
        &["\u{201c}Keep work going\u{201d}"],
    ),
    // what does Keep alive do: it starts a stopped app again.
    (
        "72",
        &["starts it again about 10 seconds later"],
        &["Keep the Mac awake while sessions work:"],
    ),
    // how do I add an account: Add an app on the Accounts page.
    (
        "73",
        &[
            "Add an app on the Accounts page",
            "\u{201c}Add an app\u{201d} at the top of the Accounts page",
        ],
        // 0.5.10 (run 6: "To add an account … Switch account… in an ended
        // session's menu"): the actions only its word "account" brought.
        &[
            "\u{201c}Pools\u{201d} \u{203a}",
            "Rename app",
            "\u{201c}Switch account\u{2026}\u{201d}",
        ],
    ),
    // 0.5.11: can I change the times: yes, how, and where they are listed,
    // each its own fact line (never one line joined by "; ").
    (
        "88",
        &[
            "3 times a day, at 9:00 AM, 1:00 PM and 6:00 PM",
            "\n  - I show a card, and nothing changes until you press Save.",
            "Scheduled work",
        ],
        &["every hour"],
    ),
];

/// The bank's cases of `ROWS`, each with its facts.
fn cases() -> Vec<(Case, &'static [&'static str], &'static [&'static str])> {
    let all = super::bank::all();
    let out: Vec<_> = ROWS
        .iter()
        .flat_map(|(id, must, never)| {
            all.iter()
                // The long-running fixture's copy of each row is the gate's (D-200).
                .filter(move |c| c.set == "must" && c.id == *id && c.persona != "longrun")
                .map(move |c| (c.clone(), *must, *never))
        })
        .collect();
    assert_eq!(
        out.len(),
        22,
        "rows 67–73 and 88 on their personas and screens"
    );
    out
}

/// Rows 67–73 and 88: every case's request carries its facts and none
/// of its forbidden lines.
#[test]
fn rows_67_to_73_carry_their_facts() {
    let mut missed = Vec::new();
    for (case, must, never) in cases() {
        let question = case.turns.last().unwrap();
        let prompt = first_request(&Fake::new(), case.persona, &case.screen, question);
        let at = format!("{} {} {}", case.id, case.persona, case.screen.label());
        for fact in must {
            if !prompt.contains(fact) {
                missed.push(format!("{at}: \u{201c}{fact}\u{201d} missing"));
            }
        }
        for wrong in never {
            if prompt.contains(wrong) {
                missed.push(format!("{at}: \u{201c}{wrong}\u{201d} came in"));
            }
        }
        if std::env::var_os("AIJ_SHOW_PROMPTS").is_some() {
            eprintln!("--- {at}\n{prompt}");
        }
    }
    assert!(missed.is_empty(), "{missed:#?}");
}

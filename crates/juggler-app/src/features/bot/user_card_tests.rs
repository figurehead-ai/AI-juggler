//! The user's card (AJ-E3873): what Bot knows about the person, always.
#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use super::user_card::{Told, lines};
use super::world::World;
use super::world::tests_support::row as named;
use crate::features::bot::dto::{BotRowInfo, BotRowKind};

const NOW: i64 = 1_800_000_000_000;
const DAY: i64 = 24 * 60 * 60_000;

fn row(kind: BotRowKind, id: &str) -> BotRowInfo {
    named(kind, id, None)
}

fn account(id: &str, provider: &str) -> BotRowInfo {
    BotRowInfo {
        provider: Some(provider.to_owned()),
        ..row(BotRowKind::Account, id)
    }
}

fn session(id: &str, project: &str, days_ago: i64) -> BotRowInfo {
    BotRowInfo {
        project: Some(project.to_owned()),
        at_ms: Some(NOW - days_ago * DAY),
        ..row(BotRowKind::Session, id)
    }
}

fn world() -> World {
    World {
        now_ms: NOW,
        accounts: vec![
            account("a1", "Claude"),
            account("a2", "Claude"),
            account("a3", "Codex"),
        ],
        sessions: vec![
            session("s1", "shop-api", 0),
            session("s2", "shop-api", 1),
            session("s3", "docs-site", 2),
            // Older than a week: not "this week".
            session("s4", "old-blog", 20),
        ],
        ..World::default()
    }
}

/// With nothing told, the card still says what Bot knows: the Accounts
/// by tool and the week's projects (never "I have no memory of you").
#[test]
fn the_card_says_what_bot_knows_with_nothing_told() {
    let said = lines(&Told::default(), &world());
    assert_eq!(
        said,
        [
            "- You use 3 Accounts: 2 Claude and 1 Codex.",
            "- This week you worked in \u{201c}shop-api\u{201d} and \u{201c}docs-site\u{201d}.",
        ]
    );
}

/// The name comes first, then what was told, cut at a word.
#[test]
fn the_name_and_what_was_told_lead_the_card() {
    let told = Told {
        name: Some("Sam".to_owned()),
        facts: vec![
            "You like short answers.".to_owned(),
            "You review pull requests in the morning, before standup, and only then start new work on anything else at all".to_owned(),
        ],
    };
    let said = lines(&told, &world());
    assert_eq!(
        said[0],
        "- Your name is Sam (you asked me to call you that)."
    );
    assert!(
        said[1].starts_with(
            "- You told me to keep: \u{201c}You like short answers\u{201d}; \u{201c}You review"
        ),
        "{said:?}"
    );
    assert!(said[1].contains("\u{2026}\u{201d}."), "{said:?}");
}

/// An empty world and nothing told: no card at all, not a line of zeros.
#[test]
fn nothing_known_is_no_card() {
    assert!(lines(&Told::default(), &World::default()).is_empty());
}

/// The name is kept once, under its one key, from the structured field; a
/// new name replaces it (its version kept), and the card says it first.
#[test]
fn a_name_is_kept_under_one_key_and_leads_the_card() {
    use crate::features::ai::tools::reads::Reads as _;
    use crate::features::bot::memory;
    let (_dir, state) = crate::features::bot::tests::state();
    let world = crate::features::bot::world::gather(&state).unwrap();
    memory::remember_name(&state, &world, "Sam", "t1")
        .unwrap()
        .unwrap();
    let kept = memory::remember_name(&state, &world, "Alex", "t2")
        .unwrap()
        .unwrap();
    assert_eq!(kept.key, memory::NAME_KEY);
    assert_eq!(kept.text, "Your name is Alex.");
    assert_eq!(kept.versions, 1);
    let card =
        crate::features::bot::tools::app_reads::AppReads::new(&state, world.now_ms).user_card();
    assert_eq!(
        card.first().map(String::as_str),
        Some("- Your name is Alex (you asked me to call you that).")
    );
}

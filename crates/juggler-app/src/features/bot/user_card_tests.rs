//! The user's card (AJ-E3873): what Bot knows about the person, always.
#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use std::sync::Arc;

use super::user_card::{Told, lines};
use super::world::World;
use super::world::tests_support::row as named;
use crate::features::bot::dto::{BotMemoryInfo, BotRowInfo, BotRowKind};
use crate::features::bot::memory;
use crate::state::AppState;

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
        lang: None,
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

/// A fresh app (its data folder kept while it lives) and its world, for
/// what the user tells Bot about themselves.
struct Fresh {
    _dir: tempfile::TempDir,
    state: Arc<AppState>,
    world: World,
}

impl Fresh {
    fn new() -> Self {
        let (dir, state) = crate::features::bot::tests::state();
        let world = crate::features::bot::world::gather(&state).unwrap();
        Self {
            _dir: dir,
            state,
            world,
        }
    }

    /// `remember` (the name's or the reply language's) keeping `what`,
    /// told in `turn`: the memory it kept.
    fn told<E: std::fmt::Debug>(
        &self,
        remember: impl Fn(&Arc<AppState>, &World, &str, &str) -> Result<Option<BotMemoryInfo>, E>,
        what: &str,
        turn: &str,
    ) -> BotMemoryInfo {
        remember(&self.state, &self.world, what, turn)
            .unwrap()
            .unwrap()
    }

    /// The card as Bot's reads give it.
    fn card(&self) -> Vec<String> {
        use crate::features::ai::tools::reads::Reads as _;
        crate::features::bot::tools::app_reads::AppReads::new(&self.state, self.world.now_ms)
            .user_card()
    }
}

/// The name is kept once, under its one key, from the structured field; a
/// new name replaces it (its version kept), and the card says it first.
#[test]
fn a_name_is_kept_under_one_key_and_leads_the_card() {
    let app = Fresh::new();
    app.told(memory::remember_name, "Sam", "t1");
    let kept = app.told(memory::remember_name, "Alex", "t2");
    assert_eq!(kept.key, memory::NAME_KEY);
    assert_eq!(kept.text, "Your name is Alex.");
    assert_eq!(kept.versions, 1);
    let card = app.card();
    assert_eq!(
        card.first().map(String::as_str),
        Some("- Your name is Alex (you asked me to call you that).")
    );
}

/// 0.5.9: the reply language is kept once, under its one key, from the
/// structured tag; a new one replaces it (its version kept), and the
/// card says it after the name, by the language's name.
#[test]
fn a_reply_language_is_kept_under_one_key_and_shown_on_the_card() {
    let app = Fresh::new();
    app.told(memory::remember_lang, "en", "t1");
    let kept = app.told(memory::remember_lang, "de", "t2");
    assert_eq!(kept.key, memory::LANG_KEY);
    assert_eq!(kept.text, "You want my answers and reports in German.");
    assert_eq!(kept.versions, 1);
    assert_eq!(
        memory::kept_lang(&app.state.storage.lock().unwrap()).as_deref(),
        Some("de")
    );
    let card = app.card();
    assert!(
        card.iter()
            .any(|l| l == "- You want my answers and reports in German (you asked me to)."),
        "{card:?}"
    );
    assert!(
        !card.iter().any(|l| l.contains("You told me to keep")),
        "the language isn't a told note too: {card:?}"
    );
    // A tag without a name here is shown as the tag.
    let told = Told {
        lang: Some("tlh".to_owned()),
        ..Told::default()
    };
    assert_eq!(
        lines(&told, &World::default()),
        ["- You want my answers and reports in tlh (you asked me to)."]
    );
}

/// A language tag is BCP-47-shaped or nothing: a language's name, a
/// sentence or a POSIX locale is refused.
#[test]
fn a_language_tag_is_bcp47_shaped() {
    use memory::lang_tag;
    assert_eq!(lang_tag("de").as_deref(), Some("de"));
    assert_eq!(lang_tag(" DE-at ").as_deref(), Some("de-AT"));
    assert_eq!(lang_tag("en-US").as_deref(), Some("en-US"));
    assert_eq!(lang_tag("zh-Hant-TW").as_deref(), Some("zh-Hant-TW"));
    assert_eq!(lang_tag("gsw").as_deref(), Some("gsw"));
    for bad in [
        "",
        "German",
        "Deutsch",
        "d",
        "de_DE",
        "de-",
        "auf Deutsch",
        "de-toolongsubtag",
    ] {
        assert_eq!(lang_tag(bad), None, "{bad}");
    }
}

/// 0.5.9: the name and the reply language are the user's own words about
/// themselves, so they are forgotten like any other told memory, and the
/// card drops them.
#[test]
fn the_name_and_the_reply_language_can_be_forgotten() {
    let app = Fresh::new();
    app.told(memory::remember_name, "Sam", "t1");
    app.told(memory::remember_lang, "de", "t2");
    assert!(memory::forgettable(memory::NAME_KEY));
    assert!(memory::forgettable(memory::LANG_KEY));
    memory::forget(&app.state, memory::NAME_KEY).unwrap();
    memory::forget(&app.state, memory::LANG_KEY).unwrap();
    assert_eq!(memory::kept_lang(&app.state.storage.lock().unwrap()), None);
    // Nothing about them is left; the setup walk's state stays (AJ-E3888).
    let card = app.card();
    assert!(
        card.iter()
            .all(|l| l.starts_with("- Setting AI Juggler up with you is ")),
        "{card:?}"
    );
}

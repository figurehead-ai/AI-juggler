//! The user's card (AJ-E3873): what Bot knows about the person, always.
#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use std::sync::Arc;

use super::user_card::{FEED_LEAD, NOTHING_TOLD, Noticed, Told, block, fitted, lines};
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
        folders: vec![format!("folder-{id}")],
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
            account("Work Max", "claude-code"),
            account("Personal Max", "claude-code"),
            account("ChatGPT Plus", "codex"),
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

/// With nothing told, the card still says what Bot knows: the projects
/// worked in most, each called a project with its sessions, the Accounts
/// by tool and by name, then one short line that nothing was told and how
/// to tell Bot (never "I have no memory of you").
#[test]
fn the_card_says_what_bot_knows_with_nothing_told() {
    let said = lines(&Told::default(), &world());
    assert_eq!(
        said,
        [
            "- The projects you worked in most this week: project \u{201c}shop-api\u{201d} (2 sessions) and project \u{201c}docs-site\u{201d} (1 session).",
            "- You have 3 accounts (2 Claude and 1 Codex): \u{201c}Work Max\u{201d} (Claude), \u{201c}Personal Max\u{201d} (Claude) and \u{201c}ChatGPT Plus\u{201d} (Codex).",
            NOTHING_TOLD,
        ]
    );
}

/// 0.5.11 (the reviewers on "What do you know about me?"): the card's
/// order. What was told comes first when there is any; then the sessions
/// running now and what waits for the user; the projects worked in most;
/// the Accounts by tool and the most used; the habits and limits as
/// counted; the feed's habits last. Each line from the records' fields.
#[test]
fn the_card_says_current_work_first_and_the_feed_last() {
    use crate::features::bot::dto::BotState;
    let mut w = world();
    let at = |s: &mut BotRowInfo, state: BotState, need: Option<&'static str>, account: &str| {
        s.state = Some(state);
        s.need = need;
        s.folders = vec![format!("folder-{account}")];
    };
    at(&mut w.sessions[0], BotState::Working, None, "Work Max");
    at(
        &mut w.sessions[1],
        BotState::AsksYou,
        Some("asks"),
        "Work Max",
    );
    at(&mut w.sessions[2], BotState::Idle, None, "ChatGPT Plus");
    // A failure long past is in no need of Home's: never waiting.
    at(&mut w.sessions[3], BotState::Failed, None, "Personal Max");
    let noticed = Noticed {
        items: vec![
            "You opened project \u{201c}shop-api\u{201d} 16 times over 3 weeks".into(),
            "Account \u{201c}Work Max\u{201d} hit its usage limit 3 times over 9 days".into(),
        ],
        feed: vec![
            "You dismissed \u{201c}usage\u{201d} posts in the feed 9 times over 9 days".into(),
        ],
    };
    let card = block(&Told::default(), &noticed, &w);
    assert_eq!(
        card,
        [
            "- Running now: 1 session: \u{201c}s1\u{201d} in project \u{201c}shop-api\u{201d}.".to_owned(),
            "- Waiting on you: 1 session: \u{201c}s2\u{201d} in project \u{201c}shop-api\u{201d} (asks you).".to_owned(),
            "- The projects you worked in most this week: project \u{201c}shop-api\u{201d} (2 sessions) and project \u{201c}docs-site\u{201d} (1 session).".to_owned(),
            "- You have 3 accounts (2 Claude and 1 Codex): \u{201c}Work Max\u{201d} (Claude), \u{201c}Personal Max\u{201d} (Claude) and \u{201c}ChatGPT Plus\u{201d} (Codex).".to_owned(),
            "- The accounts you used most this week: \u{201c}Work Max\u{201d} (Claude, 2 sessions) and \u{201c}ChatGPT Plus\u{201d} (Codex, 1 session).".to_owned(),
            "- Your own acts, as Bot noticed them: You opened project \u{201c}shop-api\u{201d} 16 times over 3 weeks.".to_owned(),
            "- Bot noticed from what happened that account \u{201c}Work Max\u{201d} hit its usage limit 3 times over 9 days.".to_owned(),
            NOTHING_TOLD.to_owned(),
            format!("{FEED_LEAD}You dismissed \u{201c}usage\u{201d} posts in the feed 9 times over 9 days."),
        ]
    );
    // Something told: it leads, and no line says nothing was.
    let told = Told {
        facts: vec![("\u{201c}I like short answers\u{201d}".to_owned(), NOW)],
        ..Told::default()
    };
    let card = block(&told, &noticed, &w);
    assert!(card[0].starts_with("- You told Bot: "), "{card:?}");
    assert!(!card.iter().any(|l| l == NOTHING_TOLD), "{card:?}");
    // A small window shortens it from the bottom: the feed goes first.
    let short = fitted(&card, 200);
    assert!(short.len() < card.len());
    assert_eq!(short[..], card[..short.len()]);
}

/// 0.5.11 (the gate, must 54 on every fixture: "You have 3 accounts: 2
/// claude-code and 1 codex"): the card names each Account by its own
/// name with its tool marked apart, never a tool id read as a name; past
/// eight, how many of each tool only; a hidden name is never said.
#[test]
fn the_card_names_the_accounts_by_name_never_by_tool_id() {
    let said = lines(&Told::default(), &world());
    let accounts = said.iter().find(|l| l.contains("accounts")).unwrap();
    assert!(!accounts.contains("claude-code"), "{accounts}");
    let mut many = world();
    many.accounts = (1..=10)
        .map(|n| account(&format!("Seat {n}"), "codex"))
        .collect();
    many.accounts[0].name_hidden = true;
    let said = lines(&Told::default(), &many);
    let accounts = said.iter().find(|l| l.contains("accounts")).unwrap();
    assert_eq!(accounts, "- You have 10 accounts: 10 Codex.");
    // Of several tools, the most first.
    many.accounts[9] = account("Grok", "grok-build");
    many.accounts[8] = account("Claude", "claude-code");
    let said = lines(&Told::default(), &many);
    let accounts = said.iter().find(|l| l.contains("accounts")).unwrap();
    assert_eq!(
        accounts,
        "- You have 10 accounts: 8 Codex, 1 Claude and 1 Grok."
    );
}

/// The name comes first, then what was told, one line each, quoted as
/// the user's own words with when, cut at a word (Bot v3 §3.1: never
/// joined by "; ").
#[test]
fn the_name_and_what_was_told_lead_the_card() {
    let told = Told {
        name: Some("Sam".to_owned()),
        lang: None,
        facts: vec![
            ("\u{201c}I like short answers\u{201d}".to_owned(), NOW - DAY),
            ("\u{201c}I review pull requests in the morning, before standup, and only then start new work on anything else at all\u{201d}".to_owned(), NOW - 2 * DAY),
        ],

        ..Told::default()
    };
    let said = lines(&told, &world());
    assert_eq!(said[0], "- You told Bot your name is Sam.");
    assert!(
        said[1].starts_with("- You told Bot: \u{201c}I like short answers\u{201d} ("),
        "{said:?}"
    );
    assert!(
        said[2].starts_with("- You told Bot: \u{201c}I review"),
        "{said:?}"
    );
    assert!(said[2].contains("\u{2026}\u{201d} ("), "{said:?}");
    assert!(said.iter().all(|l| !l.contains("; ")), "{said:?}");
}

/// What was told leads, what Bot noticed follows the Accounts. The card
/// is fitted by shortening, never stripped: from its last line, the name
/// never.
#[test]
fn what_bot_noticed_is_on_the_card_and_it_shortens_from_the_end() {
    let told = Told {
        name: Some("Sam".to_owned()),
        lang: None,
        facts: vec![("\u{201c}I like short answers\u{201d}".to_owned(), NOW)],
        ..Told::default()
    };
    let noticed = Noticed {
        items: vec!["Account \u{201c}Work\u{201d} hit its limit 4 times since Monday".into()],
        feed: Vec::new(),
    };
    let card = block(&told, &noticed, &world());
    assert_eq!(
        card,
        [
            "- You told Bot your name is Sam.",
            "- You told Bot: \u{201c}I like short answers\u{201d} (just now).",
            "- The projects you worked in most this week: project \u{201c}shop-api\u{201d} (2 sessions) and project \u{201c}docs-site\u{201d} (1 session).",
            "- You have 3 accounts (2 Claude and 1 Codex): \u{201c}Work Max\u{201d} (Claude), \u{201c}Personal Max\u{201d} (Claude) and \u{201c}ChatGPT Plus\u{201d} (Codex).",
            "- Bot noticed from what happened that account \u{201c}Work\u{201d} hit its limit 4 times since Monday.",
        ]
    );
    let short = fitted(&card, 40);
    assert_eq!(short.first(), card.first());
    assert!(short.len() < card.len());
    assert!(
        !short.iter().any(|l| l.starts_with("- Bot noticed")),
        "{short:?}"
    );
    assert_eq!(fitted(&card, 1000), card);
}

/// The control run ("The user acted on …" said back as "they acted on
/// …"): the user's own acts are said to "you", under a lead that names
/// them theirs, never as "the user", "they" or "I" acting; anything else
/// Bot noticed keeps its lead, with how sure Bot is as the line says it.
#[test]
fn the_users_own_acts_are_said_to_them() {
    use super::user_card::{ACTS_LEAD, NOTICED_LEAD};
    let noticed = Noticed {
        items: vec![
            "You opened project \u{201c}web\u{201d} 18 times over 4 weeks (Bot is sure)".into(),
            "Account \u{201c}Team\u{201d} hit its limit 9 times over 5 weeks (Bot is sure)".into(),
        ],
        feed: vec![
            "You opened \u{201c}release\u{201d} posts in the feed 6 times over 6 days".into(),
        ],
    };
    let card = block(&Told::default(), &noticed, &World::default());
    assert_eq!(
        card,
        [
            format!(
                "{ACTS_LEAD}You opened project \u{201c}web\u{201d} 18 times over 4 weeks (Bot is sure)."
            ),
            format!(
                "{NOTICED_LEAD}account \u{201c}Team\u{201d} hit its limit 9 times over 5 weeks (Bot is sure)."
            ),
            NOTHING_TOLD.to_owned(),
            format!(
                "{FEED_LEAD}You opened \u{201c}release\u{201d} posts in the feed 6 times over 6 days."
            ),
        ]
    );
    for line in &card {
        let lower = line.to_lowercase();
        for wrong in ["the user acted", "they acted", "i acted", "the user opened"] {
            assert!(!lower.contains(wrong), "{line}");
        }
    }
}

/// How sure Bot is of what it noticed, a plain word from the confidence
/// the memory has: a clear pattern is sure, one on probation fairly sure.
#[test]
fn how_sure_is_a_plain_word() {
    use crate::features::ai::world::memories::sure_words;
    assert_eq!(sure_words(1.0), "sure");
    assert_eq!(sure_words(0.8), "sure");
    assert_eq!(sure_words(0.5), "fairly sure");
    assert_eq!(sure_words(0.3), "not sure yet");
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
        crate::features::bot::keyed::texts(
            &crate::features::bot::tools::app_reads::AppReads::new(&self.state, self.world.now_ms)
                .user_card(true),
        )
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
        Some("- You told Bot your name is Alex.")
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
            .any(|l| l == "- You asked for answers and reports in German."),
        "{card:?}"
    );
    assert!(
        !card.iter().any(|l| l.contains("- told")),
        "the language isn't a told note too: {card:?}"
    );
    // A tag without a name here is shown as the tag.
    let told = Told {
        lang: Some("tlh".to_owned()),
        ..Told::default()
    };
    assert_eq!(
        lines(&told, &World::default()),
        ["- You asked for answers and reports in tlh."]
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

/// 0.5.11 (the reviewer): the most used Accounts are counted by the folder
/// each session signs in with, so two Accounts with one name each keep
/// their own sessions.
#[test]
fn the_most_used_accounts_are_joined_by_folder_never_by_name() {
    let mut w = world();
    w.accounts = vec![account("Work", "claude-code"), account("Work", "codex")];
    w.accounts[1].folders = vec!["folder-work-codex".to_owned()];
    for (s, folder) in
        w.sessions
            .iter_mut()
            .zip(["folder-Work", "folder-Work", "folder-work-codex"])
    {
        s.folders = vec![folder.to_owned()];
    }
    let card = lines(&Told::default(), &w);
    let used = card
        .iter()
        .find(|l| l.starts_with("- The accounts you used most this week: "))
        .unwrap();
    assert_eq!(
        used,
        "- The accounts you used most this week: \u{201c}Work\u{201d} (Claude, 2 sessions) and \u{201c}Work\u{201d} (Codex, 1 session)."
    );
}

/// 0.5.11 (Bot v3 §3.6, item 7): the card's habit lines carry their
/// node's key and the projects' line each project's, in its order, from
/// where the lines are made; the request says the same text as before.
#[test]
fn the_cards_habit_and_project_lines_carry_their_nodes() {
    use super::keyed::{Keyed, texts};
    use super::user_card::{ACTS_LEAD, block_keyed};
    let with_id = |id: &str, project: &str, days_ago: i64| BotRowInfo {
        project_id: Some(format!("proj-{project}")),
        ..session(id, project, days_ago)
    };
    let world = World {
        sessions: vec![
            with_id("s1", "shop-api", 0),
            with_id("s2", "shop-api", 1),
            with_id("s3", "docs-site", 2),
        ],
        ..world()
    };
    let noticed = Noticed {
        items: vec![Keyed::new(
            "You opened project \u{201c}shop-api\u{201d} 16 times over 3 weeks",
            vec!["pattern:a".to_owned()],
        )],
        feed: Vec::new(),
    };
    let card = block_keyed(&Told::default(), &noticed, &world);
    let habit = card.iter().find(|l| l.text.starts_with(ACTS_LEAD)).unwrap();
    assert_eq!(habit.nodes, ["pattern:a"]);
    let projects = card
        .iter()
        .find(|l| l.text.contains("projects you worked in"))
        .unwrap();
    let want: Vec<String> = ["proj-shop-api", "proj-docs-site"]
        .iter()
        .map(|id| crate::features::ai::world::pack::entity_key("project", id).unwrap())
        .collect();
    assert_eq!(projects.nodes, want, "in the line's order");
    assert!(
        card.iter()
            .filter(|l| l != &habit && l != &projects)
            .all(|l| l.nodes.is_empty()),
        "{card:?}"
    );
    assert_eq!(block(&Told::default(), &noticed, &world), texts(&card));
}

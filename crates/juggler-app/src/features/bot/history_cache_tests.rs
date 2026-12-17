//! AJ-E3808 R1, R2: Bot's conversation is a registered cache entry,
//! listed with its size and its own switch (Bot), cleared by Clear cache
//! as by Clear the conversation (notes stay), and never removed by
//! anything the user didn't ask for: the budget's trim, a nearly full
//! disk, turning the cache off.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use std::sync::Arc;

use juggler_platform::room::DiskSpace;

use crate::features::ai::jobs::beta_key;
use crate::features::ai::models::Job;
use crate::features::bot::commands::{bot_ask_with, bot_count_impl};
use crate::features::bot::dto::{BotAskInput, BotOutcome};
use crate::features::bot::fake::Fake;
use crate::features::bot::tests::state;
use crate::features::cache;
use crate::state::AppState;

const GB: u64 = 1024 * 1024 * 1024;

fn ask(state: &Arc<AppState>, question: &str) -> BotOutcome {
    bot_ask_with(
        state,
        &BotAskInput {
            question: question.into(),
            scope: None,
            again: None,
            refs: Vec::new(),
            here: None,
            setup: None,
        },
        &Fake::new(),
    )
    .unwrap()
    .outcome
}

fn row(state: &Arc<AppState>) -> crate::features::cache::dto::CacheRowInfo {
    cache::status_impl(state)
        .unwrap()
        .caches
        .into_iter()
        .find(|row| row.key == super::ID)
        .expect("Bot's conversation is listed")
}

#[test]
fn the_conversation_is_listed_cleared_by_clear_cache_and_nothing_else() {
    let (_dir, state) = state();
    state
        .storage
        .lock()
        .unwrap()
        .app_settings()
        .set(&beta_key(Job::Bot), "1")
        .unwrap();
    cache::register_defaults(&state);
    assert_eq!(ask(&state, "what is 3+5"), BotOutcome::General);
    assert_eq!(
        crate::features::bot::tests::told(
            &state,
            "Remember: api is the payments agent",
            "api is the payments agent"
        )
        .outcome,
        BotOutcome::General
    );
    assert_eq!(bot_count_impl(&state).unwrap().questions, 2);

    // Listed in Settings › Advanced › Local cache, with its size and its
    // own switch.
    let listed = row(&state);
    assert_eq!(listed.name, "Bot's conversation");
    assert!(listed.bytes > 0, "its words counted: {listed:?}");
    assert_eq!(listed.entries, 1);
    assert!(listed.on, "Bot is on");
    assert_eq!(listed.own_switch.as_deref(), Some("Bot"));
    assert_eq!(listed.own_switch_pane.as_deref(), Some("AI"));

    // Nothing the user didn't ask for removes it.
    let entry = super::local_cache(&state);
    let items = entry.items(10);
    assert_eq!(entry.remove(&items[0]), 0, "never for the budget");
    state.cache.pass(Some(DiskSpace {
        free: GB,
        total: 1000 * GB,
    }));
    assert_eq!(
        bot_count_impl(&state).unwrap().questions,
        2,
        "a nearly full disk keeps it"
    );
    cache::set_on_impl(&state, false).unwrap();
    state.cache.pass(Some(DiskSpace {
        free: 500 * GB,
        total: 1000 * GB,
    }));
    assert_eq!(
        bot_count_impl(&state).unwrap().questions,
        2,
        "the cache off keeps it: Bot is its switch"
    );
    cache::set_on_impl(&state, true).unwrap();

    // Clear cache clears it, as Clear the conversation does: the note stays.
    cache::clear_impl(&state).unwrap();
    let after = bot_count_impl(&state).unwrap();
    assert_eq!(after.questions, 0, "Clear cache cleared the conversation");
    assert_eq!(after.memories, 1, "the user's note stays");
    assert!(entry.items(10).is_empty());
}

#[test]
fn with_bot_off_it_says_so() {
    let (_dir, state) = state();
    // D-157 (amended): on unless the user turned it off.
    assert!(super::local_cache(&state).is_on(), "never touched: on");
    state
        .storage
        .lock()
        .unwrap()
        .app_settings()
        .set(&beta_key(Job::Bot), "0")
        .unwrap();
    let entry = super::local_cache(&state);
    assert!(!entry.is_on());
    assert!(entry.items(10).is_empty(), "nothing asked, nothing kept");
}

/// AJ-E3808 R4: a turn keeps each record's id and its state then, never
/// what an agent wrote (a session's last message, a quote).
#[test]
fn a_kept_turn_holds_ids_and_states_never_agent_words() {
    use crate::features::bot::dto::{BotRowKind, BotState};
    let mut row = crate::features::bot::world::tests_support::row(
        BotRowKind::Session,
        "web",
        Some(BotState::AsksYou),
    );
    row.id = "s-web".into();
    row.quote = Some("Allow edits to 3 files in auth/?".into());
    let kept = crate::features::bot::history::cites_json(&[row]);
    assert!(kept.contains("s-web"), "{kept}");
    assert!(!kept.contains("Allow edits"), "no agent words kept: {kept}");
}

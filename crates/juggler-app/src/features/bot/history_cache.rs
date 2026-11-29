//! AJ-E3808 R1, R2 (D-58): Bot's one conversation in the registered
//! cache. Settings › Advanced › Local cache lists it with its size, and
//! Clear cache clears it, as Bot's own Clear the conversation does
//! (secure delete, the WAL folded, a staged backup dropped; notes and
//! watches stay).
//!
//! Unlike the other caches, it can't be rebuilt: it is the user's own
//! words. So nothing removes it but a clear the user asks for: the
//! budget's trim and a nearly full disk never do (its own bound, 20 MB,
//! drops the oldest topics, `ChatHistory::append`), and turning the
//! cache off leaves it, because Bot is its own switch (Settings › AI ›
//! Models): with Bot off, no question is asked and nothing is written.

use std::path::PathBuf;
use std::sync::{Arc, Weak};
use std::time::{Duration, UNIX_EPOCH};

use crate::features::ai::jobs::beta_key;
use crate::features::ai::models::Job;
use crate::features::cache::{About, Item, LocalCache, OwnSwitch, Trim};
use crate::state::AppState;

/// Its key.
pub const ID: &str = "bot-conversation";

/// The most turns read to measure it (its 20 MB bound holds fewer).
const MEASURE_MAX: u32 = 20_000;

/// The entry to register.
#[must_use]
pub fn local_cache(state: &Arc<AppState>) -> Arc<dyn LocalCache> {
    Arc::new(BotConversation {
        state: Arc::downgrade(state),
        location: state.data_dir.join(ID),
        about: About {
            id: ID,
            name: "Bot's conversation",
            speeds_up: "Bot's one conversation, on this computer only: your questions and its answers, with the records they cite, so follow-ups and search in it work.",
            slower: "Every question and answer you asked Bot is deleted from this computer, as Clear the conversation does; your notes and watches stay. You can't undo this.",
            trim: Trim::Partly,
            own_switch: Some(OwnSwitch {
                name: "Bot",
                pane: "AI",
                section: "ai",
            }),
            max_entries: None,
            shaped_by: &[],
        },
    })
}

struct BotConversation {
    state: Weak<AppState>,
    location: PathBuf,
    about: About,
}

/// The words the conversation keeps, as its bound counts them, and its
/// newest turn's time.
fn measured(state: &AppState) -> Option<(u64, i64)> {
    let storage = state.storage.lock().ok()?;
    let chat = storage.chat();
    let mut bytes: u64 = 0;
    let mut newest = None;
    let mut before: Option<(i64, String)> = None;
    let mut read = 0;
    loop {
        let page = chat
            .page(before.as_ref().map(|(at, id)| (*at, id.as_str())), 50)
            .ok()?;
        for turn in &page.turns {
            newest = newest.max(Some(turn.at_ms));
            let words = turn.question.len()
                + turn.shown.as_ref().map_or(0, String::len)
                + turn.cites.len()
                + turn.entities.len();
            bytes = bytes.saturating_add(u64::try_from(words).unwrap_or(u64::MAX));
        }
        read += u32::try_from(page.turns.len()).unwrap_or(u32::MAX);
        let Some(oldest) = page.turns.last() else {
            break;
        };
        if !page.more || read >= MEASURE_MAX {
            break;
        }
        before = Some((oldest.at_ms, oldest.id.clone()));
    }
    newest.map(|at| (bytes, at))
}

impl LocalCache for BotConversation {
    fn about(&self) -> &About {
        &self.about
    }

    fn location(&self) -> PathBuf {
        self.location.clone()
    }

    fn items(&self, _limit: usize) -> Vec<Item> {
        // One entry: the conversation, inside AI Juggler's own store.
        self.state
            .upgrade()
            .and_then(|state| measured(&state))
            .map(|(bytes, at_ms)| Item {
                path: self.location.clone(),
                bytes,
                used: UNIX_EPOCH + Duration::from_millis(u64::try_from(at_ms).unwrap_or_default()),
            })
            .into_iter()
            .collect()
    }

    fn is_on(&self) -> bool {
        self.state.upgrade().is_some_and(|state| {
            let stored = state.app_setting(&beta_key(Job::Bot));
            crate::features::ai::jobs::switch_on(&crate::features::ai::jobs::BOT, stored.as_deref())
        })
    }

    /// Never for the budget: it is the user's own words (the module).
    fn remove(&self, _item: &Item) -> u64 {
        0
    }

    fn clear(&self) -> std::io::Result<()> {
        let Some(state) = self.state.upgrade() else {
            return Ok(());
        };
        super::commands::bot_clear_impl(&state)
            .map(|_| ())
            .map_err(|error| std::io::Error::other(error.to_string()))
    }
}

#[cfg(test)]
#[path = "history_cache_tests.rs"]
mod tests;

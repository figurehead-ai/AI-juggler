//! D-175: the report's facts for a session in the user's own apps (one AI
//! Juggler didn't start, by its source key). Reports cover every session:
//! "one report across your accounts" left out every session of a user who
//! works in their own apps, so no report was ever due (0.5.6 G45 had kept
//! them to the feed's conversation items, which stay as they are).
//!
//! Each is named as its rail row names it, attributed to its app and
//! account, and read for the turns that ended in the window behind the
//! same gates as AI Juggler's own sessions: Last messages on, and its
//! tool's adapter declaring turn ends for its kind.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use super::rollup::{AgentFacts, DigestAuthorInfo, Window};
use super::turn_facts;
use crate::features::conversations::dto::ConversationInfo;
use crate::features::feed::turns::Budget;
use crate::features::observe::Observed;
use crate::state::AppState;

/// The window's facts of `row` (the session `key`, with its `events`).
pub(super) fn facts(
    state: &Arc<AppState>,
    row: &ConversationInfo,
    key: String,
    events: Vec<(i64, Observed)>,
    window: Window,
    budget: &Budget,
) -> AgentFacts {
    let now = crate::commands::now_millis();
    let desktop = row
        .app
        .as_deref()
        .is_some_and(|app| !app.starts_with("cli:"))
        || row.started_in.is_some();
    let turns = if crate::features::conversations::last_messages::enabled(state)
        && crate::features::review::read::sees_turn_ends(state, &row.tool, row.started_in.is_some())
    {
        state
            .conversations
            .path_of(&row.account_id, &row.id)
            .map_or_else(Vec::new, |path| {
                let at_work = row.state.as_deref() == Some("working");
                turn_facts::read(&path, window, at_work, budget)
            })
    } else {
        Vec::new()
    };
    AgentFacts {
        name: crate::features::notifications::needs::conversation_name(row, now),
        author: DigestAuthorInfo {
            provider: Some(row.tool.clone()),
            folder: Some(row.account_id.clone()),
            folder_label: Some(row.account_label.clone()).filter(|label| !label.is_empty()),
            desktop,
        },
        files: None,
        turns,
        session: key,
        events,
    }
}

/// The sessions in the user's own apps among the window's, by key.
pub(super) fn rows_of(
    state: &Arc<AppState>,
    events: &BTreeMap<String, Vec<(i64, Observed)>>,
) -> HashMap<String, ConversationInfo> {
    crate::features::sessions::seen::outside_of(state, events.keys().map(String::as_str))
}

/// The open sessions in the user's own apps that didn't change in the
/// window (each counts as quiet, as an AI Juggler session does).
pub(super) fn quiet(
    state: &Arc<AppState>,
    events: &BTreeMap<String, Vec<(i64, Observed)>>,
) -> usize {
    crate::features::sessions::seen::outside_open(state)
        .iter()
        .filter(|row| !events.contains_key(&crate::features::sessions::seen::key_of(row)))
        .count()
}

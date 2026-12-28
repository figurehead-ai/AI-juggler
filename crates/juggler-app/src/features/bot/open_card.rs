//! 0.5.11 (the coordinator's ruling on the seeded-card run): a card stays
//! open until it is answered. The real model never called `forget` on
//! "yes" because the request didn't say a card was open; and a turn that
//! didn't call it dropped the card for good (only the latest turn holds
//! one). So the open card is named in the request's screen part, with the
//! never-cut lines, and a turn that doesn't close it carries it on.
//!
//! What closes it: its tool's own outcome (forgotten, kept), Keep it on
//! the card, another card taking its place, and the New topic button.
//! Every close is logged with its reason. A topic change Bot only guesses
//! never closes it.

use std::sync::Arc;

use juggler_core::storage::memory::{Actor, NewEvent, Stream, Turn};

use super::agent::{RunEnd, StepKind};
use super::dto::BotCard;
use super::history::{Carried, Meta};
use crate::state::AppState;

/// The card the conversation's last turn holds, still open.
#[derive(Clone, Debug, PartialEq)]
pub struct OpenCard {
    /// The turn holding it.
    pub turn: String,
    /// The card.
    pub card: BotCard,
    /// A bare yes may answer it: the turn showed it new, or the user's
    /// message on that turn was about it too.
    pub fresh: bool,
}

/// The card `turns`' newest (newest first, one topic) holds, if any.
#[must_use]
pub fn of(turns: &[Turn]) -> Option<OpenCard> {
    let last = turns.first()?;
    let meta = serde_json::from_str::<Meta>(&last.entities).ok()?;
    let card = meta.card?;
    Some(OpenCard {
        turn: last.id.clone(),
        card,
        fresh: meta.carried.is_none_or(|c| c.about),
    })
}

/// The open card with only the memories still kept: one forgotten by the
/// card's own Forget button or on What Bot remembers is gone from it.
/// `read` reads a memory's words by key; only a read that says it is
/// gone (`Ok(None)`) drops it, and a failed read keeps it. With none
/// left the card is closed (logged `forgotten_elsewhere`), so a later
/// forget is a new ask. 0.5.11 (the coordinator's reading of 2ac371cc9:
/// the button forgot, the card was carried on, and every later forget was
/// refused against the gone keys).
pub fn still_kept(
    state: &Arc<AppState>,
    open: OpenCard,
    read: &dyn Fn(&str) -> Result<Option<String>, crate::features::ai::tools::ToolError>,
) -> Option<OpenCard> {
    let BotCard::Forget { keys, more } = &open.card else {
        return Some(open);
    };
    let left: Vec<String> = keys
        .iter()
        .filter(|key| !matches!(read(key), Ok(None)))
        .cloned()
        .collect();
    if left.len() == keys.len() {
        return Some(open);
    }
    if left.is_empty() {
        log_closed(state, &open.turn, "forgotten_elsewhere");
        return None;
    }
    let more = *more;
    Some(OpenCard {
        card: BotCard::Forget { keys: left, more },
        ..open
    })
}

/// The open forget card's keys, and whether a bare yes may answer it;
/// none for no forget card.
#[must_use]
pub fn forget_keys(open: Option<&OpenCard>) -> (Vec<String>, bool) {
    match open {
        Some(OpenCard {
            card: BotCard::Forget { keys, .. },
            fresh,
            ..
        }) => (keys.clone(), *fresh),
        _ => (Vec::new(), true),
    }
}

/// The request's line for an open card: what it asks, its buttons, and
/// both ways on (the message may answer it, or ask something else).
/// `text_of` reads a memory's words by key. Built from the card, so each
/// kind that stays open adds its arm here; the others aren't carried.
#[must_use]
pub fn line(card: &BotCard, text_of: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    match card {
        BotCard::Forget { keys, .. } => {
            let said: Vec<String> = keys
                .iter()
                .filter_map(|key| text_of(key))
                .map(|text| format!("\u{201c}{text}\u{201d}"))
                .collect();
            let asks = match said.len() {
                0 => return None,
                1 => format!(
                    "Bot asked whether to forget {} (Forget, Keep it)",
                    said.join("")
                ),
                _ => format!(
                    "Bot asked which to forget: {} (Forget on each, Keep them all)",
                    said.join(", ")
                ),
            };
            Some(format!(
                "Open card: {asks}. If the user's message answers that, call forget with their words. If it asks something else, answer that."
            ))
        }
        BotCard::BackgroundJob | BotCard::ReportPrefs { .. } | BotCard::Setup { .. } => None,
    }
}

/// Whether a card of this kind stays open past its turn (it has a line).
#[must_use]
pub fn stays_open(card: &BotCard) -> bool {
    line(card, &|_| Some(String::new())).is_some()
}

/// Why this turn's run closed `open`, by its tool's own outcome; none
/// when it didn't.
#[must_use]
pub fn closed_by(end: &RunEnd, open: &OpenCard) -> Option<&'static str> {
    let BotCard::Forget { .. } = open.card else {
        return None;
    };
    end.steps
        .iter()
        .filter(|step| step.kind == Some(StepKind::Tool) && step.tool.as_deref() == Some("forget"))
        .find_map(|step| {
            super::tools::forget::CLOSES_CARD
                .iter()
                .find(|(key, _)| *key == step.line.key)
                .map(|(_, why)| *why)
        })
}

/// The card this turn shows: its own new one (the open one, if another,
/// is replaced), else the open one carried on unless the run closed it.
/// `about`: the user's message read as about the open card. Each close
/// is logged.
pub fn this_turns(
    state: &Arc<AppState>,
    meta: &mut Meta,
    new: Option<BotCard>,
    end: &RunEnd,
    open: Option<&OpenCard>,
    about: &dyn Fn(&OpenCard) -> bool,
) {
    let Some(open) = open else {
        meta.card = new;
        return;
    };
    if let Some(card) = new {
        if card != open.card {
            log_closed(state, &open.turn, "replaced");
        }
        meta.card = Some(card);
        return;
    }
    if let Some(why) = closed_by(end, open) {
        log_closed(state, &open.turn, why);
        return;
    }
    if !stays_open(&open.card) {
        // Not a kind that stays open: it was this turn's to answer.
        return;
    }
    meta.carried = Some(Carried { about: about(open) });
    meta.card = Some(open.card.clone());
}

/// Carries `open` onto the turn `turn` a run didn't answer (stopped, or a
/// form opened instead): its card stays on screen.
pub fn carry_onto(state: &Arc<AppState>, turn: &str, open: Option<&OpenCard>) {
    let Some(open) = open else {
        return;
    };
    if !stays_open(&open.card) {
        return;
    }
    let Ok(storage) = state.storage.lock() else {
        return;
    };
    let chat = storage.chat();
    let Ok(Some(kept)) = chat.turn(turn) else {
        return;
    };
    let mut meta: Meta = serde_json::from_str(&kept.entities).unwrap_or_default();
    if meta.card.is_some() {
        return;
    }
    meta.card = Some(open.card.clone());
    meta.carried = Some(Carried::default());
    let _ = chat.annotate(
        turn,
        &serde_json::to_string(&meta).unwrap_or_else(|_| "{}".to_owned()),
    );
}

/// Logs the card on `turn` closed, with `why` (`forgotten`, `kept`,
/// `replaced`, `keep_it`, `new_topic`, `forgotten_elsewhere`).
pub fn log_closed(state: &Arc<AppState>, turn: &str, why: &'static str) {
    let Ok(storage) = state.storage.lock() else {
        return;
    };
    let _ = append_closed(&storage, state.notifier.clock().now, turn, why);
}

/// The `card_closed` event, on a store already held.
///
/// # Errors
///
/// The log can't be written.
pub fn append_closed(
    storage: &juggler_core::storage::Storage,
    now: i64,
    turn: &str,
    why: &'static str,
) -> Result<(), juggler_core::storage::memory::MemoryError> {
    let actor = if matches!(why, "keep_it" | "new_topic") {
        Actor::User
    } else {
        Actor::App
    };
    let mut event = NewEvent::new(now, Stream::Chat, "card_closed", actor);
    event.subject = Some(("chat_turn", turn.to_owned()));
    event.payload = serde_json::json!({ "reason": why });
    storage.ai_log().append(&event, None).map(|_| ())
}

//! Other apps' conversations in the feed (D-118 R1, the conversation
//! index; AJ-E3705): the Claude app's Code tab, the Codex app, a
//! terminal the user opened. Each turn that ended is a post of its own,
//! as an AI Juggler session's turns are: a `finished` item at the time
//! its transcript gives (so a turn that ended while AI Juggler was closed
//! is told at its own time, never as a live one), with what the turn was
//! ([`super::turns`]: the request, the agent's words, its calls, its
//! tests) and one card per conversation (its turns thread under it).
//!
//! Only a tool whose adapter declares the turn ends of that kind of App
//! (`review::read::sees_turn_ends`) is read, and only while Last
//! messages is on. Otherwise, or when the transcript can't be read (gone,
//! stored compressed, past the page's time), the conversation is the
//! honest fallback: one `worked` item at its last activity, saying only
//! that.
//!
//! **Paging.** A source gives its newest items strictly before the page's
//! start. A conversation's turns run up to its last activity, so one
//! still at work after the start may hold turns before it: each
//! conversation is ranked by the newest thing it can hold before the
//! start (its kept turn ends when its file is unchanged, else its last
//! activity, at most the start), and read in that order until the page
//! has its items and no conversation left can hold a newer one.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

use juggler_core::storage::feed::FeedKey;

use super::dto::{FeedAuthorInfo, FeedFactsInfo, FeedItemInfo};
use super::items::{SAME_VERB_MS, category_of, in_chip};
use super::page::{Ask, CONVERSATIONS, Placed, Read};
use super::turns::{Budget, TurnEnd};
use crate::error::AppResult;
use crate::features::conversations::Conversation;
use crate::features::conversations::dto::ConversationInfo;
use crate::features::conversations::last_messages;
use crate::features::notifications::centre::NoticeTarget;
use crate::features::review::read::sees_turn_ends;
use crate::state::AppState;

/// How many of a page's chunks of candidates are ranked and copied at a
/// time (most pages read one chunk).
const CHUNKS: usize = 4;

/// A stable row id for a conversation's item (it has no row of its own):
/// FNV-1a of its account, its id and its turn, kept positive.
fn rowid_of(account: &str, id: &str, turn: Option<u64>) -> i64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let turn = turn.map(u64::to_le_bytes);
    for byte in account
        .bytes()
        .chain([0])
        .chain(id.bytes())
        .chain(turn.iter().flatten().copied())
    {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    i64::try_from(hash >> 1).unwrap_or(i64::MAX)
}

/// Whether the conversation's turn ends are read: its tool's adapter
/// declares them for its kind (the review's `locate` rule: started in a
/// desktop app, else a terminal's).
fn seen(state: &AppState, conversation: &Conversation) -> bool {
    sees_turn_ends(
        state,
        &conversation.tool,
        conversation.summary.started_in.is_some(),
    )
}

/// An item of `row`: its `kind` at `at_ms`, before the kind's own fields.
fn base(row: &ConversationInfo, turn_ends: bool, kind: &str, at_ms: i64) -> FeedItemInfo {
    let desktop = row
        .app
        .as_deref()
        .is_some_and(|app| !app.starts_with("cli:"))
        || row.started_in.is_some();
    let folder_name = row
        .cwd
        .as_deref()
        .and_then(|cwd| std::path::Path::new(cwd).file_name())
        .map(|name| name.to_string_lossy().into_owned());
    let conversation = format!("c:{}:{}", row.account_id, row.id);
    FeedItemInfo {
        id: conversation.clone(),
        at_ms,
        kind: kind.to_owned(),
        category: category_of(kind).to_owned(),
        level: 0,
        mine: false,
        coalesce: Some(conversation),
        rollup: None,
        rollup_window_ms: SAME_VERB_MS,
        scope: Some(format!("f:{}", row.account_id)),
        author: FeedAuthorInfo {
            kind: "app".to_owned(),
            name: None,
            provider: Some(row.tool.clone()),
            folder: Some(row.account_id.clone()),
            folder_label: Some(row.account_label.clone()).filter(|label| !label.is_empty()),
            desktop,
            turn_ends,
            app: row.app.clone(),
        },
        subject: row
            .title
            .clone()
            .or(folder_name)
            .unwrap_or_else(|| "A conversation".to_owned()),
        facts: FeedFactsInfo {
            project_id: row.project_id.clone(),
            cwd: row.cwd.clone(),
            ..FeedFactsInfo::default()
        },
        target: NoticeTarget {
            conversation_id: Some(row.id.clone()),
            account_id: Some(row.account_id.clone()),
            project_id: row.project_id.clone(),
            ..NoticeTarget::default()
        },
        digest: None,
    }
}

fn rollup(kind: &str, row: &ConversationInfo, level: u8) -> String {
    format!(
        "v:{kind}:{}:{}:L{level}",
        row.account_id,
        row.project_id.as_deref().unwrap_or("-")
    )
}

/// The honest fallback: one conversation as a `worked` item at its last
/// activity, saying only that (its turns aren't read: see the module).
#[must_use]
pub fn item_of(row: &ConversationInfo, turn_ends: bool) -> Option<Placed> {
    let at_ms = row.last_activity_ms?;
    let key = FeedKey {
        at_ms,
        source: CONVERSATIONS,
        rowid: rowid_of(&row.account_id, &row.id, None),
    };
    let mut item = base(row, turn_ends, "worked", at_ms);
    // Part B's fallback says how long it was busy: its first and last
    // lines' times, from the index (nothing read).
    item.facts.duration_ms = row
        .started_ms
        .map(|started| at_ms - started)
        .filter(|ms| *ms > 0);
    item.rollup = Some(rollup("worked", row, 0));
    Some((key, item))
}

/// One of the conversation's turns that ended, as a `finished` item (an
/// AI Juggler session's turn end is one too: a note, level 1). 0.5.5
/// J18: the conversation's newest turn, stopped by its tool at a limit,
/// waits on the user (level 2: switch, or wait for the reset); an older
/// stop is history, a note.
#[must_use]
pub fn turn_item(row: &ConversationInfo, end: &TurnEnd) -> Placed {
    let key = FeedKey {
        at_ms: end.at_ms,
        source: CONVERSATIONS,
        rowid: rowid_of(&row.account_id, &row.id, Some(end.offset)),
    };
    let mut item = base(row, true, "finished", end.at_ms);
    item.id = format!("c:{}:{}:{}", row.account_id, row.id, end.offset);
    let waits = end.last && end.facts.limit.is_some();
    item.level = if waits { 2 } else { 1 };
    item.rollup = Some(rollup("finished", row, item.level));
    item.facts.turn = Some(end.facts.clone());
    (key, item)
}

/// The conversation's items before `start`: its turns that ended, read
/// from its transcript when `read` (the gates passed: its turn ends are
/// `seen` and Last messages is on); else, or when none can be read, the
/// fallback at its last activity when that is before `start`.
fn items_of(
    conversation: &Conversation,
    row: &ConversationInfo,
    start: i64,
    seen: bool,
    read: Option<&Budget>,
) -> Vec<Placed> {
    let at_work = matches!(row.state.as_deref(), Some("working" | "asks_you"));
    if let Some(budget) = read
        && let Some(ends) = super::turns::ends_while(&conversation.path, budget, at_work)
    {
        let told: Vec<&TurnEnd> = ends.iter().filter(|end| end.ended(at_work)).collect();
        if !told.is_empty() {
            return told
                .into_iter()
                .filter(|end| end.at_ms < start)
                .map(|end| turn_item(row, end))
                .collect();
        }
    }
    item_of(row, seen)
        .filter(|(key, _)| key.at_ms <= start)
        .into_iter()
        .collect()
}

/// The newest time a conversation can hold an item before `start` (the
/// module's paging), `None` when it can hold none.
fn ranked(conversation: &Conversation, start: i64, read: bool) -> Option<i64> {
    let last = conversation.summary.last_ms?;
    if last <= start {
        return Some(last);
    }
    if !read {
        return None;
    }
    match super::turns::kept(&conversation.path) {
        Some(ends) => ends
            .iter()
            .rev()
            .map(|end| end.at_ms)
            .find(|at| *at < start),
        None => Some(start),
    }
}

/// The conversations past `before` that `ask` keeps, at most `limit`;
/// `budget` is the page's time for transcripts not read yet.
///
/// # Errors
///
/// The typed storage error; a poisoned lock.
pub fn read(
    state: &Arc<AppState>,
    before: Option<FeedKey>,
    ask: &Ask,
    limit: usize,
    budget: &Budget,
) -> AppResult<Read> {
    if ask.scope.pool.is_some()
        || ask
            .category
            .as_deref()
            .is_some_and(|chip| !in_chip("worked", chip) && !in_chip("finished", chip))
    {
        return Ok(Read::default());
    }
    let start = before.map_or(i64::MAX, |key| key.at_ms);
    let on = last_messages::enabled(state);
    let limit = limit.max(1);
    // AJ-E805 R3: the candidates a few chunks at a time, the ones read left
    // out of the next (a read changes what a conversation ranks), never
    // every conversation on the Mac copied and sorted.
    let mut done: HashSet<PathBuf> = HashSet::new();
    let next = |done: &HashSet<PathBuf>| {
        state.conversations.top_where(
            |c| {
                c.summary.last_ms.is_some_and(|last| {
                    last <= start || (on && c.summary.started_ms.unwrap_or(last) < start)
                })
            },
            |conversation| {
                if done.contains(&conversation.path) {
                    return None;
                }
                let seen = seen(state, conversation);
                ranked(conversation, start, on && seen).map(|rank| (rank, seen))
            },
            limit * CHUNKS,
        )
    };
    let (mut order, mut total) = next(&done)?;
    let mut at = 0;
    let mut items: Vec<Placed> = Vec::new();
    loop {
        if at == order.len() {
            if total <= order.len() {
                break;
            }
            (order, total) = next(&done)?;
            at = 0;
            if order.is_empty() {
                break;
            }
        }
        if items.len() >= limit {
            items.sort_by_key(|(key, _)| std::cmp::Reverse(*key));
            if order[at].0 < items[limit - 1].0.at_ms {
                break;
            }
        }
        let chunk = &order[at..(at + limit).min(order.len())];
        at += chunk.len();
        done.extend(chunk.iter().map(|(_, _, c)| c.path.clone()));
        let conversations: Vec<Conversation> = chunk.iter().map(|(_, _, c)| c.clone()).collect();
        let rows = crate::features::conversations::commands::feed_rows(state, conversations)?;
        for ((_, seen, conversation), row) in chunk.iter().zip(rows) {
            let Some(row) = row else { continue };
            let kept = ask
                .scope
                .project
                .as_ref()
                .is_none_or(|id| row.project_id.as_ref() == Some(id))
                && ask
                    .scope
                    .folders
                    .as_ref()
                    .is_none_or(|folders| folders.contains(&row.account_id));
            if kept {
                items.extend(items_of(
                    conversation,
                    &row,
                    start,
                    *seen,
                    (on && *seen).then_some(budget),
                ));
            }
        }
    }
    let full = total > at || items.len() > limit;
    items.retain(|(key, _)| before.is_none_or(|start| *key < start));
    items.sort_by_key(|(key, _)| std::cmp::Reverse(*key));
    items.truncate(limit);
    with_runway(state, &mut items);
    Ok(Read { items, full })
}

/// 0.5.5 J18: a stop whose tool's record names no reset (Codex writes
/// none beside its error, and its reading at the stop is empty) takes the
/// Account's runway's, where the runway already has it: the window its
/// newest reading at or before the stop (within the week) found used up,
/// resetting after the stop (the later of the two when both are). Only
/// a waiting stop (L2) is looked up; nothing is guessed.
fn with_runway(state: &AppState, items: &mut [Placed]) {
    use juggler_core::quota::{WEEK_MS, WindowKind};
    const SLACK_MS: i64 = 60_000;
    let wanted = |item: &FeedItemInfo| {
        item.level >= 2
            && item
                .facts
                .turn
                .as_ref()
                .and_then(|turn| turn.limit.as_ref())
                .is_some_and(|limit| limit.resets_at_ms.is_none())
    };
    if !items.iter().any(|(_, item)| wanted(item)) {
        return;
    }
    let Ok(storage) = state.storage.lock() else {
        return;
    };
    for (_, item) in items.iter_mut().filter(|(_, item)| wanted(item)) {
        let stopped = item.at_ms;
        let Some(account) = item.target.account_id.clone() else {
            continue;
        };
        let Some(limit) = item
            .facts
            .turn
            .as_mut()
            .and_then(|turn| turn.limit.as_mut())
        else {
            continue;
        };
        let kinds: &[WindowKind] = match limit.window.as_deref() {
            None => &[WindowKind::FiveHour, WindowKind::Weekly { anchor_ms: None }],
            Some("five_hour") => &[WindowKind::FiveHour],
            Some("weekly") => &[WindowKind::Weekly { anchor_ms: None }],
            Some(_) => &[],
        };
        let spent = kinds
            .iter()
            .filter_map(|kind| {
                let samples = storage
                    .usage()
                    .sourced_samples_since(&account, *kind, stopped - WEEK_MS)
                    .ok()?;
                let (sample, _) = samples
                    .into_iter()
                    .filter(|(sample, _)| sample.ts <= stopped + SLACK_MS)
                    .max_by_key(|(sample, _)| sample.ts)?;
                let reset = sample.resets_at.filter(|reset| *reset > stopped)?;
                (sample.used_pct >= 99.5).then_some((*kind, reset))
            })
            .max_by_key(|(_, reset)| *reset);
        if let Some((kind, reset)) = spent {
            limit.window = Some(kind.as_str().to_owned());
            limit.resets_at_ms = Some(reset);
        }
    }
}

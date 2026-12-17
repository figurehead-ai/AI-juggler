//! AJ-E1802: what the user sees and does with messages in AI Juggler.
//!
//! - A pool's threads, or a session's, one page at a time; a thread's
//!   messages, newest page first (shown oldest first), with where each is
//!   for each recipient and whether the user can Deliver it.
//! - The user writes to a member or the whole pool (with Deliver, or
//!   not), delivers one message, pauses, stops or resumes a thread, pauses
//!   or resumes a pool's messages, searches them, and links pools.
//!
//! Reading a thread marks the messages to the user as read. Nothing here
//! types into a terminal: Deliver queues for a driven session's next turn
//! boundary ([`super::delivery`]).

use std::collections::HashSet;
use std::sync::Arc;

use juggler_core::model::SessionId;
use juggler_core::storage::{Message, RecipientState, SENDER_USER, Storage, Thread, ThreadState};

use super::dto::{
    ComposeInput, MessageInfo, PauseInfo, RecipientInfo, ThreadInfo, ThreadPage, ThreadsPage,
};
use super::send::{Author, Outgoing, send};
use super::{NamesNow, refs_of, session_now};
use crate::commands::lock_storage_arc;
use crate::error::{AppError, AppResult};
use crate::paging::{PageRequest, fetch_limit, page_by_seq};
use crate::state::AppState;

/// A page of threads.
pub const THREADS_PAGE: u32 = 30;
/// A page of a thread's messages.
pub const MESSAGES_PAGE: u32 = 30;

fn first_line(text: &str) -> String {
    let line = text.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    juggler_core::messaging::one_line(line, 140)
}

/// A thread as a row.
fn thread_info(storage: &Storage, now: &NamesNow, thread: Thread, pool_name: &str) -> ThreadInfo {
    let repo = storage.messages();
    let recent = repo
        .thread_messages(&thread.id, None, 20)
        .unwrap_or_default();
    let mut people: Vec<String> = Vec::new();
    for message in recent.iter().rev() {
        let mut names = vec![now.of(&message.sender_ref, &message.sender_name)];
        names.extend(
            repo.recipients(&message.id)
                .unwrap_or_default()
                .into_iter()
                .map(|r| now.of(&r.recipient_ref, &r.recipient_name)),
        );
        for name in names {
            if !people.contains(&name) {
                people.push(name);
            }
        }
    }
    let unread = repo
        .inbox(
            &[SENDER_USER.to_owned()],
            &[RecipientState::Unread],
            Some(&thread.id),
            None,
            200,
        )
        .map_or(0, |rows| u32::try_from(rows.len()).unwrap_or(u32::MAX));
    let last = recent.first();
    ThreadInfo {
        pool_name: pool_name.to_owned(),
        people,
        hop_cap: super::delivery::hop_cap(storage, &thread.pool_id),
        state: thread.state.as_str().to_owned(),
        last_from: last
            .map(|m| now.of(&m.sender_ref, &m.sender_name))
            .unwrap_or_default(),
        // D-25: a task an agent names by its id reads as its title.
        last_line: last
            .map(|m| crate::features::tasks::words::name_tasks(storage, &first_line(&m.body)))
            .unwrap_or_default(),
        unread,
        id: thread.id,
        pool_id: thread.pool_id,
        subject: crate::features::tasks::words::name_tasks(storage, &thread.subject),
        count: thread.count,
        hop: thread.hop,
        state_reason: thread.state_reason,
        updated_at_ms: thread.updated_at,
    }
}

/// Where a message is for one recipient, and what Deliver does.
fn recipient_info(
    state: &Arc<AppState>,
    storage: &Storage,
    now: &NamesNow,
    thread_open: bool,
    recipient: juggler_core::storage::Recipient,
) -> RecipientInfo {
    let session = session_now(storage, &recipient.recipient_ref);
    let desktop = session
        .as_ref()
        .is_some_and(|session| juggler_core::storage::attested::is_attested_id(session.as_str()));
    let driven = session
        .as_ref()
        .is_some_and(|session| super::reachable(state, storage, session));
    let waiting = matches!(
        recipient.state,
        RecipientState::Unread | RecipientState::Read
    );
    let user = recipient.recipient_ref == SENDER_USER;
    let name = now.of(&recipient.recipient_ref, &recipient.recipient_name);
    let (deliverable, how) = match (user, recipient.state, &session) {
        (true, _, _) => (false, "To you".to_owned()),
        (_, RecipientState::Queued, _) => (false, "Goes in at its next turn".to_owned()),
        (_, RecipientState::Delivered, _) => (false, "Started its turn".to_owned()),
        (_, RecipientState::Held, _) => (false, "Waits on your OK".to_owned()),
        (_, RecipientState::Refused, _) => (false, "Not sent".to_owned()),
        (_, RecipientState::Acked, _) => (false, "It handled it".to_owned()),
        _ if !thread_open => (false, "The thread is paused or stopped".to_owned()),
        // AJ-E3013 (run 3): a desktop session reads its messages through
        // AI Juggler's connector; the person's Deliver wakes it.
        (_, _, Some(_)) if desktop => (
            waiting,
            "It reads its messages through AI Juggler's connector at its next turn: Deliver wakes it for this".to_owned(),
        ),
        (_, _, Some(_)) if driven => (
            waiting,
            "Deliver puts it in as its next prompt, between turns".to_owned(),
        ),
        (_, _, Some(_)) => (
            false,
            "Runs in a terminal AI Juggler can't type into: it reads its messages on its next turn"
                .to_owned(),
        ),
        (_, _, None) => (
            waiting,
            "Not running: Deliver gives it this as its next prompt when you resume it".to_owned(),
        ),
    };
    RecipientInfo {
        id: recipient.recipient_ref,
        name,
        session_id: session.map(|s| s.to_string()),
        state: recipient.state.as_str().to_owned(),
        via: recipient.via,
        deliverable,
        how,
    }
}

fn message_info(
    state: &Arc<AppState>,
    storage: &Storage,
    now: &NamesNow,
    thread_open: bool,
    message: Message,
) -> MessageInfo {
    let recipients = storage
        .messages()
        .recipients(&message.id)
        .unwrap_or_default()
        .into_iter()
        .map(|r| recipient_info(state, storage, now, thread_open, r))
        .collect();
    let from_session = message
        .sender_ref
        .strip_prefix("session:")
        .map(str::to_owned)
        .or_else(|| session_now(storage, &message.sender_ref).map(|s| s.to_string()));
    MessageInfo {
        id: message.id,
        thread_id: message.thread_id,
        from_name: now.of(&message.sender_ref, &message.sender_name),
        from_kind: if message.sender_kind == SENDER_USER {
            "user"
        } else {
            "agent"
        }
        .to_owned(),
        from_session_id: from_session,
        kind: message.kind,
        // D-25: on screen, tasks by their titles (the agent got the ids).
        subject: crate::features::tasks::words::name_tasks(storage, &message.subject),
        body: crate::features::tasks::words::name_tasks(storage, &message.body),
        hop: message.hop,
        redacted: message.redacted,
        to_all: message.to_all,
        at_ms: message.created_at,
        recipients,
    }
}

/// One page of threads: a pool's, or a session's (any pool), newest
/// first; a pool's page says when its messages are paused.
///
/// # Errors
///
/// Storage failures.
pub fn threads(
    state: &Arc<AppState>,
    pool_id: Option<&str>,
    session_id: Option<&str>,
    page: Option<&PageRequest>,
) -> AppResult<ThreadsPage> {
    let now = NamesNow::read(state);
    let storage = lock_storage_arc(state)?;
    let refs = session_id.map(|session| refs_of(&storage, &SessionId::new(session)));
    let (before, limit) = page
        .cloned()
        .unwrap_or_default()
        .before_seq(THREADS_PAGE as usize)?;
    let rows = storage
        .messages()
        .threads(pool_id, refs.as_deref(), before, fetch_limit(limit))?;
    let names = crate::features::pools::pool_names(&storage)?;
    let paused = pool_id.and_then(|pool| {
        storage
            .messages()
            .pool_pause(pool)
            .ok()
            .flatten()
            .map(|(at, reason)| PauseInfo {
                pool_id: pool.to_owned(),
                pool_name: names.get(pool).cloned().unwrap_or_default(),
                at_ms: at,
                reason,
            })
    });
    let threads = page_by_seq(
        rows,
        limit,
        |thread| thread.last_seq,
        |thread| {
            let name = names.get(&thread.pool_id).cloned().unwrap_or_default();
            thread_info(&storage, &now, thread, &name)
        },
    );
    Ok(ThreadsPage { threads, paused })
}

/// One page of a thread (the newest, or before the page's cursor),
/// oldest first; the messages to the user on it are marked read.
///
/// # Errors
///
/// [`AppError::Refused`] for a thread that isn't there.
pub fn thread(
    state: &Arc<AppState>,
    thread_id: &str,
    page: Option<&PageRequest>,
) -> AppResult<ThreadPage> {
    let now = NamesNow::read(state);
    let storage = lock_storage_arc(state)?;
    let repo = storage.messages();
    let thread = repo
        .thread(thread_id)?
        .ok_or_else(|| AppError::Refused("That thread isn't there any more".to_owned()))?;
    let (before, limit) = page
        .cloned()
        .unwrap_or_default()
        .before_seq(MESSAGES_PAGE as usize)?;
    let rows = repo.thread_messages(thread_id, before, fetch_limit(limit))?;
    let ids: Vec<String> = rows.iter().take(limit).map(|m| m.id.clone()).collect();
    let read = repo.set_state(
        &ids,
        &[SENDER_USER.to_owned()],
        &[RecipientState::Unread],
        RecipientState::Read,
        Some("user"),
        SENDER_USER,
        "read",
    )?;
    let open = thread.state == ThreadState::Open;
    let pool_name = super::pool_name(&storage, &thread.pool_id).unwrap_or_default();
    let pool = thread.pool_id.clone();
    let info = thread_info(&storage, &now, thread, &pool_name);
    // Newest first from storage; the page shows them oldest first.
    let mut messages = page_by_seq(
        rows,
        limit,
        |m| m.seq,
        |message| message_info(state, &storage, &now, open, message),
    );
    messages.items.reverse();
    drop(storage);
    if read > 0 {
        state.messages.notify(&pool);
    }
    Ok(ThreadPage {
        thread: info,
        messages,
    })
}

/// One message as a read-only peek gives it (0.5.5 J22's
/// `pool_messages`): who wrote it, when, in which thread, its words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeekedMessage {
    /// The thread's subject.
    pub thread: String,
    /// The sender's name when it was sent.
    pub sender: String,
    /// When, epoch ms.
    pub at_ms: i64,
    /// Its words (secrets were withheld when it was sent).
    pub body: String,
}

/// A pool's newest messages, newest first, at most `limit`, from its
/// newest threads: **read-only**, unlike [`thread`] (which marks the
/// messages to the user read as the thread view opens). Bot's
/// `pool_messages` reads through this, so asking about a pool never
/// changes what the user has read.
///
/// # Errors
///
/// Storage failures.
pub fn peek(state: &Arc<AppState>, pool_id: &str, limit: u32) -> AppResult<Vec<PeekedMessage>> {
    let storage = lock_storage_arc(state)?;
    peek_in(&storage, pool_id, limit)
}

/// [`peek`], on storage already held (the world model's pool line).
///
/// # Errors
///
/// Storage failures.
pub fn peek_in(storage: &Storage, pool_id: &str, limit: u32) -> AppResult<Vec<PeekedMessage>> {
    let repo = storage.messages();
    let mut out: Vec<PeekedMessage> = Vec::new();
    for thread in repo.threads(Some(pool_id), None, None, 4)? {
        for message in repo.thread_messages(&thread.id, None, limit)? {
            out.push(PeekedMessage {
                thread: thread.subject.clone(),
                sender: message.sender_name,
                at_ms: message.created_at,
                body: message.body,
            });
        }
    }
    out.sort_by_key(|m| std::cmp::Reverse(m.at_ms));
    out.truncate(usize::try_from(limit).unwrap_or(usize::MAX));
    Ok(out)
}

/// The user writes to a member or the pool: a person's word (it resets
/// the thread's hops and reopens it), delivered with Deliver.
///
/// # Errors
///
/// [`AppError::Refused`] with why not.
pub fn compose(state: &Arc<AppState>, input: ComposeInput) -> AppResult<ThreadPage> {
    let sent = send(
        state,
        &Outgoing {
            pool_id: input.pool_id,
            from: Author::User,
            to: input.to,
            kind: input.kind,
            subject: input.subject,
            body: input.body,
            thread: input.thread_id,
            reply_to: None,
            deliver: input.deliver,
        },
    )
    .map_err(|refused| AppError::Refused(refused.reason.unwrap_or_default()))?;
    thread(state, &sent.message.thread_id, None)
}

/// The user's Deliver for one recipient of a message: queued for its
/// session's next turn boundary (or, for a member not running, its next
/// session's). A person's click: the thread's hops go back to 0.
///
/// # Errors
///
/// [`AppError::Refused`] when it can't be delivered.
pub fn deliver(state: &Arc<AppState>, message_id: &str, recipient: &str) -> AppResult<ThreadPage> {
    let (message, session) = {
        let storage = lock_storage_arc(state)?;
        let repo = storage.messages();
        let message = repo
            .message(message_id)?
            .ok_or_else(|| AppError::Refused("That message isn't there any more".to_owned()))?;
        let row = repo
            .recipients(message_id)?
            .into_iter()
            .find(|r| r.recipient_ref == recipient && r.recipient_ref != SENDER_USER)
            .ok_or_else(|| AppError::Refused("It wasn't sent to them".to_owned()))?;
        let session = queue_for_person(state, &storage, &message, &row.recipient_ref)?;
        (message, session)
    };
    if let Some(session) = session {
        super::delivery::kick(state, &session);
    }
    state.messages.notify(&message.pool_id);
    thread(state, &message.thread_id, None)
}

/// The person's click puts `message` into `recipient`'s session: queued
/// for its next turn boundary (a member not running: its next session's;
/// a desktop member: woken through its connector). A person's click: the
/// thread's hops go back to 0, and a paused chain's ask about it is
/// answered (its card goes, the chain is open again). The session to
/// kick, when one runs. The caller kicks it once the store is unlocked.
///
/// # Errors
///
/// [`AppError::Refused`] for a session in a terminal AI Juggler can't
/// type into; storage failures.
pub(crate) fn queue_for_person(
    state: &Arc<AppState>,
    storage: &Storage,
    message: &Message,
    recipient: &str,
) -> AppResult<Option<SessionId>> {
    let repo = storage.messages();
    // AJ-E3014 item 8: a Deliver never opens a thread the person paused or
    // stopped (one paused at the hop limit is its ask's to answer).
    if let Some(thread) = repo.thread(&message.thread_id)?
        && super::delivery::held_by_person(&thread)
    {
        return Err(AppError::Refused(held_words(thread.state).to_owned()));
    }
    let session = super::live_session_of(storage, recipient);
    if let Some(session) = &session
        && !super::reachable(state, storage, session)
    {
        return Err(AppError::Refused(
            "That session runs in a terminal AI Juggler can't type into: it reads its messages on its next turn".to_owned(),
        ));
    }
    repo.reset_hop(&message.thread_id)?;
    repo.set_state(
        std::slice::from_ref(&message.id),
        &[recipient.to_owned()],
        &[RecipientState::Unread, RecipientState::Read],
        RecipientState::Queued,
        Some(super::delivery::BY_USER),
        SENDER_USER,
        "queued",
    )?;
    // Delivering a message a paused chain asked about is that ask's
    // Deliver once: its card goes and the chain is open again.
    for ask in repo.open_asks(0, 200)? {
        if ask.object_ref == message.id
            && ask.action == juggler_core::agent_access::AgentAction::DeliverToSession.as_str()
        {
            repo.close_ask(&ask.id, "once")?;
            repo.set_thread_state(&message.thread_id, ThreadState::Open, None, SENDER_USER)?;
        }
    }
    Ok(session)
}

/// Why a Deliver doesn't go in a thread the person held.
pub(crate) fn held_words(state: ThreadState) -> &'static str {
    if state == ThreadState::Stopped {
        "That thread is stopped: resume it first, then deliver"
    } else {
        "That thread is paused: resume it first, then deliver"
    }
}

/// The user's Deliver for every message waiting for a session run in AI
/// Juggler (Needs you's one click): queued for its next turn boundary,
/// at most a page; each thread's hops reset (a person's click). How many.
///
/// # Errors
///
/// [`AppError::Refused`] for a session that isn't run from AI Juggler.
pub fn deliver_waiting(state: &Arc<AppState>, session_id: &str) -> AppResult<u32> {
    let session = SessionId::new(session_id);
    let (count, pools) = {
        let storage = lock_storage_arc(state)?;
        // 0.5.7 (D-176): any session the user's Deliver can reach now,
        // however it started (a desktop one is woken by its queued copy).
        let Some(refs) = super::needs::waiting_refs(state, &storage, session_id) else {
            return Err(AppError::Refused(
                "That session can't take a message from here now: it reads its messages on its next turn"
                    .to_owned(),
            ));
        };
        let repo = storage.messages();
        let mut rows = repo.inbox(&refs, &[RecipientState::Unread], None, None, MESSAGES_PAGE)?;
        // A message with an open ask (a paused chain) goes by that ask's
        // own Deliver, which says what it does, never by this one.
        let asked = super::needs::asked_messages(&repo)?;
        rows.retain(|row| !asked.contains(&row.message.id));
        let mut pools = HashSet::new();
        for row in &rows {
            repo.reset_hop(&row.message.thread_id)?;
            pools.insert(row.message.pool_id.clone());
        }
        let ids: Vec<String> = rows.iter().map(|row| row.message.id.clone()).collect();
        let moved = repo.set_state(
            &ids,
            &refs,
            &[RecipientState::Unread],
            RecipientState::Queued,
            Some(super::delivery::BY_USER),
            SENDER_USER,
            "queued",
        )?;
        (u32::try_from(moved).unwrap_or(u32::MAX), pools)
    };
    // A desktop session's queued copy wakes it through its connector; the
    // delivery worker types into the sessions AI Juggler hosts.
    if !juggler_core::storage::attested::is_attested_id(session_id) {
        super::delivery::kick(state, &session);
    }
    for pool in pools {
        state.messages.notify(&pool);
    }
    Ok(count)
}

/// The user pauses, stops or resumes a thread (resuming resets its hops,
/// and a message its chain paused on waits as any other).
///
/// # Errors
///
/// [`AppError::Validation`] for an unknown state; storage failures.
pub fn set_thread(state: &Arc<AppState>, thread_id: &str, word: &str) -> AppResult<ThreadPage> {
    let next = match word {
        "open" => ThreadState::Open,
        "paused" => ThreadState::Paused,
        "stopped" => ThreadState::Stopped,
        other => {
            return Err(AppError::Validation {
                subject: "thread state",
                message: format!("{other} isn't open, paused or stopped"),
            });
        }
    };
    let pool = {
        let storage = lock_storage_arc(state)?;
        let repo = storage.messages();
        let reason = match next {
            ThreadState::Open => None,
            ThreadState::Paused => Some("you paused it"),
            ThreadState::Stopped => Some("you stopped it"),
        };
        repo.set_thread_state(thread_id, next, reason, SENDER_USER)?;
        if next == ThreadState::Open {
            repo.reset_hop(thread_id)?;
        }
        // A chain paused at the hop limit, resumed: its ask to deliver goes
        // without delivering, and the message waits as any other does, for
        // its Deliver or the session's own read (the rc3h walk: Home still
        // said "A chain of replies paused for you" beside an open thread).
        // Paused or stopped by the person (AJ-E3014 item 8): the ask goes
        // too, so Home doesn't ask about a thread they held, and no Deliver
        // there opens it again.
        let word = match next {
            ThreadState::Open => "resumed",
            ThreadState::Paused => "paused",
            ThreadState::Stopped => "stopped",
        };
        let deliver = juggler_core::agent_access::AgentAction::DeliverToSession.as_str();
        for ask in repo.open_asks(0, 200)? {
            let in_thread = repo
                .message(&ask.object_ref)?
                .is_some_and(|message| message.thread_id == thread_id);
            if ask.action == deliver && in_thread {
                repo.close_ask(&ask.id, word)?;
            }
        }
        repo.thread(thread_id)?
            .map(|t| t.pool_id)
            .unwrap_or_default()
    };
    state.messages.notify(&pool);
    thread(state, thread_id, None)
}

/// The user pauses or resumes a pool's messages (the breaker's pause
/// too).
///
/// # Errors
///
/// Storage failures.
pub fn set_pool(state: &Arc<AppState>, pool_id: &str, paused: bool) -> AppResult<ThreadsPage> {
    {
        let storage = lock_storage_arc(state)?;
        super::pool_name(&storage, pool_id)?;
        if paused {
            storage
                .messages()
                .pause_pool(pool_id, "you paused them", SENDER_USER)?;
        } else {
            storage.messages().resume_pool(pool_id, SENDER_USER)?;
        }
    }
    state.messages.notify(pool_id);
    threads(state, Some(pool_id), None, None)
}

/// A pool's messages with every word of `query`, newest first.
///
/// # Errors
///
/// Storage failures.
pub fn search(state: &Arc<AppState>, pool_id: &str, query: &str) -> AppResult<Vec<MessageInfo>> {
    let now = NamesNow::read(state);
    let storage = lock_storage_arc(state)?;
    let found = storage.messages().search(pool_id, query, 30)?;
    let open: HashSet<String> = found
        .iter()
        .filter_map(|m| storage.messages().thread(&m.thread_id).ok().flatten())
        .filter(|t| t.state == ThreadState::Open)
        .map(|t| t.id)
        .collect();
    Ok(found
        .into_iter()
        .map(|m| {
            let is_open = open.contains(&m.thread_id);
            message_info(state, &storage, &now, is_open, m)
        })
        .collect())
}

/// The pools linked with `pool_id` (ids).
///
/// # Errors
///
/// Storage failures.
pub fn links(state: &Arc<AppState>, pool_id: &str) -> AppResult<Vec<String>> {
    Ok(lock_storage_arc(state)?.messages().links(pool_id)?)
}

/// The user links two pools, or takes the link back.
///
/// # Errors
///
/// [`AppError::Refused`] for a pool that isn't there or itself.
pub fn link(state: &Arc<AppState>, pool_id: &str, other: &str, on: bool) -> AppResult<Vec<String>> {
    let storage = lock_storage_arc(state)?;
    super::pool_name(&storage, pool_id)?;
    super::pool_name(&storage, other)?;
    // D-62 decision 14: a sealed pool has no links.
    let pools = storage.pools();
    if on
        && [pool_id, other]
            .iter()
            .any(|id| pools.get(id).is_ok_and(|pool| pool.sealed))
    {
        return Err(AppError::Refused(
            "A sealed pool can't be linked: nothing leaves it and nothing comes in.".to_owned(),
        ));
    }
    if on {
        storage
            .messages()
            .link(pool_id, other)
            .map_err(|_| AppError::Refused("Pick another pool".to_owned()))?;
    } else {
        storage.messages().unlink(pool_id, other)?;
    }
    Ok(storage.messages().links(pool_id)?)
}

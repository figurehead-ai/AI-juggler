//! E18 (D-28, D-29): messages between the agents of a pool, and the
//! user's messages to them.
//!
//! - **Sending** ([`send`]): one pipeline for an agent's `send_message`
//!   and the user's compose. Size caps, the pool's pause, the thread's
//!   state and hop cap, the sender's rate and duplicates, then
//!   `allowed(pool, post_message)` (an ask holds the message for the
//!   user's OK in Needs you), redaction as the user chose (D-14), the
//!   store, and the loop checks (ping-pong, the breaker).
//! - **Delivery** ([`delivery`]): a message reaches a session's input only
//!   through its driven runtime's `send_turn`, between turns, never over
//!   the user's typing or at a tool's permission prompt, and only with the
//!   user's permission: a Deliver click (or the user's own compose), or
//!   `allowed(pool, deliver_to_session)` at Full or by a rule, within the
//!   hop limit. A session in a terminal is never typed into: its agent
//!   reads its inbox when it chooses, and Claude Code gets a facts-only
//!   note at turn boundaries through its hooks.
//! - **The agent's tools** ([`agent`]), **shared docs** ([`docs`]),
//!   **what waits on the user** ([`needs`]) and the **commands**
//!   ([`commands`]) the app's window calls.
//!
//! Hard lines (D-28): nothing here changes a pool, a level or a rule for
//! an agent, starts a session, picks an account, reads a credential or
//! quota, or answers a tool's own prompt. Everything is AI Juggler's own
//! data on this Mac.

pub mod agent;
pub mod catch_up;
pub mod chain;
pub mod commands;
pub mod delivery;
pub mod docs;
pub mod dto;
pub mod needs;
pub mod send;
pub mod talk;
pub mod views;

use crate::events::{AppEvent, EmitEvent as _};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use juggler_core::model::{SessionId, SessionStatus};
use juggler_core::storage::{MemberRef, SENDER_USER, Storage};
use sha2::{Digest, Sha256};

use crate::error::AppResult;
use crate::state::AppState;

/// Event: messages changed (payload: the pools' ids).
pub const EVENT_CHANGED: &str = AppEvent::MessagesChanged.name();

/// Tells the window which pools' messages changed.
pub type Notifier = Arc<dyn Fn(&str) + Send + Sync>;

/// The messages' state in the app: the delivery worker, the sessions
/// whose composer the user is typing in, and the last note each session
/// got. Everything else is in storage.
#[derive(Default)]
pub struct Messages {
    pub(crate) worker: Mutex<Option<std::sync::mpsc::Sender<String>>>,
    pub(crate) typing: Mutex<HashMap<String, Instant>>,
    pub(crate) noted: Mutex<HashMap<String, usize>>,
    /// D-140: the count each woken turn carries.
    pub(crate) chains: chain::Chains,
    notifier: Mutex<Option<Notifier>>,
}

impl std::fmt::Debug for Messages {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Messages").finish_non_exhaustive()
    }
}

impl Messages {
    /// Sets what tells the window.
    pub fn set_notifier(&self, notifier: Notifier) {
        if let Ok(mut slot) = self.notifier.lock() {
            *slot = Some(notifier);
        }
    }

    /// Tells the window `pool`'s messages changed.
    pub fn notify(&self, pool: &str) {
        let notifier = self.notifier.lock().ok().and_then(|slot| slot.clone());
        if let Some(notifier) = notifier {
            notifier(pool);
        }
    }
}

/// Starts telling the window about changes (at most every 250 ms, one
/// event a burst).
pub fn start_emitter(state: &Arc<AppState>, app: tauri::AppHandle) {
    let dirty: Arc<Mutex<std::collections::BTreeSet<String>>> = Arc::default();
    let marks = Arc::clone(&dirty);
    state.messages.set_notifier(Arc::new(move |pool| {
        if let Ok(mut dirty) = marks.lock() {
            dirty.insert(pool.to_owned());
        }
    }));
    let weak = Arc::downgrade(state);
    // poll: coalesces a burst of messages into one event for the window;
    // ends with the app.
    crate::ticks::every_while(
        "messages-emitter",
        std::time::Duration::from_millis(250),
        move || {
            if weak.upgrade().is_none() {
                return false;
            }
            let pools: Vec<String> = dirty
                .lock()
                .map(|mut d| std::mem::take(&mut *d).into_iter().collect())
                .unwrap_or_default();
            if !pools.is_empty() {
                app.emit_event(AppEvent::MessagesChanged, pools);
            }
            true
        },
    );
}

/// A new id: `prefix` and 16 random hex digits.
pub(crate) fn new_id(prefix: &str) -> String {
    use std::fmt::Write as _;
    let mut bytes = [0_u8; 8];
    // A failed draw still gives a unique id with the clock.
    if getrandom::fill(&mut bytes).is_err() {
        bytes = juggler_core::model::Timestamp::now().millis().to_le_bytes();
    }
    bytes.iter().fold(format!("{prefix}-"), |mut out, byte| {
        let _ = write!(out, "{byte:02x}");
        out
    })
}

/// SHA-256, hex.
pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    Sha256::digest(bytes)
        .iter()
        .fold(String::with_capacity(64), |mut out, byte| {
            let _ = write!(out, "{byte:02x}");
            out
        })
}

/// One member of a pool, as messages see it.
#[derive(Clone, Debug)]
pub(crate) struct Member {
    /// Its session (the card's).
    pub session_id: String,
    /// Its name.
    pub name: String,
    /// Its tool, in words.
    pub tool: String,
    /// What it stands for (its Work item, else its session).
    pub anchor: String,
    /// Its role in the pool (`lead`, `member`, `reviewer`, `observer`).
    pub role: String,
    /// Its session runs now (D-119 item 6: a pool-wide message is copied
    /// to it only then).
    pub open: bool,
}

/// A pool's members, by their cards (names, tools, roles).
pub(crate) fn roster(state: &Arc<AppState>, pool_id: &str) -> AppResult<Vec<Member>> {
    let cards = crate::features::pools::cards::cards_impl(state, pool_id)?.cards;
    let works = {
        let storage = crate::commands::lock_storage_arc(state)?;
        storage.switch_graph().works_by_session()?
    };
    Ok(cards
        .into_iter()
        .map(|card| {
            let session = SessionId::new(card.session_id.as_str());
            Member {
                anchor: MemberRef::of_session(&session, works.get(&session)).to_wire(),
                open: SessionStatus::parse(&card.state).is_some_and(is_live),
                session_id: card.session_id,
                name: card.name,
                tool: card.tool,
                role: card.role,
            }
        })
        .collect())
}

/// One session's card in a pool's roster, when it's a member.
pub(crate) fn roster_member(
    state: &Arc<AppState>,
    pool_id: &str,
    session_id: &str,
) -> Option<Member> {
    roster(state, pool_id)
        .ok()?
        .into_iter()
        .find(|m| m.session_id == session_id)
}

/// F-rc3g-11 (the P11 walk): which of a pool's `names` (as `pool_roster`
/// names its members) `who` names: its name there, case and spacing aside,
/// else the name namesakes share before they're told apart ("p4-api1" for
/// "p4-api1 · started 12:51 PM"). An agent wrote "p11-a" and was told no
/// one with that `session_id` was in the pool. More than one is for the
/// caller to refuse, naming each.
pub(crate) fn called(names: &[&str], who: &str) -> Vec<usize> {
    use crate::features::pools::{cards::untold, said::plain};
    let wanted = plain(who);
    let matching = |name_of: fn(&str) -> &str| -> Vec<usize> {
        names
            .iter()
            .enumerate()
            .filter(|(_, name)| plain(name_of(name)) == wanted)
            .map(|(at, _)| at)
            .collect()
    };
    let exact = matching(|name| name);
    if exact.is_empty() {
        matching(untold)
    } else {
        exact
    }
}

/// F-rc3g-11: the refusal of a name more than one member answers to,
/// listing `each` ([`member_words`]).
pub(crate) fn namesake_words(who: &str, each: &[String]) -> String {
    format!(
        "“{who}” could be {} members of this pool: {}. Name the one this is for by its session_id.",
        each.len(),
        each.join(", ")
    )
}

/// One member as [`namesake_words`] lists it: its name, the `session_id`
/// that names it alone, and whether it's open.
pub(crate) fn member_words(member: &Member) -> String {
    format!(
        "“{}” (session_id {}, {})",
        member.name,
        member.session_id,
        if member.open { "open now" } else { "not open" }
    )
}

/// Every ref a session's messages may be addressed to: its member ref
/// (its Work item's, so a switch keeps its inbox) and each session of
/// that Work item (a message sent before the switch).
pub(crate) fn refs_of(storage: &Storage, session: &SessionId) -> Vec<String> {
    let works = storage
        .switch_graph()
        .works_by_session()
        .unwrap_or_default();
    let mut refs = vec![format!("session:{}", session.as_str())];
    // D-62 decision 15: what was written to it while it was Watched in
    // another app, now that it's continued here.
    if let Ok(Some(facts)) = storage.sessions().pool_facts_of(session)
        && let Some((folder, id)) = facts.conversation
    {
        refs.push(format!("conversation:{folder}/{id}"));
    }
    if let Some(work) = works.get(session) {
        refs.push(MemberRef::Work(work.clone()).to_wire());
        refs.extend(
            works
                .iter()
                .filter(|(other, w)| *w == work && *other != session)
                .map(|(other, _)| format!("session:{}", other.as_str())),
        );
    }
    refs
}

/// Whether a session runs now.
pub(crate) fn is_live(status: SessionStatus) -> bool {
    matches!(
        status,
        SessionStatus::Starting
            | SessionStatus::Running
            | SessionStatus::WaitingUser
            | SessionStatus::Stuck
    )
}

/// Whether a message can go into `session` as its next prompt: AI
/// Juggler drives it, or runs it in its terminal and its tool takes a
/// typed prompt (D-29). `storage`: the caller's lock.
pub(crate) fn reachable(state: &Arc<AppState>, storage: &Storage, session: &SessionId) -> bool {
    state.runtime.is_driven(session)
        || crate::features::runtime::typed::typable(state, storage, session)
}

/// A session the user's Deliver can put a message into now: it runs, in
/// AI Juggler (driven, or typed into). The pool canvas asks this, never
/// the runtime.
pub(crate) fn deliverable_now(state: &Arc<AppState>, storage: &Storage, session: &str) -> bool {
    let id = SessionId::new(session);
    reachable(state, storage, &id)
        && storage
            .sessions()
            .get(&id)
            .is_ok_and(|record| is_live(record.status))
}

/// The live session a member ref stands for now (its Work item's newest
/// running session), when there is one.
pub(crate) fn live_session_of(storage: &Storage, member_ref: &str) -> Option<SessionId> {
    if member_ref == SENDER_USER {
        return None;
    }
    let works = storage
        .switch_graph()
        .works_by_session()
        .unwrap_or_default();
    let anchor = MemberRef::parse(member_ref)?.anchor(&works);
    let mut live: Vec<_> = storage
        .sessions()
        .live()
        .unwrap_or_default()
        .into_iter()
        .filter(|record| is_live(record.status))
        .filter(|record| MemberRef::of_session(&record.id, works.get(&record.id)) == anchor)
        .collect();
    live.sort_by_key(|record| std::cmp::Reverse(record.started_at.millis()));
    live.into_iter().next().map(|record| record.id)
}

/// The session a member ref stands for now, for who it is and whether it
/// runs (Tasks' holder, a message's sender and recipients): its Work
/// item's newest running session AI Juggler runs, else (AJ-E3013, the
/// aij-test proof run 3) a desktop conversation's attested session while
/// its facts are fresh. Delivery asks [`live_session_of`] instead: a
/// desktop session isn't typed into.
pub(crate) fn session_now(storage: &Storage, member_ref: &str) -> Option<SessionId> {
    live_session_of(storage, member_ref).or_else(|| {
        let Some(MemberRef::Conversation { folder, id }) = MemberRef::parse(member_ref) else {
            return None;
        };
        let session = juggler_core::storage::attested::attested_id(&folder, &id);
        storage.attested().get(&session).map(|_| session)
    })
}

/// The session a message's sender ref stands for, for the decisions made
/// as that sender (`allowed(deliver_to_session)` and the rest): a session
/// or a Work item's live session, or (AJ-E3013) a desktop conversation's
/// attested session. One rule for the delivery worker, Needs you's
/// release and waking a desktop member (D-119).
pub(crate) fn sender_session(storage: &Storage, sender: &str) -> Option<SessionId> {
    if let Some(MemberRef::Conversation { folder, id }) = MemberRef::parse(sender) {
        return Some(juggler_core::storage::attested::attested_id(&folder, &id));
    }
    live_session_of(storage, sender)
}

/// SK-18: the names sessions go by now, as the rail says them (the name
/// the person gave one, else its title, else its facts), by the member
/// refs that stand for them. What the app shows a person names a session
/// so (a task's holder and history, the Live feed, a message's sender and
/// recipients), never by the name it had when the row was written: the
/// soak read "p1-writer · started 11:17 AM" in Tasks for a session the
/// rail named "p1-writer". A ref no session stands for now keeps its
/// stored name, without the mark that told it from a namesake then.
#[derive(Debug, Default)]
pub(crate) struct NamesNow {
    by_ref: HashMap<String, String>,
}

impl NamesNow {
    /// The names, read once for a page. Reads the store: never call it
    /// while holding the store's lock.
    pub(crate) fn read(state: &Arc<AppState>) -> Self {
        let Ok(rows) = crate::features::sessions::list::instances_shared_snapshot(state) else {
            return Self::default();
        };
        let (works, conversations) = crate::commands::lock_storage_arc(state)
            .ok()
            .map(|storage| {
                (
                    storage
                        .switch_graph()
                        .works_by_session()
                        .unwrap_or_default(),
                    Self::conversation_refs(&storage),
                )
            })
            .unwrap_or_default();
        // 0.5.7 (D-176): a session in the user's own app (a pool's
        // `conversation:` member, a sender through AI Juggler's connector)
        // is named as the rail names it now, as every session is.
        let keys: Vec<String> = conversations.keys().cloned().collect();
        let named =
            crate::features::sessions::names::names_of(state, &keys, crate::commands::now_millis());
        let mut by_ref: HashMap<String, String> = conversations
            .into_iter()
            .filter_map(|(key, member)| Some((member, named.get(&key)?.clone())))
            .collect();
        // A Work item's sessions: its newest names it (as `live_session_of`).
        let mut newest: HashMap<String, i64> = HashMap::new();
        for row in rows {
            let session = SessionId::new(row.id.as_str());
            let name = crate::features::pools::cards::name_of(&row);
            let anchor = MemberRef::of_session(&session, works.get(&session)).to_wire();
            by_ref.insert(format!("session:{}", row.id), name.clone());
            if newest
                .get(&anchor)
                .is_none_or(|started| *started <= row.started_at_ms)
            {
                newest.insert(anchor.clone(), row.started_at_ms);
                by_ref.insert(anchor, name);
            }
        }
        Self { by_ref }
    }

    /// The `conversation:` member refs the store knows (the pools' members
    /// and the sessions attested through AI Juggler's connector), by the
    /// key their session goes by (`sessions::seen::source_key`).
    fn conversation_refs(storage: &Storage) -> HashMap<String, String> {
        let attested = storage
            .attested()
            .fresh()
            .into_iter()
            .filter_map(|facts| facts.conversation);
        storage
            .pools()
            .members()
            .unwrap_or_default()
            .into_iter()
            .filter_map(|row| match row.member {
                MemberRef::Conversation { folder, id } => Some((folder, id)),
                _ => None,
            })
            .chain(attested)
            .map(|(folder, id)| {
                (
                    crate::features::sessions::seen::source_key(&folder, &id),
                    MemberRef::Conversation { folder, id }.to_wire(),
                )
            })
            .collect()
    }

    /// `member_ref`'s name now; `stored` (the name it was written with)
    /// when no session stands for it.
    #[must_use]
    pub(crate) fn of(&self, member_ref: &str, stored: &str) -> String {
        if member_ref == SENDER_USER {
            return stored.to_owned();
        }
        self.by_ref
            .get(member_ref)
            .cloned()
            .unwrap_or_else(|| crate::features::pools::cards::untold(stored).to_owned())
    }
}

/// A pool's name as the app shows it.
pub(crate) fn pool_name(storage: &Storage, pool_id: &str) -> AppResult<String> {
    crate::features::pools::named_pool(storage, pool_id).map(|(_, name)| name)
}

#[cfg(test)]
mod names_now_tests {
    use juggler_core::storage::{MemberRef, PoolRole};

    /// 0.5.7 (D-176): a pool member in the user's own app (its terminal)
    /// is named in Tasks and messages as the rail names it now, as a
    /// session AI Juggler runs is, never by the name it was written with.
    #[test]
    fn a_member_in_the_users_own_app_is_named_as_the_rail_names_it_now() {
        let (dir, state) = crate::test_support::temp_state();
        crate::test_support::own_app_sessions(
            &state,
            dir.path(),
            dir.path(),
            crate::commands::now_millis(),
        );
        let [(folder, id), _] = crate::test_support::OWN_APP_SESSIONS;
        let member = MemberRef::Conversation {
            folder: folder.into(),
            id: id.into(),
        };
        {
            let storage = state.storage.lock().unwrap();
            let pool = storage.pools().create("Team", None).unwrap();
            storage
                .pools()
                .join(&pool.id, &member, &[], PoolRole::Member, None)
                .unwrap();
        }
        let names = super::NamesNow::read(&state);
        let now = names.of(&member.to_wire(), "writer · started 11:17 AM");
        assert!(now.contains(id), "its rail name: {now}");
        assert_eq!(
            names.of("conversation:acct-gone/c-gone", "writer · started 11:17 AM"),
            "writer",
            "no session stands for it: its stored name"
        );
    }
}

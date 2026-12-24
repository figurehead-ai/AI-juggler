//! 0.5.2 G45 (RW1 W1, W3): what the live look sees a conversation-index
//! session do (one in the user's own terminal, or in a desktop app), told on
//! the observation bus as every session's status is told
//! (`notifications::session_status`), so a watch on it, on
//! its App or project, or on any session hears it: the same engine, no
//! second rule (ADR-0036 §2.3, the transitions `ToolObserves::backed_by`
//! waited for, AJ-E3705).
//!
//! What is told, by its key where a session id goes
//! ([`super::switch_source::source_key`]):
//!
//! - **Opened** (a look finds it open that the last look didn't):
//!   `Started`, and its state if it is working or asking. Idle at its
//!   start isn't a turn's end ("finishes" never fires on an open).
//! - **Its state moved** (working, idle, asking; "done, review it" is
//!   idle): `StateEntered`. Working, then idle, is the turn's end. A turn
//!   that ended at a usage limit (the tool's own record of the stop, its
//!   reset ahead or unknown) is also `StateEntered { LimitHit }`.
//! - **Closed** (no look finds it open): `Ended`, of a kind AI Juggler
//!   can't read ([`EndKind::Unknown`]: the user's app is the process's
//!   parent, so its exit status isn't known). Whether it closed between
//!   turns is kept for the processes it leaves
//!   ([`crate::features::processes::Processes::closed`]).
//!
//! Never before the index was read whole and one look made after it: a
//! start sees every session already open, which neither opened nor moved
//! then (an idle timer armed before a restart keeps its time, G12). A
//! headless run (`claude -p`, `codex exec`) is never told (D-102). A
//! conversation with a session record is told under that record's key
//! (one conversation, one key), never here as well.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use super::live::Live;
use super::scan::{LiveEntry, State};
use crate::features::observe::{EndKind, Observed, SessionState};
use crate::state::AppState;

/// A state as a watch condition reads it; "done, review it" is idle (its
/// turn ended), and so is one at work in the background: that is told on
/// its own ([`Observed::BackgroundWork`]).
const fn observed(state: State) -> SessionState {
    match state {
        State::Working => SessionState::Working,
        State::AsksYou => SessionState::AsksYou,
        State::Idle | State::Background | State::DoneReview => SessionState::Idle,
    }
}

/// Whether something it started is at work while no turn runs.
fn works_behind(entry: &LiveEntry) -> bool {
    entry.state != Some(State::Working) && entry.still.at_work()
}

/// 0.5.16: what already runs in the background, at the first look over the
/// whole index: told alone (nothing opened or moved), in key order.
#[must_use]
pub fn at_work<S: std::hash::BuildHasher>(now: &HashMap<Live, LiveEntry, S>) -> Vec<Moved> {
    let mut out: Vec<Moved> = now
        .iter()
        .filter(|(_, entry)| !entry.background && works_behind(entry))
        .map(|(key, _)| Moved {
            key: key.clone(),
            events: vec![Observed::BackgroundWork { running: true }],
            closed_between_turns: None,
        })
        .collect();
    out.sort_by(|a, b| a.key.cmp(&b.key));
    out
}

/// [`at_work`], told now: a watch just set or resumed hears it.
pub fn tell_background(state: &Arc<AppState>) {
    let running = state
        .conversations
        .live
        .lock()
        .map(|live| at_work(&live))
        .unwrap_or_default();
    tell(state, running, crate::commands::now_millis());
}

/// What one conversation did from one look to the next.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moved {
    /// Its key in the live look.
    pub key: Live,
    /// What happened, in order.
    pub events: Vec<Observed>,
    /// For a close: whether the last look saw it between turns (idle, or
    /// done and waiting for review); `None` when it didn't close.
    pub closed_between_turns: Option<bool>,
}

/// What changed from one look (`was`) to the next (`now`), by key, in key
/// order.
#[must_use]
pub fn transitions<S: std::hash::BuildHasher, T: std::hash::BuildHasher>(
    was: &HashMap<Live, LiveEntry, S>,
    now: &HashMap<Live, LiveEntry, T>,
) -> Vec<Moved> {
    let interactive = |entry: &&LiveEntry| !entry.background;
    let moved = |key: &Live, events: Vec<Observed>| Moved {
        key: key.clone(),
        events,
        closed_between_turns: None,
    };
    let mut out: Vec<Moved> = Vec::new();
    for (key, entry) in now.iter().filter(|(_, e)| interactive(e)) {
        let state = entry.state.map(observed);
        match was.get(key).filter(interactive) {
            None => {
                let mut events = vec![Observed::Started];
                if let Some(state @ (SessionState::Working | SessionState::AsksYou)) = state {
                    events.push(Observed::StateEntered { state });
                }
                if works_behind(entry) {
                    events.push(Observed::BackgroundWork { running: true });
                }
                out.push(moved(key, events));
            }
            Some(before) => {
                let mut events = Vec::new();
                if let Some(state) = state
                    && before.state.map(observed) != Some(state)
                {
                    events.push(Observed::StateEntered { state });
                }
                // Said again after a move (whatever the session does
                // restarts an idle timer), and when it stops; a turn that
                // starts says the rest.
                let (was, works) = (works_behind(before), works_behind(entry));
                if works && (!was || !events.is_empty()) {
                    events.push(Observed::BackgroundWork { running: true });
                } else if was && !works && entry.state != Some(State::Working) {
                    events.push(Observed::BackgroundWork { running: false });
                }
                if !events.is_empty() {
                    out.push(moved(key, events));
                }
            }
        }
    }
    for (key, before) in was.iter().filter(|(_, e)| interactive(e)) {
        if now.get(key).is_none_or(|entry| entry.background) {
            out.push(Moved {
                closed_between_turns: Some(matches!(
                    before.state,
                    Some(State::Idle | State::Background | State::DoneReview)
                )),
                ..moved(
                    key,
                    vec![Observed::Ended {
                        how: EndKind::Unknown,
                    }],
                )
            });
        }
    }
    out.sort_by(|a, b| a.key.cmp(&b.key));
    out
}

/// Whether a batch is a turn's end at a usage limit worth telling: its
/// turn ended (idle), or it closed during a turn (a close between turns
/// was told at that turn's end). `None` when there's nothing to look up.
fn may_end_at_limit(moved: &Moved) -> bool {
    let idle = moved.events.contains(&Observed::StateEntered {
        state: SessionState::Idle,
    });
    idle || moved.closed_between_turns == Some(false)
}

/// Adds `StateEntered { LimitHit }` to each batch whose turn ended at a
/// usage limit: the tool's own record of the stop (nothing answered since,
/// [`crate::features::sessions::paused::conversation_pause`]), its reset
/// still ahead or not known. A stop whose reset has passed is no limit
/// now: the turn just finished.
fn mark_limits(state: &AppState, changes: &mut [Moved], at_ms: i64) {
    let wanted: HashSet<(String, String)> = changes
        .iter()
        .filter(|moved| may_end_at_limit(moved))
        .map(|moved| (moved.key.0.clone(), moved.key.2.clone()))
        .collect();
    if wanted.is_empty() {
        return;
    }
    let paths = state.conversations.paths_of(&wanted);
    for moved in changes.iter_mut().filter(|moved| may_end_at_limit(moved)) {
        let (account, tool, id) = &moved.key;
        let Some(path) = paths.get(&(account.clone(), id.clone())) else {
            continue;
        };
        let Some(pause) =
            crate::features::sessions::paused::conversation_pause(state, tool, account, path)
        else {
            continue;
        };
        if pause.resets_at_ms.is_some_and(|reset| reset <= at_ms) {
            continue;
        }
        let limit = Observed::StateEntered {
            state: SessionState::LimitHit,
        };
        // After the turn's end, or before the close.
        let at = moved
            .events
            .iter()
            .position(|event| {
                *event
                    == Observed::StateEntered {
                        state: SessionState::Idle,
                    }
            })
            .map_or_else(
                || {
                    moved
                        .events
                        .iter()
                        .position(|event| matches!(event, Observed::Ended { .. }))
                        .unwrap_or(moved.events.len())
                },
                |idle| idle + 1,
            );
        moved.events.insert(at, limit);
    }
}

/// Tells what changed. A conversation with a session record is told under
/// that record's key, by its record (as every list reads it,
/// `commands::stands_for`): one conversation, one key. Takes the storage
/// lock for a moment; the caller holds none.
pub fn tell(state: &Arc<AppState>, mut changes: Vec<Moved>, at_ms: i64) {
    if changes.is_empty() {
        return;
    }
    let links: HashMap<(String, String), juggler_core::storage::ConversationLink> =
        match crate::commands::lock_storage_arc(state)
            .map_err(drop)
            .and_then(|storage| storage.sessions().conversation_links().map_err(drop))
        {
            Ok(links) => links
                .into_iter()
                .map(|link| ((link.account.clone(), link.conversation.clone()), link))
                .collect(),
            // Unread: nothing is told rather than one conversation twice.
            Err(()) => return,
        };
    mark_limits(state, &mut changes, at_ms);
    for moved in changes {
        let (account, tool, id) = moved.key;
        let events = moved.events;
        // How it closed, for the processes it leaves (Tier 1 tidies only
        // what a session left that closed between turns).
        if let Some(between_turns) = moved.closed_between_turns {
            state.processes.closed(&tool, &id, between_turns, at_ms);
        }
        let live = state.conversations.live_entry(&account, &tool, &id);
        // 0.5.7: a switch's original handed over while open rests once it
        // closes, and is back in the lists if it opens again.
        if events
            .iter()
            .any(|event| matches!(event, Observed::Ended { .. }))
        {
            crate::features::switch::rest::on_closed(state, &account, &id);
        }
        if events.contains(&Observed::Started) {
            crate::features::switch::rest::on_opened(state, &account, &id);
        }
        let run = links.get(&(account.clone(), id.clone()));
        if let Some(session) = super::commands::stands_for(run, live.as_ref()) {
            // Its own record tells its states; what it left running in the
            // background only this look sees (0.5.16).
            let behind: Vec<Observed> = events
                .into_iter()
                .filter(|event| matches!(event, Observed::BackgroundWork { .. }))
                .collect();
            crate::features::observe::publish_for_session(state, &session, behind, at_ms);
            continue;
        }
        let key = super::switch_source::source_key(&account, &id);
        // 0.5.7 (D-176): its system notifications, as every session's.
        let row = super::commands::rows_by_key(state, &[(account.clone(), id.clone())])
            .unwrap_or_default()
            .into_iter()
            .next();
        crate::features::notifications::conversation_moved(state, &key, row.as_ref(), &events);
        crate::features::observe::publish_for_session(state, &key, events, at_ms);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(state: Option<State>) -> LiveEntry {
        LiveEntry {
            tool: "claude-code".into(),
            account_id: Some("acct-a".into()),
            session_id: "c-1".into(),
            places: Vec::new(),
            state,
            ..LiveEntry::default()
        }
    }

    fn key() -> Live {
        ("acct-a".into(), "claude-code".into(), "c-1".into())
    }

    fn look(state: Option<State>) -> HashMap<Live, LiveEntry> {
        HashMap::from([(key(), entry(state))])
    }

    fn events(changes: &[Moved]) -> Vec<Observed> {
        changes
            .iter()
            .flat_map(|moved| moved.events.clone())
            .collect()
    }

    #[test]
    fn an_open_is_a_start_and_idle_at_the_start_is_no_turn_ending() {
        let none = HashMap::new();
        assert_eq!(
            events(&transitions(&none, &look(Some(State::Idle)))),
            [Observed::Started]
        );
        assert_eq!(
            events(&transitions(&none, &look(Some(State::Working)))),
            [
                Observed::Started,
                Observed::StateEntered {
                    state: SessionState::Working
                }
            ]
        );
    }

    #[test]
    fn working_then_idle_is_told_and_the_same_state_again_is_not() {
        let working = look(Some(State::Working));
        assert_eq!(
            events(&transitions(&working, &look(Some(State::Idle)))),
            [Observed::StateEntered {
                state: SessionState::Idle
            }]
        );
        assert!(transitions(&working, &working).is_empty());
        // Done, review it is idle: no move from idle.
        assert!(transitions(&look(Some(State::Idle)), &look(Some(State::DoneReview))).is_empty());
        // A state no longer known says nothing.
        assert!(transitions(&working, &look(None)).is_empty());
    }

    /// A close is an ending of a kind AI Juggler can't read (never "clean",
    /// never "finished on its own"), and says whether it closed between
    /// turns.
    #[test]
    fn a_close_is_an_ending_of_unknown_kind_and_a_headless_run_is_never_told() {
        let closed = transitions(&look(Some(State::Idle)), &HashMap::new());
        assert_eq!(
            events(&closed),
            [Observed::Ended {
                how: EndKind::Unknown
            }]
        );
        assert_eq!(closed[0].closed_between_turns, Some(true));
        let review = transitions(&look(Some(State::DoneReview)), &HashMap::new());
        assert_eq!(review[0].closed_between_turns, Some(true));
        for during in [Some(State::Working), Some(State::AsksYou), None] {
            let closed = transitions(&look(during), &HashMap::new());
            assert_eq!(closed[0].closed_between_turns, Some(false), "{during:?}");
            assert!(!events(&closed).contains(&Observed::Ended {
                how: EndKind::Clean
            }));
        }
        assert_eq!(
            transitions(&HashMap::new(), &look(Some(State::Idle)))[0].closed_between_turns,
            None
        );
        let mut headless = look(Some(State::Working));
        headless.get_mut(&key()).unwrap().background = true;
        assert!(transitions(&HashMap::new(), &headless).is_empty());
        assert!(transitions(&headless, &HashMap::new()).is_empty());
    }

    fn behind(state: State) -> HashMap<Live, LiveEntry> {
        let mut look = look(Some(state));
        look.get_mut(&key()).unwrap().still.commands = 1;
        look
    }

    /// 0.5.16: background work is told on its own: when it starts, after
    /// each move meanwhile, and when it stops; a turn's end is told all the
    /// same, and a turn starting says the rest.
    #[test]
    fn background_work_is_told_when_it_starts_and_when_it_stops() {
        let idle = Observed::StateEntered {
            state: SessionState::Idle,
        };
        let on = Observed::BackgroundWork { running: true };
        let off = Observed::BackgroundWork { running: false };
        let working = look(Some(State::Working));
        let back = behind(State::Background);
        assert_eq!(
            events(&transitions(&working, &back)),
            [idle.clone(), on.clone()]
        );
        assert!(transitions(&back, &back).is_empty());
        assert_eq!(events(&transitions(&back, &look(Some(State::Idle)))), [off]);
        // Done, review it: the turn ended, and the work goes on beside it.
        assert_eq!(
            events(&transitions(&working, &behind(State::DoneReview))),
            [idle, on.clone()]
        );
        assert_eq!(
            events(&transitions(&back, &working)),
            [Observed::StateEntered {
                state: SessionState::Working
            }]
        );
        assert_eq!(events(&at_work(&back)), [on]);
        assert!(at_work(&look(Some(State::Idle))).is_empty());
        assert_eq!(
            transitions(&back, &HashMap::new())[0].closed_between_turns,
            Some(true)
        );
    }
}

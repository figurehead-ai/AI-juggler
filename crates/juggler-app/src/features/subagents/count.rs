//! AJ-E1520 (0.2): the rail's subagent count (I-08, a row's
//! `subtask_count`): how many subagents each live session (and its
//! subagents) has running now, read by the same readers as the session's
//! Subagents tab — one source, for every tool whose adapter lists
//! subagents (`juggler_adapter::ToolTranscripts::subagent_reader`), none named here.
//!
//! Every live session the rail shows is followed: AI Juggler's own (its
//! row, `InstanceInfo`) and the ones other apps run (their conversation's
//! row, `ConversationInfo`), so a Codex or Kimi Code session open in a
//! terminal is counted as a Claude Code session in AI Juggler is.
//!
//! Its own tick, every [`EVERY`], follows only the sessions that haven't
//! ended: each one's reader is refreshed once a pass, which reads only
//! what its records gained, within the reader's own budget (a very long
//! transcript is read over several passes). A count is published once
//! its reader has caught up, and kept while a later pass catches up
//! again; until the first, it is `null` — never a guessed 0. With it goes
//! what works in the sessions each session started (`started_work`), from
//! the same links and states the page's tree reads, so a row, its page's
//! header, its Overview and its Subagents tab say one number. A session
//! that ends leaves the count (D-06: once it has ended, a subagent its
//! records never saw end is unknown), and its reader goes with it unless
//! its tab still keeps it. Rows only read what the tick published: the
//! rail's lists never read a tool's files.

use crate::events::{AppEvent, EmitEvent as _};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use juggler_adapter::AdapterRegistry;
use juggler_adapter::subagents::{SubagentReader, SubagentScope};
use juggler_core::model::{HarnessId, ProfileId};

use super::started::{Links, SessionKey, open_now};
use super::{Entry, Key, Readers};
use crate::features::conversations::dto::ConversationInfo;
use crate::features::conversations::live::Live;
use crate::features::conversations::still_running::left_on;
use crate::features::sessions::dto::InstanceInfo;
use crate::state::AppState;

/// How often the count is read: the 2 s the process sampling uses.
pub const EVERY: std::time::Duration = std::time::Duration::from_secs(2);

/// How long after AI Juggler starts the count's first pass waits.
pub const AFTER_START: std::time::Duration = std::time::Duration::from_secs(15);

/// Starts the count's own tick: each pass refreshes the live sessions'
/// readers (within their byte budgets) and tells the rail only when a
/// count changed — the list whose row it is — so a slow store never
/// holds up the process sampling.
pub fn start(app: tauri::AppHandle, state: Arc<AppState>) {
    // The first pass reads every live session's records past their saved
    // checkpoints; it waits for the window to be up (the go sitting: a
    // fresh start spent its first minute on it).
    crate::ticks::every_after("subagents", AFTER_START, EVERY, move || {
        let changed = tick(&state);
        if changed.sessions {
            let _ = crate::features::sessions::read_model::emit_sessions(&app, &state);
        }
        if changed.conversations {
            app.emit_event(
                AppEvent::ConversationsChanged,
                crate::features::conversations::CHANGED_LIVE,
            );
        }
    });
}

/// The rail row a count is for.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Row {
    /// AI Juggler's own session, by its id.
    Session(String),
    /// A session another app runs: its conversation, by account and the
    /// tool's id for it.
    Conversation(String, String),
}

/// Which lists' counts a pass changed (each is told on its own).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Changed {
    /// A count on AI Juggler's own sessions' rows.
    pub sessions: bool,
    /// A count on the rows of sessions other apps run.
    pub conversations: bool,
}

impl Changed {
    /// Whether any count changed.
    #[must_use]
    pub fn any(self) -> bool {
        self.sessions || self.conversations
    }
}

/// A live session the count follows.
pub(crate) struct Followed {
    /// The row its count is for.
    pub row: Row,
    /// Its conversation, as the tab keeps its reader.
    pub key: Key,
    /// Its tool, whose adapter reads it.
    pub tool: String,
}

/// Makes a reader for a tool's conversation; `None` when its tool lists
/// no subagents.
pub(crate) type MakeReader<'a> =
    &'a dyn Fn(&str, SubagentScope<'_>) -> Option<Box<dyn SubagentReader>>;

/// What the tick last published: a row's running subagents, and what works
/// in the sessions a session started (each map's few live sessions).
fn published(
    state: &AppState,
) -> (
    HashMap<Row, u64>,
    HashMap<SessionKey, super::dto::StartedWorkInfo>,
) {
    let readers = &state.subagents;
    let counts = readers.counts.lock().map(|counts| counts.clone());
    let started = readers.started.lock().map(|started| started.clone());
    (counts.unwrap_or_default(), started.unwrap_or_default())
}

/// Each row's running subagents, and what works in the sessions it
/// started, as the tick last read them.
#[must_use]
pub fn counted(state: &Arc<AppState>, mut rows: Vec<InstanceInfo>) -> Vec<InstanceInfo> {
    let (counts, started) = published(state);
    for row in &mut rows {
        row.subtask_count = counts.get(&Row::Session(row.id.clone())).copied();
        row.started_work = row
            .conversation_id
            .as_ref()
            .and_then(|id| started.get(&(row.provider.clone(), id.clone())))
            .copied();
    }
    rows
}

/// Each conversation row's running subagents, and what works in the
/// sessions it started, as the tick last read them: the sessions other
/// apps run (AI Juggler's own are counted on their session's row).
#[must_use]
pub fn counted_conversations(
    state: &Arc<AppState>,
    mut rows: Vec<ConversationInfo>,
) -> Vec<ConversationInfo> {
    let (counts, started) = published(state);
    for row in &mut rows {
        let key = Row::Conversation(row.account_id.clone(), row.id.clone());
        row.subtask_count = counts.get(&key).copied();
        row.started_work = started.get(&(row.tool.clone(), row.id.clone())).copied();
    }
    rows
}

/// When each session's running subagents were last seen at work, as the
/// last pass read them (a session with none is left out).
#[must_use]
pub(crate) fn running_seen(state: &AppState) -> HashMap<Live, super::Seen> {
    let seen = state.subagents.seen.lock();
    seen.map(|seen| seen.clone()).unwrap_or_default()
}

/// A test's running subagents of a session, by when each was last seen at
/// work.
#[cfg(test)]
pub(crate) fn publish_seen_for_test(state: &AppState, session: Live, seen: &[Option<i64>]) {
    let mut published = state.subagents.seen.lock().unwrap();
    published.insert(session, seen.into());
}

/// A test's count for `row`, as a pass would publish it.
#[cfg(test)]
pub(crate) fn publish_for_test(state: &AppState, row: Row, running: u64) {
    state.subagents.counts.lock().unwrap().insert(row, running);
}

/// Reads each live session's subagents and publishes the counts; says
/// which lists' counts changed (the caller tells the UI).
pub fn tick(state: &Arc<AppState>) -> Changed {
    let mut followed = live_sessions(state);
    followed.extend(live_conversations(state, &followed));
    let rows: Vec<(SessionKey, Row)> = followed
        .iter()
        .map(|one| ((one.tool.clone(), one.key.1.clone()), one.row.clone()))
        .collect();
    let messages = crate::features::conversations::last_messages::enabled(state);
    let dir = super::index_dir(state);
    let cache = state.cache.gate();
    let mut changed = pass(
        &state.subagents,
        followed,
        &|tool, scope| reader_for(&state.registry, tool, scope),
        Some((&cache, &dir, messages)),
    );
    if started_moved(state, &rows) {
        // Its session's row may be on either list.
        changed = Changed {
            sessions: true,
            conversations: true,
        };
    }
    let passes = state
        .subagents
        .passes
        .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if passes.is_multiple_of(DETAILS_EVERY) {
        follow_details(&state.subagents, &cache, &dir, messages);
    }
    changed
}

/// Publishes what works now in the sessions each session started, from the
/// links and states the live refresher last saw and the counts just
/// published; whether it differs from before. `rows`: each followed
/// session's row.
fn started_moved(state: &Arc<AppState>, rows: &[(SessionKey, Row)]) -> bool {
    let readers = &state.subagents;
    let model = state.conversations.live_model();
    let counts = readers
        .counts
        .lock()
        .map(|counts| counts.clone())
        .unwrap_or_default();
    let mut running: HashMap<&SessionKey, u64> = HashMap::new();
    for (key, row) in rows {
        let count = counts.get(row).copied().unwrap_or(0);
        // One session on two accounts is one session.
        let most = running.entry(key).or_default();
        *most = count.max(*most);
    }
    let own: Vec<(&SessionKey, &str)> = rows
        .iter()
        .filter_map(|(key, row)| match row {
            Row::Session(session) => Some((key, session.as_str())),
            Row::Conversation(..) => None,
        })
        .collect();
    let work = Links::new(&model.started).work(&open_now(state, &model, &own), &|key| {
        running.get(key).copied().unwrap_or(0)
    });
    let Ok(mut published) = readers.started.lock() else {
        return false;
    };
    let moved = *published != work;
    *published = work;
    moved
}

/// AJ-E1520 (0.3): every this many passes (10 s), a live session's
/// subagents' own transcripts are read on (what they ran: the Processes
/// view's "started by"), within [`LIVE_BUDGET`]; AJ-E805 R3: listed,
/// redacted and saved only when its reader's revision moved.
const DETAILS_EVERY: u64 = 5;

/// What one such read takes at most, per session.
const LIVE_BUDGET: u64 = 8 * 1024 * 1024;

/// Reads on each live session's subagents' own transcripts and keeps
/// their commands (and the index) current.
fn follow_details(
    readers: &Readers,
    cache: &crate::features::cache::Gate,
    dir: &std::path::Path,
    messages: bool,
) {
    let live: Vec<Arc<Entry>> = readers
        .kept
        .lock()
        .map(|kept| kept.live.values().cloned().collect())
        .unwrap_or_default();
    for entry in live {
        // AJ-E805 R3: listed, redacted and kept again only when its reader
        // read anything new; a checkpoint a save held back for its 60 s is
        // still taken.
        let Some(listed) = entry.follow(LIVE_BUDGET, messages) else {
            entry.save_within(cache, dir, messages, super::SAVE_LIVE_EVERY);
            continue;
        };
        let Ok(cleans) = entry
            .clean
            .lock()
            .map(|mut cleaned| cleaned.all(&listed.agents, messages))
        else {
            continue;
        };
        entry.remember(&listed.agents, &cleans);
        entry.save_within(cache, dir, messages, super::SAVE_LIVE_EVERY);
    }
}

/// The reader the count makes for `tool`'s conversation `scope`: its
/// adapter's, when that adapter lists subagents (the seam: no tool is
/// named here); `None` otherwise.
#[must_use]
pub fn reader_for(
    registry: &AdapterRegistry,
    tool: &str,
    scope: SubagentScope<'_>,
) -> Option<Box<dyn SubagentReader>> {
    let adapter = registry.get(&HarnessId::new(tool))?;
    if !adapter.subagent_support().is_supported() {
        return None;
    }
    adapter.subagent_reader(scope)
}

/// The sessions that haven't ended, each with its conversation as the
/// conversations index has it (the tab's own key). One not indexed yet
/// (a session that just started) is followed from the next pass that
/// finds it.
fn live_sessions(state: &Arc<AppState>) -> Vec<Followed> {
    let wanted: Vec<(String, String, String)> = {
        let Ok(storage) = state.storage.lock() else {
            return Vec::new();
        };
        let Ok(live) = storage.sessions().live() else {
            return Vec::new();
        };
        let mut accounts: HashMap<ProfileId, Option<String>> = HashMap::new();
        live.into_iter()
            .filter_map(|record| {
                let conversation = record.conversation?;
                let account = accounts
                    .entry(record.profile.clone())
                    .or_insert_with(|| {
                        storage
                            .profiles()
                            .get(&record.profile)
                            .ok()
                            .map(|profile| profile.account.to_string())
                    })
                    .clone()?;
                Some((
                    record.id.to_string(),
                    account,
                    conversation.as_str().to_owned(),
                ))
            })
            .collect()
    };
    wanted
        .into_iter()
        .filter_map(|(session, account, id)| {
            let conversation = state.conversations.conversation_of(&account, &id)?;
            Some(Followed {
                row: Row::Session(session),
                tool: conversation.tool,
                key: (account, id, conversation.path),
            })
        })
        .collect()
}

/// The conversations a running session is on that no session in `own`
/// follows: the sessions other apps run (and an own session the tool
/// never named its conversation to), each by its conversation's row.
fn live_conversations(state: &Arc<AppState>, own: &[Followed]) -> Vec<Followed> {
    let followed: HashSet<(&str, &str)> = own
        .iter()
        .map(|one| (one.key.0.as_str(), one.key.1.as_str()))
        .collect();
    state
        .conversations
        .live_keys()
        .into_iter()
        .filter(|(account, _, id)| !followed.contains(&(account.as_str(), id.as_str())))
        .filter_map(|(account, tool, id)| {
            let conversation = state.conversations.conversation_of(&account, &id)?;
            (conversation.tool == tool).then(|| Followed {
                row: Row::Conversation(account.clone(), id.clone()),
                tool,
                key: (account, id, conversation.path),
            })
        })
        .collect()
}

/// One pass over `followed`: refreshes each one's reader (the tab's when
/// it keeps one, else its own, made by `make`), publishes the counts and
/// lets the readers of sessions no longer followed go. Says which lists'
/// counts changed.
pub(crate) fn pass(
    readers: &Readers,
    followed: Vec<Followed>,
    make: MakeReader<'_>,
    saved: Option<(&crate::features::cache::Gate, &std::path::Path, bool)>,
) -> Changed {
    let before: HashMap<Row, u64> = readers
        .counts
        .lock()
        .map(|counts| counts.clone())
        .unwrap_or_default();
    let seen_before = readers
        .seen
        .lock()
        .map(|seen| seen.clone())
        .unwrap_or_default();
    let mut counts: HashMap<Row, u64> = HashMap::with_capacity(followed.len());
    let mut seen = HashMap::new();
    let mut live: HashMap<Row, Arc<Entry>> = HashMap::with_capacity(followed.len());
    let now = crate::commands::now_millis();
    let at_work = |running: &super::Seen| {
        let at_work = running.iter().filter(|seen| !left_on(**seen, now));
        at_work.count() as u64
    };
    for one in followed {
        let kept = readers.find(&one.key).or_else(|| {
            let scope = SubagentScope {
                path: &one.key.2,
                id: &one.key.1,
            };
            make(&one.tool, scope).map(|reader| match saved {
                Some((cache, dir, messages)) => {
                    Entry::resumed(cache, dir, messages, one.key.clone(), reader)
                }
                None => Entry::new(one.key.clone(), reader),
            })
        });
        let Some(entry) = kept else {
            continue;
        };
        let session = (one.key.0.clone(), one.tool.clone(), one.key.1.clone());
        match entry.count() {
            Some((Ok(true), running)) => {
                counts.insert(one.row.clone(), at_work(&running));
                if !running.is_empty() {
                    seen.insert(session, running);
                }
            }
            // Still catching up: the last count stands until it has.
            Some((Ok(false), _)) => {
                if let Some(&last) = before.get(&one.row) {
                    counts.insert(one.row.clone(), last);
                }
                if let Some(last) = seen_before.get(&session) {
                    seen.insert(session, Arc::clone(last));
                }
            }
            // No record yet, or not readable now: not counted.
            Some((Err(_), _)) | None => {}
        }
        live.insert(one.row, entry);
    }
    if let Ok(mut kept) = readers.kept.lock() {
        kept.live = live;
    }
    let changed = changed(&before, &counts);
    if let Ok(mut published) = readers.counts.lock() {
        *published = counts;
    }
    if let Ok(mut published) = readers.seen.lock() {
        *published = seen;
    }
    changed
}

/// Which lists' rows have a count that differs between `before` and
/// `after` (one gained, lost or changed).
fn changed(before: &HashMap<Row, u64>, after: &HashMap<Row, u64>) -> Changed {
    let mut out = Changed::default();
    let differs = before
        .iter()
        .filter(|(row, count)| after.get(*row) != Some(*count))
        .chain(after.iter().filter(|(row, _)| !before.contains_key(*row)))
        .map(|(row, _)| row);
    for row in differs {
        match row {
            Row::Session(_) => out.sessions = true,
            Row::Conversation(..) => out.conversations = true,
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use std::cell::Cell;
    use std::path::PathBuf;
    use std::sync::Mutex;

    use juggler_adapter::subagents::{Subagent, SubagentStatus};

    use super::*;

    /// What a fake tool's records say on each refresh: whether it has
    /// caught up, and the statuses of its subagents.
    type Script = Arc<Mutex<Vec<std::io::Result<(bool, Vec<SubagentStatus>)>>>>;

    struct Fake {
        script: Script,
        agents: Vec<Subagent>,
    }

    impl SubagentReader for Fake {
        fn refresh(&mut self) -> std::io::Result<bool> {
            let next = {
                let mut script = self.script.lock().unwrap();
                if script.len() > 1 {
                    script.remove(0)
                } else {
                    match script.first() {
                        Some(Ok(step)) => Ok(step.clone()),
                        Some(Err(_)) | None => Err(std::io::Error::other("gone")),
                    }
                }
            };
            let (caught_up, statuses) = next?;
            self.agents = statuses
                .into_iter()
                .enumerate()
                .map(|(n, status)| Subagent {
                    id: format!("a{n}"),
                    kind: None,
                    task: None,
                    status,
                    started_ms: None,
                    ended_ms: None,
                    parent: None,
                    depth: 1,
                    background: None,
                    transcript: None,
                    details: juggler_adapter::subagents::SubagentDetails::default(),
                })
                .collect();
            Ok(caught_up)
        }

        fn subagents(&self) -> Vec<Subagent> {
            self.agents.clone()
        }
    }

    fn followed(session: &str) -> Followed {
        Followed {
            row: Row::Session(session.to_owned()),
            key: (
                "acc".to_owned(),
                format!("conv-{session}"),
                PathBuf::from(format!("/nowhere/{session}.jsonl")),
            ),
            tool: "any-tool".to_owned(),
        }
    }

    fn count(readers: &Readers, session: &str) -> Option<u64> {
        readers
            .counts
            .lock()
            .unwrap()
            .get(&Row::Session(session.to_owned()))
            .copied()
    }

    /// A session another app runs, on `tool`: its conversation's row.
    fn elsewhere(id: &str, tool: &str) -> Followed {
        Followed {
            row: Row::Conversation("acc".to_owned(), id.to_owned()),
            key: (
                "acc".to_owned(),
                id.to_owned(),
                PathBuf::from(format!("/nowhere/{id}")),
            ),
            tool: tool.to_owned(),
        }
    }

    use SubagentStatus::{Done, Running, Unknown};

    /// What the app asked of a [`Still`] reader.
    #[derive(Default)]
    struct Asked {
        running: u32,
        listed: u32,
        checkpoints: u32,
    }

    /// A reader that says its revision (moved by the test), counting what
    /// the app asks of it.
    struct Still {
        revision: Arc<std::sync::atomic::AtomicU64>,
        asked: Arc<Mutex<Asked>>,
    }

    impl SubagentReader for Still {
        fn refresh(&mut self) -> std::io::Result<bool> {
            Ok(true)
        }

        fn revision(&self) -> Option<u64> {
            Some(self.revision.load(std::sync::atomic::Ordering::Relaxed))
        }

        fn subagents(&self) -> Vec<Subagent> {
            self.asked.lock().unwrap().listed += 1;
            vec![Subagent {
                id: "a1".to_owned(),
                status: Running,
                depth: 1,
                ..Subagent::default()
            }]
        }

        fn running_seen(&self) -> Vec<Option<i64>> {
            self.asked.lock().unwrap().running += 1;
            vec![None]
        }

        fn checkpoint(&self, _: &juggler_adapter::subagents::TextFilter<'_>) -> Option<Vec<u8>> {
            self.asked.lock().unwrap().checkpoints += 1;
            Some(self.revision().unwrap_or_default().to_string().into_bytes())
        }
    }

    /// A reader whose running subagents were last seen at work then.
    struct SeenAt(Vec<Option<i64>>);

    impl SubagentReader for SeenAt {
        fn refresh(&mut self) -> std::io::Result<bool> {
            Ok(true)
        }

        fn subagents(&self) -> Vec<Subagent> {
            Vec::new()
        }

        fn running_seen(&self) -> Vec<Option<i64>> {
            self.0.clone()
        }
    }

    /// The icon said "1 agent" beside "Idle": the state had written the
    /// same one off as left on.
    #[test]
    fn one_left_on_is_not_in_the_count_its_state_reads_it_beside_the_rest() {
        const HOUR: i64 = 60 * 60 * 1000;
        let now = crate::commands::now_millis();
        let seen = vec![Some(now - HOUR), Some(now - 13 * HOUR), None];
        let make = |_: &str, _: SubagentScope<'_>| -> Option<Box<dyn SubagentReader>> {
            Some(Box::new(SeenAt(seen.clone())))
        };
        let readers = Readers::default();
        pass(&readers, vec![followed("s1")], &make, None);
        assert_eq!(count(&readers, "s1"), Some(2));
        let published = readers.seen.lock().unwrap();
        assert_eq!(published.values().next().unwrap().to_vec(), seen);
    }

    /// One live session read by a [`Still`] reader, its revision moved by
    /// the test, with the count's passes and the details pass.
    struct StillSession {
        revision: Arc<std::sync::atomic::AtomicU64>,
        asked: Arc<Mutex<Asked>>,
        readers: Readers,
        cache: crate::features::cache::Gate,
        index: tempfile::TempDir,
    }

    impl StillSession {
        fn new() -> Self {
            Self {
                revision: Arc::new(std::sync::atomic::AtomicU64::new(1)),
                asked: Arc::new(Mutex::new(Asked::default())),
                readers: Readers::default(),
                cache: crate::features::cache::Gate::default(),
                index: tempfile::tempdir().unwrap(),
            }
        }

        /// One count pass.
        fn count(&self) {
            let make = |_: &str, _: SubagentScope<'_>| -> Option<Box<dyn SubagentReader>> {
                Some(Box::new(Still {
                    revision: Arc::clone(&self.revision),
                    asked: Arc::clone(&self.asked),
                }))
            };
            pass(&self.readers, vec![followed("s1")], &make, None);
        }

        /// One details pass.
        fn details(&self) {
            follow_details(&self.readers, &self.cache, self.index.path(), true);
        }

        fn moved(&self) {
            self.revision
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }

        /// (running, listed, checkpoints) asked so far.
        fn asked(&self) -> (u32, u32, u32) {
            let asked = self.asked.lock().unwrap();
            (asked.running, asked.listed, asked.checkpoints)
        }
    }

    /// AJ-E805 R3: a reader whose revision stands is neither counted nor
    /// listed, redacted or saved again; one that moved is, at once.
    #[test]
    fn a_reader_whose_revision_stands_is_not_counted_listed_or_saved_again() {
        let session = StillSession::new();
        for _ in 0..5 {
            session.count();
            session.details();
        }
        assert_eq!(count(&session.readers, "s1"), Some(1));
        assert_eq!(session.asked(), (1, 1, 1), "counted, listed, saved once");
        session.moved();
        session.count();
        session.details();
        // Counted and listed again at once; its next checkpoint waits out
        // the 60 s between saves.
        assert_eq!(session.asked(), (2, 2, 1));
    }

    /// AJ-E805 R3: a checkpoint held back by the 60 s between saves is
    /// still taken on a later details pass with nothing new to read.
    #[test]
    fn a_held_back_checkpoint_is_taken_once_its_wait_is_over() {
        let session = StillSession::new();
        session.count();
        session.details();
        session.moved();
        session.details();
        assert_eq!(session.asked().2, 1, "held back");
        // The wait is over (as 60 s later).
        let entry =
            session.readers.kept.lock().unwrap().live[&Row::Session("s1".to_owned())].clone();
        entry.saved.lock().unwrap().at = None;
        session.details();
        assert_eq!(session.asked(), (1, 2, 2), "taken, nothing listed again");
        session.details();
        assert_eq!(session.asked().2, 2, "and not again");
    }

    #[test]
    fn any_tool_with_a_reader_is_counted_running_only_and_null_until_caught_up() {
        let script: Script = Arc::new(Mutex::new(vec![
            Ok((false, vec![Running])),
            Ok((true, vec![Running, Running, Done, Unknown])),
            Ok((true, vec![Running, Done, Done, Unknown])),
        ]));
        let made = Cell::new(0);
        let make = |tool: &str, _: SubagentScope<'_>| -> Option<Box<dyn SubagentReader>> {
            assert_eq!(tool, "any-tool");
            made.set(made.get() + 1);
            Some(Box::new(Fake {
                script: Arc::clone(&script),
                agents: Vec::new(),
            }))
        };
        let readers = Readers::default();
        assert!(
            !pass(&readers, vec![followed("s1")], &make, None).any(),
            "nothing read yet"
        );
        assert_eq!(
            count(&readers, "s1"),
            None,
            "still catching up: never a guess"
        );
        assert!(pass(&readers, vec![followed("s1")], &make, None).any());
        assert_eq!(
            count(&readers, "s1"),
            Some(2),
            "done and unknown aren't running"
        );
        assert!(pass(&readers, vec![followed("s1")], &make, None).any());
        assert_eq!(count(&readers, "s1"), Some(1));
        assert!(
            !pass(&readers, vec![followed("s1")], &make, None).any(),
            "no change, no emit"
        );
        assert_eq!(made.get(), 1, "one reader, refreshed each pass");
    }

    #[test]
    fn a_session_that_ends_leaves_the_count_and_its_reader_goes() {
        let script: Script = Arc::new(Mutex::new(vec![Ok((true, vec![Running]))]));
        let make = |_: &str, _: SubagentScope<'_>| -> Option<Box<dyn SubagentReader>> {
            Some(Box::new(Fake {
                script: Arc::clone(&script),
                agents: Vec::new(),
            }))
        };
        let readers = Readers::default();
        assert!(pass(&readers, vec![followed("s1"), followed("s2")], &make, None).any());
        assert_eq!(count(&readers, "s1"), Some(1));
        assert!(
            pass(&readers, vec![followed("s2")], &make, None).any(),
            "s1 left the count"
        );
        assert_eq!(count(&readers, "s1"), None, "ended: unknown, not 0");
        assert_eq!(count(&readers, "s2"), Some(1));
        let kept = readers.kept.lock().unwrap();
        assert_eq!(kept.live.len(), 1);
        assert!(kept.live.contains_key(&Row::Session("s2".to_owned())));
    }

    #[test]
    fn the_tabs_reader_is_the_counts_and_outlives_the_session() {
        let script: Script = Arc::new(Mutex::new(vec![Ok((true, vec![Running, Running]))]));
        let readers = Readers::default();
        let one = followed("s1");
        let tab = Entry::new(
            one.key.clone(),
            Box::new(Fake {
                script: Arc::clone(&script),
                agents: Vec::new(),
            }),
        );
        readers.used(&tab, super::super::READERS_KEPT);
        let never = |_: &str, _: SubagentScope<'_>| -> Option<Box<dyn SubagentReader>> {
            panic!("the tab's reader is reused, not a second one made")
        };
        assert!(pass(&readers, vec![one], &never, None).any());
        assert_eq!(count(&readers, "s1"), Some(2));
        assert!(Arc::ptr_eq(
            &readers.kept.lock().unwrap().live[&Row::Session("s1".to_owned())],
            &tab
        ));
        assert!(pass(&readers, Vec::new(), &never, None).any());
        assert_eq!(
            readers.kept.lock().unwrap().tab.len(),
            1,
            "the tab keeps its own"
        );
    }

    #[test]
    fn no_record_or_no_reader_is_not_counted() {
        let gone: Script = Arc::new(Mutex::new(vec![Err(std::io::Error::other("no file"))]));
        let make = |tool: &str, _: SubagentScope<'_>| -> Option<Box<dyn SubagentReader>> {
            (tool == "any-tool").then(|| {
                Box::new(Fake {
                    script: Arc::clone(&gone),
                    agents: Vec::new(),
                }) as Box<dyn SubagentReader>
            })
        };
        let readers = Readers::default();
        let mut other = followed("s2");
        other.tool = "keeps-none".to_owned();
        assert!(!pass(&readers, vec![followed("s1"), other], &make, None).any());
        assert_eq!(count(&readers, "s1"), None, "unreadable: not a 0");
        assert_eq!(count(&readers, "s2"), None, "no reader: not a 0");
        let kept = readers.kept.lock().unwrap();
        assert!(
            kept.live.contains_key(&Row::Session("s1".to_owned())),
            "kept, to read again next pass"
        );
        assert!(!kept.live.contains_key(&Row::Session("s2".to_owned())));
    }

    #[test]
    fn a_session_another_app_runs_is_counted_on_its_conversations_row_for_any_tool() {
        let script: Script = Arc::new(Mutex::new(vec![Ok((true, vec![Running, Running, Done]))]));
        let made: Mutex<Vec<String>> = Mutex::new(Vec::new());
        let make = |tool: &str, _: SubagentScope<'_>| -> Option<Box<dyn SubagentReader>> {
            made.lock().unwrap().push(tool.to_owned());
            Some(Box::new(Fake {
                script: Arc::clone(&script),
                agents: Vec::new(),
            }))
        };
        let readers = Readers::default();
        let changed = pass(
            &readers,
            vec![elsewhere("thread-1", "codex"), elsewhere("ses-2", "kimi")],
            &make,
            None,
        );
        assert_eq!(
            changed,
            Changed {
                sessions: false,
                conversations: true
            },
            "only the conversations' list is told"
        );
        let counts = readers.counts.lock().unwrap().clone();
        assert_eq!(
            counts.get(&Row::Conversation("acc".into(), "thread-1".into())),
            Some(&2)
        );
        assert_eq!(
            counts.get(&Row::Conversation("acc".into(), "ses-2".into())),
            Some(&2)
        );
        assert_eq!(
            *made.lock().unwrap(),
            ["codex", "kimi"],
            "each by its own tool"
        );

        // An own session changing tells only the sessions' list.
        let changed = pass(
            &readers,
            vec![
                elsewhere("thread-1", "codex"),
                elsewhere("ses-2", "kimi"),
                followed("s1"),
            ],
            &make,
            None,
        );
        assert_eq!(
            changed,
            Changed {
                sessions: true,
                conversations: false
            }
        );
    }
}

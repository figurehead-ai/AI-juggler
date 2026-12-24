//! AJ-E1520 (0.2): the session page's Subagents tab — every subagent a
//! session started (and theirs), for any session the app shows, its own
//! or another app's, from the tool's own records.
//!
//! Nothing here knows which tool wrote them (ADR-0002): the session's
//! tool's adapter says whether it can list them
//! (`juggler_adapter::ToolTranscripts::subagent_support`) and reads them
//! (`juggler_adapter::ToolTranscripts::subagent_reader`); this module keeps a reader per
//! session whose page is open (a few, the latest used), redacts their
//! words (D-14, `clean.rs`), and says "running" only while the session
//! is open (D-06: once it has ended, a subagent its records never saw
//! end is unknown).
//!
//! The page's rows are one tree of who works for the session (`tree.rs`):
//! its subagents, the sessions it started (`started.rs`, from their app's
//! records) and theirs, what works now first, then what finished by day.
//!
//! 0.3: what each one was given, used and did (`view.rs`: one session's
//! subagents as a tree; `detail.rs`: one subagent's page), and a saved index
//! (`index.rs`): a reader's checkpoint, redacted, so a session with
//! hundreds of subagents opens at once and reads only what grew. A
//! project's subagents are its sessions' together (`project.rs`).
//!
//! The rail's count of a live session's running subagents (I-08,
//! `count.rs`) is read by the same readers: one source for the row and
//! the tab, for every tool whose adapter lists subagents, and for every
//! live session the rail shows, AI Juggler's own or another app's.
//!
//! A subagent's conversation is read like the session's own (the same
//! last-turns reader, paged, followed while it runs), from the transcript
//! its reader found — never a path the page names. Read only when the
//! page asks, kept nowhere (D-37), and off with the session's last
//! messages in Settings.
//!
//! The index is one of the local caches (ADR-0023): written only while
//! the cache is on, its prompts, results and messages only while last
//! messages are on too, and dropped at once when last messages are
//! turned off.

pub mod attribute;
pub mod clean;
pub mod commands;
pub mod count;
pub mod detail;
pub mod dto;
pub mod index;
pub mod project;
pub mod standing;
pub mod started;
pub mod tree;
pub mod view;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use juggler_adapter::subagents::{
    Subagent, SubagentConversations, SubagentReader, SubagentScope, SubagentSupport,
    SubagentTokens, TokensCounted,
};
use juggler_core::model::HarnessId;

use crate::error::AppResult;
use crate::features::cache::Gate;
use crate::features::conversations::last_messages::{self, Ask, LastMessagesInfo};
use crate::paging::{Page, PageRequest};
use crate::state::AppState;

use dto::{SubagentsInfo, SubagentsQuery, SubagentsSummaryInfo};
pub use view::{Found, status_word};

/// How many sessions' readers the tab keeps (the pages opened last) on
/// a Mac of medium memory (half on 8 GB, twice on more than 16 GB); a
/// live session's also stays while the count follows it.
const READERS_KEPT: usize = 8;

/// The most bytes of subagents' own transcripts one ask of the tab reads
/// (a first read of a long session is spread over a few asks).
pub const TAB_BUDGET: u64 = 96 * 1024 * 1024;

/// A reader's index is saved at most this often while it changes.
const SAVE_EVERY: Duration = Duration::from_secs(15);

/// AJ-E805 R3: the rail's details pass saves a live session's index at
/// most this often (the tab's own reads still every [`SAVE_EVERY`]): a
/// working session with hundreds of subagents changes at every pass, and
/// its whole checkpoint is megabytes. The index only lets a tab open at
/// once after a restart; one a minute old has a minute's growth to read.
const SAVE_LIVE_EVERY: Duration = Duration::from_secs(60);

/// What a reader is kept by: the account, the tool's id for the
/// conversation, and the record the conversations index found for it.
type Key = (String, String, PathBuf);

/// One command a subagent ran, for the Processes view's "started by".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentCommand {
    /// When it was asked for, epoch ms.
    pub at_ms: i64,
    /// The command, redacted.
    pub command: String,
    /// The subagent's id and its task (redacted).
    pub id: String,
    /// Its task (redacted), else its type.
    pub title: String,
}

/// What a reader's index last saved.
#[derive(Default)]
struct Saved {
    at: Option<Instant>,
    print: u64,
    /// AJ-E805 R3: the reader's revision its last checkpoint was taken
    /// at; while the reader stays there, nothing is taken again.
    revision: Option<u64>,
    /// Each text's redaction, by its raw words' print (a save redacts
    /// only what's new), as kept with last messages as `memo_messages`
    /// says: a change of the setting starts it again, so a prompt kept
    /// while they were on is never saved after they're turned off.
    memo: HashMap<u64, Option<String>>,
    memo_messages: bool,
}

/// One session's reader. Its tab and the rail's count share it, each
/// taking its lock to read: another session never waits on it.
struct Entry {
    key: Key,
    reader: Mutex<Box<dyn SubagentReader>>,
    saved: Mutex<Saved>,
    clean: Mutex<clean::Cleaned>,
    commands: Mutex<Arc<Vec<AgentCommand>>>,
    /// AJ-E805 R3: the count, by the reader's revision it was taken at
    /// (taken under the reader's lock).
    counted: Mutex<Option<(u64, Seen)>>,
    /// AJ-E805 R3: the reader's revision and the last-messages setting
    /// the details pass last listed, redacted and kept the commands at.
    followed: Mutex<Option<(u64, bool)>>,
}

/// What one read of a reader found.
struct Listed {
    refreshed: std::io::Result<bool>,
    details: bool,
    agents: Vec<Subagent>,
    session_tokens: Option<SubagentTokens>,
    counted: TokensCounted,
}

impl Entry {
    fn new(key: Key, reader: Box<dyn SubagentReader>) -> Arc<Self> {
        Arc::new(Self {
            key,
            reader: Mutex::new(reader),
            saved: Mutex::new(Saved::default()),
            clean: Mutex::new(clean::Cleaned::default()),
            commands: Mutex::new(Arc::new(Vec::new())),
            counted: Mutex::new(None),
            followed: Mutex::new(None),
        })
    }

    /// A reader picked up from its saved index, when it has one.
    fn resumed(
        cache: &Gate,
        dir: &Path,
        messages: bool,
        key: Key,
        mut reader: Box<dyn SubagentReader>,
    ) -> Arc<Self> {
        let path = index::path_for(dir, &key.0, &key.1, &key.2);
        if let Some(bytes) = index::load(cache, &path, messages) {
            let _ = reader.resume(&bytes);
        }
        Self::new(key, reader)
    }

    /// Reads what its records gained (within the reader's budget) and how
    /// many run; `None` when a read panicked on this reader (the next ask
    /// makes a new one).
    ///
    /// AJ-E805 R3: a reader that says its revision is counted again only
    /// when that moved (a session whose records stand still costs its
    /// reader's own check).
    fn count(&self) -> Option<(std::io::Result<bool>, Seen)> {
        let mut reader = self.reader.lock().ok()?;
        let refreshed = reader.refresh();
        let revision = reader.revision();
        let mut counted = self.counted.lock().ok()?;
        let running = match (&*counted, revision) {
            (Some((at, running)), Some(now)) if *at == now => Arc::clone(running),
            _ => {
                let running: Seen = reader.running_seen().into();
                *counted = revision.map(|now| (now, Arc::clone(&running)));
                running
            }
        };
        Some((refreshed, running))
    }

    /// AJ-E805 R3: the details pass's read: what its records and its
    /// subagents' own gained (the latter within `budget` bytes), listed
    /// only when the reader's revision (or the last-messages setting)
    /// moved since the last such listing; `None` when nothing did, or when
    /// a read panicked on this reader.
    fn follow(&self, budget: u64, messages: bool) -> Option<Listed> {
        let mut reader = self.reader.lock().ok()?;
        let refreshed = reader.refresh();
        let details = reader.refresh_details(budget).unwrap_or(true);
        let revision = reader.revision();
        let mut followed = self.followed.lock().ok()?;
        if let Some(now) = revision
            && *followed == Some((now, messages))
        {
            return None;
        }
        *followed = revision.map(|now| (now, messages));
        Some(Listed {
            refreshed,
            details,
            agents: reader.subagents(),
            session_tokens: reader.session_tokens(),
            counted: reader.tokens_counted(),
        })
    }

    /// Reads what its records and its subagents' own gained (the latter
    /// within `budget` bytes) and lists every subagent.
    fn list(&self, budget: u64) -> Option<Listed> {
        let mut reader = self.reader.lock().ok()?;
        let refreshed = reader.refresh();
        let details = reader.refresh_details(budget).unwrap_or(true);
        Some(Listed {
            refreshed,
            details,
            agents: reader.subagents(),
            session_tokens: reader.session_tokens(),
            counted: reader.tokens_counted(),
        })
    }

    /// Keeps each subagent's commands (redacted) for the Processes view.
    fn remember(&self, agents: &[Subagent], cleans: &HashMap<String, Arc<clean::Clean>>) {
        let mut out = Vec::new();
        for agent in agents {
            let Some(clean) = cleans.get(&agent.id) else {
                continue;
            };
            let title = clean
                .task
                .clone()
                .or_else(|| agent.kind.clone())
                .unwrap_or_else(|| "A subagent".to_owned());
            for (at, command) in &clean.commands {
                if let Some(at) = at {
                    out.push(AgentCommand {
                        at_ms: *at,
                        command: command.clone(),
                        id: agent.id.clone(),
                        title: title.clone(),
                    });
                }
            }
        }
        out.sort_by_key(|command| command.at_ms);
        if let Ok(mut kept) = self.commands.lock() {
            *kept = Arc::new(out);
        }
    }

    /// Saves its index when it's due and something changed (never while
    /// the cache is off or the disk nearly full).
    fn save(&self, cache: &Gate, dir: &Path, messages: bool) {
        self.save_within(cache, dir, messages, SAVE_EVERY);
    }

    /// [`Self::save`], at most every `every`.
    fn save_within(&self, cache: &Gate, dir: &Path, messages: bool, every: Duration) {
        if !cache.may_write() {
            return;
        }
        let Ok(mut saved) = self.saved.lock() else {
            return;
        };
        if saved.memo_messages != messages {
            saved.memo.clear();
            saved.memo_messages = messages;
            saved.at = None;
            saved.revision = None;
        }
        let Ok(reader) = self.reader.lock() else {
            return;
        };
        // AJ-E805 R3: nothing read since the last checkpoint: nothing to
        // take (a checkpoint is the whole of what was read, redacted).
        let revision = reader.revision();
        if revision.is_some() && saved.revision == revision {
            return;
        }
        if saved.at.is_some_and(|at| at.elapsed() < every) {
            return;
        }
        let memo = std::cell::RefCell::new(std::mem::take(&mut saved.memo));
        let filter = |kind, text: &str| {
            let print = print_of(kind, text);
            if let Some(kept) = memo.borrow().get(&print) {
                return kept.clone();
            }
            let kept = clean::kept(kind, text, messages);
            memo.borrow_mut().insert(print, kept.clone());
            kept
        };
        let checkpoint = reader.checkpoint(&filter);
        drop(reader);
        saved.memo = memo.into_inner();
        saved.at = Some(Instant::now());
        let Some(bytes) = checkpoint else {
            saved.revision = revision;
            return;
        };
        // A reader that says its revision moved has read something, and a
        // checkpoint holds every offset: no print of the whole (megabytes)
        // to find an unchanged one. A reader that can't tell is printed.
        let print = if revision.is_some() {
            0
        } else {
            print_of(
                juggler_adapter::subagents::SubagentText::Task,
                &String::from_utf8_lossy(&bytes),
            )
        };
        if revision.is_none() && print == saved.print {
            return;
        }
        let path = index::path_for(dir, &self.key.0, &self.key.1, &self.key.2);
        if index::save(cache, &path, messages, &bytes).unwrap_or(false) {
            saved.print = print;
            saved.revision = revision;
        }
    }
}

/// A text's print, with its kind.
fn print_of(kind: juggler_adapter::subagents::SubagentText, text: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325 ^ (kind as u64);
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

/// The readers kept.
#[derive(Default)]
struct Kept {
    /// The sessions whose Subagents tab was opened last, the latest last.
    tab: Vec<Arc<Entry>>,
    /// Each live session's, by its rail row (`count.rs`).
    live: HashMap<count::Row, Arc<Entry>>,
}

/// When each running subagent of a session was last seen at work (`None`:
/// not recorded).
pub(crate) type Seen = Arc<[Option<i64>]>;

/// Each session's subagent reader, for its tab and the rail's count, and
/// the count each live session last read.
#[derive(Default)]
pub struct Readers {
    kept: Mutex<Kept>,
    /// What the count last published: each live session's subagents at
    /// work, by its rail row.
    counts: Mutex<HashMap<count::Row, u64>>,
    /// When each one was last seen at work, the ones left on too, by its
    /// session's account, tool and the tool's id for it: a session's state
    /// reads them
    /// (`conversations::still_running::add_subagents`).
    seen: Mutex<HashMap<crate::features::conversations::live::Live, Seen>>,
    /// What works now in the sessions each session started, by the session
    /// that started them (its tool and the tool's id for it).
    started: Mutex<HashMap<started::SessionKey, dto::StartedWorkInfo>>,
    /// The count's passes so far.
    passes: std::sync::atomic::AtomicU64,
}

impl std::fmt::Debug for Readers {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (tab, live) = self
            .kept
            .lock()
            .map_or((0, 0), |kept| (kept.tab.len(), kept.live.len()));
        let counted = self.counts.lock().map_or(0, |counts| counts.len());
        f.debug_struct("Readers")
            .field("tab", &tab)
            .field("live", &live)
            .field("counted", &counted)
            .finish_non_exhaustive()
    }
}

impl Readers {
    /// 0.5.5 J22's follow-up (Bot's count): every subagent the count last
    /// published as running, over the live sessions; `None` before its
    /// first pass (never a guessed 0).
    #[must_use]
    pub fn running_now(&self) -> Option<u64> {
        let counts = self.counts.lock().ok()?;
        let passes = self.passes.load(std::sync::atomic::Ordering::Relaxed);
        (passes > 0 || !counts.is_empty()).then(|| counts.values().sum())
    }

    /// Each live session's running subagents, as the count last published
    /// them (the rows with none left out); `None` before its first pass.
    #[must_use]
    pub fn running_by_row(&self) -> Option<Vec<(count::Row, u64)>> {
        let counts = self.counts.lock().ok()?;
        let passes = self.passes.load(std::sync::atomic::Ordering::Relaxed);
        (passes > 0 || !counts.is_empty()).then(|| {
            counts
                .iter()
                .filter(|(_, n)| **n > 0)
                .map(|(row, n)| (row.clone(), *n))
                .collect()
        })
    }

    /// The reader kept for `key`, the tab's or the count's (one a read
    /// panicked on is passed over).
    fn find(&self, key: &Key) -> Option<Arc<Entry>> {
        let kept = self.kept.lock().ok()?;
        kept.tab
            .iter()
            .chain(kept.live.values())
            .find(|entry| &entry.key == key && !entry.reader.is_poisoned())
            .cloned()
    }

    /// Whether the reader of `account`'s conversation `id` is kept.
    fn keeps(&self, account: &str, id: &str) -> bool {
        self.kept.lock().is_ok_and(|kept| {
            kept.tab
                .iter()
                .chain(kept.live.values())
                .any(|entry| entry.key.0 == account && entry.key.1 == id)
        })
    }

    /// The tab used `entry`: it is the latest, and the oldest beyond
    /// `keep` goes (a live session's stays with the count).
    fn used(&self, entry: &Arc<Entry>, keep: usize) {
        if let Ok(mut kept) = self.kept.lock() {
            kept.tab.retain(|other| other.key != entry.key);
            kept.tab.push(Arc::clone(entry));
            let extra = kept.tab.len().saturating_sub(keep);
            kept.tab.drain(..extra);
        }
    }

    /// AJ-E1520 (0.3): the commands the subagents of `account`'s
    /// conversation `id` ran, as its kept reader last listed them (no
    /// read: a session nobody follows has none).
    #[must_use]
    pub fn commands_of(&self, account: &str, id: &str) -> Arc<Vec<AgentCommand>> {
        let Ok(kept) = self.kept.lock() else {
            return Arc::default();
        };
        kept.tab
            .iter()
            .chain(kept.live.values())
            .find(|entry| entry.key.0 == account && entry.key.1 == id)
            .and_then(|entry| entry.commands.lock().ok().map(|c| Arc::clone(&c)))
            .unwrap_or_default()
    }
}

/// Why nothing is listed.
#[derive(Clone, Copy, Debug)]
pub enum Missing {
    /// No record of the session on this Mac.
    None,
    /// Its tool keeps none AI Juggler reads.
    Unsupported(&'static str),
    /// Its record couldn't be read.
    Unreadable,
}

/// The index folder, under AI Juggler's data folder.
fn index_dir(state: &AppState) -> PathBuf {
    state.data_dir.join(index::DIR)
}

/// Reads `account`'s conversation `id`'s subagents with its tool's
/// adapter (their own transcripts within `budget` bytes), keeping the
/// reader for the next ask and its index saved.
///
/// # Errors
///
/// Why nothing can be listed.
pub fn found(
    state: &Arc<AppState>,
    account: &str,
    id: &str,
    budget: u64,
) -> Result<Found, Missing> {
    let how = Reading {
        budget,
        keep: READERS_KEPT,
        messages: last_messages::enabled(state),
    };
    read(state, account, id, &how)
}

/// How one session of an ask is read.
struct Reading {
    /// The most bytes of its subagents' own transcripts.
    budget: u64,
    /// How many readers stay kept as pages', its own the latest (0: it
    /// isn't kept as one; the count already keeps a live session's).
    keep: usize,
    /// Whether last messages are on: one read of the setting per ask. Its
    /// storage lock can be held for seconds, and a project's page reads up
    /// to [`project::SESSIONS_MAX`] sessions.
    messages: bool,
}

/// [`found`], as `how` says.
fn read(state: &Arc<AppState>, account: &str, id: &str, how: &Reading) -> Result<Found, Missing> {
    let conversation = state
        .conversations
        .conversation_of(account, id)
        .ok_or(Missing::None)?;
    let adapter = state
        .registry
        .get(&HarnessId::new(conversation.tool.as_str()))
        .ok_or(Missing::Unsupported(juggler_adapter::subagents::UNANSWERED))?;
    let support = adapter.subagent_support();
    if let Some(reason) = support.reason() {
        return Err(Missing::Unsupported(reason));
    }
    let messages = how.messages;
    let dir = index_dir(state);
    let cache = state.cache.gate();
    let key = (account.to_owned(), id.to_owned(), conversation.path.clone());
    let entry = match state.subagents.find(&key) {
        Some(entry) => entry,
        None => Entry::resumed(
            &cache,
            &dir,
            messages,
            key,
            adapter
                .subagent_reader(SubagentScope {
                    path: &conversation.path,
                    id,
                })
                .ok_or(Missing::None)?,
        ),
    };
    if how.keep > 0 {
        // A page of many sessions keeps them all while it shows: one let
        // go would be read from its index again at every ask.
        let kept = cache.tier().scale(READERS_KEPT).max(how.keep);
        state.subagents.used(&entry, kept);
    }
    let listed = entry.list(how.budget).ok_or(Missing::Unreadable)?;
    let caught_up = listed.refreshed.map_err(|_| Missing::Unreadable)?;
    let cleans = entry
        .clean
        .lock()
        .map(|mut cleaned| cleaned.all(&listed.agents, messages))
        .map_err(|_| Missing::Unreadable)?;
    entry.remember(&listed.agents, &cleans);
    entry.save(&cache, &dir, messages);
    Ok(Found {
        support,
        live: state.conversations.is_live(account, &conversation.tool, id),
        reading: !(caught_up && listed.details),
        agents: listed.agents,
        cleans,
        session_tokens: listed.session_tokens,
        counted: listed.counted,
        tool: adapter.spec().display_name,
        now_ms: crate::commands::now_millis(),
    })
}

/// The most started sessions whose subagents one ask reads.
const STARTED_READ: usize = 24;

/// The least of the budget one session gets when a page reads several.
const LEAST: u64 = 8 * 1024 * 1024;

/// How long one ask starts reading sessions it hasn't read yet: the window
/// gives up on an ask after 12 s, and shows what is read so far while the
/// rest fills in over the next ones.
const READ_FOR: Duration = Duration::from_secs(3);

/// What one ask read of a page's sessions.
struct Parts {
    /// Each session, with its subagents when they were read.
    listed: Vec<tree::Part>,
    /// Why a root's can't be listed.
    missing: Vec<Missing>,
    /// Sessions were left for the next ask: the time ran out.
    more: bool,
}

/// A page's sessions (`roots`) and every session they started, each with
/// its subagents: a started session's are read while it's open, once the
/// user opens its row, or when the query looks for something. `own`: the
/// one root is the page itself. With each root's reason when its subagents
/// can't be listed. After `read_for` no session is read for the first time
/// (one always is, so every ask gets further); those read before are
/// always read on, since only what they gained is.
///
/// # Errors
///
/// The conversation index can't be read.
fn parts(
    state: &Arc<AppState>,
    roots: &[started::Root],
    query: &SubagentsQuery,
    own: bool,
    read_for: Duration,
) -> AppResult<Parts> {
    let began = Instant::now();
    let sessions = started::sessions(state, roots)?;
    let seeks = tree::seeks(query);
    let asked = |info: &dto::StartedSessionInfo| {
        info.live || seeks || query.open.contains(&format!("s:{}", info.conversation_id))
    };
    let to_read: Vec<usize> = sessions
        .iter()
        .enumerate()
        .filter(|(_, (place, info))| place.root.is_none() && asked(info))
        .map(|(n, _)| n)
        .take(STARTED_READ)
        .collect();
    let count = (to_read.len() + roots.len()).max(1) as u64;
    let share = (TAB_BUDGET / count).max(LEAST);
    let mut read_now: HashMap<usize, Found> = HashMap::new();
    let mut missing = Vec::new();
    let messages = last_messages::enabled(state);
    let (mut first_reads, mut more) = (0, false);
    // The page's own last: its readers are the ones kept.
    for n in to_read
        .into_iter()
        .chain((0..sessions.len()).filter(|n| sessions[*n].0.root.is_some()))
    {
        let (place, info) = &sessions[n];
        let Some(account) = info.account_id.as_deref() else {
            continue;
        };
        if !state.subagents.keeps(account, &info.conversation_id) {
            if first_reads > 0 && began.elapsed() >= read_for {
                more = true;
                continue;
            }
            first_reads += 1;
        }
        let how = Reading {
            budget: share,
            keep: if place.root.is_some() || !info.live {
                usize::try_from(count).unwrap_or(READERS_KEPT)
            } else {
                0
            },
            messages,
        };
        match read(state, account, &info.conversation_id, &how) {
            Ok(found) => {
                read_now.insert(n, found);
            }
            Err(why) if place.root.is_some() => missing.push(why),
            Err(_) => {}
        }
    }
    let parts = sessions
        .into_iter()
        .enumerate()
        .map(|(n, (place, session))| tree::Part {
            session,
            found: read_now.remove(&n),
            parent: place.parent,
            own: own && place.root.is_some(),
            counted: place.root.is_some(),
        })
        .collect();
    Ok(Parts {
        listed: parts,
        missing,
        more,
    })
}

/// Who works for a session, a page of rows at a time.
///
/// # Errors
///
/// A cursor this app didn't make; the conversation index can't be read.
pub fn list_impl(
    state: &Arc<AppState>,
    account: &str,
    id: &str,
    query: &SubagentsQuery,
    request: &PageRequest,
) -> AppResult<SubagentsInfo> {
    let conversation = state.conversations.conversation_of(account, id);
    // Open and not in the index yet: its app may already say what it
    // started.
    let Some(tool) = conversation
        .as_ref()
        .map(|c| c.tool.clone())
        .or_else(|| open_tool(state, account, id))
    else {
        return Ok(without(Missing::None));
    };
    let root = started::Root {
        account: account.to_owned(),
        key: (tool.clone(), id.to_owned()),
        conversation,
    };
    let Parts {
        listed: parts,
        missing,
        more,
    } = parts(state, &[root], query, true, READ_FOR)?;
    let missing = missing.first().copied();
    if let (Some(why), 1) = (missing, parts.len()) {
        return Ok(without(why));
    }
    let zone = crate::features::schedule::zone::local();
    let mut info = tree::listed(&parts, query, request, &zone)?;
    info.reading |= more;
    if let Some(why) = missing {
        // Its own can't be listed, the sessions it started can: say why.
        info.conversations_note = without(why).reason;
    }
    if info.tool.is_empty()
        && let Some(adapter) = state.registry.get(&HarnessId::new(tool.as_str()))
    {
        info.tool = adapter.spec().display_name;
    }
    Ok(info)
}

/// The tool `account`'s session `id` is open in.
fn open_tool(state: &Arc<AppState>, account: &str, id: &str) -> Option<String> {
    state
        .conversations
        .live_keys()
        .into_iter()
        .find(|(on, _, open)| on == account && open == id)
        .map(|(_, tool, _)| tool)
}

/// The answer when nothing can be listed.
#[must_use]
pub fn without(missing: Missing) -> SubagentsInfo {
    let (state, reason) = match missing {
        Missing::None => ("none", None),
        Missing::Unsupported(reason) => ("unsupported", Some(reason.to_owned())),
        Missing::Unreadable => (
            "unreadable",
            Some("Its record couldn't be read just now.".to_owned()),
        ),
    };
    SubagentsInfo {
        state: state.to_owned(),
        reason,
        page: Page::empty(),
        summary: SubagentsSummaryInfo {
            counted: "none".to_owned(),
            ..SubagentsSummaryInfo::default()
        },
        kinds: Vec::new(),
        matched: 0,
        running: 0,
        reading: false,
        live: false,
        conversations_note: None,
        tool: String::new(),
    }
}

/// A subagent's conversation, read like the session's own.
///
/// # Errors
///
/// None today; the answer says what it couldn't read.
pub fn conversation_impl(
    state: &Arc<AppState>,
    account: &str,
    id: &str,
    subagent: &str,
    ask: &Ask,
) -> AppResult<LastMessagesInfo> {
    if !last_messages::enabled(state) {
        return Ok(LastMessagesInfo::without("off"));
    }
    let transcript = transcript_of(state, account, id, subagent);
    Ok(last_messages::read_subagent(transcript.as_deref(), ask))
}

/// 0.3.5: a subagent's own transcript, when its tool keeps one this app
/// reads (the feed follows it, ADR-0024).
#[must_use]
pub fn transcript_of(
    state: &Arc<AppState>,
    account: &str,
    id: &str,
    subagent: &str,
) -> Option<std::path::PathBuf> {
    found(state, account, id, 0).ok().and_then(|found| {
        if !matches!(
            found.support,
            SubagentSupport::Supported {
                conversations: SubagentConversations::Read,
                ..
            }
        ) {
            return None;
        }
        found
            .agents
            .into_iter()
            .find(|agent| agent.id == subagent)?
            .transcript
    })
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tree_tests;

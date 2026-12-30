//! AJ-E1520 (0.2): Claude Code's subagents, for the Subagents tab, from
//! its own files (read-only, D-28/D-37).
//!
//! Claude Code (2.1.31x) keeps each subagent beside its session's
//! transcript: `<project>/<session-id>.jsonl` is the session, and
//! `<project>/<session-id>/subagents/` holds `agent-<id>.jsonl` (the
//! subagent's own conversation), `agent-<id>.meta.json` (`agentType`,
//! `description`, `toolUseId` — the Agent call that started it —,
//! `spawnDepth`, `parentAgentId` for a nested one, `requestShape`
//! `background`/`foreground`, `stoppedByUser`, `worktreePath` and
//! `worktreeBranch`) and `agent-<id>.prefix.json` (not read). The same
//! layout serves the Claude app's Code tab, which runs the same Claude
//! Code on the same files.
//!
//! How each one stands comes from the transcript that started it (the
//! session's, or a nested one's parent subagent's), read by the shared
//! subagent log (`claude_transcript::subtask_line`): the Agent call (its
//! prompt, and the user's message that turn began with), its answer (an
//! error, `completed` with the result and what Claude Code reported, or
//! `async_launched` for one in the background) and, for a background
//! one, the `<task-notification>` that says how it ended. A subagent
//! whose files have no meta and that no transcript names is unknown,
//! never a guess.
//!
//! AJ-E1520 (0.3): each subagent's own transcript says what it used and
//! did (`own.rs`: tokens, model, tools, files, commands), read as it
//! grows within the tab's byte budget ([`SubagentReader::refresh_details`]);
//! the rail's count never reads it. What was read is saved by the app as
//! a checkpoint (`saved.rs`) so a long session's tab opens at once.
//! Transcripts are read as they grow (only what was appended), a meta
//! again only when it changed.
//!
//! AJ-E805 R3 (0.5.4): the rail's count refreshes every live session's
//! reader every 2 s, so a refresh that finds nothing new must cost next
//! to nothing. The `subagents` folder is listed again only when its own
//! time or identity moved (an agent's files were added, removed or
//! renamed), when that time was too recent to trust (a file system whose
//! times are coarse), or a minute after it was last listed; in between
//! only the metas of the agents still open (the ones whose meta can still
//! change how they stand: `stoppedByUser`) and the transcripts with no
//! first time yet are looked at, each by its size and time. The details
//! read looks at the agents' own transcripts but passes over an ended
//! agent's once it was read to its end after it ended (an ended agent
//! writes no more; the next listing looks at it again). How many run is
//! counted once whenever what they stand on changed, not at every ask,
//! and [`SubagentReader::revision`] says when anything did.
//!
//! An agent that ended can be sent another message and works again: its
//! own transcript says so (`again.rs`).

mod again;
mod own;
mod saved;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use juggler_adapter::subagents::{
    DetailSource, DetailSources, FILES_MAX, Subagent, SubagentConversations, SubagentDetails,
    SubagentReader, SubagentScope, SubagentStatus, SubagentSupport, SubagentTokens, TextFilter,
    TokensCounted, running_seen,
};
use serde::{Deserialize, Serialize};

use crate::file_stamp::{Seen, Stamp};
use crate::subtasks::{Subtask, SubtaskState};
use crate::transcript_tail::TranscriptTail;
use own::OwnLog;

/// What the Claude Code adapter answers.
pub const SUPPORT: SubagentSupport = SubagentSupport::Supported {
    route: "Claude Code's files beside the session's transcript: subagents/agent-<id>.meta.json and .jsonl, and the session's own transcript for how each ended",
    conversations: SubagentConversations::Read,
    stop_hint: Some("In Claude Code: /tasks, select it, press x."),
    // Its own transcript says its prompt, model and commands; the
    // session's says its answer, failure and the message that started it
    // (once it ends; the session's own only); tool, line and file counts
    // are counted from its transcript where the end report has none.
    details: DetailSources {
        prompt: DetailSource::Exact,
        result: DetailSource::WhereRecorded,
        failure: DetailSource::WhereRecorded,
        model: DetailSource::Exact,
        tokens: DetailSource::PartOfSession,
        tools: DetailSource::Derived,
        lines: DetailSource::Derived,
        files: DetailSource::Derived,
        commands: DetailSource::Exact,
        asked: DetailSource::WhereRecorded,
    },
};

/// The folder beside a session's transcript that holds its subagents.
pub const SUBAGENTS_DIR: &str = "subagents";

/// The most bytes read from one meta file (they hold a few fields).
const META_MAX: u64 = 256 * 1024;

/// The most bytes read from a subagent's transcript for its first time.
const HEAD_MAX: u64 = 64 * 1024;

/// The most subagents one session's folder is read for.
const AGENTS_MAX: usize = 5_000;

/// The most bytes of the transcripts that start subagents one refresh
/// reads (256 MiB).
const REFRESH_BYTES: u64 = 256 * 1024 * 1024;

/// The session's own transcript in [`Read::tails`].
const SESSION: &str = "";

/// The `subagents` folder is listed again at least this often, whatever
/// its stamp says (a file system that doesn't move a folder's time).
const LIST_EVERY: Duration = Duration::from_secs(60);

/// A reader for the conversation `scope` names: a `.jsonl` transcript.
#[must_use]
pub fn reader(scope: SubagentScope<'_>) -> Option<Box<dyn SubagentReader>> {
    let path = scope.path;
    if path.extension().is_none_or(|ext| ext != "jsonl") {
        return None;
    }
    Some(Box::new(ClaudeSubagents::new(path)))
}

/// What a meta file says (every field optional: never assumed).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Meta {
    agent_type: Option<String>,
    description: Option<String>,
    tool_use_id: Option<String>,
    spawn_depth: Option<u32>,
    parent_agent_id: Option<String>,
    request_shape: Option<String>,
    stopped_by_user: Option<bool>,
    worktree_path: Option<String>,
    worktree_branch: Option<String>,
}

/// A meta as read, with the file's size and time then (read again when
/// they change).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct MetaSeen {
    meta: Meta,
    len: u64,
    modified_ms: i64,
}

/// A subagent's own transcript.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct AgentFile {
    path: PathBuf,
    /// Its first line's time, once it has one.
    first_ms: Option<i64>,
}

/// Everything read so far (what a checkpoint saves).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Read {
    /// Each transcript read: the session's ([`SESSION`]) and each
    /// subagent's, by its id.
    tails: HashMap<String, TranscriptTail<OwnLog>>,
    metas: HashMap<String, MetaSeen>,
    files: HashMap<String, AgentFile>,
}

/// One session's subagents, read as its files grow.
#[derive(Debug)]
pub struct ClaudeSubagents {
    session: PathBuf,
    folder: PathBuf,
    read: Read,
    /// Moves on whenever anything it answers may have changed.
    revision: u64,
    /// The `subagents` folder's stamp when last listed, and when that was.
    listed: (Seen, Option<Instant>),
    /// Moves on whenever a meta was read (a new one, or one that changed).
    metas_read: u64,
    /// The agents that start others, as the metas said at `metas_read`.
    spawners: (u64, Vec<String>),
    /// What the count last stood on, and what it found then.
    counted: Option<(Standing, Counted)>,
    /// Agents' transcripts with no first time yet, by the size each had
    /// when last looked at (looked at again only once it grew).
    untimed: HashMap<String, u64>,
    /// How many times the folder was listed (the tests' proof that a
    /// folder standing still isn't).
    listings: u64,
    /// Agents that had ended when their own transcript was last read to
    /// its end: the details read passes them over until the folder is
    /// listed again (at least every [`LIST_EVERY`]), as an ended agent
    /// writes no more.
    quiet: HashSet<String>,
    /// The agents' transcripts, as last looked at for work since an end.
    again: HashMap<String, again::LastSeen>,
}

/// What the count stands on: whatever can change how many run (an
/// agent's files or meta, a start, a start named, an end).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Standing {
    metas_read: u64,
    files: usize,
    starts: usize,
    named: usize,
    ended: usize,
    /// The sum of their ends' times: an agent that ended again moves it.
    ends: i64,
    /// The same of when each was last seen at work.
    seen: i64,
}

/// What the count found.
#[derive(Clone, Debug, Default)]
struct Counted {
    /// When each running one started.
    running: Vec<Option<i64>>,
    /// The agents with a meta that haven't ended: their metas are looked
    /// at on every refresh.
    open: Vec<String>,
    /// The agents that ended (and aren't at work again).
    ended: HashSet<String>,
}

impl ClaudeSubagents {
    /// The subagents of the session whose transcript is `session`.
    #[must_use]
    pub fn new(session: &Path) -> Self {
        Self {
            session: session.to_path_buf(),
            folder: session.with_extension("").join(SUBAGENTS_DIR),
            read: Read::default(),
            revision: 0,
            listed: (Seen::default(), None),
            metas_read: 0,
            spawners: (0, Vec::new()),
            counted: None,
            untimed: HashMap::new(),
            listings: 0,
            quiet: HashSet::new(),
            again: HashMap::new(),
        }
    }

    /// Looks whether an agent that ended works again and, when the folder
    /// was just `listed`, when each one still at work last wrote (a day's
    /// work isn't left on; what was read of its own transcript may be
    /// behind).
    fn look_again(&mut self, listed: bool) {
        for item in self
            .read
            .tails
            .values()
            .flat_map(|t| t.log().nested.subtasks())
        {
            if let Some(agent) = &item.agent
                && (item.ended_ms.is_some() || listed && !item.state.is_final())
                && let Some(file) = self.read.files.get(agent)
                && self
                    .again
                    .entry(agent.clone())
                    .or_default()
                    .look(&file.path, item.ended_ms)
            {
                self.revision += 1;
                self.quiet.remove(agent);
            }
        }
    }

    /// When the agent `id` last wrote in its own transcript, by what was
    /// read of it and the last look at its end.
    fn seen_ms(&self, id: &str) -> Option<i64> {
        let read = self.read.tails.get(id).and_then(|tail| tail.log().last_ms);
        read.max(self.again.get(id).and_then(|seen| seen.last_ms))
    }

    /// When the agent `item` started was last seen at work, if it ended
    /// and works again.
    fn again_ms(&self, item: &Subtask) -> Option<i64> {
        self.again
            .get(item.agent.as_deref()?)?
            .since(item.ended_ms?)
    }

    /// What the `subagents` folder gained: listed again only when it
    /// changed (see the module's doc), every meta and transcript then
    /// looked at; otherwise only the open agents' metas and the untimed
    /// transcripts are (an ended agent's meta rewritten in place, which
    /// moves no folder time, is read at the next listing).
    fn read_folder(&mut self) {
        let Some(stamp) = Stamp::at(&self.folder) else {
            return;
        };
        let (seen, at) = &self.listed;
        if !seen.unchanged(&stamp) || at.is_none_or(|at| at.elapsed() >= LIST_EVERY) {
            self.list_folder(stamp);
            return;
        }
        let looked: Vec<String> = self
            .counted
            .as_ref()
            .map(|(_, counted)| counted.open.clone())
            .unwrap_or_default();
        for id in looked {
            let path = self.folder.join(format!("agent-{id}.meta.json"));
            if let Ok(metadata) = std::fs::metadata(&path) {
                self.meta_seen(&id, &path, &metadata);
            }
        }
        let untimed: Vec<String> = self.untimed.keys().cloned().collect();
        for id in untimed {
            self.timed(&id);
        }
    }

    /// Lists the `subagents` folder (whose stamp was `stamp` just before):
    /// every agent's files.
    fn list_folder(&mut self, stamp: Stamp) {
        let at = Instant::now();
        let Ok(entries) = std::fs::read_dir(&self.folder) else {
            return;
        };
        self.listings += 1;
        self.quiet.clear();
        for entry in entries.flatten().take(AGENTS_MAX * 3) {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let Some(rest) = name.strip_prefix("agent-") else {
                continue;
            };
            if let Some(id) = rest.strip_suffix(".meta.json") {
                let Ok(metadata) = entry.metadata() else {
                    continue;
                };
                self.meta_seen(id, &entry.path(), &metadata);
            } else if let Some(id) = rest.strip_suffix(".jsonl") {
                if !self.read.files.contains_key(id) {
                    self.read.files.insert(
                        id.to_owned(),
                        AgentFile {
                            path: entry.path(),
                            first_ms: None,
                        },
                    );
                    self.revision += 1;
                }
                if self
                    .read
                    .files
                    .get(id)
                    .is_some_and(|f| f.first_ms.is_none())
                {
                    self.timed(id);
                }
            }
        }
        self.listed.0.read(stamp);
        self.listed.1 = Some(at);
    }

    /// A meta file as it is now: read again when its size or time moved.
    fn meta_seen(&mut self, id: &str, path: &Path, metadata: &std::fs::Metadata) {
        let (len, modified_ms) = (metadata.len(), modified_ms(metadata));
        let fresh = self
            .read
            .metas
            .get(id)
            .is_some_and(|seen| seen.len == len && seen.modified_ms == modified_ms);
        if !fresh && let Some(meta) = read_meta(path) {
            self.read.metas.insert(
                id.to_owned(),
                MetaSeen {
                    meta,
                    len,
                    modified_ms,
                },
            );
            self.metas_read += 1;
            self.revision += 1;
        }
    }

    /// Looks for `id`'s transcript's first time, once it grew since the
    /// last look (a transcript with none yet is kept in `untimed`).
    fn timed(&mut self, id: &str) {
        let Some(file) = self.read.files.get_mut(id) else {
            self.untimed.remove(id);
            return;
        };
        let Ok(len) = std::fs::metadata(&file.path).map(|meta| meta.len()) else {
            return;
        };
        if self.untimed.get(id) == Some(&len) {
            return;
        }
        file.first_ms = first_timestamp(&file.path);
        if file.first_ms.is_some() {
            self.untimed.remove(id);
            self.revision += 1;
        } else {
            self.untimed.insert(id.to_owned(), len);
        }
    }

    /// Reads what `id`'s transcript gained, within `budget` bytes: true
    /// when caught up, and the bytes read. Gone or unreadable: caught up
    /// (it stands as its files say).
    fn read_agent(&mut self, id: &str, budget: u64) -> (bool, u64) {
        let Some(path) = self.read.files.get(id).map(|file| file.path.clone()) else {
            return (true, 0);
        };
        let tail = self.read.tails.entry(id.to_owned()).or_default();
        if std::fs::metadata(&path).is_ok_and(|meta| meta.len() == tail.offset()) {
            return (true, 0);
        }
        if budget == 0 {
            return (false, 0);
        }
        let before = tail.taken();
        let read = tail.read_within(&path, budget).unwrap_or((true, 0));
        if tail.taken() != before {
            self.revision += 1;
        }
        read
    }

    /// Reads on the transcripts of the agents that start others (their
    /// own transcripts say how those stand): true when caught up.
    fn read_spawners(&mut self) -> bool {
        if self.spawners.0 != self.metas_read {
            let spawners: BTreeSet<String> = self
                .read
                .metas
                .values()
                .filter_map(|seen| seen.meta.parent_agent_id.clone())
                .collect();
            self.spawners = (self.metas_read, spawners.into_iter().collect());
        }
        let mut caught_up = true;
        for spawner in self.spawners.1.clone() {
            caught_up &= self.read_agent(&spawner, REFRESH_BYTES).0;
        }
        caught_up
    }

    /// What the count stands on now.
    fn standing(&self) -> Standing {
        let mut standing = Standing {
            metas_read: self.metas_read,
            files: self.read.files.len(),
            ..Standing::default()
        };
        // A transcript that grew without a start, a name or an end in it
        // changes nothing the count reads.
        for tail in self.read.tails.values() {
            for item in tail.log().nested.subtasks() {
                standing.starts += 1;
                standing.named += usize::from(item.agent.is_some());
                standing.ended += usize::from(item.state.is_final());
                standing.ends = standing
                    .ends
                    .wrapping_add(item.ended_ms.unwrap_or_default());
                let seen = item.agent.as_deref().and_then(|agent| self.seen_ms(agent));
                standing.seen = standing.seen.wrapping_add(seen.unwrap_or_default());
            }
        }
        standing
    }

    /// Counts again when what the count stands on changed.
    fn settle(&mut self) {
        let standing = self.standing();
        if self
            .counted
            .as_ref()
            .is_some_and(|(stood, _)| *stood == standing)
        {
            return;
        }
        let agents = self.listed(false);
        let counted = Counted {
            running: running_seen(&agents),
            open: agents
                .iter()
                .filter(|agent| !agent.status.is_final() && self.read.metas.contains_key(&agent.id))
                .map(|agent| agent.id.clone())
                .collect(),
            ended: agents
                .into_iter()
                .filter(|agent| agent.status.is_final())
                .map(|agent| agent.id)
                .collect(),
        };
        self.counted = Some((standing, counted));
    }

    /// Every subagent; with `details`, what each one's records add.
    fn listed(&self, details: bool) -> Vec<Subagent> {
        // Every start the transcripts hold, by agent id and by call id.
        let mut by_agent: HashMap<&str, (&Subtask, Option<&str>)> = HashMap::new();
        let mut by_call: HashMap<&str, (&Subtask, Option<&str>)> = HashMap::new();
        for (spawner, tail) in &self.read.tails {
            let spawner = (spawner != SESSION).then_some(spawner.as_str());
            for item in tail.log().nested.subtasks() {
                let entry = (item, spawner);
                by_call.insert(item.id.as_str(), entry);
                if let Some(agent) = item.agent.as_deref() {
                    by_agent.insert(agent, entry);
                }
            }
        }
        let mut ids: BTreeSet<&str> = self.read.files.keys().map(String::as_str).collect();
        ids.extend(self.read.metas.keys().map(String::as_str));
        let mut used_calls: BTreeSet<&str> = BTreeSet::new();
        let mut out: Vec<Subagent> = Vec::new();
        for id in ids.into_iter().take(AGENTS_MAX) {
            let meta = self.read.metas.get(id).map(|seen| &seen.meta);
            let start = by_agent.get(id).copied().or_else(|| {
                meta.and_then(|meta| meta.tool_use_id.as_deref())
                    .and_then(|call| by_call.get(call).copied())
            });
            if let Some((item, _)) = start {
                used_calls.insert(item.id.as_str());
            }
            let file = self.read.files.get(id);
            let own = details
                .then(|| self.read.tails.get(id).map(TranscriptTail::log))
                .flatten();
            let mut agent = described(id, meta, start, file);
            let again = agent.status.is_final()
                && start.is_some_and(|(item, _)| self.again_ms(item).is_some());
            if details {
                agent.details = details_of(meta, start.map(|(item, _)| item), own);
            }
            agent.details.last_activity_ms = self.seen_ms(id);
            if again {
                agent.status = SubagentStatus::Running;
                agent.ended_ms = None;
                // What its last end said isn't what it is doing now.
                agent.details.result = None;
                agent.details.failure = None;
                agent.details.duration_ms = None;
            }
            out.push(agent);
        }
        // Starts with no files (yet, or a version that kept them in the
        // session's own transcript).
        for (call, (item, spawner)) in &by_call {
            if used_calls.contains(call)
                || item.agent.as_deref().is_some_and(|agent| {
                    self.read.files.contains_key(agent) || self.read.metas.contains_key(agent)
                })
            {
                continue;
            }
            let id = item.agent.clone().unwrap_or_else(|| item.id.clone());
            let mut agent = described(&id, None, Some((item, *spawner)), None);
            if details {
                agent.details = details_of(None, Some(item), None);
            }
            out.push(agent);
        }
        crate::subtasks::fill_depths(&mut out);
        out
    }
}

impl SubagentReader for ClaudeSubagents {
    fn refresh(&mut self) -> std::io::Result<bool> {
        let tail = self.read.tails.entry(SESSION.to_owned()).or_default();
        let before = tail.taken();
        let read = tail.read_within(&self.session, REFRESH_BYTES);
        let grew = tail.taken() != before;
        if grew {
            self.revision += 1;
        }
        let (mut caught_up, _) = read?;
        let listings = self.listings;
        self.read_folder();
        // A subagent that started others: its own transcript says how they
        // stand.
        caught_up &= self.read_spawners();
        let listed = self.listings != listings;
        if grew || listed {
            self.look_again(listed);
        }
        self.settle();
        Ok(caught_up)
    }

    fn revision(&self) -> Option<u64> {
        Some(self.revision)
    }

    fn subagents(&self) -> Vec<Subagent> {
        self.listed(true)
    }

    fn running_seen(&self) -> Vec<Option<i64>> {
        match &self.counted {
            Some((_, counted)) => counted.running.clone(),
            None => running_seen(&self.listed(false)),
        }
    }

    fn refresh_details(&mut self, budget: u64) -> std::io::Result<bool> {
        let caught_up = self.refresh_details_within(budget);
        self.settle();
        Ok(caught_up)
    }
    fn session_tokens(&self) -> Option<SubagentTokens> {
        self.read
            .tails
            .get(SESSION)
            .map(|tail| tail.log().tokens)
            .filter(|tokens| tokens.total() > 0)
    }

    fn tokens_counted(&self) -> TokensCounted {
        TokensCounted::InSession
    }

    fn checkpoint(&self, text: &TextFilter<'_>) -> Option<Vec<u8>> {
        saved::save(&self.session, &self.read, text)
    }

    fn resume(&mut self, bytes: &[u8]) -> bool {
        match saved::load(&self.session, bytes) {
            Some(read) => {
                self.read = read;
                // Everything it answers may differ: the folder is listed
                // and the count taken again.
                self.revision += 1;
                self.listed = (Seen::default(), None);
                self.metas_read += 1;
                self.counted = None;
                self.untimed.clear();
                true
            }
            None => false,
        }
    }
}

impl ClaudeSubagents {
    /// Reads what each agent's own transcript gained (the latest started
    /// first) within `budget` bytes, passing over the ended ones already
    /// read to their end: true when caught up.
    fn refresh_details_within(&mut self, budget: u64) -> bool {
        self.read_folder();
        // The latest started first: what runs now is read first. An agent
        // that ended and was read to its end since isn't looked at again
        // until the folder is next listed.
        let mut ids: Vec<(Option<i64>, String)> = self
            .read
            .files
            .iter()
            .filter(|(id, _)| !self.quiet.contains(*id))
            .map(|(id, file)| (file.first_ms, id.clone()))
            .collect();
        ids.sort_by(|a, b| b.cmp(a));
        let mut left = budget;
        let mut caught_up = true;
        for (_, id) in ids {
            let (done, used) = self.read_agent(&id, left);
            left = left.saturating_sub(used);
            caught_up &= done;
            if done
                && self
                    .counted
                    .as_ref()
                    .is_some_and(|(_, counted)| counted.ended.contains(&id))
            {
                self.quiet.insert(id);
            }
        }
        caught_up
    }
}

/// One subagent from what its meta, its start and its file say.
fn described(
    id: &str,
    meta: Option<&Meta>,
    start: Option<(&Subtask, Option<&str>)>,
    file: Option<&AgentFile>,
) -> Subagent {
    let item = start.map(|(item, _)| item);
    let mut status = match item.map(|item| item.state) {
        Some(SubtaskState::Running | SubtaskState::Background) => SubagentStatus::Running,
        Some(SubtaskState::Done) => SubagentStatus::Done,
        Some(SubtaskState::Failed) => SubagentStatus::Failed,
        Some(SubtaskState::Stopped) => SubagentStatus::Stopped,
        // Nothing links its files to a start: how it stands is unknown.
        None => SubagentStatus::Unknown,
    };
    if !status.is_final() && meta.and_then(|meta| meta.stopped_by_user) == Some(true) {
        status = SubagentStatus::Stopped;
    }
    let text = |value: Option<&String>| value.filter(|v| !v.trim().is_empty()).cloned();
    let background = meta
        .and_then(|meta| meta.request_shape.as_deref())
        .map(|shape| shape == "background")
        .or_else(|| {
            item.and_then(|item| {
                if item.background {
                    Some(true)
                } else if item.state.is_final() {
                    Some(false)
                } else {
                    None
                }
            })
        });
    Subagent {
        id: id.to_owned(),
        kind: text(meta.and_then(|meta| meta.agent_type.as_ref()))
            .or_else(|| item.and_then(|item| item.kind.clone())),
        task: text(meta.and_then(|meta| meta.description.as_ref()))
            .or_else(|| item.map(|item| item.task.clone()).filter(|t| !t.is_empty())),
        status,
        started_ms: item
            .and_then(|item| item.started_ms)
            .or_else(|| file.and_then(|file| file.first_ms)),
        ended_ms: if status.is_final() {
            item.and_then(|item| item.ended_ms)
        } else {
            None
        },
        parent: meta
            .and_then(|meta| meta.parent_agent_id.clone())
            .or_else(|| start.and_then(|(_, spawner)| spawner.map(str::to_owned))),
        depth: meta.and_then(|meta| meta.spawn_depth).unwrap_or(0),
        background,
        transcript: file.map(|file| file.path.clone()),
        details: SubagentDetails::default(),
    }
}

/// What a subagent's meta, its start (and end) and its own transcript
/// say beyond where it stands. What Claude Code reported at the end
/// (exact) wins over what its transcript was counted to say.
fn details_of(
    meta: Option<&Meta>,
    item: Option<&Subtask>,
    own: Option<&OwnLog>,
) -> SubagentDetails {
    let reported = item.map(|item| &item.reported);
    let tokens = own
        .map(|own| own.tokens)
        .filter(|tokens| tokens.total() > 0);
    let edited = own.is_some_and(|own| own.tools.edits > 0);
    SubagentDetails {
        prompt: item
            .and_then(|item| item.prompt.clone())
            .or_else(|| own.and_then(|own| own.prompt.clone())),
        result: item.and_then(|item| item.result.clone()),
        failure: item.and_then(|item| item.failure.clone()),
        model: own
            .and_then(|own| own.model.clone())
            .or_else(|| reported.and_then(|reported| reported.model.clone())),
        tokens,
        tools: reported
            .and_then(|reported| reported.tools)
            .or_else(|| own.map(|own| own.tools).filter(|tools| tools.total > 0)),
        lines: reported
            .and_then(|reported| reported.lines)
            .or_else(|| own.and_then(|own| own.lines).filter(|_| edited)),
        files: own
            .map(|own| own.files_ranked(FILES_MAX))
            .unwrap_or_default(),
        files_total: own.map_or(0, |own| own.files_total),
        commands: own
            .map(|own| own.commands.iter().cloned().collect())
            .unwrap_or_default(),
        asked: item.and_then(|item| item.asked.clone()),
        stopped_by_user: meta.and_then(|meta| meta.stopped_by_user),
        worktree: meta.and_then(|meta| meta.worktree_path.clone()),
        branch: meta.and_then(|meta| meta.worktree_branch.clone()),
        duration_ms: reported.and_then(|reported| reported.duration_ms),
        // The caller's: read, or looked at, whichever is later.
        last_activity_ms: None,
    }
}

fn modified_ms(metadata: &std::fs::Metadata) -> i64 {
    metadata
        .modified()
        .ok()
        .and_then(|at| at.duration_since(std::time::UNIX_EPOCH).ok())
        .and_then(|at| i64::try_from(at.as_millis()).ok())
        .unwrap_or_default()
}

fn read_meta(path: &Path) -> Option<Meta> {
    let file = std::fs::File::open(path).ok()?;
    let mut bytes = Vec::new();
    file.take(META_MAX).read_to_end(&mut bytes).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// The first `"timestamp"` in a transcript's head.
fn first_timestamp(path: &Path) -> Option<i64> {
    let file = std::fs::File::open(path).ok()?;
    let mut bytes = Vec::new();
    file.take(HEAD_MAX).read_to_end(&mut bytes).ok()?;
    own::timestamp_of(&bytes)
}

#[cfg(test)]
mod tests;

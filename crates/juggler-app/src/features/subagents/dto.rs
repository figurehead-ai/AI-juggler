//! The Subagents tab's wire types (AJ-E1520: 0.2, the list; 0.3, the
//! views, tree and a subagent's own page).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::standing::Standing;
use crate::features::conversations::dto::ConversationInfo;
use crate::features::sessions::dto::{InstanceInfo, TokenCountsInfo};
use crate::paging::Page;

/// What the tab asks for: a view, a search, a type, an order, and what the
/// user opened or folded.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct SubagentsQuery {
    /// `attention` (failed, stopped, unknown, a session waiting on the
    /// user) or `all` (the default).
    #[serde(default)]
    pub view: Option<String>,
    /// Words to find in a subagent's task, prompt, result, type or files;
    /// `type:<word>` and `file:<word>` narrow to one.
    #[serde(default)]
    pub search: Option<String>,
    /// Only this type (a [`SubagentKindInfo::kind`]).
    #[serde(default)]
    pub kind: Option<String>,
    /// `newest` (the default), `tokens` (most first) or `longest`.
    #[serde(default)]
    pub sort: Option<String>,
    /// What the user opened (a heading's `key`, a started session's row key).
    #[serde(default)]
    pub open: Vec<String>,
    /// What the user folded.
    #[serde(default)]
    pub closed: Vec<String>,
}

/// A session's subagents (or a project's), a page of rows at a time, or
/// why there are none.
#[derive(Clone, Debug, Serialize, TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct SubagentsInfo {
    /// `listed`; `unsupported` (its tool keeps no record AI Juggler
    /// reads: `reason` says why); `none` (no record of the session on
    /// this Mac); `unreadable` (its record couldn't be read just now).
    pub state: String,
    /// Why they aren't listed (`unsupported`, `unreadable`).
    pub reason: Option<String>,
    /// This page of rows: each heading (what works now, what finished, by
    /// day), then what is under it as a tree, in the order asked.
    pub page: Page<SubagentRowInfo>,
    /// Counts over all of them (whatever the view).
    pub summary: SubagentsSummaryInfo,
    /// Each type and how many, for the Type filter.
    pub kinds: Vec<SubagentKindInfo>,
    /// How many match the view, search and type.
    pub matched: u32,
    /// How many are running now (the summary's, kept for the rail's line).
    pub running: u32,
    /// A very long session is still being read: what's found so far is
    /// listed; ask again for the rest.
    pub reading: bool,
    /// Whether the session is open now (a subagent the records never saw
    /// end is unknown once it isn't).
    pub live: bool,
    /// Why a subagent's conversation can't be opened, when its tool keeps
    /// none AI Juggler reads; `null` when it can.
    pub conversations_note: Option<String>,
    /// The tool's name ("Claude Code"), for "Not recorded by …".
    pub tool: String,
}

/// Counts over all of a session's subagents, and the sessions it started.
#[derive(Clone, Debug, Default, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct SubagentsSummaryInfo {
    /// Every subagent the tree lists under its headings: its own, and the
    /// ones still at work under a session it started (that session's
    /// finished ones are listed only when it is opened, and counted there).
    /// With `sessions` and `sessions_further`, the headings' counts added up.
    pub total: u32,
    /// At work now (only while the session is open).
    pub running: u32,
    /// Ended with an error.
    pub failed: u32,
    /// Stopped before it finished.
    pub stopped: u32,
    /// How it ended isn't on record.
    pub unknown: u32,
    /// Failed, stopped or unknown, and the sessions waiting on the user: the
    /// Needs attention view.
    pub attention: u32,
    /// Their tokens together (`null`: not recorded per subagent).
    #[ts(type = "number | null")]
    pub tokens: Option<u64>,
    /// Their share of all the session's tokens, 0–100 (`null`: not
    /// known).
    pub share_pct: Option<f64>,
    /// `in_session` (part of the session's total: a share, never added
    /// on top), `separate` (apart from the parent's) or `none`.
    pub counted: String,
    /// Everything working now, at any depth: subagents, sessions started and
    /// their own subagents.
    pub working: u32,
    /// The sessions it started itself.
    pub sessions: u32,
    /// The sessions those started, at any depth.
    pub sessions_further: u32,
    /// Of all of them, the ones working now.
    pub sessions_working: u32,
    /// Of all of them, the ones waiting on the user.
    pub sessions_waiting: u32,
}

/// One type of subagent and how many there are.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct SubagentKindInfo {
    /// The type as the tool records it.
    pub kind: String,
    /// How many.
    pub count: u32,
}

/// One row of the tree: a heading, a subagent or a session.
#[derive(Clone, Debug, Serialize, TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct SubagentRowInfo {
    /// Unique in the list (`g:…` a heading, `a:…` a subagent, `s:…` a
    /// session).
    pub key: String,
    /// `section`, `agent` or `session`.
    pub row: String,
    /// The heading, on a heading's row.
    pub section: Option<SubagentSectionInfo>,
    /// The subagent, on an agent row.
    pub agent: Option<SubagentInfo>,
    /// The session, on a session row.
    pub session: Option<StartedSessionInfo>,
    /// For each level above this row's: whether a line runs down past it
    /// (that ancestor has a later sibling shown): the tree's `│`.
    pub guides: Vec<bool>,
    /// The last of its siblings shown (`└` rather than `├`).
    pub last: bool,
    /// Shown only for a row under it (dimmed): it isn't one of its
    /// heading's own.
    pub context: bool,
    /// Whether it is open, when the query folds it (a heading, a started
    /// session whose finished subagents are listed on asking); `null`
    /// otherwise.
    pub open: Option<bool>,
    /// What started it, when that isn't the row it hangs from (a finished
    /// subagent whose parent still works).
    pub by: Option<String>,
}

/// A heading of the tree and the rows under it: what is working now, the
/// subagents left running, the sessions waiting on the user, the paused
/// ones, what has finished, or one
/// day of it.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct SubagentSectionInfo {
    /// What `open` and `closed` name: `working`, `left`, `waiting`, `paused`, `finished`,
    /// `day:<yyyy-mm-dd>` (`day:none`: no time recorded).
    pub key: String,
    /// `working`, `left`, `waiting`, `paused`, `finished` or `day`.
    pub what: String,
    /// A moment of the day, on a day (`null`: no time recorded), epoch ms.
    #[ts(type = "number | null")]
    pub at_ms: Option<i64>,
    /// Everything under it that counts: subagents and the sessions started,
    /// at any depth.
    pub count: u32,
    /// Of those, the sessions.
    pub sessions: u32,
    /// Of those, the subagents that finished.
    pub done: u32,
    /// Of those, the subagents that failed.
    pub failed: u32,
    /// Its subagents' tokens together (a started session's are its own,
    /// never added here).
    #[ts(type = "number | null")]
    pub tokens: Option<u64>,
    /// Open (its rows listed after it).
    pub open: bool,
}

/// One session in the tree: one that another session started, as its app
/// records it, or (a project's page) one of the project's own.
#[derive(Clone, Debug, Default, Serialize, TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
#[expect(
    clippy::struct_excessive_bools,
    reason = "a wire row: each says one thing of its own to the UI"
)]
pub struct StartedSessionInfo {
    /// Its tool.
    pub tool: String,
    /// Its conversation.
    pub conversation_id: String,
    /// The account it is on (`null`: it isn't in this Mac's list of
    /// conversations yet).
    pub account_id: Option<String>,
    /// Its title.
    pub title: Option<String>,
    /// How long it has run, ms: from its start to now while it works, else
    /// to its last activity (`null`: its start isn't on record).
    #[ts(type = "number | null")]
    pub duration_ms: Option<i64>,
    /// Its last activity, epoch ms.
    #[ts(type = "number | null")]
    pub last_activity_ms: Option<i64>,
    /// Its state in E21's words: `asks_you`, `working`, `idle` or
    /// `done_review`; `null` when it isn't open or the tool doesn't say.
    pub state: Option<String>,
    /// The state was worked out, not recorded by the tool.
    pub probably: bool,
    /// Open now.
    pub live: bool,
    /// In a running app's sidebar with no process on it.
    pub inactive: bool,
    /// Another session of this tree started it (else it is one of the
    /// project's own sessions).
    pub started: bool,
    /// Its own tokens: never added to the session's that started it.
    #[ts(type = "number | null")]
    pub tokens: Option<u64>,
    /// Where it stands in the tree, by what its rail row says.
    pub standing: Standing,
    /// Why it needs the user, in Needs you's word (`asks`, `limit`, …);
    /// `null` when it doesn't.
    pub need: Option<String>,
    /// The user snoozed that need: it waits all the same, and no count of
    /// what needs attention has it.
    pub snoozed: bool,
    /// That need was worked out, not reported.
    pub need_probably: bool,
    /// The row its rail row is made from, when a session of AI Juggler's
    /// list is on it.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub instance: Option<Box<InstanceInfo>>,
    /// Else its conversation's; neither: not in this Mac's list of
    /// conversations yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub conversation: Option<Box<ConversationInfo>>,
}

/// What works now in the sessions a session started, at any depth.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct StartedWorkInfo {
    /// Those sessions working now.
    pub sessions: u32,
    /// Their own subagents running now.
    pub subagents: u32,
}

/// The session a subagent is in, when it isn't the page's own.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct SubagentSessionInfo {
    /// Its account.
    pub account_id: String,
    /// The tool's id for its conversation.
    pub conversation_id: String,
    /// Its title, when it has one.
    pub title: Option<String>,
}

/// One subagent, as the tab shows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct SubagentInfo {
    /// The tool's id for it (unique in the session).
    pub id: String,
    /// Its type or name, when the tool records one.
    pub kind: Option<String>,
    /// What it was asked to do, redacted (D-14), when recorded.
    pub task: Option<String>,
    /// `running`, `left` (no activity for 12 hours and no end on record:
    /// left running), `done`, `failed`, `stopped` or `unknown` (D-06: never
    /// a guess).
    pub status: String,
    /// When it started, epoch ms.
    #[ts(type = "number | null")]
    pub started_ms: Option<i64>,
    /// When it ended, epoch ms (only once ended).
    #[ts(type = "number | null")]
    pub ended_ms: Option<i64>,
    /// How long it ran (or has run), ms.
    #[ts(type = "number | null")]
    pub duration_ms: Option<i64>,
    /// When its records last changed, epoch ms.
    #[ts(type = "number | null")]
    pub last_activity_ms: Option<i64>,
    /// The subagent that started it; `null` when the session did.
    pub parent: Option<String>,
    /// 1 when the session started it, 2 for one of its subagents', ….
    pub depth: u32,
    /// Whether it ran in the background, when the tool records it.
    pub background: Option<bool>,
    /// Whether its own conversation can be opened.
    pub has_conversation: bool,
    /// Its tokens with those of the subagents it started.
    #[ts(type = "number | null")]
    pub tokens: Option<u64>,
    /// Its own tokens.
    #[ts(type = "number | null")]
    pub own_tokens: Option<u64>,
    /// The model it ran on, as the tool names it.
    pub model: Option<String>,
    /// How many subagents it started.
    pub children: u32,
    /// Its records say a subagent started it, not which one.
    pub parent_unrecorded: bool,
    /// The session it is in, when that isn't the page's own (a session it
    /// started, a project's view), else `null`.
    pub session: Option<SubagentSessionInfo>,
}

/// One subagent's own page.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct SubagentDetailInfo {
    /// `shown`; `none` (no such subagent, or no record of the session);
    /// `unsupported`; `unreadable`.
    pub state: String,
    /// Why it isn't shown.
    pub reason: Option<String>,
    /// The subagent.
    pub agent: Option<SubagentInfo>,
    /// The subagents above it, the session's first.
    pub chain: Vec<SubagentCrumbInfo>,
    /// The prompt it was given, redacted (`null`: not recorded, or last
    /// messages are off).
    pub prompt: Option<String>,
    /// The start of its answer, redacted (markdown).
    pub result: Option<String>,
    /// Why it failed, in one line.
    pub failure: Option<String>,
    /// Last messages are off: no prompt or result is read or shown.
    pub messages_off: bool,
    /// The user's message the turn that started it (or its first
    /// ancestor) began with, redacted.
    pub asked: Option<String>,
    /// Its tool calls by kind (`null`: not recorded).
    pub tools: Option<SubagentToolsInfo>,
    /// Lines its edits added and removed.
    pub lines: Option<SubagentLinesInfo>,
    /// The files it edited, most-edited first (at most 200).
    pub files: Vec<String>,
    /// How many files it edited in all.
    pub files_total: u32,
    /// The subagents it started (at most 50).
    pub children: Vec<SubagentInfo>,
    /// How many it started.
    pub children_total: u32,
    /// Its own tokens by kind (`null`: not recorded).
    pub tokens: Option<TokenCountsInfo>,
    /// How its tokens relate to the session's (`in_session`, `separate`,
    /// `none`).
    pub counted: String,
    /// An estimate of what its tokens cost (USD), from the price list.
    pub cost_usd: Option<f64>,
    /// Its tokens (with its subagents') as a share of the session's,
    /// 0–100.
    pub share_pct: Option<f64>,
    /// Processes it probably started (matched from its commands).
    pub processes: Vec<SubagentProcessInfo>,
    /// The Processes view's id for the session (to open it there).
    pub process_session: Option<String>,
    /// How many commands it ran (what processes are matched by).
    pub commands: u32,
    /// How to stop it in the tool itself (AI Juggler can't stop one
    /// subagent inside a session), when the tool has a way.
    pub stop_hint: Option<String>,
    /// The worktree it ran in, and its branch.
    pub worktree: Option<String>,
    /// That worktree's branch.
    pub branch: Option<String>,
    /// The user stopped it, when recorded.
    pub stopped_by_user: Option<bool>,
    /// The tool's name.
    pub tool: String,
}

/// A subagent above another, for the breadcrumbs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct SubagentCrumbInfo {
    /// Its id.
    pub id: String,
    /// Its task, redacted, else its type.
    pub title: Option<String>,
}

/// Tool calls by kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct SubagentToolsInfo {
    /// Every call.
    pub total: u32,
    /// Files read.
    pub reads: u32,
    /// Searches.
    pub searches: u32,
    /// Commands run.
    pub commands: u32,
    /// Files edited or written.
    pub edits: u32,
    /// Anything else.
    pub other: u32,
}

/// Lines added and removed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct SubagentLinesInfo {
    #[ts(type = "number")]
    /// Added.
    pub added: u64,
    #[ts(type = "number")]
    /// Removed.
    pub removed: u64,
}

/// A process a subagent probably started.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct SubagentProcessInfo {
    /// The Processes view's row key (to select it there).
    pub key: String,
    /// Its process id.
    pub pid: u32,
    /// Its program's name.
    pub name: String,
    /// The command it was matched by, redacted.
    pub command: String,
    #[ts(type = "number")]
    /// Its memory now, bytes.
    pub rss_bytes: u64,
    /// Its CPU now, percent of one core.
    pub cpu_pct: Option<f64>,
    /// Still running.
    pub alive: bool,
}

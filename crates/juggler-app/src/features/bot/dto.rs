//! Bot's wire types (D-136): a found row with its source, one turn of the
//! conversation, and a page of the stream. Every sentence is the window's
//! (`ui/src/lib/bot-words.ts`); these carry ids, states, numbers and the
//! records' own names.

use serde::{Deserialize, Serialize};

use crate::features::ai::run::{AiCount, AiFailure};

/// What kind of record a row is: its link opens that page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub enum BotRowKind {
    /// A session (its page).
    Session,
    /// A task (its pool's board).
    Task,
    /// An Account (its page).
    Account,
    /// Something the user told Bot to remember (AJ-E3832 G9): their own
    /// words, shown only to them; its chip opens What Bot remembers on it.
    /// Its id is the memory's random subject id (a turn keeps nothing
    /// else of it: the words are read again, or it is gone).
    Memory,
    /// ADR-0040 §3.4: a post in Home's feed (its id `n:12`, `l:34`, …),
    /// read by the agent's `feed_item` tool; its link opens Home.
    FeedItem,
    /// ADR-0040 §3.4: a pool (its board), read by the `pools` tool.
    Pool,
    /// 0.5.5 J22: an App (a desktop app or profile, a CLI folder): its
    /// link opens the Apps page on it. Its id is the App's.
    App,
    /// 0.5.5 J22: a project (a code folder): its link opens the project's
    /// page. Its id is the project's.
    Project,
}

impl BotRowKind {
    /// Its wire name (as serde writes it): the name the world model's
    /// registry knows its rows by
    /// ([`crate::features::ai::world::pack::entity_of_row`]).
    #[must_use]
    pub const fn wire(self) -> &'static str {
        match self {
            Self::Session => "session",
            Self::Task => "task",
            Self::Account => "account",
            Self::Memory => "memory",
            Self::FeedItem => "feed_item",
            Self::Pool => "pool",
            Self::App => "app",
            Self::Project => "project",
        }
    }
}

/// A row's state, from the owning module's facts. Never merged: each row
/// says its own (the lead is built from these, one clause per state).
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, ts_rs::TS,
)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub enum BotState {
    /// The session asks you.
    AsksYou,
    /// It looks stuck.
    Stuck,
    /// It reached its limit.
    Limit,
    /// It stopped with an error.
    Failed,
    /// The task is blocked.
    Blocked,
    /// The task waits for a review.
    InReview,
    /// It is working (a task: in progress).
    Working,
    /// 0.5.2 G45: the session is open, between turns (the rail's Idle).
    Idle,
    /// 0.5.11: the session is parked until its limit resets (Home's
    /// Parked): calm, and not open (`sessions::shown::session_open`).
    Parked,
    /// 0.5.11: the session is running in the background (a live headless
    /// run: `-p`, `exec`, an SDK): not open, and not ended
    /// (`sessions::shown::conversation_running_headless`).
    Background,
    /// The session finished.
    Finished,
    /// The session was ended (stopped, handed over).
    Ended,
    /// The task is done.
    Done,
    /// The task is ready to pick up.
    Ready,
    /// The task isn't ready yet.
    Todo,
    /// The task was dropped.
    Cancelled,
}

impl BotState {
    /// Its attention level (D-117): 2 needs you, 1 worth a look, 0 calm.
    #[must_use]
    pub const fn level(self) -> u8 {
        match self {
            Self::AsksYou | Self::Stuck | Self::Limit => 2,
            Self::Failed | Self::Blocked | Self::InReview => 1,
            _ => 0,
        }
    }

    /// Its stored code (history's then-state).
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::AsksYou => "asks_you",
            Self::Stuck => "stuck",
            Self::Limit => "limit",
            Self::Failed => "failed",
            Self::Blocked => "blocked",
            Self::InReview => "in_review",
            Self::Working => "working",
            Self::Idle => "idle",
            Self::Parked => "parked",
            Self::Background => "background",
            Self::Finished => "finished",
            Self::Ended => "ended",
            Self::Done => "done",
            Self::Ready => "ready",
            Self::Todo => "todo",
            Self::Cancelled => "cancelled",
        }
    }
}

/// How many matched records are of one kind in one state: the lead
/// sentence counts every match with these, not only the rows shown (the
/// 0.5 walk's F-04: "8 sessions finished" over six rows and "7 more").
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotTally {
    /// The records' kind.
    pub kind: BotRowKind,
    /// Their state when asked (an Account has none).
    pub state: Option<BotState>,
    /// How many.
    pub n: u32,
}

/// One found record: its source (kind and id: the link is built from
/// these, never from text), its name, its state and AI Juggler's facts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
#[allow(
    clippy::struct_excessive_bools,
    reason = "wire DTO: each flag is its own fact a row shows"
)]
pub struct BotRowInfo {
    /// What it is.
    pub kind: BotRowKind,
    /// Its id.
    pub id: String,
    /// Its name (agent-written names are guarded: an order is removed).
    pub title: String,
    /// The name held an order and was left out.
    #[serde(default)]
    pub name_hidden: bool,
    /// Its state, when it has one (an Account has none).
    pub state: Option<BotState>,
    /// When its state began, or its last activity.
    #[ts(type = "number | null")]
    pub at_ms: Option<i64>,
    /// When it started (a session).
    #[ts(type = "number | null")]
    pub started_ms: Option<i64>,
    /// Its tool (a session), for its App's name and mark.
    pub provider: Option<String>,
    /// Its App's id (a session).
    pub app_id: Option<String>,
    /// Its folder's or profile's label (a session).
    pub app_label: Option<String>,
    /// A desktop app's session.
    #[serde(default)]
    pub desktop: bool,
    /// Its project's name.
    pub project: Option<String>,
    /// Its project's id.
    pub project_id: Option<String>,
    /// Its pool's name (a task).
    pub pool: Option<String>,
    /// Its pool's id (a task).
    pub pool_id: Option<String>,
    /// Who holds it (a task).
    pub holder: Option<String>,
    /// Files changed and not committed (a session).
    pub files_changed: Option<u32>,
    /// Its branch (a session).
    pub branch: Option<String>,
    /// The share of its window used (an Account), percent.
    pub used_percent: Option<u32>,
    /// Which window that is: `five_hour` or `weekly`.
    pub window: Option<String>,
    /// When that window resets.
    #[ts(type = "number | null")]
    pub resets_at_ms: Option<i64>,
    /// How many tasks block it (a task).
    pub blocked_by: Option<u32>,
    /// The agent's own words, quoted data after the guard (only while
    /// Last messages is on).
    pub quote: Option<String>,
    /// History: its state when the question was asked, when that differs.
    pub then_state: Option<BotState>,
    /// History: it no longer exists.
    #[serde(default)]
    pub gone: bool,
    /// 0.5.6: AI Juggler made it, not the user (a project's "· all
    /// sessions" pool).
    #[serde(default)]
    #[ts(as = "Option<bool>", optional)]
    pub made_by_app: bool,
    /// 0.5.6: why its own screen doesn't list it, in words Bot can say
    /// (an empty project pool, an archived session); `None` when listed.
    /// Bot still knows and answers about it.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub unlisted: Option<String>,
    /// A memory: the record it names (a name the user gave to "api").
    #[serde(default)]
    #[ts(optional = nullable)]
    pub about: Option<String>,
    /// A memory: its key in What Bot remembers (never kept with a turn).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub memory_key: Option<String>,
    /// 0.5.11 (item 7): a memory Bot noticed from what happens (a habit's
    /// Pattern), not one the user told it.
    #[serde(default)]
    #[ts(as = "Option<bool>", optional)]
    pub noticed: bool,
    /// 0.5.2 G18: what a session needs of the user now, its row's own
    /// need (`sessions::need`, the one rule Needs you, the bell and the
    /// count read): it asks, may be stuck, hit its limit, has room again,
    /// stopped with an error, or finished work to review; a task's by
    /// Home's rule. Read by the look-up, the needs part and the answer's
    /// check; never sent or kept.
    #[serde(skip)]
    #[ts(skip)]
    pub need: Option<&'static str>,
    /// An ask worked out from the session's transcript rather than told
    /// by its app (its row's `probably`): Needs you says it "probably
    /// needs your reply", and so does Bot. Never sent or kept.
    #[serde(skip)]
    #[ts(skip)]
    pub probably: bool,
    /// AJ-E3829: an Account's every tracked window (five-hour, weekly),
    /// each with its use and reset, for the usage reading
    /// ([`super::usage`]); never sent or kept.
    #[serde(skip)]
    #[ts(skip)]
    pub windows: Vec<BotWindow>,
    /// D-181: an Account whose figure comes from an old reading, in words
    /// after it ("estimated; last reading 71% used, a day ago" or "as of
    /// a day ago"), so Bot never says a stale figure as now, and its row
    /// on screen says the same.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub used_note: Option<String>,
    /// 0.5.7 (must 7, "How many accounts": "each marked"): an Account
    /// that can't run now for its sign-in, in code's words: "signed out"
    /// (its tool's adapter reads no sign-in in its folder) or "needs a
    /// sign-in since 10:05 AM today" (its folder's sign-in reads as there
    /// but its newest session stopped on its tool's own sign-in error);
    /// `None` while signed in, or when it can't be told.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub sign_in: Option<String>,
    /// 0.5.9 (AJ-E3874, the dead Open chip): an Account row's own id is its
    /// folder's (`accounts.id`, what its usage and watches are kept under);
    /// the Account it is signed in to (D-62, `acct:<vendor>:<hash>`) is
    /// the key its page is opened by. `None` when its folder is signed in
    /// to no Account AI Juggler knows: then nothing offers to open it.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub account_key: Option<String>,
    /// AJ-E3875: an Account's folders (`accounts.id`), in the Accounts
    /// screen's order: its usage, watches and sessions are kept under
    /// them; a session's (0.5.10), the one folder it signs in with; never
    /// sent or kept.
    #[serde(skip)]
    #[ts(skip)]
    pub folders: Vec<String>,
    /// AJ-E3875: an Account signed in through more than one app or
    /// profile: their names, so Bot can say which ("through “Work Max”
    /// and “Claude app · Work”"). Empty for one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<String>>", optional)]
    pub folder_names: Vec<String>,
}

/// AJ-E3829: one window an Account tracks, as the usage pipeline shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BotWindow {
    /// `five_hour` or `weekly`.
    pub window: &'static str,
    /// The share used, percent.
    pub used_percent: u32,
    /// When it resets, epoch ms.
    pub resets_at_ms: Option<i64>,
}

/// What a question was asked about (D-136 point 3): the chip "About:
/// api ×". It rides on the question and travels by id.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotScope {
    /// `session`, `app`, `project`, `pool` or `account`.
    pub kind: BotScopeKind,
    /// Its id.
    pub id: String,
    /// Its name, as the chip shows it.
    pub name: String,
    /// An App's sessions, by id (the window knows which are the App's).
    #[serde(default)]
    pub sessions: Vec<String>,
}

/// A scope's kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub enum BotScopeKind {
    /// One session.
    Session,
    /// Every session in an App.
    App,
    /// Every session and task in a project.
    Project,
    /// Every task in a pool.
    Pool,
    /// One Account.
    Account,
}

/// ADR-0040 §7 (D-162): a reference chip in the question: a record by
/// its kind and id, never its words pasted as text. The composer holds
/// the text and the chips apart; `at` is the chip's place in the question,
/// in characters. The name is as the chip shows it, never sent to the
/// model as an instruction.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotRef {
    /// What it names.
    pub kind: crate::features::ai::tools::RefKind,
    /// The owning module's id (a feed post's `n:12`, a session's id, …).
    pub id: String,
    /// Its name, as the chip shows it.
    pub name: String,
    /// Its place in the question, in characters.
    pub at: u32,
}

/// The most chips one question carries.
pub const REFS_MAX: usize = 5;

impl BotRef {
    /// The ref an older window's scope chip stands for (read as one ref
    /// for one release, ADR-0040 §7).
    #[must_use]
    pub fn of_scope(scope: &BotScope) -> Self {
        use crate::features::ai::tools::RefKind;
        Self {
            kind: match scope.kind {
                BotScopeKind::Session => RefKind::Session,
                BotScopeKind::App => RefKind::App,
                BotScopeKind::Project => RefKind::Project,
                BotScopeKind::Pool => RefKind::Pool,
                BotScopeKind::Account => RefKind::Account,
            },
            id: scope.id.clone(),
            name: scope.name.clone(),
            at: 0,
        }
    }

    /// The scope today's look-up reads for this ref, when it has one (a
    /// feed post, a task or a memory has none).
    #[must_use]
    pub fn as_scope(&self) -> Option<BotScope> {
        use crate::features::ai::tools::RefKind;
        let kind = match self.kind {
            RefKind::Session => BotScopeKind::Session,
            RefKind::App => BotScopeKind::App,
            RefKind::Project => BotScopeKind::Project,
            RefKind::Pool => BotScopeKind::Pool,
            RefKind::Account => BotScopeKind::Account,
            RefKind::FeedItem | RefKind::Task | RefKind::Memory => return None,
        };
        Some(BotScope {
            kind,
            id: self.id.clone(),
            name: self.name.clone(),
            sessions: Vec::new(),
        })
    }

    /// As the run's ref table holds a chip.
    #[must_use]
    pub fn issued(&self) -> crate::features::ai::tools::Issued {
        crate::features::ai::tools::Issued {
            kind: self.kind,
            id: self.id.clone(),
            name: self.name.clone(),
        }
    }
}

/// How a turn ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub enum BotOutcome {
    /// The found rows (the look-up view).
    Rows,
    /// A written answer was shown above the rows (Beta).
    Answered,
    /// "I don't know".
    DontKnow,
    /// Outside what Bot answers.
    OutOfScope,
    /// What Bot can do.
    Help,
    /// A memory kept ("Remember …").
    Remembered,
    /// A memory refused (it looked like a secret).
    Refused,
    /// A watch set from a confirm card.
    WatchSet,
    /// AJ-E3830: Bot filled the Watches form (the user adds the watch).
    WatchDraft,
    /// D-148: the model's own short answer to a question with no records
    /// in it, labelled general (never from the records).
    General,
    /// AJ-E3825: the engine failed: one plain line with its fix.
    Failed,
    /// AJ-E3804 R3: the user stopped the answer; nothing it wrote is kept.
    Stopped,
}

impl BotOutcome {
    /// The stored code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Rows => "rows",
            Self::Answered => "answered",
            Self::DontKnow => "dont_know",
            Self::OutOfScope => "out_of_scope",
            Self::Help => "help",
            Self::Remembered => "remembered",
            Self::Refused => "refused",
            Self::WatchSet => "watch_set",
            Self::WatchDraft => "watch_draft",
            Self::General => "general",
            Self::Failed => "failed",
            Self::Stopped => "stopped",
        }
    }

    /// The outcome a stored code names.
    #[must_use]
    pub fn parse(code: &str) -> Self {
        match code {
            "answered" => Self::Answered,
            "dont_know" => Self::DontKnow,
            "out_of_scope" => Self::OutOfScope,
            "help" => Self::Help,
            "remembered" => Self::Remembered,
            "refused" => Self::Refused,
            "watch_set" => Self::WatchSet,
            "watch_draft" => Self::WatchDraft,
            "general" => Self::General,
            "failed" => Self::Failed,
            "stopped" => Self::Stopped,
            _ => Self::Rows,
        }
    }
}

/// Why Bot doesn't know.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub enum BotUnknown {
    /// Nothing in AI Juggler matched.
    NothingFound,
    /// AI Juggler doesn't record how long tests take.
    TestDurations,
    /// AI Juggler doesn't record test results for a session.
    TestResults,
    /// Bot doesn't look up costs (Usage has them).
    Costs,
    /// AI Juggler doesn't record who wrote what.
    Authors,
    /// D-144: the AI couldn't give an answer that checks out against the
    /// records it looked at (they are shown as what it checked).
    Unverified,
}

/// The nearest screen that answers it (no AI needed).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub enum BotShortcut {
    /// Needs you, in the rail.
    NeedsMe,
    /// Home, filtered to Finished.
    FinishedToday,
    /// Room left per account: each App's runway in Home's Your apps
    /// (0.5.8; it was the Runway by account card).
    Runway,
    /// Open now.
    Running,
    /// Usage.
    Usage,
    /// 0.5.6: Bot's memory screen, under an answer about what Bot keeps.
    Memory,
    /// 0.5.6: how Bot reports (its settings, on the memory screen), under
    /// an answer about Bot's reports.
    HowReports,
}

/// What a turn looked at (the "Looked at" line), from the scope's kind
/// and name and the look-up's own reach, never from model text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotLooked {
    /// `everything` (every session, task and pool), `accounts`, `scope`
    /// (the chip's), `subject` (the record the question named), `run`
    /// (ADR-0040 §10: the agent loop's own reads), `counted` (0.5.5 J16:
    /// a count over every record, `counted` says of what).
    pub reach: String,
    /// The scope or the subject, by kind and name.
    pub scope: Option<BotScope>,
    /// Memories used (the receipt's count).
    #[serde(default)]
    pub memories: u32,
    /// ADR-0040 §6.1: the run that answered, by id (its steps are read
    /// with it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub run: Option<String>,
    /// The run's steps that read or delegated (its tools, sub-agents and
    /// notes), counted by code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub steps: Option<u32>,
    /// ADR-0040 §2.6: the distinct records the run's tools returned
    /// ("Checked against N records"), counted by code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub records: Option<u32>,
    /// 0.5.5 J16: what a count counted over every record (`accounts`,
    /// `sessions`, `tasks`, `records`, `apps`, `projects`, `pools`), with
    /// `reach` `counted`: "Looked at" says what was counted and as of
    /// when, never an age.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub counted: Option<String>,
}

/// A written answer (Beta, ADR-0034 §6.5): shown only when every name,
/// number and state in it was found in the rows it cites.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotWritten {
    /// Its sentences, each with the rows it cites (1-based).
    pub parts: Vec<BotWrittenPart>,
    /// The model's display name (from the `models` section).
    pub model_name: String,
    /// On this Mac (always, in 0.5).
    pub on_this_mac: bool,
}

/// One sentence of a written answer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotWrittenPart {
    /// The words.
    pub text: String,
    /// The rows it rests on, 1-based.
    pub cites: Vec<u32>,
}

/// D-148: the model's own answer to a question with no records in it.
/// Shown as Bot's own answer, never with record chips.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotGeneral {
    /// The model's words, one sentence per line (0.5.11: the window shows
    /// the first as the answer and lists what follows it).
    pub text: String,
    /// The model's display name.
    pub model_name: String,
    /// The question was outside AI Juggler: the window adds that Bot is
    /// here for your AI apps and sessions.
    pub off_topic: bool,
}

/// One part of what was sent to the model (the context breakdown).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub enum BotContextPart {
    /// Bot's instructions (the system part).
    Instructions,
    /// What the user told Bot to remember, used in this turn.
    Memory,
    /// The records looked up, and what isn't recorded.
    Records,
    /// Earlier exchanges in this topic.
    History,
    /// The question itself.
    Question,
    /// What Bot's world model connected to the question, read live
    /// (ADR-0038 §5).
    World,
}

/// One thing Bot's world model put into a turn's context, and why
/// (ADR-0038 §5, from `explain`), in plain words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotWorldItemInfo {
    /// What it is: `session`, `project`, `App`, `Account`, `pool`, `task`,
    /// `memory`, `earlier question` or `note`.
    pub kind: String,
    /// Its name (a session's, the user's words for a memory).
    pub name: String,
    /// Why it went in: "named in your question", "your own name for it",
    /// "matches your words", "connected to web".
    pub why: String,
    /// It is something the user said or set (counted under memory).
    pub memory: bool,
}

/// One part's size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotContextShare {
    /// The part.
    pub part: BotContextPart,
    /// Its tokens.
    pub tokens: AiCount,
}

/// A turn's context use: what went to the model, against its window.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotContext {
    /// The model's context window, in tokens (the engine's own figure).
    pub window: u32,
    /// What the request filled: the engine's count when it gave one.
    pub used: AiCount,
    /// The most the answer could take.
    pub answer_room: u32,
    /// Each part, estimated (labelled) unless the engine counted it.
    pub parts: Vec<BotContextShare>,
}

/// One kind of memory in a turn.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotMemoryShare {
    /// `preferences`, `notes`, `asked` (earlier questions and answers)
    /// or `watches`.
    pub kind: String,
    /// How many records.
    pub n: u32,
    /// Their tokens.
    pub tokens: AiCount,
}

/// AJ-E3825 R8/R9: an answer's calm details line and its breakdowns.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotDetails {
    /// The model's display name.
    pub model_name: String,
    /// Tokens read.
    pub tokens_in: AiCount,
    /// Tokens written.
    pub tokens_out: AiCount,
    /// How long the answer took, in milliseconds (the helpers don't
    /// stream, so there is no first-token time).
    #[ts(type = "number")]
    pub ms: u64,
    /// Records sent as grounding.
    pub records: u32,
    /// The context breakdown.
    pub context: BotContext,
    /// The memory in this turn, by kind.
    pub memory: Vec<BotMemoryShare>,
    /// What the world model connected, and why (empty when it wasn't
    /// ready or found nothing).
    pub world: Vec<BotWorldItemInfo>,
}

/// The topic's running totals (AJ-E3825 R8): tokens this topic and the
/// latest turn's context and memory.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotTopicUsageInfo {
    /// Answers in this topic.
    pub answers: u32,
    /// Tokens read this topic.
    pub tokens_in: AiCount,
    /// Tokens written this topic.
    pub tokens_out: AiCount,
    /// The latest answer's details (its context and memory).
    pub latest: Option<BotDetails>,
}

/// A memory used or kept (the echo, the "Looked at" receipt).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotMemoryInfo {
    /// Its subject key (Forget targets it).
    pub key: String,
    /// `alias`, `focus` or `note`.
    pub slot: String,
    /// The user's words.
    pub text: String,
    /// The name of what it is about (an alias's record).
    pub about: Option<String>,
    /// The kind of that record (`session`, `app`, `project`, `pool`).
    pub about_kind: Option<String>,
    /// When it was said.
    #[ts(type = "number")]
    pub at_ms: i64,
    /// How many times it was used.
    pub used: u32,
    /// Earlier versions kept.
    pub versions: u32,
}

/// One turn of the conversation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotTurnInfo {
    /// Its id.
    pub id: String,
    /// 0.5.5 J20: its place in the conversation's pages: `bot_page` from
    /// this cursor reads the turns before it (opaque, as every cursor).
    pub cursor: String,
    /// When it was asked.
    #[ts(type = "number")]
    pub at_ms: i64,
    /// The user's words.
    pub question: String,
    /// The question's language (the lead's words follow it).
    pub lang: BotLang,
    /// How it ended.
    pub outcome: BotOutcome,
    /// The chip it was asked with.
    pub scope: Option<BotScope>,
    /// ADR-0040 §7: the chips it was asked with (read again by id).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<BotRef>>", optional)]
    pub refs: Vec<BotRef>,
    /// The found rows, at most eight.
    pub rows: Vec<BotRowInfo>,
    /// How many matched in all ("and 4 more").
    pub total: u32,
    /// Every match counted by kind and state, for the lead (empty on a
    /// turn kept before 0.5.0's fix: the lead then counts the rows).
    #[serde(default)]
    pub tallies: Vec<BotTally>,
    /// Why Bot doesn't know, and the nearest record or screen.
    pub unknown: Option<BotUnknown>,
    /// The nearest screen for "I don't know" and the no-model shortcuts.
    pub shortcut: Option<BotShortcut>,
    /// What it looked at.
    pub looked: BotLooked,
    /// The written answer (Beta), when one passed the check.
    pub written: Option<BotWritten>,
    /// The memory kept or used.
    pub memory: Option<BotMemoryInfo>,
    /// The memories used, for "Looked at".
    #[serde(default)]
    pub used: Vec<BotMemoryInfo>,
    /// Rows read now (a past turn shows how it stands now).
    pub live: bool,
    /// Forget cleared its words.
    pub redacted: bool,
    /// The user said "This is wrong" about its written answer.
    #[serde(default)]
    pub flagged: bool,
    /// D-148: the model's general answer.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub general: Option<BotGeneral>,
    /// AJ-E3825: why the engine failed.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub failure: Option<AiFailure>,
    /// AJ-E3825: the answer's details line.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub details: Option<BotDetails>,
    /// AJ-E3830: the Watches form to open, filled in (only on the turn
    /// just asked: the form opens once; a past turn keeps its line).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub watch_draft: Option<crate::features::watches::draft::WatchDrafted>,
    /// 0.5.2 G30: a turn that drafted a reminder, read back (after a
    /// relaunch its draft is gone): whether the user set it, and which.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub past_reminder: Option<BotPastReminder>,
    /// ADR-0040 §3.3: the card the answer offers for the user's click (a
    /// run's draft, checked by code); nothing happens until they click.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub card: Option<BotCard>,
}

/// ADR-0040 §3.3 and §6.3, ADR-0042 §6.2: a run's draft, carried to the
/// window as its confirm card. It writes nothing: only the user's click
/// runs the existing command (`bot_job_start`, `reports_prefs_save`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case", tag = "card")]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub enum BotCard {
    /// "This needs longer. Keep working on it in the background?": the
    /// job's goal is the turn's question, never model text.
    BackgroundJob,
    /// Report preferences, each change checked by code
    /// (`reports::prefs::check`) before the card is shown.
    ReportPrefs {
        /// The changes, as Save sends them.
        changes: Vec<crate::features::reports::prefs::ReportPrefChange>,
        /// Each change's setting name, code's words ("Reports only about
        /// web-app").
        labels: Vec<String>,
    },
    /// 0.5.11: forget one of these memories? Each is shown in its own
    /// words, read again from the store by its key (no words kept here),
    /// with Forget (the memory screen's own sheet) and Keep it; nothing
    /// goes before the user's yes.
    Forget {
        /// The memories' keys, best match first.
        keys: Vec<String>,
        /// How many more matched (they are in What Bot remembers).
        more: u32,
    },
    /// AJ-E3871: a step of setting AI Juggler up with Bot (`bot::setup`):
    /// its button opens the app's own flow; only the user's click does.
    Setup {
        /// The topic's id (`bot::setup::TOPICS`).
        topic: String,
        /// Its place in "3 of 8" (the name is 0).
        number: u32,
        /// How many "3 of 8" counts.
        of: u32,
        /// Its title, in plain words.
        title: String,
        /// The guide page it teaches from.
        page: String,
        /// Why it can't run yet, with the fix (shown disabled, D-127).
        blocked: Option<String>,
    },
}

/// ADR-0040 §6, §10: a background job the user started, as its topic and
/// Bot's header show it (`bot_jobs_live`). Ids, states and numbers; its
/// goal is the user's own question.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotJobInfo {
    /// Its id (Stop names it).
    pub id: String,
    /// The turn it was started from.
    pub turn: String,
    /// Its topic.
    pub conversation_id: String,
    /// The user's question.
    pub goal: String,
    /// `queued`, `running` or `paused`.
    pub state: String,
    /// When it was started.
    #[ts(type = "number")]
    pub started_ms: i64,
    /// Model steps taken so far.
    pub steps: u32,
    /// Its budget's model steps.
    pub steps_max: u32,
    /// Distinct records read so far.
    pub records: u32,
}

/// ADR-0040 §7: one line of the `＠` picker: a record a chip can name,
/// by kind and id, with the words that place it ("Session · Claude app ·
/// web-app").
#[derive(Clone, Debug, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotMentionInfo {
    /// What it names.
    pub kind: crate::features::ai::tools::RefKind,
    /// Its id.
    pub id: String,
    /// Its name, as the chip shows it.
    pub name: String,
    /// Where it is, code's words (its App and project; an Account's
    /// room), when known.
    pub place: Option<String>,
    /// Suggested: already in this topic, or needing the user now.
    pub suggested: bool,
    /// A session's App, for its own logo read at run time.
    pub app_id: Option<String>,
    /// A session's tool (`claude`, `codex`, …).
    pub provider: Option<String>,
    /// A session in a desktop app (else a CLI).
    pub desktop: bool,
}

/// 0.5.2 G30: a reminder turn as it ended: the reminder set from it (its
/// schedule id), or none when it was never set.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotPastReminder {
    /// The reminder set from it, by id (the Reminders list opens on it).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub set: Option<String>,
}

/// The languages the words cover.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub enum BotLang {
    /// English.
    #[default]
    En,
    /// German.
    De,
}

/// Where a New topic divider goes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotTopicInfo {
    /// Its id.
    pub id: String,
    /// When it began.
    #[ts(type = "number")]
    pub started_ms: i64,
    /// The very first topic: no divider.
    pub first: bool,
}

/// One page of the conversation, newest first.
#[derive(Clone, Debug, PartialEq, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotPageInfo {
    /// The turns, newest first (a [`Page`](crate::paging::Page): its
    /// cursor reads the older ones).
    pub turns: crate::paging::Page<BotTurnInfo>,
    /// The topics that begin within the page.
    pub topics: Vec<BotTopicInfo>,
}

/// What the clear sheet says goes and what stays.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotCountInfo {
    /// Questions in the conversation.
    pub questions: u32,
    /// The oldest one's time.
    #[ts(type = "number | null")]
    pub since_ms: Option<i64>,
    /// The user's notes and names (they stay).
    pub memories: u32,
    /// Watches (they stay).
    pub watches: u32,
}

/// A turn's position in the stream (search: "1 of 5").
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotFoundInfo {
    /// The turn's id.
    pub id: String,
    /// When it was asked.
    #[ts(type = "number")]
    pub at_ms: i64,
}

/// The question as asked.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotAskInput {
    /// The user's words.
    pub question: String,
    /// The chip, when one rides on it (an older window's; read as one
    /// ref for one release).
    pub scope: Option<BotScope>,
    /// ADR-0040 §7: the question's reference chips, at most
    /// [`REFS_MAX`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<BotRef>>", optional)]
    pub refs: Vec<BotRef>,
    /// AJ-E1548 #2: Ask again: the turn whose answer was marked wrong
    /// (its question asked again with a note saying so).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub again: Option<String>,
    /// 0.5.6: where the user asked from (north star §2): data Bot reads
    /// first, never a limit on what it reads.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub here: Option<BotHere>,
    /// 0.5.10 (AJ-E3888): the setup way in the user clicked (`start`,
    /// `resume` or `next`, the walk's fixed order): code takes that step
    /// before the model's first, and the model words it. Set by the button
    /// only, never read from the words.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub setup: Option<String>,
}

#[cfg(test)]
impl BotAskInput {
    /// The question alone, as typed with nothing else on it (tests).
    pub(crate) fn asking(question: &str) -> Self {
        Self {
            question: question.to_owned(),
            scope: None,
            again: None,
            refs: Vec::new(),
            here: None,
            setup: None,
        }
    }
}

/// 0.5.6 (`docs/design/bot-north-star.md` §2): the screen a question was
/// asked from. Bot reads it first and says things as that screen shows
/// them; it never narrows what Bot may read.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotHere {
    /// The screen, as the app names it ("Home", "Pools", "Pool", …).
    pub screen: String,
    /// Its filter or view, in the words the screen shows ("Bot reports").
    #[serde(default)]
    #[ts(optional = nullable)]
    pub filter: Option<String>,
    /// The record the screen is about (a pool's page, a session's).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub about: Option<BotRef>,
    /// The records it shows, in its order, at most
    /// [`super::agent::given::HERE_MAX`] (more are dropped).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<BotRef>>", optional)]
    pub visible: Vec<BotRef>,
}

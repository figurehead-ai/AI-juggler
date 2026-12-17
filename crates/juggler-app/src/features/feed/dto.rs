//! The feed's wire types (D-118). Facts only: every sentence is the
//! window's (`ui/src/lib/feed-words.ts`), so the words are written and
//! tested in one place.

use crate::features::notifications::centre::NoticeTarget;

/// Who acted: the author line of an item.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct FeedAuthorInfo {
    /// `app` (a session's App), `agent` (a pool agent), `account` (an
    /// Account's room), `juggler` (AI Juggler's own act) or `you`.
    pub kind: String,
    /// Its name, when the item names one (an agent's, an Account's).
    pub name: Option<String>,
    /// An App's tool (`claude-code`, `codex`…).
    pub provider: Option<String>,
    /// An App's Account folder (`accounts.id`).
    pub folder: Option<String>,
    /// That folder's name.
    pub folder_label: Option<String>,
    /// The App runs on the desktop (the Claude app), not in a terminal.
    pub desktop: bool,
    /// AJ-E3705: AI Juggler sees this App's turn ends (its adapter
    /// declares them for its kind, `review::read::sees_turn_ends`), so a
    /// post's turn can be reviewed and summed up; left out when not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub turn_ends: bool,
    /// AJ-E3705 Part B: the App, by the id its rail row and its profile's
    /// badge colour are keyed by (`app:<host>:<instance>` or
    /// `cli:<folder>`), when the item knows it (another app's
    /// conversation: the index's `app`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub app: Option<String>,
}

/// What an item's sentence and facts line are made from. Every field is
/// optional: an item fills what its journal keeps, never a guess.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct FeedFactsInfo {
    /// The project, by name and id.
    pub project: Option<String>,
    /// See `project`.
    pub project_id: Option<String>,
    /// A session's working folder (its name when nothing better).
    pub cwd: Option<String>,
    /// How long it ran, ms (an ending: since it started).
    #[ts(type = "number | null")]
    pub duration_ms: Option<i64>,
    /// An ending's detail (`exit code 1`, `signal 9`), or why a switch failed.
    pub detail: Option<String>,
    /// A restart's try, of `tries`.
    pub attempt: Option<u32>,
    /// See `attempt`.
    pub tries: Option<u32>,
    /// An Account's window (`5-hour` | `weekly`).
    pub window: Option<String>,
    /// When it resets, epoch ms.
    #[ts(type = "number | null")]
    pub resets_at_ms: Option<i64>,
    /// Room left, percent (measured).
    #[ts(type = "number | null")]
    pub meter: Option<i64>,
    /// Live sessions on the Account.
    pub sessions: Option<u32>,
    /// Credits that carry on, in the tool's words.
    pub credits: Option<String>,
    /// A version (an update).
    pub version: Option<String>,
    /// A switch: from and to (Account folder name and tool), how, and
    /// what it said it carried.
    pub from_label: Option<String>,
    /// See `from_label`.
    pub from_provider: Option<String>,
    /// See `from_label`.
    pub to_label: Option<String>,
    /// See `from_label`.
    pub to_provider: Option<String>,
    /// See `from_label`.
    pub mechanism: Option<String>,
    /// See `from_label`.
    pub fidelity: Option<String>,
    /// A pool, by name and id.
    pub pool: Option<String>,
    /// See `pool`.
    pub pool_id: Option<String>,
    /// A thread's subject, and its messages in all.
    pub thread: Option<String>,
    /// See `thread`.
    #[ts(type = "number | null")]
    pub thread_count: Option<i64>,
    /// An agent's words, quoted (a pool message's body, at most 280
    /// characters; redacted when written).
    pub quote: Option<String>,
    /// A task's change, as logged (`In progress → Done`).
    pub change: Option<String>,
    /// A resolved need's kind (`asks`, `limit`…): the history line's.
    pub need: Option<String>,
    /// The notice's own line, for a kind the window has no words for yet.
    pub line: Option<String>,
    /// AJ-E3817: a watch's alert: what happened ("finished").
    pub told: Option<String>,
    /// AJ-E3713 R6a: what the turn changed, from its own edit and write
    /// calls in the session's transcript (never git); none when it changed
    /// no file or its tool's transcript isn't read.
    #[ts(optional = nullable)]
    pub changes: Option<FeedChangesInfo>,
    /// AJ-E3704 G7 (S12): the files the session left not committed when
    /// it ended, from the folder's cached git status then (changed and
    /// untracked); none when that status wasn't read (never 0 for
    /// unknown).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub dirty_files: Option<u32>,
    /// AJ-E3704 G7 (S12): the files the session's turns changed, read
    /// once after it ended from its own transcript through its adapter;
    /// none for a tool whose turns aren't read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub edited_files: Option<u32>,
    /// AJ-E3704 G3 (W4, W5): a runway crossing's phase: `low` (the first
    /// warning), `lower` (the last) or `out` (no room left).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub phase: Option<String>,
    /// AJ-E3704 G3: the reading behind a runway crossing is an estimate
    /// (the words say "about").
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub estimate: bool,
    /// AJ-E3704 G6 (W10): a day's usage, from the usage store.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub usage_day: Option<FeedUsageDayInfo>,
    /// AJ-E3705: what the turn was, from its own transcript (the request,
    /// the agent's words, its calls, its tests), while Last messages is
    /// on and its App's turn ends are seen; none otherwise.
    #[ts(optional = nullable)]
    pub turn: Option<FeedTurnInfo>,
    /// AJ-E3706: a `pr` item's pull request, its state as last seen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub pr: Option<FeedPrInfo>,
    /// AJ-E3706: a `commits` item's count, the folder's at a session's end.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub commits: Option<FeedCommitsInfo>,
    /// AJ-E3706 (G5): the note an agent left when it finished a task or
    /// sent it for review (`task_update`'s `note`, redacted when written).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub note: Option<String>,
    /// AJ-E3715: a day's repeats of one notice, folded on the server into
    /// its newest (`features/feed/folds.rs`): how many it stands for
    /// ("Over now: … (9 times)"). Set on every folded item, 1 when the day
    /// had one; none for an item that doesn't fold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub times: Option<u32>,
    /// AJ-E3715: a folded item's first time, epoch ms (its time is the
    /// newest's).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub first_ms: Option<i64>,
}

/// AJ-E3705: a turn as its transcript tells it, through the readers the
/// turn review and the feed's summary use (`review::turn`,
/// `feed::line::assemble`): the user's and the agent's words redacted
/// and through Bot's input guard, each cut short. Facts only: the words
/// are the window's.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct FeedTurnInfo {
    /// What the user asked, in their own words (at most 200 characters).
    pub request: Option<String>,
    /// AJ-E3708: the agent's own words for what came of it
    /// (`feed::line::plain`, A's rules): its opening (its question when it
    /// asks, its failure when the turn failed), then any caveat it states,
    /// then git's line beside a file the turn put back; one line each, at
    /// most three and git's, each at most 200 characters. The post shows
    /// two lines and Show more.
    pub excerpt: Option<String>,
    /// [`Self::excerpt`] as for a turn that ended failed, when that
    /// differs: the post's kind says which shows (`feed::turns::attach`).
    #[serde(skip)]
    #[ts(skip)]
    pub excerpt_failed: Option<String>,
    /// The agent's question to the user, in its own words.
    pub question: Option<String>,
    /// Part B: the reply's first sentence, in the agent's own words (at
    /// most 240 characters): the stand-up's lead when it reports a thing
    /// done.
    #[ts(optional = nullable)]
    pub said: Option<String>,
    /// Part B: the reply's own sentence saying a part isn't done or that
    /// it stopped for the user (the review's G50 lead), when it says one.
    #[ts(optional = nullable)]
    pub not_done: Option<String>,
    /// Part B: its words say it undid its change.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub undone: bool,
    /// Part B: the turn's last command, when it failed (redacted, at most
    /// 120 characters).
    #[ts(optional = nullable)]
    pub failed_command: Option<String>,
    /// Part B: the tests' count, as the agent's own words say it ("all 92
    /// tests pass").
    #[ts(optional = nullable)]
    pub tests_count: Option<u32>,
    /// Its calls per tool, in the order first used.
    pub tools: Vec<FeedToolInfo>,
    /// The commands it ran.
    pub commands: u32,
    /// The commands that failed.
    pub commands_failed: u32,
    /// Its tests, results first: `passed`, `failed` or `not_run`; none
    /// when it ran none and its words don't say.
    pub tests: Option<String>,
    /// How many test runs.
    pub test_runs: u32,
    /// AJ-E3708: the agent's task list or plan, as a count ("3 of 7 tasks
    /// done"): the last one its calls in the turn wrote, else, for a
    /// conversation's newest turn, the list its tool keeps beside the
    /// session; none when it keeps none (newer Claude models write none
    /// by default), never guessed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub tasks: Option<FeedTasksInfo>,
    /// AJ-E3706: what the turn shipped, from its own commands and its
    /// tool's own links (adapters that declare `SHIPPED`); none when it
    /// shipped nothing that was read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub shipped: Option<FeedShippedInfo>,
    /// 0.5.5 J18: the tool stopped the turn at a limit (its own record,
    /// read by its adapter): a stop, said as a state ("stopped: hit its
    /// weekly limit"), never a reply; none when it didn't.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub limit: Option<crate::features::conversations::feed::dto::TurnLimitInfo>,
}

/// AJ-E3706: what a turn shipped: the commits it made and the pull
/// requests it opened, each as its own records say it.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct FeedShippedInfo {
    /// Its commits, in order (at most [`SHIPPED_MAX`]).
    pub commits: Vec<FeedCommitInfo>,
    /// Commits past those kept.
    pub commits_more: u32,
    /// The pull requests it opened, each once (at most [`SHIPPED_MAX`]).
    pub prs: Vec<FeedPrInfo>,
}

/// The most commits or pull requests one turn's facts keep.
pub const SHIPPED_MAX: usize = 8;

impl FeedShippedInfo {
    /// A turn's facts of what it shipped; `None` for nothing.
    #[must_use]
    pub fn of(shipped: &[juggler_adapter::shipped::Shipped]) -> Option<Self> {
        use juggler_adapter::shipped::Shipped;
        let mut out = Self::default();
        let mut commits = 0usize;
        for item in shipped {
            match item {
                Shipped::Commit(commit) => {
                    commits += 1;
                    if out.commits.len() < SHIPPED_MAX {
                        out.commits.push(FeedCommitInfo::from(commit));
                    }
                }
                Shipped::PullRequest(pr) if out.prs.len() < SHIPPED_MAX => {
                    out.prs.push(FeedPrInfo::from(pr));
                }
                Shipped::PullRequest(_) => {}
            }
        }
        out.commits_more = u32::try_from(commits - out.commits.len()).unwrap_or(u32::MAX);
        (commits > 0 || !out.prs.is_empty()).then_some(out)
    }
}

/// AJ-E3706: a commit, as `git commit` printed it.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct FeedCommitInfo {
    /// Its short id.
    pub sha: String,
    /// Its subject (redacted, at most 200 characters).
    pub subject: String,
    /// The branch it went on; none on a detached head.
    #[ts(optional = nullable)]
    pub branch: Option<String>,
    /// It amended the commit before it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub amended: bool,
}

impl From<&juggler_adapter::shipped::Commit> for FeedCommitInfo {
    fn from(commit: &juggler_adapter::shipped::Commit) -> Self {
        Self {
            sha: commit.sha.chars().take(7).collect(),
            subject: commit.subject.clone(),
            branch: commit.branch.clone(),
            amended: commit.amended,
        }
    }
}

/// AJ-E3706: a pull request (a GitLab merge request): where it is, its
/// number and link, and its state when a record keeps it.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct FeedPrInfo {
    /// The host (`github.com`, `gitlab.com`, an Enterprise host).
    pub host: String,
    /// The repository's path on it (`owner/repo`).
    pub repo: String,
    /// Its number (a pull request's link holds at most nine digits).
    pub number: u32,
    /// Its `https` link (a pull request's shape, checked).
    pub url: String,
    /// Its title, when the command that opened it gave one (redacted).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub title: Option<String>,
    /// Its state as last seen: `open`, `merged` or `closed`; none when
    /// no record keeps it (looked up only on the user's click).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub state: Option<String>,
    /// The Claude app watches its checks (its record's Auto-fix).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub auto_fix: bool,
}

/// AJ-E3706: the commits a folder gained while a session ran, from the
/// folder's own git at the session's end: not said to be the agent's
/// (git can't say who made them).
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct FeedCommitsInfo {
    /// How many.
    pub count: u32,
    /// The branch the folder is on; none on a detached head.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub branch: Option<String>,
    /// Counted from the commit the session started at (exact), not by
    /// time.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub from_start: bool,
}

impl From<&juggler_adapter::shipped::PullRequest> for FeedPrInfo {
    fn from(pr: &juggler_adapter::shipped::PullRequest) -> Self {
        Self {
            host: pr.host.clone(),
            repo: pr.repo.clone(),
            number: u32::try_from(pr.number).unwrap_or(u32::MAX),
            url: pr.url.clone(),
            title: pr.title.clone(),
            state: None,
            auto_fix: false,
        }
    }
}

/// AJ-E3704 G6 (W10): one local day's usage, summed from the usage store.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct FeedUsageDayInfo {
    /// The day's start, local midnight, epoch ms.
    #[ts(type = "number")]
    pub day_ms: i64,
    /// New tokens, as Usage counts them: input, cache writes, output and
    /// reasoning (cache reads apart).
    #[ts(type = "number")]
    pub tokens: i64,
    /// Sessions with usage that day.
    pub sessions: u32,
    /// Accounts with usage that day (folders grouped by Account, D-62).
    pub accounts: u32,
    /// The project that used the most tokens, when known.
    #[ts(optional = nullable)]
    pub busiest: Option<String>,
    /// The fullest window any Account reached that day: its name, the
    /// window and the percent used.
    #[ts(optional = nullable)]
    pub top: Option<FeedWindowPeakInfo>,
}

/// AJ-E3704 G6: the fullest window an Account reached in a day.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct FeedWindowPeakInfo {
    /// The Account's name.
    pub account: String,
    /// The folder the reading was taken for (named by its Account on the
    /// page, `usage_days::name_accounts`).
    #[serde(skip)]
    #[ts(skip)]
    pub folder: String,
    /// `5-hour` | `weekly`.
    pub window: String,
    /// Percent used at its fullest (measured).
    pub used: u32,
}

/// AJ-E3708: a task list's count.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct FeedTasksInfo {
    /// Items marked done.
    pub done: u32,
    /// Every item on the list.
    pub total: u32,
}

impl From<juggler_adapter::excerpts::TaskTally> for FeedTasksInfo {
    fn from(tally: juggler_adapter::excerpts::TaskTally) -> Self {
        Self {
            done: tally.done,
            total: tally.total,
        }
    }
}

/// AJ-E3705: one tool's calls in a turn.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct FeedToolInfo {
    /// The tool, as its transcript names it (`Edit`, `Bash`).
    pub tool: String,
    /// Its calls.
    pub calls: u32,
}

/// AJ-E3713 R6a: the files a turn changed and, when every call says, the
/// lines it added and removed (the post's diff stat).
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct FeedChangesInfo {
    /// The turn, as a key (its file and where it starts, hashed): two
    /// items telling one turn count it once.
    pub turn: String,
    /// The files it changed, each once.
    pub files: u32,
    /// Their names (a path's last two parts), first changed first; at
    /// most 50.
    pub names: Vec<String>,
    /// Lines added; `None` when a call doesn't say (files only).
    pub added: Option<u32>,
    /// Lines removed; see `added`.
    pub removed: Option<u32>,
}

/// One item of the feed, newest first.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct FeedItemInfo {
    /// Unique in the feed (`n:12`, `l:34`, `w:56`, `t:78`, `m:90`).
    pub id: String,
    /// When it happened, epoch ms.
    #[ts(type = "number")]
    pub at_ms: i64,
    /// Its type (the catalogue's, `docs/research/home-feed/events.md`):
    /// `finished`, `failed`, `crashed`, `ended`, `restarted`, `stopped`,
    /// `reviewed`, `archived`, `answered` (a need resolved), `switch`,
    /// `switch_failed`, `quota`, `reset`, `renewal`, `credits`,
    /// `this_mac`, `app_started`, `keep_alive_paused`, `update`, `found`,
    /// `import`, `task_done`, `task_review`, `task_blocked`, `message`.
    pub kind: String,
    /// The filter chip it is under: `needs` | `finished` | `switches` |
    /// `pools` | `mac` | `other`.
    pub category: String,
    /// Its attention level when it happened (D-117: 3 broke, 2 needed
    /// you, 1 a note, 0 calm). In the stream every item is a quiet line;
    /// the level keeps rollups apart and orders the away digest.
    pub level: u8,
    /// The user's own act (hidden unless "Include my actions").
    pub mine: bool,
    /// One thing, one card: items with this key are one card, its newest
    /// state shown ("one session, one card").
    pub coalesce: Option<String>,
    /// Items with this key roll up into one card when they fall within
    /// `rollup_window_ms` of each other. The level is part of the key, so
    /// nothing broken is ever folded into a quiet rollup.
    pub rollup: Option<String>,
    /// See `rollup`.
    #[ts(type = "number")]
    pub rollup_window_ms: i64,
    /// What a rollup belongs to (an App's folder, a pool): another kind of
    /// item of the same scope starts the window again.
    pub scope: Option<String>,
    /// Who acted.
    pub author: FeedAuthorInfo,
    /// The object's name (a session, a task, a thread, an Account): the
    /// value of the sentence, and its link.
    pub subject: String,
    /// The facts its sentence and facts line say.
    pub facts: FeedFactsInfo,
    /// What a click opens.
    pub target: NoticeTarget,
    /// AJ-E3712: an agent digest's lines (`agent_digest` only).
    pub digest: Option<crate::features::digest::rollup::DigestInfo>,
    /// ADR-0042: Bot's report (`bot_report` only).
    #[ts(optional = nullable)]
    pub report: Option<crate::features::reports::source::BotReportInfo>,
}

/// What the feed is narrowed to (the window's filters).
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct FeedFiltersInfo {
    /// One tab (`needs`, `sessions`, `tasks`, `pools`, `switches`, `mac`;
    /// 0.5.1's `finished` still reads); none: All.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub category: Option<String>,
    /// One project, by id.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub project: Option<String>,
    /// One pool, by id.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub pool: Option<String>,
    /// The Account folders of one Account or App.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub folders: Option<Vec<String>>,
    /// The user's own acts too (off by default).
    #[serde(default)]
    pub include_mine: bool,
    /// AJ-E3713 R5: one state chip (`running`, `finished`, `failed`);
    /// none: every state.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub state: Option<String>,
}

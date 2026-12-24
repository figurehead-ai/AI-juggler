//! The conversations feature's wire types.

/// One conversation on one of the user's accounts, in any App
/// (AJ-E1529).
#[allow(clippy::struct_excessive_bools)] // wire DTO: each flag is its own fact the rail shows
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct ConversationInfo {
    /// The tool's id for it (what `--resume` takes).
    pub id: String,
    /// Its tool.
    pub tool: String,
    /// The account it's on.
    pub account_id: String,
    /// That account's name.
    pub account_label: String,
    /// The project it belongs to (worktrees fold into their repository),
    /// when AI Juggler knows it.
    pub project_id: Option<String>,
    /// The folder it ran in.
    pub cwd: Option<String>,
    /// Its title: the tool's summary, else the first thing asked.
    pub title: Option<String>,
    /// The git branch it last recorded.
    pub git_branch: Option<String>,
    /// 0.3.5: the desktop app it was started from (a host registry id, its
    /// tool's record), so one the app ran is that app's when it isn't open.
    #[ts(optional = nullable)]
    pub started_in: Option<String>,
    /// ADR-0032 (D-100): the App it belongs to (`app:<host>:<instance>`
    /// or `cli:<folder>`), as `features::presence` decides it: open, the
    /// App its process runs in; closed, the one it was last seen in. Every
    /// list, count and the rail group by this, and nothing else decides it.
    #[ts(optional = nullable)]
    pub app: Option<String>,
    /// 0.3.9: the conversation it was started from, when its app records
    /// one (a Claude app side session): the rail draws it under that one,
    /// as the app's sidebar does.
    #[ts(optional = nullable)]
    pub started_from: Option<String>,
    /// First activity, epoch ms.
    #[ts(type = "number | null")]
    pub started_ms: Option<i64>,
    /// Last activity, epoch ms.
    #[ts(type = "number | null")]
    pub last_activity_ms: Option<i64>,
    /// Tokens, each message counted once.
    pub tokens: Option<crate::features::sessions::dto::TokenCountsInfo>,
    /// A running session of its tool is on it now.
    pub live: bool,
    /// The session id this conversation has, when it has one (the rail
    /// shows that session instead).
    pub session_id: Option<String>,
    /// AJ-E2101: where it is open now, one place per process running it
    /// (open in two apps: two places, one row). Empty when it isn't open.
    pub places: Vec<PlaceInfo>,
    /// The first place's process id.
    pub pid: Option<u32>,
    /// Its state in E21's words: `asks_you`, `working`,
    /// `working_background`, `idle` or `done_review`; `None` when it isn't open or the tool doesn't say.
    pub state: Option<String>,
    /// AJ-E2107: the state was worked out (from the transcript's tail),
    /// not recorded by the tool: the UI says "probably".
    pub probably: bool,
    /// When the user last had it in front in its app, epoch ms, as the app
    /// recorded it: "viewed N min ago", never "in front".
    #[ts(type = "number | null")]
    pub viewed_ms: Option<i64>,
    /// A headless run (`-p`, `exec`, an SDK), not an interactive session.
    pub background: bool,
    /// In a running app's sidebar, with no process on it now.
    pub inactive: bool,
    /// rc7 walk: its app archived it (the app's sidebar hides it, open
    /// or closed); left out when not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub app_archived: bool,
    /// 0.4.1: archived in AI Juggler (`conversations::archive`): hidden
    /// here, still listed in its app; left out when not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub archived_here: bool,
    /// 0.4.3: its App is a desktop app whose own records no longer list
    /// it (deleted in the app, or never in its sidebar), or (D-102) it's a
    /// script's run (`claude -p`, `codex exec`) with no session id:
    /// it's left out of every App's lists and counts; History still has it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(as = "Option<bool>", optional)]
    pub app_unlisted: bool,
    /// I-08: how many subagents it started (and theirs) are running now,
    /// as its tool's adapter reads them — the same count an AI Juggler
    /// session's row has (AJ-E1520, `features::subagents::count`); `null`
    /// until read (not open, its tool records none AI Juggler reads, or
    /// not read yet), and on the row of a conversation AI Juggler's own
    /// session is (its session's row has it) — never a guessed count.
    #[ts(type = "number | null")]
    pub subtask_count: Option<u64>,
    /// What works now in the sessions it started, at any depth
    /// (`features::subagents::count`): with `subtask_count`, all its page's
    /// "Working now" counts. Left out when nothing does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub started_work: Option<crate::features::subagents::dto::StartedWorkInfo>,
    /// 0.5.16: what the session started that still runs in the background
    /// (its commands), or a server it left on; left out when
    /// nothing does, or it can't be known. The state words read it, and
    /// nothing else works it out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub still_running: Option<crate::features::conversations::still_running::StillRunningInfo>,
    /// rc21: why its tool won't resume it by its id (a copy an older AI
    /// Juggler made), with the way out (`features::launch::resume_gate`);
    /// left out when it does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub resume_refusal: Option<crate::features::launch::resume_gate::ResumeRefusalInfo>,
    /// 0.5.5 J25: its last turn stopped at a usage limit and nothing has
    /// carried on since (its tool's own record): its rows say "Paused: out
    /// of usage", never "Ended". Read for the window's working set only
    /// (`features::sessions::paused::attach`); left out when not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub paused: Option<crate::features::sessions::paused::PausedInfo>,
    /// 0.5.11: open now, by the one rule Home's and the rail's open
    /// counts, the menu bar and Bot read (`sessions::shown::conversation_open`):
    /// the window reads it, never works it out.
    pub open: bool,
    /// 0.5.11: why the rail and Home don't list it, in words
    /// (`sessions::shown::conversation_unlisted`: its app's sessions are
    /// turned off in Settings); absent when they do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub unlisted: Option<String>,
}

impl ConversationInfo {
    /// 0.5.16: whether something of it runs now: a turn, or what it started
    /// in the background (once its reply is done, looked at or not). One
    /// that asks you waits, whatever else runs.
    #[must_use]
    pub fn at_work(&self) -> bool {
        self.live
            && match self.state.as_deref() {
                Some("working") => true,
                Some("asks_you") => false,
                _ => self
                    .still_running
                    .as_ref()
                    .is_some_and(|still| still.at_work),
            }
    }

    /// 0.5.16: its pause as every list reads it (the window's `pausedOf`):
    /// none while it works or asks (a newer turn went on), else its stop at
    /// a usage limit. A turn that stopped there isn't done to review.
    #[must_use]
    pub fn pause(&self) -> Option<&crate::features::sessions::paused::PausedInfo> {
        self.paused
            .as_ref()
            .filter(|_| !matches!(self.state.as_deref(), Some("working" | "asks_you")))
    }

    /// ADR-0032: the App it belongs to, as the list decided it
    /// ([`Self::app`]); a row made without one (a test's) by `app_of`.
    #[must_use]
    pub fn owner(&self, desktop: &crate::features::places::DesktopApps) -> String {
        self.app.clone().unwrap_or_else(|| {
            crate::features::places::app_of(
                desktop,
                None,
                Some(&self.account_id),
                Some(&crate::features::places::book::conversation_key(
                    &self.tool, &self.id,
                )),
                self.in_a_terminal(),
            )
        })
    }

    /// It ran in a terminal: open now, its first place is one; closed,
    /// no desktop app started it (its tool's files say which did,
    /// `started_in`). It's its folder's CLI App's, whichever desktop App
    /// holds that folder ([`crate::features::places::app_of`]; the rail's
    /// `appKeyOf`).
    #[must_use]
    pub fn in_a_terminal(&self) -> bool {
        ran_in_a_terminal(
            self.live,
            self.places.first().and_then(|place| place.kind.as_deref()),
            self.started_in.as_deref(),
        )
    }
}

/// [`ConversationInfo::in_a_terminal`] from its facts: open, the kind of
/// its first place; closed, the desktop app its tool says started it.
#[must_use]
pub fn ran_in_a_terminal(live: bool, place_kind: Option<&str>, started_in: Option<&str>) -> bool {
    if live {
        // ADR-0032: open, only a desktop app on its process's chain makes
        // it a desktop App's; a terminal, an editor, tmux or no app at all
        // is a CLI session's detail.
        place_kind != Some("desktop")
    } else {
        started_in.is_none()
    }
}

/// AJ-E2101: one place a conversation is open: the app, the profile and
/// the app's instance, from the process's parent chain and its own files
/// (never its environment).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct PlaceInfo {
    /// The app's name as the Dock shows it (`Claude`, `Terminal`,
    /// `ChatGPT`); empty when its parent chain names no app.
    pub app: String,
    /// D-62: its name on screen ("Claude app"); `app` is the Dock's.
    pub shown: String,
    /// The host registry's id for the app, when it knows it.
    pub app_id: Option<String>,
    /// The profile it runs in: its account's name, else its folder's.
    pub profile: Option<String>,
    /// The app's instance (its data folder's name) when the app runs
    /// several.
    pub instance: Option<String>,
    /// The process running the session.
    pub pid: u32,
    /// What kind of app: `desktop`, `terminal` or `editor`, when known.
    pub kind: Option<String>,
    /// AJ-E2104: the app's own process, which the place's Open brings
    /// forward; `None` when no app runs it (0.3.3: a remembered place's
    /// Open starts it then, `features::places`).
    pub app_pid: Option<u32>,
    /// The place in words: `Claude · b-work`, `Terminal`.
    pub label: String,
}

/// AJ-E2102: what Go to it did, in words, and the step it reached.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct GoToOutcomeInfo {
    /// What happened, for the toast: "Brought Claude · Work forward; pick
    /// the session in its sidebar".
    pub outcome: String,
    /// The step reached: `thread`, `tab`, `folder`, `app`, `started`,
    /// `pending` (still on it after 1.5 s), `lost` (0.3.8: it runs but
    /// lost its window when the system restarted the display; the toast offers
    /// Restart), `quit` (0.5.1 F98: Quit… closed it) or `none`.
    pub reached: String,
    /// 0.3.8: with `lost`, the remembered app or profile to restart
    /// (`places_restart`); with `started`, the one being started, which
    /// the window follows until it runs; absent otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub place_id: Option<String>,
    /// 0.4.6 (the rc3c walk): a `pending` answer's ticket. What happened
    /// follows as `go-to://late` with the same ticket, so "Starting … the
    /// session opens once it's up" becomes what it did.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub ticket: Option<String>,
}

//! ADR-0031 (D-93): a switch by **move**. Where one tool's two accounts
//! keep their conversations on one disk in the same format (two profiles
//! of the Claude app, two `CLAUDE_CONFIG_DIR` folders of Claude Code), a
//! conversation and its whole family can be moved into the other account's
//! folders: the same ids, the full history, its sub-sessions and rewind,
//! opened there under that account's own sign-in. Nothing is rebuilt.
//!
//! The adapter knows the tool's layout, so it **plans**: it reads both
//! sides (never writes) and says, step by step, what moves where, what is
//! put aside, which records are written, and what stays where it is on
//! purpose. AI Juggler's transaction engine (`juggler-handover::moving`)
//! applies the plan with backups, a journal and checks, the same for every
//! tool. No tool's name appears outside its adapter.
//!
//! A move is offered only where the tool supports it (`in_place_move`,
//! [`crate::switching::SwitchCapability::InPlaceMove`]) and the data it
//! rewrites has the shape the adapter knows, on any version (D-128);
//! anything the adapter can't plan exactly is a [`Refusal`] that says
//! whether the user can clear it (D-127), and the user still has Copy.

use std::path::{Path, PathBuf};

use crate::error::AdapterError;

/// One side of a move: the account's tool folder and, when the
/// conversation lives in a desktop app, that app instance's folder.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MoveSide {
    /// The account's tool folder (Claude Code's `CLAUDE_CONFIG_DIR`).
    pub tool_dir: PathBuf,
    /// The desktop app's instance folder (its `--user-data-dir`), when
    /// this side is an app profile.
    pub host_dir: Option<PathBuf>,
    /// The installed version of the app (or, without one, the tool) on
    /// this side: never a gate by itself (D-128); named with what didn't
    /// fit when a shape check fails.
    pub version: Option<String>,
}

/// What to do with the project's shared notes when both accounts have
/// their own and they differ.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotesChoice {
    /// The target keeps its own notes (nothing project-wide changes).
    #[default]
    KeepTarget,
    /// The conversation's notes go with it; the target's are put aside
    /// (they are shared by every conversation of the project there).
    TakeSource,
}

/// A request to plan a move.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MoveRequest {
    /// The conversation's id in the tool (Claude Code's session UUID).
    pub conversation: String,
    /// Where it is.
    pub source: MoveSide,
    /// Where it goes.
    pub target: MoveSide,
    /// The notes choice, when the plan names a conflict.
    pub notes: NotesChoice,
}

/// Where a member of the family was found.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemberSide {
    /// In the source account: it moves.
    Source,
    /// In the target account already, under an older record of the same
    /// conversation (an alias): it is re-linked to the moved family.
    Target,
}

/// One conversation of the family.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MoveMember {
    /// The app's own id for it (Claude app: `local_…`), when it has one.
    /// Not the conversation's id: the two differ.
    pub record_id: Option<String>,
    /// The conversation's id in the tool.
    pub conversation: String,
    /// Its parent's app id, when it was started from another.
    pub parent: Option<String>,
    /// The app's title for it.
    pub title: Option<String>,
    /// Archived in the app (kept as it is).
    pub archived: bool,
    /// Where it was found.
    pub side: MemberSide,
    /// Its history file, where it is now.
    pub transcript: Option<PathBuf>,
    /// Where its history file goes.
    pub transcript_to: Option<PathBuf>,
    /// Its own nested agents' histories.
    pub subagents: usize,
    /// Its bytes in all (history, nested agents, rewind).
    pub bytes: u64,
    /// Its working folder is gone (an archived worktree): its history is
    /// kept, nothing is recreated.
    pub folder_missing: bool,
}

/// Why something is put aside.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HoldWhy {
    /// The target's own, different version of the same conversation: kept,
    /// never joined to or overwritten by the moved one.
    DivergentBranch,
    /// The source app's record of a moved conversation, so one account
    /// owns it.
    RetiredRecord,
    /// The target's project notes, replaced by the conversation's (the
    /// user chose it).
    ReplacedNotes,
    /// A list the app keeps beside its records and makes again from them
    /// (it loads without one), which the move would leave out of date.
    AppHint,
}

/// One step of a plan. The engine journals, applies and checks each, and
/// can undo every one from its backups.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum MoveStep {
    /// Makes a folder (and nothing else) where moved files go.
    MakeDir {
        /// The folder.
        path: PathBuf,
    },
    /// Renames a file or folder to a place on the same disk, keeping its
    /// identity. `history` marks a conversation's history file, whose
    /// first bytes are checked again after the app runs (it may append).
    Rename {
        /// Where it is.
        from: PathBuf,
        /// Where it goes (must not exist).
        to: PathBuf,
        /// It is a history file the app appends to.
        history: bool,
    },
    /// Puts what is at `path` aside in the move's holding place.
    Hold {
        /// What is put aside.
        path: PathBuf,
        /// Why.
        why: HoldWhy,
    },
    /// Writes an app record: a new one, or one whose structured fields
    /// changed (every field the adapter doesn't know is kept as it was).
    WriteRecord {
        /// The record's file.
        path: PathBuf,
        /// Its whole new content.
        value: serde_json::Value,
    },
    /// Clones a file or folder to a new place (the copy is independent).
    Clone {
        /// The original.
        from: PathBuf,
        /// The new place (must not exist).
        to: PathBuf,
    },
    /// AJ-E2328: rewrites another of the app's own files, whole (a
    /// profile's worktree file: who owns each worktree, what its cleanup
    /// has seen), every field the adapter doesn't know kept as it was. The
    /// engine backs it up first like every touched path, so Undo restores
    /// it byte for byte; it is applied only while the file is exactly its
    /// backup.
    WriteAppFile {
        /// The file.
        path: PathBuf,
        /// Its whole new content.
        value: serde_json::Value,
    },
    /// AJ-E2329: adds one line of the tool's own bookkeeping to the end
    /// of a history an earlier step of the plan renamed to `path` (never a
    /// turn: the adapter's `appended` sorts `line` as bookkeeping). It is
    /// applied only while the file is the moved one with exactly the
    /// bytes it was backed up with, and Undo puts the original back from
    /// that backup, byte for byte.
    AppendLine {
        /// The history, where the move put it.
        path: PathBuf,
        /// The line, without its line end.
        line: String,
    },
}

impl MoveStep {
    /// Every path this step reads or writes.
    #[must_use]
    pub fn paths(&self) -> Vec<&Path> {
        match self {
            Self::MakeDir { path }
            | Self::Hold { path, .. }
            | Self::WriteRecord { path, .. }
            | Self::WriteAppFile { path, .. }
            | Self::AppendLine { path, .. } => vec![path],
            Self::Rename { from, to, .. } | Self::Clone { from, to } => vec![from, to],
        }
    }
}

/// A file or folder left where it is on purpose, and why: cleanup must
/// keep it while anything still names it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Retained {
    /// The path.
    pub path: PathBuf,
    /// The conversation that depends on it.
    pub conversation: String,
    /// Why, in words.
    pub why: String,
}

/// D-183: the part of an app's formats a move relies on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatPart {
    /// The app's session records.
    Records,
    /// Its worktree file.
    Worktrees,
    /// Its notes.
    Notes,
    /// Its file history.
    History,
}

impl FormatPart {
    /// The part as usage statistics name it.
    #[must_use]
    pub const fn wire(self) -> &'static str {
        match self {
            Self::Records => "records",
            Self::Worktrees => "worktrees",
            Self::Notes => "notes",
            Self::History => "history",
        }
    }
}

/// One thing in an app's formats a move doesn't know (D-179), with its
/// part (D-183).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormatDrift {
    /// Where it is.
    pub part: FormatPart,
    /// What doesn't fit, in words.
    pub words: String,
}

/// Whether the user can clear a refusal themselves (D-127). The switch
/// screen hides a move refused for a reason the user can't clear, and
/// shows it waiting, with the how, only for one they can.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RefusalKind {
    /// Something the user can finish, end, quit or sign in to (work
    /// running in a profile, a session open elsewhere, a full disk): the
    /// words say what, and that the move is there once it's done.
    UserCanClear,
    /// The setup can't move (the disks, the kinds of the two sides, one
    /// folder for both, records the adapter can't read exactly): Move is
    /// shown disabled with the words (D-178).
    Setup,
    /// D-179 / 1h: what a move relies on is in a format the adapter
    /// doesn't know (a newer app). Move is shown disabled with the words,
    /// and the person may "Move anyway" ([`MovePlan::anyway`]): a backup
    /// first, Undo restores it exactly. Never for an unreadable or damaged
    /// source (those are [`RefusalKind::Setup`]).
    Drift,
}

/// Why a plan can't be applied, and whether the user can clear it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Refusal {
    /// Whether the user can clear it.
    pub kind: RefusalKind,
    /// In words; for [`RefusalKind::UserCanClear`], what to do.
    pub words: String,
}

impl Refusal {
    /// A refusal the user can't clear.
    #[must_use]
    pub fn setup(words: impl Into<String>) -> Self {
        Self {
            kind: RefusalKind::Setup,
            words: words.into(),
        }
    }

    /// D-179: a format the adapter doesn't know (the person may move
    /// anyway).
    #[must_use]
    pub fn drift(words: impl Into<String>) -> Self {
        Self {
            kind: RefusalKind::Drift,
            words: words.into(),
        }
    }

    /// A refusal the user can clear, its words saying how.
    #[must_use]
    pub fn user_can_clear(words: impl Into<String>) -> Self {
        Self {
            kind: RefusalKind::UserCanClear,
            words: words.into(),
        }
    }

    /// Whether the user can clear it.
    #[must_use]
    pub fn clearable(&self) -> bool {
        self.kind == RefusalKind::UserCanClear
    }
}

/// A read-only plan: everything a move will do, worked out before
/// anything changes.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MovePlan {
    /// The conversation the user moves (its id in the tool).
    pub conversation: String,
    /// What the target opens after the move (its id in the tool).
    pub resume: String,
    /// Every conversation of the family, the moved one first.
    pub members: Vec<MoveMember>,
    /// The steps, in order.
    pub steps: Vec<MoveStep>,
    /// What stays where it is on purpose.
    pub retained: Vec<Retained>,
    /// The folders every step must stay inside (both sides' tool and app
    /// folders): the engine refuses a step outside them.
    pub roots: Vec<PathBuf>,
    /// What the user should know (a missing worktree, a kept branch, a
    /// notes conflict), in words.
    pub notes: Vec<String>,
    /// The project notes differ on the two sides (the user may choose).
    pub notes_conflict: Option<String>,
    /// Why it can't move, each with whether the user can clear it. A
    /// plan with any is never applied.
    pub refusals: Vec<Refusal>,
    /// D-128: what the move relies on that isn't shaped as the adapter
    /// knows it on the installed version, in words (each also refuses).
    /// The gate watch lists them with the tool's version.
    #[serde(default)]
    pub shape: Vec<String>,
    /// AJ-E2328: what the app keeps for the family outside its records and
    /// histories that moves with it (a worktree's ownership, side-session
    /// notes), for the preview's words.
    #[serde(default)]
    pub carried: Vec<Carried>,
    /// AJ-E2329: what belongs to the source account and stays with it,
    /// for the preview's words (empty when the two sides are one account).
    #[serde(default)]
    pub left: Vec<Left>,
}

/// AJ-E2329: something of the family's that belongs to the account it
/// was made under, so a move to another account leaves it there.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Left {
    /// Published pages the family watched for comments and answered by
    /// itself: they stay the source account's, and the move turns their
    /// automatic replies off in the moved histories, so the other account
    /// never tries to restart them.
    CommentReplies {
        /// How many pages.
        pages: usize,
        /// The tool's own name for one ("Artifact"), for the words.
        called: String,
    },
}

/// AJ-E2328: one thing outside the records and histories that a move
/// carries with the family.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Carried {
    /// A worktree the family works in: the target app owns it after the
    /// move (its files never move or change).
    Worktree {
        /// The worktree's folder name.
        name: String,
        /// The branch it is on (read from the worktree itself).
        branch: Option<String>,
    },
    /// AJ-E2329 R11: published pages AI Juggler had stopped answering
    /// comments for that answer again on the target, the account that
    /// published them.
    CommentReplies {
        /// How many pages.
        pages: usize,
        /// The tool's own name for one ("Artifact").
        called: String,
    },
    /// A conversation's side-session notes folder.
    Notes {
        /// The conversation's title, else its id.
        of: String,
        /// How many files it holds.
        files: usize,
    },
}

/// D-179 / 1h: the note a plan moved anyway carries (kept in its journal,
/// so the move's record says so).
pub const ANYWAY_NOTE: &str = "moved anyway, though the app keeps its conversations in a way AI Juggler doesn't know yet: a backup was taken first, and Undo puts everything back exactly";

impl MovePlan {
    /// D-179 / 1h ("Move anyway"): the plan with its format-drift
    /// refusals passed over, when they are its only ones, noted as such;
    /// unchanged when anything else refuses (an unreadable or damaged
    /// source, room for the backup, work running).
    #[must_use]
    pub fn anyway(mut self) -> Self {
        if !self.refusals.is_empty() && self.refusals.iter().all(|r| r.kind == RefusalKind::Drift) {
            self.refusals.clear();
            if !self.notes.iter().any(|n| n == ANYWAY_NOTE) {
                self.notes.push(ANYWAY_NOTE.to_owned());
            }
        }
        self
    }

    /// Whether this plan was moved anyway ([`MovePlan::anyway`]).
    #[must_use]
    pub fn moved_anyway(&self) -> bool {
        self.notes.iter().any(|n| n == ANYWAY_NOTE)
    }

    /// Whether the plan can be applied.
    #[must_use]
    pub fn can_move(&self) -> bool {
        self.refusals.is_empty() && !self.steps.is_empty()
    }

    /// The plan's shape, for the check after the apps quit: the family and
    /// every path a step touches. Two plans of one shape move the same
    /// things (record contents may differ: the app writes at quit).
    #[must_use]
    pub fn shape(&self) -> Vec<String> {
        let mut out: Vec<String> = self
            .members
            .iter()
            .map(|m| {
                format!(
                    "member {} {} {:?}",
                    m.record_id.as_deref().unwrap_or("-"),
                    m.conversation,
                    m.side
                )
            })
            .collect();
        for step in &self.steps {
            let kind = match step {
                MoveStep::MakeDir { .. } => "dir",
                MoveStep::Rename { .. } => "rename",
                MoveStep::Hold { .. } => "hold",
                MoveStep::WriteRecord { .. } => "write",
                MoveStep::Clone { .. } => "clone",
                MoveStep::WriteAppFile { .. } => "edit",
                MoveStep::AppendLine { .. } => "append",
            };
            let paths: Vec<String> = step
                .paths()
                .iter()
                .map(|p| p.display().to_string())
                .collect();
            out.push(format!("{kind} {}", paths.join(" -> ")));
        }
        out
    }
}

/// One check the adapter makes of its own records after a move.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MoveCheck {
    /// What was checked, in words.
    pub what: String,
    /// Whether it holds.
    pub pass: bool,
}

/// What a line the app appended to a moved history after it started is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Appended {
    /// The app's own bookkeeping (titles, modes, summaries).
    Bookkeeping,
    /// A notice the app wrote into the history only (a background command
    /// that stopped when the app quit): not a turn.
    SystemNotice,
    /// A turn: someone typed, or the model answered. A move itself never
    /// writes one.
    Turn,
    /// Not a line of a shape the adapter knows.
    Unknown,
}

/// AJ-E2318 (the review's B2): one running process as the move's
/// [`InPlaceMove::writers`] hook reads it, as the OS lists it. Nothing
/// else of the process (never its environment) is handed to an adapter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProcView<'a> {
    /// Its pid.
    pub pid: u32,
    /// Its parent's pid, when known.
    pub ppid: Option<u32>,
    /// Its executable, when the OS reports it.
    pub exe: Option<&'a Path>,
    /// Its arguments, the first being the program.
    pub args: &'a [String],
    /// When it started, epoch seconds.
    pub start_secs: Option<i64>,
}

/// What tells that a process writes a conversation the move touches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WriterEvidence {
    /// The tool's own per-session file names it (Claude Code's
    /// `<tool_dir>/sessions/<pid>.json`), its recorded start matching the
    /// live process's.
    SessionFile,
    /// It was started to resume the conversation (`--resume=<id>`).
    ResumeArg,
    /// It holds the tool's own writer lock of the conversation (Codex's
    /// `thread-writer-locks/<id>.lock`).
    HeldLock,
    /// It holds a file the move touches open for writing (a backup for
    /// writers no hook names).
    OpenFile,
}

/// A process that can write a conversation the move touches now, with
/// the evidence that says so.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Writer {
    /// Its pid.
    pub pid: u32,
    /// When it started, epoch seconds, as the OS lists it.
    pub start_secs: Option<i64>,
    /// The conversation it writes, when the evidence names one.
    pub conversation: Option<String>,
    /// How it is known.
    pub evidence: WriterEvidence,
}

/// AJ-E2328: a conversation whose app-side ownership of an outside
/// resource (its worktree) sits in another app profile than the one that
/// holds the conversation, or names another branch than the worktree is
/// on: the damage a move before 0.5.1 could leave. Found by
/// [`InPlaceMove::splits`], put right by [`InPlaceMove::repair`].
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Split {
    /// A stable key for it (the worktree's folder name and both profiles).
    pub key: String,
    /// The worktree's folder name.
    pub worktree: String,
    /// The app profile that owns it now (holds its lease).
    pub owner: PathBuf,
    /// The app profile that holds the conversation.
    pub holder: PathBuf,
    /// The conversation's id in the tool.
    pub conversation: String,
    /// The app's title for it, when it has one.
    pub title: Option<String>,
    /// The branch the worktree is on (read from the worktree), when known.
    pub branch: Option<String>,
    /// The branch the app has for it differs from that.
    pub branch_differs: bool,
    /// Other app profiles that clean up unused folders where the worktree
    /// is (said in the repair's words, left as they are).
    pub also_swept_by: Vec<PathBuf>,
    /// The worktree the conversation's record names now, when it is
    /// another one (one conversation, two worktrees: the app made a fresh
    /// one). The repair keeps both.
    #[serde(default)]
    pub other_worktree: Option<String>,
}

/// AJ-E2328: a worktree one app profile owns that another profile's
/// cleanup of unused folders has seen (and so may remove once it looks
/// unused there). Told, never changed.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Tidied {
    /// The worktree's folder name.
    pub worktree: String,
    /// The app profile that owns it.
    pub owner: PathBuf,
    /// The other profiles whose cleanup has seen it.
    pub by: Vec<PathBuf>,
}

/// AJ-E2329 R9: a move AI Juggler made, as its own record keeps it, for
/// the check of what an older move left behind.
#[derive(Clone, Debug, PartialEq)]
pub struct Moved {
    /// What was asked.
    pub request: MoveRequest,
    /// What it did.
    pub plan: MovePlan,
    /// Each moved history's old place and its bytes when it moved.
    pub at_move: Vec<(PathBuf, u64)>,
}

/// AJ-E2329 R9: a conversation an older move took to another account
/// whose history still watches pages it watched there, so the new
/// account tries to restart each and says it can't on every resume.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LeftWatching {
    /// A stable key for it.
    pub key: String,
    /// The conversation's id in the tool.
    pub conversation: String,
    /// The app's title for it, when it has one.
    pub title: Option<String>,
    /// Its history, where it is now.
    pub history: PathBuf,
    /// AJ-E2329 R11: the pages it still watches that aren't the holding
    /// account's (what its repair stops), by their id.
    pub stale: Vec<String>,
    /// How many.
    pub pages: usize,
    /// The tool's own name for one ("Artifact").
    pub called: String,
    /// The tool folder that holds it now.
    pub tool_dir: PathBuf,
    /// The app profile that holds it now, when it is an app's.
    pub host: Option<PathBuf>,
    /// The app profile it left, when it was an app's.
    pub left: Option<PathBuf>,
    /// Its watches are in a form the adapter doesn't know: nothing can
    /// be changed, and the words say so.
    pub unknown: bool,
}

/// A tool's in-place move ([`crate::ToolHandover::in_place_move`]).
pub trait InPlaceMove: Send + Sync {
    /// Plans a move of `request.conversation` and its whole family from
    /// `request.source` to `request.target`. Reads only. A plan the
    /// adapter can't make exactly carries its refusals.
    ///
    /// # Errors
    ///
    /// A side can't be read at all.
    fn plan(&self, request: &MoveRequest) -> Result<MovePlan, AdapterError>;

    /// AJ-E2329 R11: [`InPlaceMove::plan`] with AI Juggler's own record of
    /// its earlier committed moves and repairs (`earlier`, oldest first),
    /// so what follows the account that made it (a published page's
    /// comment replies) can follow it back. Default: `plan`.
    ///
    /// # Errors
    ///
    /// As [`InPlaceMove::plan`].
    fn plan_with(
        &self,
        request: &MoveRequest,
        earlier: &[Moved],
    ) -> Result<MovePlan, AdapterError> {
        let _ = earlier;
        self.plan(request)
    }

    /// The adapter's checks of its own records once `plan` was applied
    /// (before the apps start again): every member is where the plan put
    /// it, linked to the parent it should be, archived as it was, and no
    /// record still claims a moved conversation on the source.
    fn verify(&self, request: &MoveRequest, plan: &MovePlan) -> Vec<MoveCheck>;

    /// What one line the app appended to a moved history is.
    fn appended(&self, line: &[u8]) -> Appended;

    /// The link that opens `conversation` in the target's app, sent to
    /// that app's own process.
    fn resume_link(&self, conversation: &str) -> Option<String>;

    /// AJ-E2318 (the review's B2): the processes in `table` that can write
    /// any of `conversations` under the tool folder `tool_dir` now, each
    /// with its evidence. The move waits only on these and the apps' main
    /// processes; it asks for both accounts' folders, whatever the place.
    /// Reads only. Default: none known.
    fn writers(
        &self,
        tool_dir: &Path,
        conversations: &[String],
        table: &[ProcView<'_>],
    ) -> Vec<Writer> {
        let _ = (tool_dir, conversations, table);
        Vec::new()
    }

    /// AJ-E2328: the conversations among the app profiles `hosts` whose
    /// ownership is split ([`Split`]). Reads only. Default: none.
    ///
    /// # Errors
    ///
    /// A profile's files are in a format the adapter doesn't know (in
    /// words): nothing can be told then.
    fn splits(&self, hosts: &[PathBuf]) -> Result<Vec<Split>, String> {
        let _ = hosts;
        Ok(Vec::new())
    }

    /// AJ-E2328: the worktrees among the app profiles `hosts` that one
    /// owns and another's cleanup has seen ([`Tidied`]). Reads only.
    /// Default: none.
    ///
    /// # Errors
    ///
    /// As [`InPlaceMove::splits`].
    fn also_tidied(&self, hosts: &[PathBuf]) -> Result<Vec<Tidied>, String> {
        let _ = hosts;
        Ok(Vec::new())
    }

    /// D-179: what in app profile `host` doesn't have the shape a move
    /// (and the repair) rely on, read now on whatever version runs (empty:
    /// it fits), each with the part it's in (D-183); `None`: this tool's
    /// moves have no app-side formats. Reads only.
    fn formats_drift(&self, host: &std::path::Path) -> Option<Vec<FormatDrift>> {
        let _ = host;
        None
    }

    /// AJ-E2328: the plan that puts `split` right (its ownership moved to
    /// the profile holding the conversation, the branch the worktree is
    /// on recorded), made again from the disk now, with `version` the
    /// app's installed version. Never a step inside the worktree. A
    /// split that no longer holds, or that can't be put right exactly,
    /// is a plan with refusals. Reads only.
    fn repair(&self, split: &Split, version: Option<&str>) -> MovePlan {
        let _ = (split, version);
        MovePlan {
            refusals: vec![Refusal::setup("this tool has nothing to repair")],
            ..MovePlan::default()
        }
    }

    /// AJ-E2329 R9: the conversations `moves` (AI Juggler's committed
    /// moves, oldest first) took to another account whose histories still
    /// watch pages they watched when they moved ([`LeftWatching`]). Only
    /// each conversation's latest move counts. Reads only. Default: none.
    fn left_watching(&self, moves: &[Moved]) -> Vec<LeftWatching> {
        let _ = moves;
        Vec::new()
    }

    /// AJ-E2329 R10: the plan that stops `found`'s pages being watched
    /// (made again from the disk now): one line of the tool's own
    /// bookkeeping after the history's last byte, nothing else. A finding
    /// that no longer holds, or whose format the adapter doesn't know, is
    /// a plan with refusals. Reads only.
    fn stop_watching(&self, found: &LeftWatching) -> MovePlan {
        let _ = found;
        MovePlan {
            refusals: vec![Refusal::setup("this tool has nothing to stop")],
            ..MovePlan::default()
        }
    }
}

/// Whether `path` is inside one of `roots` (by its components, never by
/// following links).
#[must_use]
pub fn contained(path: &Path, roots: &[PathBuf]) -> bool {
    let plain = path
        .components()
        .all(|part| !matches!(part, std::path::Component::ParentDir));
    plain
        && roots
            .iter()
            .any(|root| path.starts_with(root) && path != root)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_outside_the_roots_or_climbing_out_is_not_contained() {
        let roots = vec![PathBuf::from("/a/profile")];
        assert!(contained(Path::new("/a/profile/projects/x.jsonl"), &roots));
        assert!(!contained(Path::new("/a/profile"), &roots));
        assert!(!contained(Path::new("/a/profile-two/x"), &roots));
        assert!(!contained(Path::new("/a/profile/../other/x"), &roots));
    }

    /// D-127: a refusal carries whether the user can clear it, on the
    /// wire too (the switch screen hides a move it can't clear).
    #[test]
    fn a_refusal_says_whether_the_user_can_clear_it() {
        let busy = Refusal::user_can_clear("2 sessions are working");
        let setup = Refusal::setup("another disk");
        assert!(busy.clearable());
        assert!(!setup.clearable());
        assert_eq!(
            serde_json::to_value(&busy).unwrap(),
            serde_json::json!({"kind": "user_can_clear", "words": "2 sessions are working"})
        );
        assert_eq!(
            serde_json::to_value(&setup).unwrap()["kind"],
            serde_json::json!("setup")
        );
        // A manifest of an applied move (no refusals) still reads.
        let plan: MovePlan = serde_json::from_value(serde_json::json!({
            "conversation": "c", "resume": "c", "members": [], "steps": [],
            "retained": [], "roots": [], "notes": [], "notes_conflict": null,
            "refusals": []
        }))
        .unwrap();
        assert!(plan.refusals.is_empty());
    }

    #[test]
    fn a_plans_shape_names_members_and_paths_not_contents() {
        let mut plan = MovePlan {
            members: vec![MoveMember {
                record_id: Some("local_a".into()),
                conversation: "c".into(),
                parent: None,
                title: None,
                archived: false,
                side: MemberSide::Source,
                transcript: None,
                transcript_to: None,
                subagents: 0,
                bytes: 0,
                folder_missing: false,
            }],
            steps: vec![MoveStep::WriteRecord {
                path: "/p/r.json".into(),
                value: serde_json::json!({"a": 1}),
            }],
            ..MovePlan::default()
        };
        let before = plan.shape();
        plan.steps[0] = MoveStep::WriteRecord {
            path: "/p/r.json".into(),
            value: serde_json::json!({"a": 2}),
        };
        assert_eq!(plan.shape(), before);
        assert!(plan.can_move());
        plan.refusals.push(Refusal::setup("no"));
        assert!(!plan.can_move());
    }
}

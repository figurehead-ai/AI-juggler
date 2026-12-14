//! AJ-E3013 (D-116, ADR-0020's D-116 addendum) and AJ-E3015 (D-198, its
//! CLI addendum): who a caller with no key is, as an App's adapter
//! attests it, for either App kind.
//!
//! A session AI Juggler didn't launch never holds a key. The app attests
//! such a caller instead, on every call: it takes the peer's pid from the
//! socket, its parent chain from the kernel's own records ([`ProcStep`]),
//! and asks each App's adapter, for that App's kind ([`AppKind`]), whether
//! that chain is one of the App's sessions, from the tool's own records
//! ([`AppPeer::attest`]). The adapter's answer is [`PeerVerdict::Attested`]
//! only when every check holds; anything less is
//! [`PeerVerdict::Unattested`], with the reason. Nothing the caller says
//! is part of it. A Desktop App and a CLI App differ only in what their
//! tool technically records, which their adapter knows.

use std::path::Path;

/// One process in a caller's chain, as the kernel lists it (never as the
/// caller says).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProcStep {
    /// Its pid.
    pub pid: u32,
    /// When it started, epoch seconds.
    pub start_secs: i64,
}

/// The two kinds of App (the maintainer's rule, 2026-12-06): a Desktop
/// app, and a CLI app (a wrapper around a terminal CLI). An App row's
/// `kind` is one of [`AppKind::word`]; what each kind can do is its tool's
/// adapter's to say ([`crate::ToolRuntime::app_peer`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AppKind {
    /// A desktop app (or one of its profiles).
    Desktop,
    /// A terminal CLI, however its sessions are opened.
    Cli,
}

impl AppKind {
    /// The kind an App row's `kind` names (`None`: neither).
    #[must_use]
    pub fn of_row(kind: &str) -> Option<Self> {
        [Self::Desktop, Self::Cli]
            .into_iter()
            .find(|one| one.word() == kind)
    }

    /// Its word in an App row.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Desktop => "desktop",
            Self::Cli => "cli",
        }
    }
}

/// Where an App keeps its files: the tool's config folder it runs with
/// (Claude Code's `CLAUDE_CONFIG_DIR`, Codex's `CODEX_HOME`) and, for a
/// desktop App, the app's own data folder (its `--user-data-dir`).
#[derive(Clone, Copy, Debug)]
pub struct AppPlace<'a> {
    /// The tool's config folder.
    pub config_dir: &'a Path,
    /// The app instance's own folder: a desktop App's; `None` for a CLI
    /// App, which has none.
    pub instance_dir: Option<&'a Path>,
}

/// The session an adapter found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttestedSession {
    /// The tool's own conversation id (Claude Code's `sessionId`).
    pub conversation: String,
    /// The app's own id for it (the Claude app's `local_<id>`); `None` for
    /// a CLI App's session, which no app records.
    pub host_session: Option<String>,
    /// The tool's process the caller descends from.
    pub tool_pid: u32,
    /// That process's start time, epoch seconds, as the kernel lists it.
    pub tool_start: i64,
    /// The session's working folder, as the app's own record names it
    /// (its project), when it does: there from the session's first call,
    /// before any conversation index has read its transcript (the aij-test
    /// proof, run 2).
    pub cwd: Option<std::path::PathBuf>,
    /// The session's title, as the app's own record names it, when it does.
    pub title: Option<String>,
}

/// An adapter's answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PeerVerdict {
    /// Every check held: the caller is this session.
    Attested(AttestedSession),
    /// Not this App's session, or not provably: why, in words. `stale`
    /// names a conversation whose record no longer matches its process
    /// (the app forgets what it kept for it).
    Unattested {
        /// Why.
        reason: String,
        /// A conversation found stale on the way.
        stale: Option<String>,
    },
}

impl PeerVerdict {
    /// Not attested, for `reason`.
    #[must_use]
    pub fn no(reason: impl Into<String>) -> Self {
        Self::Unattested {
            reason: reason.into(),
            stale: None,
        }
    }
}

/// The most steps up from the caller a tool's process may be: its MCP
/// server is its child; a hook runs under `sh`, so a grandchild.
pub const MAX_HOPS: usize = 2;

/// M1: what the app above a desktop App's tool must be, by its running
/// code only (never a path or a name).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HostCheck {
    /// What the App's own main process must meet.
    pub host: &'static str,
    /// What the one helper that may stand between it and the tool must
    /// meet.
    pub helper: &'static str,
}

/// An App's half of the attestation, for its kind (Claude: its session
/// registry, plus the app's own record for a desktop App; Codex: none
/// yet).
pub trait AppPeer: Send + Sync {
    /// Whether the caller whose chain is `chain` (the caller first, then
    /// its parent and grandparent, as the kernel lists them) is one of
    /// the sessions of the App at `place`. Reads only the tool's own
    /// records, never a secret, and never trusts anything the caller
    /// said.
    fn attest(&self, place: &AppPlace<'_>, chain: &[ProcStep]) -> PeerVerdict;

    /// Whether this App's sessions can be woken by a pool message (D-119):
    /// `false` when no session of it has an inbox AI Juggler's connector
    /// can reach (a Codex app thread).
    fn can_wake(&self) -> bool;

    /// M1: whether `exe` (a running process's real executable, no link on
    /// its path) is this App's own copy of the tool: where the App keeps
    /// it under its own folder. `false` (the default): nothing passes.
    fn tool_binary(&self, place: &AppPlace<'_>, exe: &Path) -> bool {
        let _ = (place, exe);
        false
    }

    /// M1: the code-signing requirement the tool's **running** program
    /// must meet (its identifier, Apple's anchor, its maker's team).
    /// `None` (the default): nothing passes.
    fn tool_requirement(&self) -> Option<&'static str> {
        None
    }

    /// M1: the app above the tool, for a desktop App: the requirements its
    /// own main process and the one helper that may stand between it and
    /// the tool must meet (bundle identifier, Apple's anchor, its maker's
    /// team). `None` (the default, and a CLI
    /// App's: no app runs its tool): the tool's own running code is the
    /// whole of the second witness (D-198).
    fn host(&self) -> Option<HostCheck> {
        None
    }

    /// H3: whether `session`, attested earlier, is still the one the
    /// tool's own records name for its process (its registry entry still
    /// there, for the same conversation, with the same start time).
    /// `false` (the default) drops what was kept for it at once.
    fn still_current(&self, place: &AppPlace<'_>, session: &AttestedSession) -> bool {
        let _ = (place, session);
        false
    }

    /// Whether this App's sessions can be attested at all (`false`: every
    /// keyless call from them is refused, and the window says why).
    fn attests(&self) -> bool {
        true
    }

    /// Why AI Juggler's connector isn't offered for this App yet, in the
    /// window's words; `None`: it is. An App whose sessions can't be told
    /// apart says so, and the window offers no Add for it.
    fn not_offered(&self) -> Option<String> {
        None
    }
}

/// Whether a recorded start time and the process's own are the same
/// process: both known, at most a second apart (one is rounded, the
/// other truncated). Unlike [`crate::live::same_start`], nothing recorded
/// is never a match: attestation takes nothing on trust.
#[must_use]
pub fn same_start_strict(recorded: Option<i64>, actual: i64) -> bool {
    recorded.is_some_and(|recorded| (recorded - actual).abs() <= 1)
}

#[cfg(test)]
mod tests {
    use super::{AppKind, same_start_strict};

    #[test]
    fn an_app_rows_kind_is_one_of_two() {
        for kind in [AppKind::Desktop, AppKind::Cli] {
            assert_eq!(AppKind::of_row(kind.word()), Some(kind));
        }
        assert_eq!(AppKind::of_row("terminal"), None);
    }

    #[test]
    fn nothing_recorded_is_never_the_same_process() {
        assert!(same_start_strict(Some(100), 100));
        assert!(same_start_strict(Some(101), 100));
        assert!(!same_start_strict(Some(102), 100));
        assert!(!same_start_strict(None, 100));
    }
}

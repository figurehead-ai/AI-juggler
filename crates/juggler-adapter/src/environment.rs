//! Environment scanning and config import for smart onboarding (spec §12,
//! ADR-0006).
//!
//! The onboarding wizard assumes the user knows nothing about how harness
//! config directories work: adapters scan the machine for existing
//! installations so the wizard can offer "import what you already have"
//! instead of a blank form.
//!
//! Guardrails (ADR-0003/0006): scanning is **metadata-only** — file
//! presence, sizes, and timestamps, never contents; importing is
//! **read-only toward the source** — a plain byte copy into a fresh managed
//! dir, with the source left untouched and unmarked.

use std::path::PathBuf;

use crate::model::HarnessId;

/// Login evidence for a discovered install, probed without reading
/// credential contents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LoginProbe {
    /// Credentials are present for this config dir.
    LoggedIn,
    /// No credentials found for this config dir.
    #[default]
    LoggedOut,
}

/// Sign-in state of a managed account (AJ-E308 Req.1 taxonomy), detected
/// without reading credential contents. Each adapter documents what its
/// probe looks at; the wire names live in the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginState {
    /// Credentials are present and structurally usable.
    SignedIn,
    /// A credentials file exists but is EMPTY — an OAuth abandoned
    /// halfway in this dir ("Sign-in didn't finish").
    Partial,
    /// Credentials exist with a PAST expiry claim (the documented
    /// field is parsed; token contents are never read or logged).
    Expired,
    /// An SSO session marker exists without completed credentials —
    /// finish in the browser/IdP window, then return.
    SsoPending,
    /// An API-key account (settings metadata NAMES a key — the value
    /// is never read; subscription rings never apply).
    ApiKey,
    /// No credentials found for this config dir.
    LoggedOut,
    /// The probe itself failed (unreadable dir) — NEVER renders as
    /// [`LoginState::LoggedOut`] (AJ-E308 Req.1).
    Unknown,
    /// 0.5.11: unknown because the Mac's Keychain, where the sign-in is
    /// kept, couldn't be asked (locked, no answer, kept off): the cause
    /// carried beside [`LoginState::Unknown`] so each reader says it
    /// (never a sign-out, as Unknown).
    KeychainCantTell,
}

impl LoginState {
    /// What a scan reports of it: signed in (a sign-in or a key), or not.
    #[must_use]
    pub fn probe(self) -> LoginProbe {
        match self {
            Self::SignedIn | Self::ApiKey => LoginProbe::LoggedIn,
            Self::Partial
            | Self::Expired
            | Self::SsoPending
            | Self::LoggedOut
            | Self::Unknown
            | Self::KeychainCantTell => LoginProbe::LoggedOut,
        }
    }

    /// What a scan of a sign-in folder reports of it: signed in only when
    /// the tool's own sign-in is there (a key or a half-done sign-in is
    /// not one); the account wire carries the full taxonomy (AJ-E308).
    #[must_use]
    pub fn sign_in_probe(self) -> LoginProbe {
        if self == Self::SignedIn {
            LoginProbe::LoggedIn
        } else {
            LoginProbe::LoggedOut
        }
    }
}

/// How a discovered install's location came to exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallOrigin {
    /// The harness's own default location (e.g. `~/.claude`).
    VendorDefault,
    /// Pointed at by the harness's env override (e.g. `$CLAUDE_CONFIG_DIR`)
    /// — typically another manager tool or a manual setup.
    EnvOverride,
    /// Matched a config-naming pattern in the user's home — created
    /// manually, by another tool, or by an AI assistant.
    HomePattern,
    /// Found under another manager tool's profile root (e.g. t3.codes'
    /// `ClaudeCodeProfiles/`) — managed elsewhere, imported read-only.
    ManagerTool,
    /// Pointed at by a shell rc assignment (`CLAUDE_CONFIG_DIR=` in
    /// `~/.zshrc`) — a forgotten manual setup (AJ-E302 S5).
    ShellAlias,
}

impl InstallOrigin {
    /// Wire name for the UI (`vendor-default` / `env-override` /
    /// `home-pattern` / `manager-tool`).
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::VendorDefault => "vendor-default",
            Self::EnvOverride => "env-override",
            Self::HomePattern => "home-pattern",
            Self::ManagerTool => "manager-tool",
            Self::ShellAlias => "shell-alias",
        }
    }
}

/// One existing harness installation found on this machine.
#[derive(Debug, Clone)]
pub struct DiscoveredInstall {
    /// Harness this install belongs to.
    pub harness: HarnessId,
    /// Config dir root (e.g. `~/.claude`).
    pub path: PathBuf,
    /// How the location came to exist.
    pub origin: InstallOrigin,
    /// Login evidence for this exact path (metadata-only probe).
    pub login: LoginProbe,
    /// Approximate bytes on disk (bounded walk; caches excluded).
    pub bytes: u64,
    /// Most recent mtime among top-level entries, unix seconds.
    pub last_used_secs: Option<u64>,
    /// True when the dir already carries the AI Juggler management marker
    /// (a previous import or managed setup).
    pub managed: bool,
    /// Human-facing hints the wizard shows verbatim.
    pub notes: Vec<String>,
}

/// Result of importing an existing config dir into a managed account dir.
#[derive(Debug, Clone)]
pub struct ImportOutcome {
    /// Files copied into the managed dir.
    pub files_copied: u64,
    /// Bytes copied into the managed dir.
    pub bytes_copied: u64,
    /// Relative paths skipped as rebuildable cache/noise, with reasons.
    pub skipped: Vec<String>,
    /// Login state of the **destination** after the copy.
    pub login: LoginProbe,
    /// When login did not carry over, the plain-language reason and what
    /// the user should do (e.g. macOS keychain path-locking).
    pub login_note: Option<String>,
    /// AJ-E307 Req.3: per-top-level-entry bytes, largest first — the
    /// Confirm-source breakdown (and the Summary's copy receipt).
    pub folders: Vec<(String, u64)>,
    /// True when this was the settings-only degraded import (Req.4).
    pub degraded: bool,
    /// AJ-E2006: links that point outside the folder, left out (the
    /// copy never reaches outside it), each with where it pointed.
    pub left_outside: Vec<String>,
    /// AJ-E2006: the copied files other than the sign-in files (which are
    /// meant to be there), for the app's redaction scan.
    pub to_scan: Vec<std::path::PathBuf>,
}

/// AJ-E307 Req.3: the pre-copy source inspection (metadata-only —
/// nothing read beyond metadata, nothing written).
#[derive(Debug, Clone, Default)]
pub struct SourceInspect {
    /// Total importable bytes (after the rebuildable-cache skips).
    pub total_bytes: u64,
    /// Importable file count (bounded walk; `truncated` flags the cap).
    pub file_count: u64,
    /// Per top-level entry (folder or file) importable bytes,
    /// largest first — the Confirm-source breakdown.
    pub folders: Vec<(String, u64)>,
    /// True when the walk stopped at the bounded-file cap.
    pub truncated: bool,
    /// The adapter's copy ceiling in bytes (the UI offers the
    /// degraded path from this, never a raw ceiling string).
    pub ceiling_bytes: u64,
    /// Config evidence — false renders the plain-language rejection.
    pub is_config: bool,
    /// Already managed by AI Juggler.
    pub already_managed: bool,
    /// The source's login state.
    pub login: LoginProbe,
    /// R16: the entries found in the source that the import keeps back
    /// (a sign-in file), each in the import outcome's words:
    /// `path (why)`. Never counted in `folders` or the totals.
    pub kept_back: Vec<String>,
}

/// The vendor's own web sign-in page for this harness, when one exists.
/// Opening it is the maximum login aid allowed: the user completes the
/// vendor's flow; AI Juggler never touches credentials.
pub type LoginUrl = &'static str;

// ---------------------------------------------------------------------------
// AJ-E302: the widened scan — per-probe health, shell-alias hints,
// manager hints (S1–S10, pass2/03 §3). Every probe is
// metadata-only: existence, counts, names — never credential
// contents, never keychain values (existence only).

/// One probe's health (AJ-E302 Req.4): the scan NEVER fails whole —
/// a denied or partial probe reports itself and the rest continue.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ScanHealth {
    /// The probe ran to completion.
    #[default]
    Ok,
    /// The probe ran but some sources were unreadable/skipped — the
    /// reason is surfaced verbatim.
    Partial(String),
    /// The probe could not run (permissions, locked DB) — setups it
    /// would have found will not appear.
    Denied(String),
}

impl ScanHealth {
    /// Wire name (`ok` / `partial` / `denied`).
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Partial(_) => "partial",
            Self::Denied(_) => "denied",
        }
    }

    /// The human reason, when not `Ok`.
    #[must_use]
    pub fn reason(&self) -> Option<&str> {
        match self {
            Self::Ok => None,
            Self::Partial(reason) | Self::Denied(reason) => Some(reason),
        }
    }
}

/// A path-valued env assignment found in a shell rc file (S5):
/// `CLAUDE_CONFIG_DIR=~/work-claude` at `~/.zshrc:42`, or in another
/// manager's settings (AJ-E1519). Parsing is
/// line-scoped to the two known variable names — never general shell
/// evaluation, never other variables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AliasHint {
    /// The variable name (`CLAUDE_CONFIG_DIR` / `CODEX_HOME`).
    pub variable: String,
    /// The assigned path (value only — a path, never other data).
    pub path: PathBuf,
    /// Source file (display path).
    pub source_file: String,
    /// 1-based line number.
    pub line: u32,
    /// False when the assigned dir doesn't exist (the dangling case
    /// — shown as a hint, never an import candidate).
    pub target_exists: bool,
    /// The tool whose settings set it (`Claude Squad`'s profile, `Vibe
    /// Kanban`'s executor profile, AJ-E1519); `None` for the shell.
    pub set_by: Option<String>,
}

/// Another manager tool's presence (S3/S4): metadata only —
/// existence, row counts, provider NAMES. Never tokens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManagerHint {
    /// Manager id (`t3` / `cc-switch`).
    pub manager: String,
    /// Present on this machine.
    pub present: bool,
    /// Metadata-only detail (e.g. "3 providers: work, personal").
    pub detail: String,
    /// The probe's health.
    pub health: ScanHealth,
}

#[cfg(test)]
mod tests {
    use super::{LoginProbe, LoginState};

    #[test]
    fn a_scan_counts_a_sign_in_or_a_key_as_signed_in() {
        for state in [LoginState::SignedIn, LoginState::ApiKey] {
            assert_eq!(state.probe(), LoginProbe::LoggedIn, "{state:?}");
        }
        for state in [
            LoginState::Partial,
            LoginState::Expired,
            LoginState::SsoPending,
            LoginState::LoggedOut,
            LoginState::Unknown,
            LoginState::KeychainCantTell,
        ] {
            assert_eq!(state.probe(), LoginProbe::LoggedOut, "{state:?}");
        }
    }
}

//! The `HarnessAdapter` contract — the only place harness specifics are allowed
//! to live (ADR-0002).
//!
//! This crate defines the [`HarnessAdapter`] trait, capability flags,
//! discovery reports, launch specs, and session-watching interfaces that every
//! harness integration (Claude Code, Codex, `ZCode`, future community
//! adapters) implements. It is semver-protected public API: external adapters
//! build against it, so breaking changes are guarded by `cargo-semver-checks`
//! in CI. Requirements: `docs/SPEC.md` §4.
//!
//! Must not know: any one tool's files, names or formats (those are
//! juggler-adapters'), Tauri or the window.

#![cfg_attr(
    test,
    allow(clippy::pedantic, clippy::unwrap_used, clippy::expect_used)
)]

pub mod adapter;
pub mod agent_bridge;
pub mod automation;
pub mod capabilities;
pub mod compat;
pub mod connector;
pub mod conversation;
pub mod desktop_app;
pub mod discovery;
pub mod endpoint;
pub mod environment;
pub mod error;
pub mod excerpts;
pub mod folder_trust;
pub mod handover;
pub mod identity;
pub mod inventory;
pub mod jsonc;
pub mod launch;
pub mod live;
pub mod memory;
pub mod moving;
pub mod observes;
pub mod peer;
pub mod plan_usage;
pub mod readiness;
pub mod registry;
pub mod reports;
pub mod runtime;
pub mod screen_text;
pub mod shell_line;
pub mod shipped;
pub mod siblings;
pub mod sign_in_page;
pub mod spec;
pub mod stored_turns;
pub mod subagents;
pub mod switching;
pub mod system_tools;
pub mod transcript_read;
pub mod user_path;
pub mod watcher;

/// Re-exported so adapter authors need only depend on this crate for types
/// (they still come from `juggler-core`, the single source of truth).
pub use juggler_core::model;

pub use adapter::{
    HarnessAdapter, LimitsCapture, SharedAdapter, ToolConfig, ToolDiscovery, ToolHandover,
    ToolIdentity, ToolInventory, ToolLaunch, ToolLive, ToolQuota, ToolRuntime, ToolSignIn,
    ToolTranscripts,
};
pub use agent_bridge::{BridgeFile, BridgeInjection, BridgeLaunch, BridgeOff, HomeEntry};
pub use capabilities::Capabilities;
pub use discovery::{DiscoveryReport, InstallStatus, VerificationStatus};
pub use environment::{
    DiscoveredInstall, ImportOutcome, InstallOrigin, LoginProbe, LoginState, LoginUrl,
};
pub use error::AdapterError;
pub use identity::{IdentityProbe, SignInNames, SignInWriter};
/// AJ-E1605: where an installed app is, for a tool whose engine ships
/// inside its app.
pub use juggler_platform::apps;
/// The OS seam for files only this user can read, for adapters that write
/// a tool's own records (ADR-0028).
pub use juggler_platform::private_fs;
/// AJ-E3013 (L5): files under a folder, opened without following a link.
pub use juggler_platform::safe_fs;
/// AJ-E3306: the home folder, the one way (`$HOME` when set), for the
/// adapters, which reach the OS seam through this crate.
pub use juggler_platform::user::home;
pub use juggler_platform::{file_trust, keychain, process, transfer};
pub use launch::{DesktopLaunch, EnvMap, LaunchMode, LaunchSpec};
pub use observes::{Observes, ToolObserves};
pub use registry::AdapterRegistry;
pub use runtime::{
    DrivenLaunch, DrivenRuntime, DrivenSession, DrivenSpec, Maturity, Release, ReleaseOutcome,
    Runtime, RuntimeEvent, TerminalView, Transport,
};
pub use sign_in_page::{PageRule, SignInPage, SignInStamp};
pub use spec::{
    FloorFamilies, ReleaseFeed, SetupGroup, SignInWords, ToolFlags, ToolKind, ToolSpec, ToolTerms,
    VersionProbe,
};
pub use subagents::{
    Asked, LinesChanged, Subagent, SubagentCommand, SubagentConversations, SubagentDetails,
    SubagentReader, SubagentScope, SubagentStatus, SubagentSupport, SubagentText, SubagentTokens,
    TextFilter, TokensCounted, ToolCounts,
};
pub use watcher::{SessionEvent, SessionWatcher};

/// AJ-E2016: the adapter contract in one import, for an adapter's own
/// file: [`HarnessAdapter`] and every capability trait it's made of.
pub mod prelude {
    pub use crate::adapter::{
        HarnessAdapter, ToolConfig, ToolDiscovery, ToolHandover, ToolIdentity, ToolInventory,
        ToolLaunch, ToolLive, ToolQuota, ToolRuntime, ToolSignIn, ToolTranscripts,
    };
}

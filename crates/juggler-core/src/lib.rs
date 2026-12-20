//! Domain model, storage, and usage accounting for AI Juggler.
//!
//! This crate is the pure heart of the system: entities ([`Account`],
//! [`Profile`], [`SessionRecord`], usage snapshots and windows), the `SQLite`
//! persistence layer, and crash-safe filesystem helpers. It knows nothing
//! about specific harnesses, the app shell, or the UI, and must stay fully
//! unit-testable (architecture rules in `docs/plan/QUALITY.md` §4;
//! requirements in `docs/SPEC.md` §3, §6).
//!
//! Must not know: processes, the network, Tauri, any tool or the operating
//! system: it is the model and its storage.

#![cfg_attr(
    test,
    allow(clippy::pedantic, clippy::unwrap_used, clippy::expect_used)
)]

pub mod agent_access;
pub mod alerts;
pub mod backup_archive;
pub mod budget;
pub mod clock;
pub mod cost_ledger;
pub mod error;
pub mod fs;
pub mod funnel_events;
pub mod injected;
pub mod lab;
pub mod messaging;
pub mod model;
pub mod naming;
pub mod pools;
pub mod quality;
pub mod quota;
pub mod quota_forecast;
pub mod quota_runway;
pub mod ranking;
pub mod recommendation;
pub mod redacted;
pub mod renewal;
pub mod storage;
pub mod tasks;
pub mod time;
pub mod words;

pub use error::CoreError;
pub use model::{
    Account, AccountId, Confidence, HarnessId, MachineId, PlanTier, Profile, ProfileId,
    QuotaWindow, SessionId, SessionRecord, SessionStatus, SettingsOverlay, Timestamp, TokenCounts,
    TranscriptRef, UsageSnapshot,
};

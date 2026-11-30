//! The company at one moment (AJ-E3505, ADR-0026 §5): what the Floor
//! draws and what the main window's Floor list shows, from one build, so
//! the two never disagree. Only what the backend knows; every state comes
//! from [`crate::state`], the rail's own rules.
//!
//! The backend (`juggler-app`'s `features/floor`) builds it; the render
//! thread and the UI read it. Nothing here reads a file or a clock.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::state::FloorState;

/// How an App is used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub enum FloorAppKind {
    /// A command-line tool on a folder.
    Cli,
    /// A desktop app, or one of its profiles.
    Desktop,
}

/// One session at a desk.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct FloorSession {
    /// The rail's key: `s:<id>` for AI Juggler's own, `c:<account>/<id>`
    /// for another app's. A click opens it.
    pub key: String,
    /// Its title, as the rail says it.
    pub title: String,
    /// How the Floor draws it.
    pub state: FloorState,
    /// Its state in words ("Probably stuck").
    pub word: String,
    /// Subagents running.
    pub subagents: u32,
    /// Its project's name, when it has one.
    pub project: Option<String>,
    /// Its open tasks.
    pub tasks: u32,
    /// Its processes' CPU, percent of one core (the fire goes on the
    /// busiest desk).
    pub cpu_pct: f32,
    /// When it started (epoch ms): desks go in this order.
    #[ts(type = "number")]
    pub started_ms: i64,
    /// Its last activity (epoch ms).
    #[ts(type = "number")]
    pub last_ms: i64,
    /// AJ-E3517: open now in an app its adapter can bring forward to it
    /// (Go to it): that app's name on screen ("Claude app", "Terminal");
    /// the hover card's second button.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub go_to: Option<String>,
    /// AJ-E3616 (D-117): its attention level, 0–3, from the one rule (the
    /// backend's `attention_level()`, the window's `attentionLevel()`),
    /// worked out by the feed: the Floor's flags and counts and the list's
    /// marks read it and never work it out again. 0 for a session parked
    /// until its reset, as the rail has it.
    #[serde(default)]
    pub level: u8,
    /// Its state is worked out, not reported ("Probably stuck"): the
    /// list's mark is a ring, as the rail's.
    #[serde(default)]
    pub probably: bool,
}

/// One App's area.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct FloorApp {
    /// The App's id (D-62).
    pub id: String,
    /// Its name ("Claude Code · Work Max").
    pub name: String,
    /// Its tool, for its mark (drawn by the UI; never branched on).
    pub tool: String,
    /// A desktop App's host app (the registry's id), for its own icon.
    pub host_app: Option<String>,
    /// The print of its floor logo kept now (AJ-E3508), when one is.
    pub logo: Option<String>,
    /// How it's used.
    pub kind: FloorAppKind,
    /// Its tool's style family, by word.
    pub family: String,
    /// Its colour slot (`MARK_COLOURS`).
    pub colour_slot: u8,
    /// Its Account, when it has one.
    pub account_id: Option<String>,
    /// Its Account's initials, for the floor logo.
    pub initials: String,
    /// Open: running now, or with a live session.
    pub open: bool,
    /// Its last activity (epoch ms), for "unused".
    #[ts(type = "number | null")]
    pub last_active_ms: Option<i64>,
    /// Its processes' CPU, in percent of one core.
    pub cpu_pct: f32,
    /// Since when it has been over the overload threshold (epoch ms).
    #[ts(type = "number | null")]
    pub hot_since_ms: Option<i64>,
    /// Its sessions, live ones first, then by start.
    pub sessions: Vec<FloorSession>,
}

/// One Account's usage.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct FloorAccount {
    /// Its id.
    pub id: String,
    /// Its name.
    pub label: String,
    /// What's left of its tightest limit, 0–100, when known.
    pub left_pct: Option<f32>,
    /// When that limit resets (epoch ms), when known.
    #[ts(type = "number | null")]
    pub resets_ms: Option<i64>,
    /// Its last use (epoch ms).
    #[ts(type = "number | null")]
    pub last_used_ms: Option<i64>,
    /// Out: at a limit now.
    pub out: bool,
    /// When that limit resets, in the user's own words and clock ("9:31
    /// PM", "8:00 AM tomorrow"), for the Floor's "OUT · RESETS …"; the
    /// app's rule and formatter (`juggler-platform::clock`).
    #[serde(default)]
    #[ts(optional)]
    pub resets_words: Option<String>,
    /// AJ-E3616 (D-117): its room's attention level, 0–3, from the one
    /// rule (`quota`: the room left and the live sessions on it), worked
    /// out by the feed: low or out with nothing running on it is a note
    /// (1), at 10 % or less under live work 2, out under live work 3.
    #[serde(default)]
    pub level: u8,
}

/// One pool and the sessions in it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct FloorPool {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Sealed: its sessions are in no other pool.
    pub sealed: bool,
    /// Its sessions, by the rail's key.
    pub sessions: Vec<String>,
}

/// This Mac's health.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct FloorMachine {
    /// Its load, 0–1 (the rack's lights).
    pub load: f32,
    /// Since when its overload alert has been on (epoch ms).
    #[ts(type = "number | null")]
    pub alert_since_ms: Option<i64>,
    /// The alert in words ("CPU 96% for 6 minutes").
    pub alert: Option<String>,
    /// Its room in the app's own words ("Plenty of room", "Tight on
    /// memory"), as the header says it (AJ-E3514 F2: the rack said
    /// nothing a person could read).
    #[serde(default)]
    pub room: Option<String>,
    /// The alert's kind (`memory_pressure`, `swap`, `cpu`, `thermal`,
    /// `disk`, `heavy`): the Floor's Mac chip says it in a few words.
    #[serde(default)]
    pub alert_kind: Option<String>,
    /// The alert is critical (macOS's critical memory pressure or heat, a
    /// disk out of room): the chip is red, not amber.
    #[serde(default)]
    pub alert_critical: bool,
}

/// The company at one moment.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct FloorSnapshot {
    /// When it was built (epoch ms).
    #[ts(type = "number")]
    pub at_ms: i64,
    /// Every App the Floor shows, in no particular order (the office
    /// model orders them).
    pub apps: Vec<FloorApp>,
    /// Every Account.
    pub accounts: Vec<FloorAccount>,
    /// Every pool.
    pub pools: Vec<FloorPool>,
    /// This Mac.
    pub machine: FloorMachine,
    /// Unread notifications, for the lobby's board.
    pub notices: u32,
    /// Needs you: the backend's one count, the same number as Home, the
    /// bell and the app badge (AJ-E2502). The Floor says it beside the
    /// sessions waiting on its floor, so the two never disagree.
    #[serde(default)]
    pub needs: u32,
}

impl FloorSnapshot {
    /// Sessions waiting on the user (a question, a permission, stuck, out),
    /// for N (the next one) and the list's count.
    #[must_use]
    pub fn waiting(&self) -> Vec<&FloorSession> {
        self.apps
            .iter()
            .flat_map(|app| &app.sessions)
            .filter(|s| {
                matches!(
                    s.state,
                    FloorState::Asks | FloorState::Stuck | FloorState::Ready | FloorState::Limit
                )
            })
            .collect()
    }
}

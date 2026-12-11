//! D-25: the OS access this platform needs, one entry per thing it makes
//! possible — for the first-run step and for asking in context later.
//!
//! - **Reading never prompts.** [`os_access_list_impl`] only checks, so the
//!   UI can poll it while the step is open and flip an entry the moment the
//!   user says yes in the system dialog.
//! - **Allow does the asking**, through the gate (AJ-E1547): our sheet
//!   first for a prompt not primed yet. [`os_access_request_impl`] raises the
//!   system's own prompts (on macOS: the Accessibility prompt that adds AI
//!   Juggler to the list, the Automation prompt for System Events, the
//!   Screen Recording prompt). When the user said no before, the system
//!   won't ask again, so the entry offers its settings pane instead.
//! - **Per platform.** macOS lists window focus (Accessibility + Automation:
//!   focus drives System Events) and the live preview (Screen Recording).
//!   Local Network is asked for by Fleet when it's turned on, not here.
//!   Other platforms list nothing yet, and the step is skipped.
//! - **Screen Recording needs a reopen.** macOS answers the Screen
//!   Recording check once per process: allowed in System Settings, it
//!   still reads "not allowed" until AI Juggler reopens (the 0.0.12
//!   report). Once asked and still not allowed, the entry offers
//!   `reopen`: [`crate::app_relaunch`] relaunches the app (asking first
//!   when sessions are live). It never says "allowed" before the OS does.

// Tauri command signatures take State/values by value (as in commands.rs).
#![allow(clippy::needless_pass_by_value)]

use std::sync::Arc;

use crate::error::{AppError, AppResult};
use crate::state::AppState;

/// One thing the OS must allow.
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct OsAccessInfo {
    /// Stable id: `focus` | `preview`.
    pub id: String,
    /// What it makes possible, as the user would say it.
    pub title: String,
    /// One line of why, and what it never does.
    pub why: String,
    /// The name the OS gives it (shown so the system dialog makes sense).
    pub system_name: String,
    /// `allowed` | `not_allowed` (asked, said no or not yet on) |
    /// `not_asked`.
    pub status: String,
    /// The next action: `prompt` (Allow raises the system dialog) |
    /// `settings` (only the settings pane can change it now) | `reopen`
    /// (allowed in the settings pane, macOS shows it only after AI
    /// Juggler reopens; the pane stays offered too) | `none`.
    pub action: String,
    /// A note for after the grant (e.g. "reopen AI Juggler"), when any.
    pub note: Option<String>,
}

const ASKED_PREFIX: &str = "os_access_asked:";
const AUTOMATION_KEY: &str = "os_access_automation";

#[cfg(target_os = "macos")]
fn asked(state: &Arc<AppState>, id: &str) -> bool {
    state
        .storage
        .lock()
        .ok()
        .and_then(|storage| {
            storage
                .app_settings()
                .get(&format!("{ASKED_PREFIX}{id}"))
                .ok()
                .flatten()
        })
        .is_some_and(|raw| raw == "1")
}

fn set_setting(state: &Arc<AppState>, key: &str, value: &str) -> AppResult<()> {
    crate::commands::lock_storage_arc(state)?
        .app_settings()
        .set(key, value)?;
    Ok(())
}

/// The status and next action of an entry, from what the OS reports
/// (`granted`) and whether AI Juggler has asked before.
#[must_use]
pub fn status_of(granted: bool, asked_before: bool) -> (&'static str, &'static str) {
    match (granted, asked_before) {
        (true, _) => ("allowed", "none"),
        (false, false) => ("not_asked", "prompt"),
        (false, true) => ("not_allowed", "settings"),
    }
}

/// The live preview's entry (Screen Recording), from what the OS reports
/// and whether AI Juggler asked. macOS's only prompt for it sends the user
/// to System Settings, and the answer it gives this process doesn't
/// change until AI Juggler reopens: so once asked, a "no" may be a stale
/// "yes", and the entry offers the reopen — in words that don't claim it.
#[must_use]
pub fn preview_state(
    granted: bool,
    asked_before: bool,
) -> (&'static str, &'static str, Option<&'static str>) {
    match status_of(granted, asked_before) {
        ("allowed", action) => ("allowed", action, None),
        ("not_allowed", _) => ("not_allowed", "reopen", Some(REOPEN_NOTE)),
        (status, action) => (
            status,
            action,
            Some("macOS may ask you to reopen AI Juggler after you allow it."),
        ),
    }
}

/// The preview entry's words once the user may have allowed it.
pub const REOPEN_NOTE: &str =
    "Allowed it in System Settings? macOS needs AI Juggler to reopen to see it.";

/// Reads an osascript probe of System Events: `Some(true)` = allowed (the
/// script ran), `Some(false)` = refused (error -1743), `None` = unknown.
#[must_use]
pub fn automation_from_probe(ok: bool, stderr: &str) -> Option<bool> {
    if ok {
        Some(true)
    } else if stderr.contains("-1743") || stderr.to_lowercase().contains("not authorized") {
        Some(false)
    } else {
        None
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use super::{AppState, Arc, OsAccessInfo};
    use juggler_platform::os_prompt::{self, Status};

    /// AJ-E1547: read through the gate's seam, never asking.
    pub(super) fn accessibility_trusted() -> bool {
        os_prompt::accessibility_status() == Status::Allowed
    }

    pub(super) fn screen_recording_allowed() -> bool {
        os_prompt::screen_recording_status() == Status::Allowed
    }

    pub(super) fn settings_url(id: &str) -> &'static str {
        match id {
            "preview" => {
                "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture"
            }
            _ => "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility",
        }
    }

    pub(super) fn entries(state: &Arc<AppState>) -> Vec<OsAccessInfo> {
        // 0.5.1 F23: the same reads as setup's two cards (one answer).
        let focus_granted =
            accessibility_trusted() && super::system_events_status(state) == Some(Status::Allowed);
        let (status, action) = super::status_of(focus_granted, super::asked(state, "focus"));
        let (preview_status, preview_action, preview_note) =
            super::preview_state(screen_recording_allowed(), super::asked(state, "preview"));
        let mut entries = vec![
            OsAccessInfo {
                id: "focus".to_owned(),
                title: "Jump to a session's own window".to_owned(),
                why: "Brings the right terminal window to the front when you open a session."
                    .to_owned(),
                system_name: "Accessibility and Automation".to_owned(),
                status: status.to_owned(),
                action: action.to_owned(),
                note: None,
            },
            OsAccessInfo {
                id: "preview".to_owned(),
                title: "See a live preview of each session".to_owned(),
                why: "Shows a session's window inside AI Juggler, on this Mac only; nothing is recorded or sent."
                    .to_owned(),
                system_name: "Screen Recording".to_owned(),
                status: preview_status.to_owned(),
                action: preview_action.to_owned(),
                note: preview_note.map(str::to_owned),
            },
        ];
        // Screen Recording only once a tool can show a live preview: never
        // ask for a permission nothing can use (the docs fact-check).
        if !super::preview_supported(state) {
            entries.retain(|entry| entry.id != "preview");
        }
        entries
    }
}

/// Whether any registered tool can show a session's live preview (its
/// adapter declares a desktop app). None does today.
#[must_use]
pub fn preview_supported(state: &Arc<AppState>) -> bool {
    state.registry.ids().iter().any(|id| {
        state.registry.get(id).is_some_and(|adapter| {
            adapter
                .capabilities()
                .contains(juggler_adapter::Capabilities::DESKTOP_APP)
        })
    })
}

#[cfg(not(target_os = "macos"))]
mod platform {
    use super::{AppState, Arc, OsAccessInfo};

    pub(super) fn entries(_state: &Arc<AppState>) -> Vec<OsAccessInfo> {
        Vec::new()
    }
}

/// What AI Juggler's own System Events ask found (`None`: never asked).
#[must_use]
pub fn stored_automation(state: &Arc<AppState>) -> Option<bool> {
    state
        .storage
        .lock()
        .ok()
        .and_then(|storage| storage.app_settings().get(AUTOMATION_KEY).ok().flatten())
        .map(|raw| raw == "1")
}

/// Whether AI Juggler may ask System Events about an app's windows: the
/// one read behind setup's "Find a session's window" card, Settings ›
/// Desktop apps' exact window and Go to it (0.5.1 F23: setup said
/// "Allowed" from the system while Settings said "Set up…" from AI
/// Juggler's own record, empty when the grant came from elsewhere). What
/// the system says now comes first (a never-asking Apple event); AI
/// Juggler's own record of its ask only when the system can't say (System
/// Events not running). `None`: neither knows.
#[must_use]
pub fn system_events_status(state: &Arc<AppState>) -> Option<juggler_platform::os_prompt::Status> {
    let live = juggler_platform::os_prompt::automation_status(
        crate::os_prompts::registry::SYSTEM_EVENTS_BUNDLE,
    );
    system_events_from(live, stored_automation(state))
}

/// [`system_events_status`] from the system's answer and AI Juggler's
/// record (pure).
#[must_use]
pub fn system_events_from(
    live: Option<juggler_platform::os_prompt::Status>,
    stored: Option<bool>,
) -> Option<juggler_platform::os_prompt::Status> {
    use juggler_platform::os_prompt::Status;
    live.or_else(|| {
        stored.map(|allowed| {
            if allowed {
                Status::Allowed
            } else {
                Status::NotAllowed
            }
        })
    })
}

/// Keeps what the System Events ask found.
///
/// # Errors
///
/// A poisoned lock or a storage error.
pub fn store_automation(state: &Arc<AppState>, allowed: bool) -> AppResult<()> {
    set_setting(state, AUTOMATION_KEY, if allowed { "1" } else { "0" })
}

/// AJ-E2102: whether Go to it may reach exact windows: the user turned on
/// window focus in Settings (Accessibility granted, and System Events
/// allowed through AI Juggler's own ask). Never prompts: a click never
/// raises a permission dialog.
#[must_use]
pub fn exact_windows_allowed(state: &Arc<AppState>) -> bool {
    #[cfg(target_os = "macos")]
    {
        platform::accessibility_trusted()
            && system_events_status(state) == Some(juggler_platform::os_prompt::Status::Allowed)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = state;
        false
    }
}

/// AJ-E2102: the setting that lets Go to it select a terminal's tab
/// (`AppleScript` to that terminal, which macOS asks about once per
/// terminal). Off until the user turns it on in Settings.
pub const TERMINAL_TABS_KEY: &str = "go_to_terminal_tabs";

/// Whether the user turned terminal tabs on.
#[must_use]
pub fn terminal_tabs_allowed(state: &Arc<AppState>) -> bool {
    state
        .storage
        .lock()
        .ok()
        .and_then(|storage| storage.app_settings().get(TERMINAL_TABS_KEY).ok().flatten())
        .is_some_and(|raw| raw == "1")
}

/// Core: what this OS needs, as it stands. Never prompts.
#[must_use]
pub fn os_access_list_impl(state: &Arc<AppState>) -> Vec<OsAccessInfo> {
    platform::entries(state)
}

/// Core: Allow — raises the system's prompts for one entry, records that
/// AI Juggler asked, and returns the list as it now stands.
///
/// # Errors
///
/// [`AppError::Validation`] for an id this platform doesn't list.
pub fn os_access_request_impl(state: &Arc<AppState>, id: &str) -> AppResult<Vec<OsAccessInfo>> {
    if !os_access_list_impl(state)
        .iter()
        .any(|entry| entry.id == id)
    {
        return Err(AppError::Validation {
            subject: "OS access",
            message: format!("{id:?} isn't needed on this computer"),
        });
    }
    // AJ-E1547: each system prompt through the gate, our sheet first for
    // one not primed yet; Not now asks nothing and marks nothing.
    let prompts = match id {
        "focus" => [
            crate::os_prompts::registry::ACCESSIBILITY,
            crate::os_prompts::registry::SYSTEM_EVENTS,
        ]
        .as_slice(),
        "preview" => [crate::os_prompts::registry::SCREEN_RECORDING].as_slice(),
        _ => [].as_slice(),
    };
    let mut called = false;
    for prompt in prompts {
        if let Some(entry) = crate::os_prompts::registry::entry(prompt.id) {
            let outcome =
                crate::os_prompts::prime_call(state, entry, juggler_platform::os_prompt::user())?;
            if outcome.result != "called" {
                break;
            }
            called = true;
        }
    }
    if called {
        set_setting(state, &format!("{ASKED_PREFIX}{id}"), "1")?;
    }
    Ok(os_access_list_impl(state))
}

/// What this OS needs (the first-run step polls this).
#[tauri::command]
///
/// # Errors
///
/// The work could not finish off the main thread.
pub async fn os_access_list(
    state: tauri::State<'_, Arc<AppState>>,
) -> AppResult<Vec<OsAccessInfo>> {
    crate::ipc::blocking(state.inner(), "os access list", move |state| {
        Ok(os_access_list_impl(state))
    })
    .await
}

/// Allow: raises the system prompts for one entry. Runs off the UI
/// thread: the Automation prompt blocks until it's answered.
///
/// # Errors
///
/// See [`os_access_request_impl`].
#[tauri::command]
pub async fn os_access_request(
    state: tauri::State<'_, Arc<AppState>>,
    id: String,
) -> AppResult<Vec<OsAccessInfo>> {
    let state = Arc::clone(state.inner());
    tauri::async_runtime::spawn_blocking(move || os_access_request_impl(&state, &id))
        .await
        .map_err(|error| AppError::Io {
            context: "ask for OS access",
            message: error.to_string(),
        })?
}

/// Opens the settings pane for one entry (the fixed link for that id —
/// never a caller-supplied URL).
///
/// # Errors
///
/// Returns the typed [`AppError`] when the pane cannot open, or for an id
/// this platform doesn't list.
#[tauri::command]
pub async fn os_access_open_settings(
    state: tauri::State<'_, Arc<AppState>>,
    id: String,
) -> AppResult<()> {
    crate::ipc::blocking(state.inner(), "os access open settings", move |state| {
        if !os_access_list_impl(state)
            .iter()
            .any(|entry| entry.id == id)
        {
            return Err(AppError::Validation {
                subject: "OS access",
                message: format!("{id:?} isn't needed on this computer"),
            });
        }
        #[cfg(target_os = "macos")]
        {
            // F67: through the launcher (none of our environment).
            juggler_adapter::apps::open(juggler_adapter::apps::Opening::Link(
                platform::settings_url(&id),
            ))
            .map_err(|e| AppError::Io {
                context: "open the system settings",
                message: e.to_string(),
            })?;
        }
        Ok(())
    })
    .await
}

/// A system settings page outside the permissions above, that a screen
/// links to (AJ-E3812's Models screen): opened through this seam, at a
/// fixed address per system, never a caller's URL.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub enum SystemPage {
    /// Where free disk is made (macOS: General › Storage).
    Storage,
    /// Where the system's own AI is turned on (macOS: Apple Intelligence
    /// & Siri).
    AppleIntelligence,
    /// Where an app's reading of protected folders and other disks is
    /// allowed again after a no (macOS: Privacy & Security › Files and
    /// Folders).
    FilesAndFolders,
}

impl SystemPage {
    /// Its fixed address on this system (`None`: none here yet).
    #[must_use]
    pub const fn url(self) -> Option<&'static str> {
        if cfg!(target_os = "macos") {
            Some(match self {
                Self::Storage => "x-apple.systempreferences:com.apple.settings.Storage",
                Self::AppleIntelligence => {
                    "x-apple.systempreferences:com.apple.Siri-Settings.extension"
                }
                Self::FilesAndFolders => {
                    "x-apple.systempreferences:com.apple.preference.security?Privacy_FilesAndFolders"
                }
            })
        } else {
            None
        }
    }
}

/// Opens `page` in the system's settings (nothing where this system has
/// none yet).
///
/// # Errors
///
/// The page can't be opened.
pub fn open_system_page(page: SystemPage) -> AppResult<()> {
    let Some(url) = page.url() else {
        return Ok(());
    };
    // F67: through the launcher (none of our environment).
    juggler_adapter::apps::open(juggler_adapter::apps::Opening::Link(url)).map_err(|e| {
        AppError::Io {
            context: "open the system settings",
            message: e.to_string(),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_system_page_opens_only_its_fixed_address() {
        let on_macos = cfg!(target_os = "macos");
        for page in [
            SystemPage::Storage,
            SystemPage::AppleIntelligence,
            SystemPage::FilesAndFolders,
        ] {
            let url = page.url();
            assert_eq!(url.is_some(), on_macos, "{page:?}");
            if let Some(url) = url {
                assert!(url.starts_with("x-apple.systempreferences:com.apple."));
            }
        }
    }

    #[test]
    fn status_says_what_to_do_next() {
        assert_eq!(status_of(true, false), ("allowed", "none"));
        assert_eq!(status_of(true, true), ("allowed", "none"));
        assert_eq!(status_of(false, false), ("not_asked", "prompt"));
        assert_eq!(
            status_of(false, true),
            ("not_allowed", "settings"),
            "the system won't ask twice, so the settings pane is the way"
        );
    }

    /// The 0.0.12 report: allowed in System Settings, the preview card
    /// never turned to Allowed (macOS answers once per process).
    #[test]
    fn the_preview_offers_a_reopen_once_asked_and_says_allowed_only_when_the_os_does() {
        // Not asked yet: Allow raises the system prompt.
        let (status, action, note) = preview_state(false, false);
        assert_eq!((status, action), ("not_asked", "prompt"));
        assert!(note.is_some_and(|n| n.contains("reopen")));
        // Asked, back from System Settings, the OS still says no: offer
        // the reopen, and don't claim it's allowed.
        assert_eq!(
            preview_state(false, true),
            ("not_allowed", "reopen", Some(REOPEN_NOTE))
        );
        assert!(REOPEN_NOTE.starts_with("Allowed it in System Settings?"));
        // After the reopen, the OS says yes: Allowed, nothing to do.
        assert_eq!(preview_state(true, true), ("allowed", "none", None));
        assert_eq!(preview_state(true, false), ("allowed", "none", None));
    }

    /// 0.5.1 F23: setup said System Events "Allowed" (the system's own
    /// answer) while Settings said "Set up…" (AI Juggler's record, empty
    /// as the grant came from elsewhere). One read: the system first.
    #[test]
    fn system_events_has_one_answer_the_systems_first() {
        use juggler_platform::os_prompt::Status;
        assert_eq!(
            system_events_from(Some(Status::Allowed), None),
            Some(Status::Allowed)
        );
        // Taken back in System Settings: the old record doesn't keep it on.
        assert_eq!(
            system_events_from(Some(Status::NotAllowed), Some(true)),
            Some(Status::NotAllowed)
        );
        assert_eq!(
            system_events_from(Some(Status::NotAsked), Some(true)),
            Some(Status::NotAsked)
        );
        // System Events not running: AI Juggler's record of its ask.
        assert_eq!(system_events_from(None, Some(true)), Some(Status::Allowed));
        assert_eq!(
            system_events_from(None, Some(false)),
            Some(Status::NotAllowed)
        );
        assert_eq!(system_events_from(None, None), None);
    }

    #[test]
    fn the_automation_probe_tells_allowed_refused_and_unknown_apart() {
        assert_eq!(automation_from_probe(true, ""), Some(true));
        assert_eq!(
            automation_from_probe(
                false,
                "execution error: Not authorized to send Apple events to System Events. (-1743)"
            ),
            Some(false)
        );
        assert_eq!(automation_from_probe(false, "some other failure"), None);
    }
}

//! AJ-E2303 (D-40, ADR-0022 decision 3): Codex driven through the user's
//! own `codex app-server`, the default runtime for the Codex sessions AI
//! Juggler starts.
//!
//! - **One server per session, over stdio**: `codex app-server --listen
//!   stdio://` with the profile's `CODEX_HOME` and `CODEX_SQLITE_HOME` (the
//!   terminal launch's own environment), newline-delimited JSON-RPC on its
//!   stdin and stdout. The app spawns it under its supervisor (a child in
//!   the spawn ledger) and it ends when its stdin closes; AI Juggler never
//!   attaches to Codex's own daemon. (The lab of 2026-10-25 found that
//!   `--listen unix://PATH` speaks WebSocket and puts the socket under
//!   `/private/tmp/codex-daemon-<uid>/` behind a symlink: stdio needs no
//!   socket at all, ADR-0022.)
//! - **Honest client**: `clientInfo { name: "ai_juggler", title: "AI
//!   Juggler" }`; a server whose `codexHome` isn't the profile's is refused.
//!   Stable methods only ([`surface`]).
//! - **Pinned protocol**: from [`surface::DRIVEN_FROM`]; a newer Codex is
//!   driven only while its own generated schema has every method AI
//!   Juggler uses. Anything else starts in the terminal, with the reason.
//! - **The real TUI on the same thread**, by hand-over at a turn boundary:
//!   the driver lets go, the server ends, and `codex resume <thread>` runs
//!   in AI Juggler's terminal ([`DrivenRuntime::terminal_view`]); never two
//!   writers. A live `--remote` attach waits for a listener in AI Juggler's
//!   own folder (ADR-0022, the lab's open point).
//! - **Answers are the user's**: approvals and questions become asks with
//!   Codex's own options ([`asks`]); nothing here answers one by itself.

use juggler_adapter::ToolDiscovery;
use juggler_adapter::ToolLaunch;
pub mod asks;
pub mod codec;
pub mod rpc;
pub mod session;
pub mod surface;

use std::path::{Path, PathBuf};

use juggler_adapter::runtime::{
    Connection, DrivenLaunch, DrivenRuntime, DrivenSession, DrivenSpec, Maturity, Runtime,
    TerminalView, ViewOf,
};
use juggler_adapter::{AdapterError, InstallStatus};
use juggler_core::model::{Account, Profile};

use crate::codex::CodexAdapter;

/// `clientInfo.name`: how AI Juggler names itself to Codex (and to the
/// vendor's compliance logs), never another client's name.
pub const CLIENT_NAME: &str = "ai_juggler";
/// `clientInfo.title`.
pub const CLIENT_TITLE: &str = "AI Juggler";

/// The variables a schema check removes (an API key never reaches it).
const SCHEMA_UNSET: &[&str] = &["CODEX_API_KEY", "OPENAI_API_KEY"];

/// Generates the installed Codex's protocol schema offline, with a scratch
/// `CODEX_HOME` (no sign-in, no network), and says what AI Juggler uses
/// that it lacks.
fn schema_gap(bin: &Path) -> Result<Vec<&'static str>, String> {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let scratch = std::env::temp_dir().join(format!(
        "ai-juggler-codex-schema-{}-{nanos}",
        std::process::id()
    ));
    let home = scratch.join("codex-home");
    let out = scratch.join("schema");
    std::fs::create_dir_all(&home).map_err(|e| e.to_string())?;
    let mut command = juggler_adapter::user_path::command(bin);
    command
        .args(["app-server", "generate-json-schema", "--out"])
        .arg(&out)
        .env("CODEX_HOME", &home)
        .env_remove("CODEX_SQLITE_HOME")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    for key in SCHEMA_UNSET {
        command.env_remove(key);
    }
    let status = command.status().map_err(|e| e.to_string());
    let gap = surface::missing_in(&out);
    let _ = std::fs::remove_dir_all(&scratch);
    match status {
        Ok(status) if status.success() => Ok(gap),
        Ok(status) => Err(format!("its schema generator exited with {status}")),
        Err(error) => Err(error),
    }
}

impl CodexAdapter {
    /// Why driven sessions can't run, worked out once per binary and
    /// version (see [`DrivenRuntime::unavailable`]).
    fn driven_check(&self) -> Option<String> {
        let report = self.discover();
        let (Some(bin), InstallStatus::Installed { version }) = (report.binary, report.install)
        else {
            return Some("Codex isn't installed here".into());
        };
        let key = (bin.clone(), version.clone());
        if let Ok(cache) = self.driven_cache().lock()
            && let Some((known, why)) = cache.as_ref()
            && *known == key
        {
            return why.clone();
        }
        let why = if surface::new_enough(&version) {
            match schema_gap(&bin) {
                Ok(gap) if gap.is_empty() => None,
                Ok(gap) => Some(format!(
                    "Codex {version}'s app-server lacks what AI Juggler uses: {}",
                    gap.join(", ")
                )),
                Err(why) => Some(format!(
                    "Codex {version}'s protocol couldn't be checked: {why}"
                )),
            }
        } else {
            Some(format!(
                "Codex {version} is older than {}, the first AI Juggler drives",
                surface::DRIVEN_FROM
            ))
        };
        if let Ok(mut cache) = self.driven_cache().lock() {
            *cache = Some((key, why.clone()));
        }
        why
    }
}

impl DrivenRuntime for CodexAdapter {
    fn label(&self) -> &'static str {
        "Codex's app-server"
    }

    fn default_runtime(&self) -> Runtime {
        Runtime::Driven
    }

    fn maturity(&self) -> Maturity {
        Maturity::Stable
    }

    /// `turn/steer`.
    fn steers(&self) -> bool {
        true
    }

    /// AJ-E3403: `turn/start` takes pictures as `localImage` paths (the
    /// research's app-server page, 2026-11-03): AI Juggler writes each
    /// to its own owner-only folder for the turn.
    fn compose_caps(&self) -> juggler_adapter::runtime::compose::ComposeCaps {
        juggler_adapter::runtime::compose::ComposeCaps {
            images: Some(juggler_adapter::runtime::compose::ImageCaps {
                max_bytes: 20_000_000,
                max_count: 8,
                by_file: true,
            }),
            steer: true,
        }
    }

    /// Codex's app-server page (research §2.2, checked 2026-10-25).
    fn terms_note(&self) -> Option<&'static str> {
        Some(
            "Its sessions run through your own Codex's app-server, with your own sign-in: OpenAI lets a local or open-source app do that, never a commercial or hosted service.",
        )
    }

    fn unavailable(&self) -> Option<String> {
        self.driven_check()
    }

    /// The terminal launch's binary, environment and folder, serving
    /// app-server on its stdin and stdout instead of the TUI.
    fn driven_spec(
        &self,
        account: &Account,
        profile: &Profile,
        cwd: &Path,
        launch: &DrivenLaunch,
    ) -> Result<DrivenSpec, AdapterError> {
        let mode = crate::common::driven::launch_mode(launch)?;
        let spec = self.launch_spec(account, profile, cwd, &mode)?;
        let args = ["app-server", "--listen", "stdio://"]
            .map(str::to_owned)
            .to_vec();
        let model = profile.settings_overlay.model.clone();
        let resume = launch.resume.clone();
        Ok(crate::common::driven::over_stdio(spec, args, resume, model))
    }

    fn connect(
        &self,
        io: Connection,
        spec: &DrivenSpec,
        account: &Account,
    ) -> Result<Box<dyn DrivenSession>, AdapterError> {
        let session = session::connect(
            io,
            &account.state_dir,
            &spec.launch.cwd,
            spec.native_id.as_deref(),
            spec.model.as_deref(),
        )?;
        Ok(Box::new(session))
    }

    /// The terminal resume (`codex resume <thread> --no-daemon`), after the
    /// driver lets go at a turn boundary: one writer at a time.
    fn terminal_view(
        &self,
        account: &Account,
        profile: &Profile,
        cwd: &Path,
        of: &ViewOf,
    ) -> Result<TerminalView, AdapterError> {
        crate::common::driven::terminal_resume(self, account, profile, cwd, of)
    }
}

/// The cache [`CodexAdapter::driven_check`] keeps.
pub(crate) type DrivenCache =
    std::sync::Arc<std::sync::Mutex<Option<((PathBuf, String), Option<String>)>>>;

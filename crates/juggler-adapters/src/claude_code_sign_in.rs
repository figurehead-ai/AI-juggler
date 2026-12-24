//! Claude Code's sign-in (split from `claude_code.rs` by feature): the
//! page and code its sign-in shows, the managed folder it signs into, the
//! import and adoption of an existing folder, and whose sign-in a folder
//! holds (only a definite answer from its state file is a sign-out).
//! Credentials are never read (ADR-0003).

use std::path::{Path, PathBuf};

use juggler_adapter::environment::{ImportOutcome, LoginProbe, LoginState, LoginUrl};
use juggler_adapter::prelude::*;
use juggler_adapter::{AdapterError, EnvMap};
use juggler_core::model::Account;

use super::{
    CLAUDE_CODE_ID, ClaudeCodeAdapter, ENV_CONFIG_DIR, claude_state_file, home_dir,
    is_vendor_default_dir_in, prepare_managed_dir,
};
use crate::claude_environment;

/// AJ-E1545 R8: how Claude Code's sign-in output is read: its own page (claude.ai), with a code to paste back when the browser can't call it back.
const SIGN_IN_PAGE: juggler_adapter::PageRule = juggler_adapter::PageRule {
    hosts: &["claude.ai", "claude.com", "anthropic.com"],
    device_codes: false,
    paste_words: &["paste code", "paste the code", "paste your code"],
};

impl ToolSignIn for ClaudeCodeAdapter {
    fn sign_in_page_rule(&self) -> Option<&'static juggler_adapter::PageRule> {
        Some(&SIGN_IN_PAGE)
    }
    /// AJ-E1553: its sign-in file's size and time (never its contents).
    fn sign_in_stamp(&self, state_dir: &Path) -> Option<juggler_adapter::SignInStamp> {
        crate::sign_in::stamp(CLAUDE_CODE_ID, state_dir)
    }
    fn prepare_account(&self, state_dir: &Path) -> Result<EnvMap, AdapterError> {
        prepare_managed_dir(state_dir)?;
        let mut env = EnvMap::new();
        env.insert(
            ENV_CONFIG_DIR.to_string(),
            state_dir.to_string_lossy().into_owned(),
        );
        Ok(env)
    }
    fn import_account(&self, source: &Path, dest: &Path) -> Result<ImportOutcome, AdapterError> {
        let probe = signed_in_probe();
        claude_environment::import_claude_config(source, dest, &probe)
    }
    fn can_use_in_place(&self) -> bool {
        true
    }
    fn adopt_account(&self, source: &Path) -> Result<ImportOutcome, AdapterError> {
        let probe = signed_in_probe();
        claude_environment::adopt_claude_config(source, &probe)
    }
    fn inspect_source(
        &self,
        source: &Path,
    ) -> Result<juggler_adapter::environment::SourceInspect, AdapterError> {
        let probe = signed_in_probe();
        claude_environment::inspect_source(source, &probe)
    }
    fn import_account_degraded(
        &self,
        source: &Path,
        dest: &Path,
    ) -> Result<ImportOutcome, AdapterError> {
        let probe = signed_in_probe();
        claude_environment::import_settings_only(source, dest, &probe)
    }
    fn login_url(&self) -> Option<LoginUrl> {
        Some("https://claude.ai/login")
    }
    fn sign_in_vendor(&self) -> String {
        "anthropic".to_owned()
    }
    /// AJ-E1001: reads ONLY the `oauthAccount` object of the state
    /// dir's `.claude.json` — the account id, email and organisation
    /// name Claude Code records there. Credentials live elsewhere (the
    /// Keychain or `.credentials.json`) and are never opened.
    fn probe_identity(&self, account: &Account) -> juggler_adapter::IdentityProbe {
        probe_claude_identity(&account.state_dir)
    }
    /// AJ-E3210 (D-63 as amended): the Claude app's own sign-in in an
    /// instance, by its records' folder names only.
    fn desktop_sign_in(&self, instance_dir: &Path) -> Option<juggler_adapter::SignInNames> {
        crate::claude_sign_ins::desktop_sign_in(instance_dir)
    }
    /// AJ-E3210 (Q2): the kind of the newest run in the folder.
    fn sign_in_writer(&self, state_dir: &Path) -> juggler_adapter::SignInWriter {
        crate::claude_sign_ins::writer(state_dir)
    }
    fn login_state(&self, state_dir: &Path) -> LoginState {
        ClaudeCodeAdapter::login_state(self, state_dir)
    }
    fn complete_first_run(&self, state_dir: &Path) -> Result<(), AdapterError> {
        crate::claude_ready::complete_first_run_in(&claude_state_file(state_dir))
    }
}

/// A folder's sign-in as a scan sees it: binary (the inference's
/// signed-in/not vocabulary); the account-state wire carries the full
/// taxonomy (AJ-E308).
fn signed_in_probe() -> impl Fn(&Path) -> LoginProbe {
    let adapter = ClaudeCodeAdapter::new();
    move |path: &Path| adapter.login_state(path).sign_in_probe()
}

/// [`super::claude_state_file_in`] where "is it there" must be answered for sure
/// (0.5.11, a sign-in read): the default folder's `~/.claude.json` is
/// checked with `try_exists`, so a home that can't be looked in is an
/// error, never "it isn't there" (which would point at the folder's own
/// file and read a sign-out). Other callers keep [`claude_state_file`].
///
/// # Errors
///
/// Whether `~/.claude.json` is there couldn't be checked.
pub fn claude_state_file_checked_in(dir: &Path, home: &Path) -> std::io::Result<PathBuf> {
    if is_vendor_default_dir_in(dir, home) && home.join(".claude.json").try_exists()? {
        return Ok(home.join(".claude.json"));
    }
    Ok(dir.join(".claude.json"))
}

/// AJ-E1001: Claude Code's sign-in metadata for a config dir (see
/// [`ClaudeCodeAdapter::probe_identity`]).
#[must_use]
pub fn probe_claude_identity(state_dir: &Path) -> juggler_adapter::IdentityProbe {
    match home_dir() {
        Some(home) => probe_claude_identity_in(state_dir, &home),
        None => probe_claude_state(state_dir, Ok(state_dir.join(".claude.json"))),
    }
}

/// [`probe_claude_identity`] for an explicit home folder (pure but for the
/// files it reads, testable).
#[must_use]
pub fn probe_claude_identity_in(state_dir: &Path, home: &Path) -> juggler_adapter::IdentityProbe {
    probe_claude_state(state_dir, claude_state_file_checked_in(state_dir, home))
}

/// 0.5.11 (the lost Account links): only a definite answer is a sign-out.
/// Signed out: the folder is there and its state file isn't, or the file
/// has no sign-in. A folder that isn't there (a drive not mounted, a
/// folder moved), a file that can't be read, and a sign-in with nothing
/// to name it by are "couldn't tell": the folder keeps its Account.
fn probe_claude_state(
    state_dir: &Path,
    file: std::io::Result<PathBuf>,
) -> juggler_adapter::IdentityProbe {
    use juggler_adapter::IdentityProbe;
    let unreadable = || IdentityProbe::Unverifiable {
        reason: "Claude Code's state file couldn't be read".into(),
    };
    let Ok(file) = file else {
        return unreadable();
    };
    let raw = match std::fs::read(&file) {
        Ok(raw) => raw,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            // Missing in a folder that's there: signed out. The folder
            // itself gone (or not checkable): couldn't tell.
            return match state_dir.try_exists() {
                Ok(true) => IdentityProbe::SignedOut,
                Ok(false) | Err(_) => IdentityProbe::Unverifiable {
                    reason: "Claude Code's folder isn't there just now".into(),
                },
            };
        }
        Err(_) => return unreadable(),
    };
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(&raw) else {
        return IdentityProbe::Unverifiable {
            reason: "Claude Code's state file couldn't be read".into(),
        };
    };
    let Some(oauth) = value.get("oauthAccount").filter(|v| v.is_object()) else {
        return IdentityProbe::SignedOut;
    };
    let text = |key: &str| {
        oauth
            .get(key)
            .and_then(serde_json::Value::as_str)
            .filter(|v| !v.is_empty())
            .map(str::to_owned)
    };
    let email = text("emailAddress");
    // A sign-in is there but names nothing to tell it by: couldn't tell
    // (never a sign-out).
    let Some(subject) = text("accountUuid").or_else(|| email.clone()) else {
        return IdentityProbe::Unverifiable {
            reason: "Claude Code's sign-in names no account".into(),
        };
    };
    let mut label = email.as_deref().map_or_else(
        || "signed in".to_owned(),
        juggler_adapter::identity::mask_email,
    );
    // SK-16: a personal organisation is named after its email, so any
    // email in its name is masked too.
    if let Some(org) = text("organizationName") {
        label = format!(
            "{label} · {}",
            juggler_adapter::identity::mask_emails_in(&org)
        );
    }
    IdentityProbe::SignedIn {
        subject,
        label,
        org: text("organizationUuid"),
    }
}

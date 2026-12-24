//! 0.5.11 (the lost Account links): a sign-in read whose keychain half
//! couldn't be checked (a keychain locked, kept off or not answering) is
//! never a sign-out. On a folder a desktop App shares, the Accounts read
//! asks whether the folder's own CLI credential is there; when the
//! keychain can't tell, the folder keeps the Account it was last read as
//! (and its open sessions keep that Account's pools), and a folder that
//! never had one stays in none: it is never linked to the desktop App's
//! Account on that read.
//!
//! "Couldn't tell" without touching a real keychain: the test runs itself
//! again as a child with `AIJ_NO_KEYCHAIN=1` (debug and test builds honour
//! it), so no `security` process runs.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic,
    reason = "a test: a failed step fails the test"
)]
#![cfg(target_os = "macos")]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use juggler_adapter::AdapterRegistry;
use juggler_adapters::ClaudeCodeAdapter;
use juggler_app::features::pools;
use juggler_app::features::subscriptions::list_impl;
use juggler_app::state::AppState;
use juggler_core::model::{
    Account, AccountId, HarnessId, InstanceKind, InstanceRecord, LaunchRecipe, MachineId,
    ProfileId, SessionId, SessionStatus, Timestamp,
};

#[path = "../../juggler-supervisor/tests/fixtures/stand_in.rs"]
mod stand_in;

const CHILD: &str = "AIJ_TEST_KEYCHAIN_CHILD";

/// Runs `test` again as a child with the keychain kept off.
fn run_child(test: &str) {
    let output = Command::new(std::env::current_exe().unwrap())
        .args([test, "--exact", "--nocapture"])
        .env(CHILD, "1")
        .env("AIJ_NO_KEYCHAIN", "1")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn app_state(dir: &Path) -> Arc<AppState> {
    let bin: PathBuf = dir.join("claude");
    stand_in::write(&bin, "#!/bin/sh\nexit 0\n");
    let mut registry = AdapterRegistry::new();
    registry.register(Arc::new(ClaudeCodeAdapter::with_bin(bin)));
    Arc::new(AppState::init_with_registry(dir.join("app-data"), registry).unwrap())
}

/// A Claude Code folder `id` with its launch settings, signed in (by its
/// state file) as `subject`; no credentials file, so its CLI credential
/// is the keychain's to say.
fn folder(state: &Arc<AppState>, id: &str, subject: &str) {
    let dir = state.accounts_dir().join(id);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join(".claude.json"),
        format!(
            r#"{{"oauthAccount":{{"accountUuid":"{subject}","organizationUuid":"org-{subject}","emailAddress":"you@example.invalid"}}}}"#
        ),
    )
    .unwrap();
    let storage = state.storage.lock().unwrap();
    storage
        .accounts()
        .insert(&Account {
            id: AccountId::new(id),
            harness: HarnessId::new("claude-code"),
            label: id.into(),
            plan: None,
            state_dir: dir,
            cleanup_opt_in: false,
            renewal_date: None,
            preview_opt_in: false,
            import_source_path: None,
            import_origin: None,
            imported_at: None,
            in_place: false,
        })
        .unwrap();
    storage
        .profiles()
        .insert(&LaunchRecipe {
            id: ProfileId::new(format!("rec-{id}")),
            name: "Main".into(),
            account: AccountId::new(id),
            settings_overlay: Default::default(),
            default_cwd: None,
        })
        .unwrap();
}

/// The Claude app, added by the user, sharing folder `id`.
fn desktop_on(state: &Arc<AppState>, id: &str, instance: &Path) {
    std::fs::create_dir_all(instance).unwrap();
    let storage = state.storage.lock().unwrap();
    let app = storage
        .apps()
        .upsert_desktop(
            "claude-code",
            &format!("claude-app-{id}"),
            Some(&instance.to_string_lossy()),
            1,
        )
        .unwrap();
    storage.apps().set_folder(&app, Some(id)).unwrap();
    assert!(storage.apps().add(&app).unwrap());
}

/// An open session on folder `id`.
fn open_session(state: &Arc<AppState>, id: &str, cwd: &Path) -> SessionId {
    let session = SessionId::new(format!("s-{id}"));
    state
        .storage
        .lock()
        .unwrap()
        .sessions()
        .insert(&InstanceRecord {
            id: session.clone(),
            conversation: None,
            profile: ProfileId::new(format!("rec-{id}")),
            machine: MachineId::new("this-mac"),
            kind: InstanceKind::Terminal,
            project: None,
            cwd: cwd.to_path_buf(),
            status: SessionStatus::Running,
            started_at: Timestamp::now(),
            last_activity: Some(Timestamp::now()),
            usage: Default::default(),
            attention: None,
            running: None,
            transcript_ref: None,
            window: None,
        })
        .unwrap();
    session
}

fn link(state: &Arc<AppState>, id: &str) -> Option<String> {
    state
        .storage
        .lock()
        .unwrap()
        .subscriptions()
        .folders()
        .unwrap()
        .into_iter()
        .find(|(folder, _)| folder == id)
        .and_then(|(_, account)| account)
}

fn pools_of(state: &Arc<AppState>, session: &SessionId) -> Vec<String> {
    let mut ids: Vec<String> = pools::model::session_pools_impl(state, session.as_str())
        .unwrap()
        .pools
        .into_iter()
        .map(|p| p.pool_id)
        .collect();
    ids.sort();
    ids
}

#[test]
fn a_keychain_that_cant_tell_keeps_a_shared_folders_account_and_pools() {
    if std::env::var_os(CHILD).is_none() {
        // 0.5.4 H50: only a debug or test build honours AIJ_NO_KEYCHAIN; a
        // release run would reach the real keychain, so it doesn't run.
        if juggler_platform::keychain::ENV_OFF_HONOURED {
            run_child("a_keychain_that_cant_tell_keeps_a_shared_folders_account_and_pools");
        }
        return;
    }
    assert!(juggler_platform::keychain::off().is_some());
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    // Linked on a read before the Claude app shared it.
    folder(&state, "work", "subject-work");
    list_impl(&state).unwrap();
    let account = link(&state, "work").expect("read as its sign-in");
    let session = open_session(&state, "work", dir.path());
    let info = pools::pool_create_impl(&state, "Work account", None).unwrap();
    let pool = info
        .pools
        .iter()
        .find(|p| p.name == "Work account")
        .unwrap()
        .id
        .clone();
    pools::model::join_impl(
        &state,
        &pool,
        &format!("account:{account}"),
        "member",
        None,
        &[],
    )
    .unwrap();
    let before = pools_of(&state, &session);
    assert!(before.contains(&pool), "{before:?}");

    // The Claude app shares it now; the keychain can't tell whether the
    // terminal's own sign-in is there: the folder keeps its Account.
    desktop_on(&state, "work", &dir.path().join("instance-work"));
    let listed = list_impl(&state).unwrap();
    assert_eq!(link(&state, "work").as_deref(), Some(account.as_str()));
    assert_eq!(pools_of(&state, &session), before, "its pools stay");
    let profile = listed
        .iter()
        .flat_map(|a| a.profiles.iter())
        .find(|p| p.id == "work")
        .unwrap();
    assert_ne!(
        profile.unchecked.as_deref(),
        Some(juggler_app::features::subscriptions::app_accounts::HELD_REASON),
        "nothing the app wrote is held"
    );

    // A shared folder never linked stays in none on such a read (never
    // the desktop App's Account).
    folder(&state, "never", "subject-never");
    desktop_on(&state, "never", &dir.path().join("instance-never"));
    list_impl(&state).unwrap();
    assert_eq!(link(&state, "never"), None);
}

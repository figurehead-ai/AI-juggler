//! 0.5.11: removing an Account (its copy's folder to the Trash) and
//! forgetting a project are refused while anything is open there, in
//! whichever App: the user's own terminal chat, a Claude app chat, one
//! paused at its usage limit, an App running on the folder; and when that
//! couldn't be checked. A closed chat keeps nothing.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::features::conversations::scan::{LiveEntry, LiveModel, Place, State};
use crate::manage::{self, CopyFolder};
use crate::state::AppState;

const TITLE: &str = "Tidy the build script";

/// An app state with copy Account "work" (`acct-work`, its folder inside
/// AI Juggler's own data) and the user's own chat on it in `dir/repo`,
/// closed. Returns the state, the repo and the Account's folder.
fn with_copy(dir: &Path) -> (Arc<AppState>, PathBuf, PathBuf) {
    let dir = dir.canonicalize().unwrap();
    let state = crate::test_support::claude_state(&dir, false);
    let folder = state.accounts_dir().join("work");
    std::fs::create_dir_all(&folder).unwrap();
    state
        .storage
        .lock()
        .unwrap()
        .accounts()
        .insert(&crate::test_support::account(
            "acct-work",
            juggler_adapters::CLAUDE_CODE_ID,
            "work",
            folder.clone(),
        ))
        .unwrap();
    let repo = dir.join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    crate::test_support::own_session(
        &state,
        "acct-work",
        &repo,
        crate::commands::now_millis() - 5_000,
    );
    crate::test_support::live_look(&state, &[]);
    (state, repo, folder)
}

/// Removes "work" with its folder to the Trash, counting the moves.
fn remove(state: &Arc<AppState>, moved: &Cell<u32>) -> Result<(), String> {
    manage::account_remove_impl(state, "acct-work", CopyFolder::Trash, &|_| {
        moved.set(moved.get() + 1);
        Ok(())
    })
    .map(|_| ())
    .map_err(|error| error.wire().user_message)
}

/// Forgets the project at `repo`.
fn forget(state: &Arc<AppState>, repo: &Path) -> Result<(), String> {
    let id = state
        .storage
        .lock()
        .unwrap()
        .projects()
        .ensure(repo)
        .unwrap()
        .id;
    manage::project_forget_impl(state, id.as_str(), true).map_err(|error| error.wire().user_message)
}

/// The user's own chat open in an app's window: the Claude app's.
fn open_in_claude_app(state: &Arc<AppState>, folder: &Path) {
    let adapter = state
        .registry
        .get(&juggler_core::model::HarnessId::new(
            juggler_adapters::CLAUDE_CODE_ID,
        ))
        .unwrap();
    let app = adapter
        .host_apps()
        .into_iter()
        .find(|host| host.kind == juggler_adapter::live::HostKind::Desktop)
        .unwrap();
    let host = crate::features::conversations::places::Host {
        app_id: Some(app.id),
        name: "Claude".into(),
        shown: "Claude app".into(),
        kind: Some(juggler_adapter::live::HostKind::Desktop),
        pid: 990_301,
        start: None,
        instance_dir: None,
        instance: None,
    };
    crate::features::conversations::ConversationIndex::look_for_test(
        state,
        LiveModel {
            entries: vec![LiveEntry {
                tool: juggler_adapters::CLAUDE_CODE_ID.into(),
                account_id: Some("acct-work".into()),
                session_id: "c-1".into(),
                places: vec![Place {
                    pid: 990_302,
                    start: None,
                    host: Some(host),
                    profile: Some(folder.to_path_buf()),
                    app_session: None,
                }],
                state: Some(State::Idle),
                probably: false,
                viewed_ms: None,
                app_title: None,
                background: false,
            }],
            ..LiveModel::default()
        },
    )
    .unwrap();
}

/// The chat's last turn stopped at its weekly limit (Claude Code's own
/// line for it; every value invented).
fn paused_at_its_limit(repo: &Path) {
    let info = serde_json::json!({"status": "rejected", "rateLimitType": "seven_day", "resetsAt": 1_796_572_800_i64});
    let line = serde_json::json!({
        "isSidechain": false, "type": "assistant", "uuid": "a1", "sessionId": "c-1",
        "timestamp": "2026-12-03T09:00:02Z", "entrypoint": "cli",
        "message": {"id": "m-a1", "model": "<synthetic>", "role": "assistant",
            "content": [{"type": "text", "text": "You've hit your weekly limit"}]},
        "error": "rate_limit", "isApiErrorMessage": true, "apiErrorStatus": 429,
        "apiErrorParams": {"rate_limit_info": info},
        "quotaLimits": info,
    });
    let transcripts = repo.join(".lab-transcripts");
    std::fs::create_dir_all(&transcripts).unwrap();
    std::fs::write(transcripts.join("c-1.jsonl"), format!("{line}\n")).unwrap();
}

fn removed(state: &Arc<AppState>) -> bool {
    state
        .storage
        .lock()
        .unwrap()
        .accounts()
        .is_removed(&juggler_core::model::AccountId::new("acct-work"))
        .unwrap()
}

#[test]
fn the_users_own_terminal_chat_keeps_the_account_and_its_folder() {
    let dir = tempfile::tempdir().unwrap();
    let (state, _repo, _) = with_copy(dir.path());
    crate::test_support::own_session_is(&state, "acct-work", State::Idle);
    let moved = Cell::new(0);
    let words = remove(&state, &moved).unwrap_err();
    assert!(
        words.starts_with("“work” is still in use: “Tidy the build script” in "),
        "{words}"
    );
    assert!(
        words.ends_with("Close or finish it first, then remove the account"),
        "{words}"
    );
    assert_eq!(moved.get(), 0);
    assert!(!removed(&state));
}

#[test]
fn a_claude_app_chat_keeps_the_account() {
    let dir = tempfile::tempdir().unwrap();
    let (state, _repo, folder) = with_copy(dir.path());
    open_in_claude_app(&state, &folder);
    let moved = Cell::new(0);
    let words = remove(&state, &moved).unwrap_err();
    assert!(words.contains(&format!("“{TITLE}” in ")), "{words}");
    assert!(words.contains("Claude app"), "{words}");
    assert_eq!(moved.get(), 0);
    assert!(!removed(&state));
}

#[test]
fn a_chat_paused_at_its_usage_limit_keeps_the_account() {
    let dir = tempfile::tempdir().unwrap();
    let (state, repo, _) = with_copy(dir.path());
    paused_at_its_limit(&repo);
    let moved = Cell::new(0);
    let words = remove(&state, &moved).unwrap_err();
    assert!(words.contains(&format!("“{TITLE}” in ")), "{words}");
    assert!(words.contains("(paused at its usage limit)"), "{words}");
    assert_eq!(moved.get(), 0);
}

#[test]
fn an_app_running_on_the_folder_keeps_the_account_with_no_chat_open() {
    let dir = tempfile::tempdir().unwrap();
    let (state, _repo, _) = with_copy(dir.path());
    // A Claude app profile on the Account, running, nothing open in it.
    let profile = dir.path().canonicalize().unwrap().join("profile");
    let place = crate::features::places::book::KnownPlace {
        account_id: Some("acct-work".into()),
        ..crate::test_support::claude_profile(&profile.to_string_lossy())
    };
    let id = crate::features::places::book::place_id(&place.app_id, place.instance_dir.as_deref());
    crate::features::places::with_book(&state, |book| {
        book.places.insert(id.clone(), place);
    })
    .unwrap();
    crate::features::presence::watch::saw(
        &state,
        std::iter::once(id).collect(),
        crate::commands::now_millis(),
    );
    let moved = Cell::new(0);
    let words = remove(&state, &moved).unwrap_err();
    assert!(
        words.contains(" is open. Close or finish it first"),
        "{words}"
    );
    assert_eq!(moved.get(), 0);
}

#[test]
fn a_tool_running_in_a_terminal_on_the_folder_keeps_the_account() {
    let dir = tempfile::tempdir().unwrap();
    let (state, _repo, folder) = with_copy(dir.path());
    crate::features::conversations::ConversationIndex::look_for_test(
        &state,
        LiveModel {
            pid_dirs: std::iter::once((990_401, folder)).collect(),
            ..LiveModel::default()
        },
    )
    .unwrap();
    let moved = Cell::new(0);
    let words = remove(&state, &moved).unwrap_err();
    assert!(
        words.contains(" is open. Close or finish it first"),
        "{words}"
    );
    assert_eq!(moved.get(), 0);
}

#[test]
fn a_closed_chat_keeps_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let (state, repo, _) = with_copy(dir.path());
    assert_eq!(forget(&state, &repo), Ok(()));
    let moved = Cell::new(0);
    assert_eq!(remove(&state, &moved), Ok(()));
    assert_eq!(moved.get(), 1);
    assert!(removed(&state));
}

#[test]
fn chats_not_read_yet_keep_the_account_and_the_project() {
    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path().canonicalize().unwrap();
    let state = crate::test_support::claude_state(&dir, false);
    let folder = state.accounts_dir().join("work");
    std::fs::create_dir_all(&folder).unwrap();
    state
        .storage
        .lock()
        .unwrap()
        .accounts()
        .insert(&crate::test_support::account(
            "acct-work",
            juggler_adapters::CLAUDE_CODE_ID,
            "work",
            folder,
        ))
        .unwrap();
    // The app's background pass reads the chats, and hasn't yet.
    state.conversations.read_in_background();
    let moved = Cell::new(0);
    let words = remove(&state, &moved).unwrap_err();
    assert_eq!(
        words,
        "Couldn't check whether anything is open on “work” (AI Juggler is still reading your chats), \
         so it stays. Try again in a moment"
    );
    assert_eq!(moved.get(), 0);
    assert!(!removed(&state));
    let repo = dir.join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    let words = forget(&state, &repo).unwrap_err();
    assert!(
        words.starts_with("Couldn't check whether a chat is open in repo"),
        "{words}"
    );
}

#[test]
fn a_chat_opened_before_the_move_keeps_the_folder() {
    let dir = tempfile::tempdir().unwrap();
    let (state, _repo, _) = with_copy(dir.path());
    let moved = Cell::new(0);
    let words = manage::account_remove_with(
        &state,
        "acct-work",
        CopyFolder::Trash,
        &|_| {
            moved.set(moved.get() + 1);
            Ok(())
        },
        // Between the first check and the move, the user opens the chat.
        &|| crate::test_support::own_session_is(&state, "acct-work", State::Working),
    )
    .unwrap_err()
    .wire()
    .user_message;
    assert!(words.contains(&format!("“{TITLE}” in ")), "{words}");
    assert_eq!(moved.get(), 0);
    assert!(!removed(&state));
}

#[test]
fn the_users_own_chat_keeps_its_project() {
    let dir = tempfile::tempdir().unwrap();
    let (state, repo, _) = with_copy(dir.path());
    crate::test_support::own_session_is(&state, "acct-work", State::Working);
    let words = forget(&state, &repo).unwrap_err();
    assert!(
        words.starts_with("repo is still in use: “Tidy the build script” in "),
        "{words}"
    );
    assert!(
        words.ends_with("Close or finish it first, then forget the project"),
        "{words}"
    );
}

#[test]
fn a_claude_app_chat_keeps_its_project() {
    let dir = tempfile::tempdir().unwrap();
    let (state, repo, folder) = with_copy(dir.path());
    open_in_claude_app(&state, &folder);
    let words = forget(&state, &repo).unwrap_err();
    assert!(words.contains("Claude app"), "{words}");
}

#[test]
fn a_chat_paused_at_its_usage_limit_keeps_its_project() {
    let dir = tempfile::tempdir().unwrap();
    let (state, repo, _) = with_copy(dir.path());
    paused_at_its_limit(&repo);
    let words = forget(&state, &repo).unwrap_err();
    assert!(words.contains("(paused at its usage limit)"), "{words}");
}

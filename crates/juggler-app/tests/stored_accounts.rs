//! D-62 (AJ-E3202): reading the Accounts list stores each sign-in as an
//! Account, once: two folders signed in to one plan point at one Account,
//! a team seat on the same email is another, and a folder signed out
//! points at none. Ids never reach the row (only their hash).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

use std::path::{Path, PathBuf};
use std::sync::Arc;

use juggler_adapter::AdapterRegistry;
use juggler_adapters::{ClaudeCodeAdapter, CodexAdapter};
use juggler_app::commands;
use juggler_app::features::subscriptions::list_impl;
use juggler_app::state::AppState;

#[path = "../../juggler-supervisor/tests/fixtures/stand_in.rs"]
mod stand_in;

fn app_state(dir: &Path) -> Arc<AppState> {
    let bin: PathBuf = dir.join("claude");
    stand_in::write(&bin, "#!/bin/sh\nexit 0\n");
    let mut registry = AdapterRegistry::new();
    registry.register(Arc::new(ClaudeCodeAdapter::with_bin(bin)));
    Arc::new(AppState::init_with_registry(dir.join("app-data"), registry).unwrap())
}

fn folder(state: &Arc<AppState>, name: &str, signed_in: Option<(&str, &str)>) -> String {
    let made =
        juggler_app::features::account::create_account(state, "claude-code", name, None).unwrap();
    let dir = commands::find_account_arc(state, &made.id)
        .unwrap()
        .state_dir;
    if let Some((subject, org)) = signed_in {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join(".claude.json"),
            format!(
                r#"{{"oauthAccount":{{"accountUuid":"{subject}","organizationUuid":"{org}","emailAddress":"you@example.invalid"}}}}"#
            ),
        )
        .unwrap();
    }
    made.id
}

#[test]
fn one_plan_on_two_folders_is_one_stored_account() {
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let work = folder(&state, "Work", Some(("subject-a", "org-personal")));
    let side = folder(&state, "Side", Some(("subject-a", "org-personal")));
    let team = folder(&state, "Team", Some(("subject-a", "org-team")));
    let out = folder(&state, "Out", None);

    let listed = list_impl(&state).unwrap();
    let stored = state
        .storage
        .lock()
        .unwrap()
        .subscriptions()
        .list()
        .unwrap();
    assert_eq!(stored.len(), 2, "the plan and the team seat: {stored:?}");
    assert!(stored.iter().all(|account| account.vendor == "anthropic"));
    assert!(
        stored
            .iter()
            .all(|account| !account.identity_hash.contains("subject")),
        "only a hash of the sign-in is kept"
    );
    let folders: std::collections::BTreeMap<String, Option<String>> = state
        .storage
        .lock()
        .unwrap()
        .subscriptions()
        .folders()
        .unwrap()
        .into_iter()
        .collect();
    assert_eq!(folders[&work], folders[&side]);
    assert!(folders[&work].is_some());
    assert_ne!(folders[&team], folders[&work]);
    assert_eq!(folders[&out], None);

    let plan = listed
        .iter()
        .find(|account| account.profiles.iter().any(|p| p.id == work))
        .unwrap();
    assert_eq!(plan.account_id, folders[&work]);

    // Read again: nothing new is made.
    list_impl(&state).unwrap();
    assert_eq!(
        state
            .storage
            .lock()
            .unwrap()
            .subscriptions()
            .list()
            .unwrap(),
        stored
    );

    // Named once: every read says it; blank is its default again.
    let id = folders[&work].clone().unwrap();
    juggler_app::features::subscriptions::rename_impl(&state, &id, Some(" Work plan ")).unwrap();
    let named = list_impl(&state).unwrap();
    let plan = named
        .iter()
        .find(|a| a.account_id.as_deref() == Some(id.as_str()))
        .unwrap();
    assert_eq!(plan.name.as_deref(), Some("Work plan"));
    juggler_app::features::subscriptions::rename_impl(&state, &id, Some("  ")).unwrap();
    assert!(list_impl(&state).unwrap().iter().all(|a| a.name.is_none()));
    assert!(
        juggler_app::features::subscriptions::rename_impl(&state, "acct:nope:1", Some("x"))
            .is_err()
    );
}

fn state_file(state: &Arc<AppState>, folder: &str) -> PathBuf {
    commands::find_account_arc(state, folder)
        .unwrap()
        .state_dir
        .join(".claude.json")
}

fn links(state: &Arc<AppState>) -> std::collections::BTreeMap<String, Option<String>> {
    state
        .storage
        .lock()
        .unwrap()
        .subscriptions()
        .folders()
        .unwrap()
        .into_iter()
        .collect()
}

fn row_of<'a>(
    listed: &'a [juggler_app::features::subscriptions::SubscriptionInfo],
    folder: &str,
) -> (
    &'a juggler_app::features::subscriptions::SubscriptionInfo,
    &'a juggler_app::features::subscriptions::SubscriptionProfileInfo,
) {
    listed
        .iter()
        .find_map(|account| {
            account
                .profiles
                .iter()
                .find(|p| p.id == folder)
                .map(|p| (account, p))
        })
        .unwrap()
}

/// 0.4.1 (main's ruling): a sign-in that couldn't be checked (here a
/// state file caught mid-write) never drops a folder from its Account. It
/// stays linked, says "couldn't check", and the next good read clears it.
#[test]
fn a_sign_in_that_couldnt_be_checked_keeps_its_account() {
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let work = folder(&state, "Work", Some(("subject-a", "org-a")));
    let side = folder(&state, "Side", Some(("subject-a", "org-a")));
    list_impl(&state).unwrap();
    let before = links(&state);
    let account = before[&work].clone().unwrap();

    std::fs::write(state_file(&state, &work), "{\"oauthAcc").unwrap();
    let listed = list_impl(&state).unwrap();
    assert_eq!(links(&state), before, "the stored link stays");
    let (row, profile) = row_of(&listed, &work);
    assert_eq!(row.account_id.as_deref(), Some(account.as_str()));
    assert_eq!(row.state, "signed_in");
    assert!(row.profiles.iter().any(|p| p.id == side), "beside its twin");
    assert_eq!(
        profile.unchecked.as_deref(),
        Some("Claude Code's state file couldn't be read")
    );
    let names = juggler_app::features::subscriptions::folder_accounts(&state);
    assert_eq!(names[&work].id, account, "notices still name its Account");

    // The next read checks again; a good one clears the mark.
    std::fs::write(
        state_file(&state, &work),
        r#"{"oauthAccount":{"accountUuid":"subject-a","organizationUuid":"org-a"}}"#,
    )
    .unwrap();
    let listed = list_impl(&state).unwrap();
    assert_eq!(row_of(&listed, &work).1.unchecked, None);
    assert_eq!(links(&state), before);
}

/// Alone too: the Account it was linked to is still its Account.
#[test]
fn a_lone_folder_that_couldnt_be_checked_is_still_its_account() {
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let work = folder(&state, "Work", Some(("subject-a", "org-a")));
    list_impl(&state).unwrap();
    let account = links(&state)[&work].clone().unwrap();
    std::fs::write(state_file(&state, &work), "").unwrap();
    let listed = list_impl(&state).unwrap();
    let (row, profile) = row_of(&listed, &work);
    assert_eq!(row.account_id.as_deref(), Some(account.as_str()));
    assert_ne!(row.display_name, "Account unknown");
    assert!(profile.unchecked.is_some());
    assert_eq!(links(&state)[&work].as_deref(), Some(account.as_str()));
}

/// A folder never linked (a Codex API key's sign-in is never readable)
/// stands alone as before: keeping a link invents none.
#[test]
fn a_folder_never_linked_stays_alone_when_it_cant_be_checked() {
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let odd = folder(&state, "Odd", None);
    let file = state_file(&state, &odd);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, "not json").unwrap();
    let listed = list_impl(&state).unwrap();
    let (row, profile) = row_of(&listed, &odd);
    assert_eq!(row.state, "unverified");
    assert_eq!(row.account_id, None);
    assert_eq!(row.profiles.len(), 1);
    assert_eq!(profile.unchecked, None, "nothing kept, nothing said twice");
    assert_eq!(links(&state)[&odd], None);
}

/// A definite answer still moves it: signed out unlinks; signed in as
/// another account moves it there.
#[test]
fn signed_out_unlinks_and_another_account_moves_it() {
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let work = folder(&state, "Work", Some(("subject-a", "org-a")));
    let other = folder(&state, "Other", Some(("subject-b", "org-b")));
    list_impl(&state).unwrap();
    let before = links(&state);

    std::fs::write(
        state_file(&state, &work),
        r#"{"oauthAccount":{"accountUuid":"subject-b","organizationUuid":"org-b"}}"#,
    )
    .unwrap();
    let listed = list_impl(&state).unwrap();
    assert_eq!(links(&state)[&work], before[&other], "moved to the other");
    assert!(
        row_of(&listed, &work)
            .0
            .profiles
            .iter()
            .any(|p| p.id == other)
    );

    std::fs::remove_file(state_file(&state, &work)).unwrap();
    let listed = list_impl(&state).unwrap();
    assert_eq!(links(&state)[&work], None, "signed out: in none");
    let (row, profile) = row_of(&listed, &work);
    assert_eq!(row.state, "signed_out");
    assert_eq!(profile.unchecked, None);
}

fn codex_state(dir: &Path) -> Arc<AppState> {
    let bin: PathBuf = dir.join("codex");
    stand_in::write(&bin, "#!/bin/sh\nexit 0\n");
    let mut registry = AdapterRegistry::new();
    registry.register(Arc::new(CodexAdapter::with_bin(bin)));
    Arc::new(AppState::init_with_registry(dir.join("app-data"), registry).unwrap())
}

fn codex_auth(state: &Arc<AppState>, folder: &str, auth: &str) {
    let dir = commands::find_account_arc(state, folder).unwrap().state_dir;
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("auth.json"), auth).unwrap();
}

const CHATGPT: &str = r#"{"auth_mode":"chatgpt","tokens":{"id_token":"fixture.id.token","refresh_token":"fixture","account_id":"acct-fixture-9f2c"}}"#;
const KEY: &str = r#"{"auth_mode":"apikey","OPENAI_API_KEY":"sk-fixture"}"#;

/// 0.4.1: an API key is a definite answer, not "couldn't tell": a folder
/// that leaves its ChatGPT sign-in for a key leaves that Account.
#[test]
fn a_folder_that_moves_to_an_api_key_leaves_its_account() {
    let dir = tempfile::tempdir().unwrap();
    let state = codex_state(dir.path());
    let made =
        juggler_app::features::account::create_account(&state, "codex", "Work", None).unwrap();
    codex_auth(&state, &made.id, CHATGPT);
    list_impl(&state).unwrap();
    assert!(
        links(&state)[&made.id].is_some(),
        "linked to its ChatGPT account"
    );

    codex_auth(&state, &made.id, KEY);
    let listed = list_impl(&state).unwrap();
    assert_eq!(links(&state)[&made.id], None, "a key: in no Account");
    let (row, profile) = row_of(&listed, &made.id);
    assert_eq!(row.account_id, None);
    assert_eq!(row.state, "unverified", "said as key folders always were");
    assert_eq!(
        row.reason.as_deref(),
        Some("API-key sign-ins carry no account id")
    );
    assert_eq!(profile.unchecked, None, "no “couldn't check” for a key");
}

/// A key folder from the start stands alone, as it always did.
#[test]
fn a_key_folder_stands_alone() {
    let dir = tempfile::tempdir().unwrap();
    let state = codex_state(dir.path());
    let a = juggler_app::features::account::create_account(&state, "codex", "A", None).unwrap();
    let b = juggler_app::features::account::create_account(&state, "codex", "B", None).unwrap();
    codex_auth(&state, &a.id, KEY);
    codex_auth(&state, &b.id, KEY);
    let listed = list_impl(&state).unwrap();
    for id in [&a.id, &b.id] {
        let (row, profile) = row_of(&listed, id);
        assert_eq!(row.profiles.len(), 1, "never grouped with another key");
        assert_eq!(row.state, "unverified");
        assert_eq!(row.display_name, "Account unknown");
        assert_eq!(profile.unchecked, None);
        assert_eq!(links(&state)[id], None);
    }
}

/// 0.4.1: a folder alone in its Account that can't be checked keeps the
/// name and email its last read gave.
#[test]
fn a_lone_unchecked_folder_keeps_its_last_name_and_email() {
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let work = folder(&state, "Work", Some(("subject-a", "org-a")));
    let listed = list_impl(&state).unwrap();
    let (row, _) = row_of(&listed, &work);
    let (name, email) = (row.display_name.clone(), row.email.clone());
    assert_eq!(email.as_deref(), Some("y…@example.invalid"));

    std::fs::write(state_file(&state, &work), "{\"oauthAcc").unwrap();
    let listed = list_impl(&state).unwrap();
    let (row, profile) = row_of(&listed, &work);
    assert!(profile.unchecked.is_some());
    assert_eq!(row.display_name, name, "its name, as last read");
    assert_eq!(row.email, email, "its email, as last read");
}

/// A Claude Code folder `~/.claude-<word>` signed in as `subject`,
/// brought in where it is under `name`; `accepted`: the user saw the
/// name and kept it (the window's bring-in), else it was given without
/// them (a desktop profile's linked folder).
fn imported(state: &Arc<AppState>, dir: &Path, word: &str, name: &str, accepted: bool) -> String {
    let folder = dir.join(format!(".claude-{word}"));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join(".claude.json"),
        r#"{"oauthAccount":{"accountUuid":"subject-a","organizationUuid":"org-a","emailAddress":"you@example.invalid"}}"#,
    )
    .unwrap();
    juggler_app::features::account::import::account_import_mode_impl(
        state,
        "claude-code",
        folder.to_str().unwrap(),
        name,
        juggler_app::features::account::import::ImportRequest {
            in_place: true,
            accepted_name: accepted,
            ..juggler_app::features::account::import::ImportRequest::default()
        },
    )
    .unwrap()
    .account
    .id
    .as_str()
    .to_owned()
}

fn name_of(state: &Arc<AppState>, folder: &str) -> String {
    let listed = list_impl(state).unwrap();
    row_of(&listed, folder).0.display_name.clone()
}

/// AJ-E3202 req. 3 (0.4.1): an Account with no team and no plan takes the
/// name all its Apps were accepted under at import ("Work", first run's
/// found step), stored, so it reads the same after a restart.
#[test]
fn the_name_accepted_at_import_names_the_account_and_survives_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let work = imported(&state, dir.path(), "work", "Work", true);
    let again = imported(&state, dir.path(), "work-b", "Work", true);
    let listed = list_impl(&state).unwrap();
    let (row, profile) = row_of(&listed, &work);
    assert_eq!(row.profiles.len(), 2, "one sign-in, one Account");
    assert!(row.profiles.iter().any(|p| p.id == again));
    assert_eq!(profile.accepted_name.as_deref(), Some("Work"));
    assert_eq!(row.display_name, "Work");
    drop(listed);
    drop(state);

    let state = app_state(dir.path());
    assert_eq!(name_of(&state, &work), "Work", "kept across a restart");
}

#[test]
fn a_rename_wins_over_the_name_accepted_at_import() {
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let work = imported(&state, dir.path(), "work", "Work", true);
    assert_eq!(name_of(&state, &work), "Work");
    let id = links(&state)[&work].clone().unwrap();
    juggler_app::features::subscriptions::rename_impl(&state, &id, Some("Day job")).unwrap();
    assert_eq!(name_of(&state, &work), "Day job");
    juggler_app::features::subscriptions::rename_impl(&state, &id, None).unwrap();
    assert_eq!(
        name_of(&state, &work),
        "Work",
        "cleared: the accepted name again"
    );
}

/// One App on a folder the user never accepted a name for at import (a
/// name given without them, a folder made in AI Juggler): the order it
/// always had, here its masked email.
#[test]
fn an_app_not_accepted_at_import_leaves_the_account_its_usual_name() {
    // A second folder, its name given without the user.
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let work = imported(&state, dir.path(), "work", "Work", true);
    assert_eq!(name_of(&state, &work), "Work");
    imported(&state, dir.path(), "side", "Work", false);
    assert_eq!(name_of(&state, &work), "y…@example.invalid");

    // A folder made in AI Juggler, on the same sign-in.
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let work = imported(&state, dir.path(), "work", "Work", true);
    folder(&state, "Work", Some(("subject-a", "org-a")));
    assert_eq!(name_of(&state, &work), "y…@example.invalid");
}

/// A Claude app profile on the folder the user accepted as "Work" is the
/// same sign-in on a folder they named: the Account stays "Work".
#[test]
fn a_claude_app_profile_on_an_accepted_folder_keeps_its_name() {
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let work = imported(&state, dir.path(), "work", "Work", true);
    // AJ-E3210: the folder's CLI is signed in (its credential's stand-in),
    // and the profile's own records name the same sign-in.
    std::fs::write(dir.path().join(".claude-work/.credentials.json"), "{}").unwrap();
    let instance = dir.path().join("ClaudeProfiles/work");
    std::fs::create_dir_all(instance.join("claude-code-sessions/subject-a/org-a")).unwrap();
    std::fs::write(
        instance.join("claude-code-sessions/subject-a/org-a/local_1.json"),
        "{}",
    )
    .unwrap();
    let desktop = juggler_core::storage::App {
        id: juggler_core::storage::desktop_app_id("claude-app", instance.to_str()),
        kind: "desktop".into(),
        tool: "claude-code".into(),
        host_app_id: Some("claude-app".into()),
        instance_dir: instance.to_str().map(str::to_owned),
        folder_id: Some(work.clone()),
        label: None,
        hidden: false,
        keep_alive: false,
        paused_json: None,
        launch_json: None,
        sessions_json: None,
        first_seen: 1,
        added: true,
        last_seen: 1,
    };
    state
        .storage
        .lock()
        .unwrap()
        .apps()
        .put_desktop(&desktop)
        .unwrap();
    let listed = juggler_app::features::subscriptions::list_with_apps_impl(&state).unwrap();
    let (row, _) = row_of(&listed, &work);
    assert!(
        row.apps.as_ref().unwrap().contains(&desktop.id),
        "the profile is one of its Apps"
    );
    assert_eq!(row.display_name, "Work");
}

/// F-rc3c-3 (the 0.4.6 rc3c walk, parts 1–3): a Claude app profile and
/// its CLI share one folder, which holds two sign-ins: the CLI's (a
/// terminal `claude` there reads the Team seat's) and the app's own (the
/// personal plan, as its records say). Started on the folder
/// (`CLAUDE_CONFIG_DIR`), the app's Code tab runs the folder's `claude` on
/// the app's sign-in, and that `claude` writes it into the folder's
/// `.claude.json`. That write is the app's, not the CLI signing in as
/// another: the folder's CLI App stays on the Team seat's Account, and the
/// move isn't made silently on every read. Before AJ-E3210 (D-135) the
/// read moved the folder (both Apps with it) to the personal plan's
/// Account, with no record, and back on the next terminal run.
#[test]
fn a_profiles_own_sign_in_written_into_its_folder_doesnt_move_its_cli_app() {
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let shared = folder(&state, "aij-test", Some(("subject-a", "org-team")));
    let plan = folder(&state, "Personal", Some(("subject-a", "org-personal")));
    // The folder's own CLI sign-in (its credential's stand-in: AI Juggler
    // only checks that it's there), and its CLI App, the user's (a
    // terminal session ran there; here: named).
    let folder_dir = state_file(&state, &shared).parent().unwrap().to_path_buf();
    std::fs::write(folder_dir.join(".credentials.json"), "{}").unwrap();
    state
        .storage
        .lock()
        .unwrap()
        .apps()
        .upsert_cli("claude-code", &shared, 1)
        .unwrap();
    juggler_app::features::apps::rename_impl(
        &state,
        &format!("cli:{shared}"),
        Some("aij-test CLI"),
    )
    .unwrap();
    // The profile on the shared folder; its own records are under its own
    // sign-in (`claude-code-sessions/<account>/<org>`).
    let instance = dir.path().join("ClaudeProfiles/aij-test");
    let records = instance.join("claude-code-sessions/subject-a/org-personal");
    std::fs::create_dir_all(&records).unwrap();
    std::fs::write(
        records.join("local_1.json"),
        r#"{"sessionId":"local_1","cliSessionId":"00000000-0000-4000-8000-000000000001","cwd":"/w/p"}"#,
    )
    .unwrap();
    let desktop = juggler_core::storage::App {
        id: juggler_core::storage::desktop_app_id("claude-app", instance.to_str()),
        kind: "desktop".into(),
        tool: "claude-code".into(),
        host_app_id: Some("claude-app".into()),
        instance_dir: instance.to_str().map(str::to_owned),
        folder_id: Some(shared.clone()),
        label: None,
        hidden: false,
        keep_alive: false,
        paused_json: None,
        launch_json: None,
        sessions_json: None,
        first_seen: 1,
        added: true,
        last_seen: 1,
    };
    state
        .storage
        .lock()
        .unwrap()
        .apps()
        .put_desktop(&desktop)
        .unwrap();
    list_impl(&state).unwrap();
    let team = links(&state)[&shared].clone().expect("on the Team seat");
    assert_ne!(Some(&team), links(&state)[&plan].as_ref());

    // A conversation picked in the profile's Code tab: the app's `claude`
    // (entrypoint `claude-desktop`) registers in the folder and writes the
    // app's own sign-in into the folder's state file.
    std::fs::create_dir_all(folder_dir.join("sessions")).unwrap();
    std::fs::write(
        folder_dir.join("sessions/4242.json"),
        r#"{"pid":4242,"sessionId":"00000000-0000-4000-8000-000000000001","cwd":"/w/p","status":"busy","hostSessionId":"local_1","entrypoint":"claude-desktop","kind":"interactive"}"#,
    )
    .unwrap();
    std::fs::write(
        state_file(&state, &shared),
        r#"{"oauthAccount":{"accountUuid":"subject-a","organizationUuid":"org-personal","emailAddress":"you@example.invalid"}}"#,
    )
    .unwrap();
    let listed = juggler_app::features::subscriptions::list_with_apps_impl(&state).unwrap();
    assert_eq!(
        links(&state)[&shared].as_ref(),
        Some(&team),
        "the folder's CLI sign-in is still the Team seat's"
    );
    let cli = format!("cli:{shared}");
    let (row, _) = row_of(&listed, &shared);
    assert_eq!(row.account_id.as_ref(), Some(&team));
    assert!(
        row.apps.as_ref().is_some_and(|apps| apps.contains(&cli)),
        "its CLI App is listed under the Team seat: {:?}",
        row.apps
    );
}

/// An open session on folder `folder` (its launch settings made here).
fn open_session(state: &Arc<AppState>, folder: &str, cwd: &Path) -> juggler_core::model::SessionId {
    use juggler_core::model::{
        AccountId, InstanceKind, InstanceRecord, LaunchRecipe, MachineId, ProfileId, SessionId,
        SessionStatus, Timestamp,
    };
    let storage = state.storage.lock().unwrap();
    storage
        .profiles()
        .insert(&LaunchRecipe {
            id: ProfileId::new(format!("rec-{folder}")),
            name: "Main".into(),
            account: AccountId::new(folder),
            settings_overlay: Default::default(),
            default_cwd: None,
        })
        .unwrap();
    let session = SessionId::new(format!("s-{folder}"));
    storage
        .sessions()
        .insert(&InstanceRecord {
            id: session.clone(),
            conversation: None,
            profile: ProfileId::new(format!("rec-{folder}")),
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

/// 0.5.11 (the lost Account links): a state file that can't be read, and
/// a folder that isn't there (a drive not mounted), are "couldn't tell":
/// the folder keeps its Account, and its open session that Account's
/// pools. Only a definite answer moves it.
#[cfg(unix)]
#[test]
fn an_unreadable_sign_in_or_a_missing_folder_keeps_the_account_and_its_pools() {
    use juggler_app::features::pools;
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let state = app_state(dir.path());
    let work = folder(&state, "Work", Some(("subject-a", "org-a")));
    list_impl(&state).unwrap();
    let account = links(&state)[&work].clone().expect("linked");
    let session = open_session(&state, &work, dir.path());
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
    let pools_of = || -> Vec<String> {
        let mut ids: Vec<String> = pools::model::session_pools_impl(&state, session.as_str())
            .unwrap()
            .pools
            .into_iter()
            .map(|p| p.pool_id)
            .collect();
        ids.sort();
        ids
    };
    let before = pools_of();
    assert!(before.contains(&pool), "{before:?}");

    let file = state_file(&state, &work);
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o000)).unwrap();
    let listed = list_impl(&state);
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
    listed.unwrap();
    assert_eq!(links(&state)[&work].as_deref(), Some(account.as_str()));
    assert_eq!(pools_of(), before, "its pools stay");

    // The folder isn't there just now: kept too.
    let folder_dir = commands::find_account_arc(&state, &work).unwrap().state_dir;
    let away = dir.path().join("away");
    std::fs::rename(&folder_dir, &away).unwrap();
    list_impl(&state).unwrap();
    std::fs::rename(&away, &folder_dir).unwrap();
    assert_eq!(links(&state)[&work].as_deref(), Some(account.as_str()));
    assert_eq!(pools_of(), before);

    // A readable file with no sign-in still unlinks.
    std::fs::write(&file, r#"{"numStartups":1}"#).unwrap();
    list_impl(&state).unwrap();
    assert_eq!(links(&state)[&work], None, "signed out: in none");
}

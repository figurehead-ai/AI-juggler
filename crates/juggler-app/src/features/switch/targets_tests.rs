//! AJ-E213: the switch list lists each App with its own sign-in. Fixtures
//! only: temp folders, `true` standing in for the tool, a made-up Claude
//! app profile; nothing runs and no real profile is read.

use std::sync::Arc;

use super::{app_rows, terminal_refused};
use crate::features::conversations::switch_source::source_key;
use crate::features::switch::dto::SwitchTargetInfo;
use crate::state::AppState;

const NATIVE: &str = "7a2b3c4d-5e6f-4a1b-9c2d-00112233ccdd";

struct Lab {
    _dir: tempfile::TempDir,
    root: std::path::PathBuf,
    state: Arc<AppState>,
    work: String,
    home: String,
    home_recipe: String,
    /// 0.5.11: the keychain holds no item for Home's terminal (its check
    /// faked on this thread: `security`'s item-not-found; nothing runs).
    _no_item: juggler_platform::keychain::Answering,
}

/// Work and Home (beta switches on), one closed terminal conversation on
/// Work, and a Claude app profile "Home" on Home's folder. Home's tool in
/// a terminal isn't signed in (no credentials in its folder, and no
/// keychain item: 0.5.11, a keychain that can't tell is no sign-out).
fn lab() -> Lab {
    let no_item = juggler_platform::keychain::answer_on_this_thread(
        juggler_platform::keychain::Item::Missing,
    );
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let two = crate::test_support::work_and_home_switching(&root, NATIVE);
    let home = crate::commands::lock_storage_arc(&two.state)
        .unwrap()
        .accounts()
        .list()
        .unwrap()
        .into_iter()
        .find(|account| account.label == "Home")
        .unwrap()
        .id
        .to_string();
    Lab {
        _dir: dir,
        root,
        state: two.state,
        work: two.work,
        home,
        home_recipe: two.home_recipe,
        _no_item: no_item,
    }
}

impl Lab {
    /// The Claude app profile "Home" on Home's folder, one of the user's
    /// Apps (named, as the user's Add makes it one): its place id.
    fn home_app(&self) -> String {
        let id = crate::features::places::remember_test_profile(
            &self.state,
            &self.root,
            "Home",
            Some(&self.home),
        )
        .0;
        crate::features::apps::rename_impl(&self.state, &id, Some("Home")).unwrap();
        id
    }

    /// An ended AI Juggler terminal session on Home's folder: something
    /// counts under its CLI App, so that is one of the user's Apps (D-84).
    fn terminal_session_on_home(&self) {
        let session = crate::test_support::instance(
            "s-home",
            &self.home_recipe,
            juggler_core::model::SessionStatus::Finished,
            self.root.join("site"),
        );
        crate::commands::lock_storage_arc(&self.state)
            .unwrap()
            .sessions()
            .insert(&session)
            .unwrap();
    }

    /// Home's tool signed in in a terminal too (a credentials file there;
    /// only its presence is read).
    fn sign_in_home_terminal(&self) {
        let dir = self
            .state
            .accounts_dir()
            .join(juggler_adapters::CLAUDE_CODE_ID)
            .join(&self.home);
        std::fs::write(dir.join(".credentials.json"), "{}").unwrap();
    }

    fn key(&self) -> String {
        source_key(&self.work, NATIVE)
    }

    /// Home's rows, in the list's order.
    fn home_rows(&self) -> Vec<SwitchTargetInfo> {
        super::switch_targets_impl(&self.state, &self.key())
            .unwrap()
            .into_iter()
            .filter(|row| row.account_id == self.home)
            .collect()
    }
}

/// R1, R2: a signed-in Claude app profile and its folder's signed-out
/// terminal are two rows, each its own App by id, each with its own
/// sign-in; the signed-out one shows no room and is never suggested.
#[test]
fn r1_r2_a_profile_and_its_signed_out_terminal_are_two_rows_each_with_its_own_sign_in() {
    let lab = lab();
    let app = lab.home_app();
    lab.terminal_session_on_home();
    let rows = lab.home_rows();
    assert_eq!(rows.len(), 2, "one row per App: {rows:?}");
    let (desktop, cli) = (&rows[0], &rows[1]);
    assert_eq!(desktop.place_id.as_deref(), Some(app.as_str()));
    assert_eq!(desktop.app_id, app);
    assert!(
        !desktop.signed_out,
        "the profile is signed in (its records)"
    );
    assert_eq!(desktop.filtered_reason, None, "the profile is suggestable");
    assert_eq!(cli.place_id, None);
    assert_eq!(cli.app_id, juggler_core::storage::cli_app_id(&lab.home));
    assert!(cli.signed_out, "the terminal isn't signed in");
    assert!(!cli.suggested, "a signed-out App is never suggested");
    assert!(
        cli.top_factors
            .iter()
            .chain(cli.factors.iter().map(|(words, _)| words))
            .all(|words| !juggler_core::ranking::is_room_words(words)),
        "no account's room on a signed-out App: {cli:?}"
    );
    // The terminal the switch would refuse says so, and where it is signed in.
    let why = cli.filtered_reason.as_deref().unwrap_or_default();
    assert!(
        why.contains("signs in through") && why.contains("Claude app · Home"),
        "{why}"
    );
    // At most one row of an account is the suggestion, never a signed-out one.
    assert!(rows.iter().filter(|row| row.suggested).count() <= 1);
}

/// R1 (D-84): a folder only the profile holds, with nothing under its CLI
/// App, is that profile's: one row, the profile, never "Claude Code CLI ·
/// Home", an App the user doesn't have (the 0.4.6 RC walk K3).
#[test]
fn r1_a_folder_only_the_profile_holds_is_one_row_the_profile() {
    let lab = lab();
    let app = lab.home_app();
    let rows = lab.home_rows();
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].place_id.as_deref(), Some(app.as_str()));
    assert_eq!(rows[0].app_id, app);
}

/// R4: an account's Apps sit together; signed in, the one of the same
/// kind as where the conversation is (a terminal here) comes first.
#[test]
fn r4_an_accounts_apps_rank_together_the_signed_in_first_then_the_same_kind() {
    let lab = lab();
    let app = lab.home_app();
    lab.terminal_session_on_home();
    // Signed out in a terminal: the profile first.
    let rows = lab.home_rows();
    assert_eq!(rows[0].place_id.as_deref(), Some(app.as_str()));
    // Both signed in: the terminal first (the conversation is in one), and
    // neither carries a refusal.
    lab.sign_in_home_terminal();
    let rows = lab.home_rows();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].place_id, None, "{rows:?}");
    assert_eq!(rows[1].place_id.as_deref(), Some(app.as_str()));
    assert!(
        rows.iter()
            .all(|row| !row.signed_out && row.filtered_reason.is_none())
    );
    assert!(rows.iter().filter(|row| row.suggested).count() <= 1);
    // Together in the whole list: nothing else between them.
    let all = super::switch_targets_impl(&lab.state, &lab.key()).unwrap();
    let at: Vec<usize> = all
        .iter()
        .enumerate()
        .filter(|(_, row)| row.account_id == lab.home)
        .map(|(index, _)| index)
        .collect();
    assert_eq!(at, vec![at[0], at[0] + 1]);
}

/// R4 (the order, unit): signed in first, then the source's kind, then as
/// listed (the desktop Apps by when they were seen last).
#[test]
fn r4_app_rows_order() {
    let apps = [
        ("a".to_owned(), "A".to_owned()),
        ("b".to_owned(), "B".to_owned()),
    ];
    let order = |signed_out, from_desktop| -> Vec<Option<String>> {
        app_rows(&apps, Some(signed_out), from_desktop)
            .into_iter()
            .map(|(place, _)| place)
            .collect()
    };
    let (a, b) = (Some("a".to_owned()), Some("b".to_owned()));
    assert_eq!(order(true, false), vec![a.clone(), b.clone(), None]);
    assert_eq!(order(true, true), vec![a.clone(), b.clone(), None]);
    assert_eq!(order(false, false), vec![None, a.clone(), b.clone()]);
    assert_eq!(order(false, true), vec![a, b, None]);
    // A folder with no desktop App: its CLI App alone, with its sign-in.
    assert_eq!(app_rows(&[], Some(true), false), vec![(None, true)]);
    // A folder whose CLI App isn't one of the user's: its desktop Apps only.
    assert_eq!(app_rows(&apps, None, false).len(), 2);
    // Only a signed-out terminal beside an App of its tool is refused.
    assert!(terminal_refused("Home", Some(&"Claude app · Home".to_owned()), true).is_some());
    assert!(terminal_refused("Home", Some(&"Claude app · Home".to_owned()), false).is_none());
    assert!(terminal_refused("Home", None, true).is_none());
}

/// R3: picking a desktop App's row continues in Desktop, a CLI App's in a
/// terminal; the terminal row the list greys is refused by the switch in
/// the same words.
#[test]
fn r3_the_row_picked_decides_where_it_continues() {
    use crate::features::switch::execute::destination_of;
    assert_eq!(
        destination_of(None, Some("app:claude-app:x")),
        Some("desktop")
    );
    assert_eq!(
        destination_of(Some("cli"), Some("app:claude-app:x")),
        Some("desktop")
    );
    assert_eq!(destination_of(None, None), Some("cli"));
    assert_eq!(destination_of(Some("desktop"), None), Some("desktop"));

    let lab = lab();
    lab.home_app();
    lab.terminal_session_on_home();
    let rows = lab.home_rows();
    let cli = rows.iter().find(|row| row.place_id.is_none()).unwrap();
    let refused = crate::features::switch::execute::switch_execute_core(
        &lab.state,
        &lab.key(),
        &lab.home_recipe,
        "stop-now",
        None,
        &[],
        "manual",
        &[],
        None,
        None,
        None,
    )
    .unwrap_err()
    .to_string();
    assert!(
        refused.contains(cli.filtered_reason.as_deref().unwrap()),
        "the switch refuses the greyed row in its words: {refused}"
    );
    // The preflight of the desktop row names that App.
    let desktop = rows.iter().find(|row| row.place_id.is_some()).unwrap();
    let preflight = crate::features::switch::preflight::switch_preflight_in(
        &lab.state,
        &lab.key(),
        &lab.home_recipe,
        desktop.place_id.as_deref(),
    )
    .unwrap();
    assert_eq!(
        preflight.destinations.desktop.map(|d| d.place_id),
        desktop.place_id.clone()
    );
}

/// R5: the 0.4.1 qualifier's field is gone from what the window reads.
#[test]
fn r5_no_desktop_field_on_a_target() {
    let lab = lab();
    lab.home_app();
    lab.terminal_session_on_home();
    for row in lab.home_rows() {
        let wire = serde_json::to_value(&row).unwrap();
        assert!(wire.get("desktop").is_none(), "{wire}");
        assert!(wire.get("signed_out").is_some());
        assert!(wire.get("app_id").is_some());
    }
}

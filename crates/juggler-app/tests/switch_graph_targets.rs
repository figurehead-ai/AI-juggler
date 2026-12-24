//! AJ-E209 integration: the badged ranked switch targets (§Q6 with
//! the switch extensions; badges never "lossless", cross-Provider
//! always Beta + Drop list), the Switch Graph A→B→A timeline
//! (the switch back, resumable nodes, the S-F9 hop note, D-13-ready
//! ids), the graph's Export pack action through the AJ-E208 GLOBAL
//! redaction policy (unset blocks; Strip leaves zero canary bytes),
//! and ranking determinism (same inputs → same order + same
//! explanation).

// Test crates are pragmatic by policy (QUALITY.md §2: tests excepted).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]
#![cfg(unix)]

#[path = "support/set_up.rs"]
mod set_up;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use juggler_adapter::AdapterRegistry;
use juggler_adapters::{CLAUDE_CODE_ID, ClaudeCodeAdapter, FAKE_HARNESS_ID, FakeHarnessAdapter};
use juggler_app::state::AppState;
#[path = "../../juggler-supervisor/tests/fixtures/stand_in.rs"]
mod stand_in;

fn claude_stub(dir: &Path) -> PathBuf {
    let path = dir.join("claude-stub");
    stand_in::write(
        &path,
        // Written whole, then moved into place: a reader never sees it
        // half-written (the same fix as parked_reset's stub).
        "#!/bin/sh\nprintf '%s\\n' \"$@\" > \"$CLAUDE_CONFIG_DIR/last-args.tmp\" && mv \"$CLAUDE_CONFIG_DIR/last-args.tmp\" \"$CLAUDE_CONFIG_DIR/last-args\"\n",
    );
    path
}

/// Claude + the fake harness (a registered second Provider, so a
/// cross-Provider target can rank — no real vendor anything).
fn app_state(dir: &Path) -> Arc<AppState> {
    let stub = claude_stub(dir);
    let mut registry = AdapterRegistry::new();
    let claude = Arc::new(ClaudeCodeAdapter::with_bin(&stub));
    registry.register(claude.clone());
    registry.register_handover(claude);
    registry.register(Arc::new(FakeHarnessAdapter::new(dir.join("fake-harness"))));
    let state = Arc::new(AppState::init_with_registry(dir.join("app-data"), registry).unwrap());
    // D-127: these rows are about ranking and readiness, not about which
    // switches are tested yet: beta switches are on, so every route lists.
    juggler_app::settings_policy::app_setting_set_impl(
        &state,
        juggler_app::features::validation::BETA_SWITCHES_KEY,
        "1",
    )
    .unwrap();
    state
}

fn config_dir_of(state: &Arc<AppState>, account_id: &str) -> PathBuf {
    state.accounts_dir().join(CLAUDE_CODE_ID).join(account_id)
}

/// A non-empty `.credentials.json` marks the account signed-in — a
/// test marker file under the temp state dir, never a real
/// credential.
fn sign_in(state: &Arc<AppState>, account_id: &str) {
    std::fs::write(
        config_dir_of(state, account_id).join(".credentials.json"),
        r#"{"stub":true}"#,
    )
    .unwrap();
}

fn transcript_of(state: &Arc<AppState>, account_id: &str, cwd: &str, native: &str) -> PathBuf {
    config_dir_of(state, account_id)
        .join("projects")
        .join(juggler_adapter::handover::mangled_dir(cwd))
        .join(format!("{native}.jsonl"))
}

fn append_turn(path: &Path, uuid: &str, role: &str, text: &str, cwd: &str) {
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .unwrap();
    writeln!(
        file,
        "{{\"type\":\"{role}\",\"uuid\":\"{uuid}\",\"cwd\":\"{cwd}\",\"message\":{{\"role\":\"{role}\",\"content\":\"{text}\"}}}}"
    )
    .unwrap();
}

fn seed_transcript(path: &Path, cwd: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, String::new()).unwrap();
    append_turn(path, "u1", "user", "start the storefront work", cwd);
    append_turn(path, "u2", "assistant", " scaffold laid out", cwd);
}

/// Launches A (claude stub) with a seeded transcript and waits for
/// the setup stub write (the race guard from the E207 fixture).
struct LaunchedSource {
    state: Arc<AppState>,
    cwd: String,
    session_id: String,
    transcript: PathBuf,
}

fn launch_source(work: &Path) -> LaunchedSource {
    let state = app_state(work);
    let project_dir = work.join("storefront");
    std::fs::create_dir_all(&project_dir).unwrap();
    let cwd = project_dir.to_string_lossy().into_owned();

    let account_a = set_up::set_up(
        &state,
        juggler_app::features::account::create_account(&state, CLAUDE_CODE_ID, "Work Max", None)
            .unwrap(),
    );
    let profile_a =
        juggler_app::features::profile::create_profile(&state, &account_a.id, "Main", None, None)
            .unwrap();
    let launched =
        juggler_app::features::launch::launch_profile(&state, &profile_a.id, Some(cwd.clone()))
            .unwrap();
    {
        let setup_args = config_dir_of(&state, &account_a.id).join("last-args");
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while !setup_args.is_file() {
            assert!(std::time::Instant::now() < deadline, "setup stub never ran");
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }
    let transcript = transcript_of(
        &state,
        &account_a.id,
        &cwd,
        "5e5e5e5e-0000-4000-8000-000000000005",
    );
    seed_transcript(&transcript, &cwd);
    {
        let storage = state.storage.lock().unwrap();
        let mut record = storage
            .sessions()
            .get(&juggler_core::model::SessionId::new(
                launched.session_id.clone(),
            ))
            .unwrap();
        record.transcript_ref = Some(juggler_core::model::TranscriptRef {
            path: transcript.clone(),
            native_id: Some("5e5e5e5e-0000-4000-8000-000000000005".to_owned()),
        });
        storage.sessions().update(&record).unwrap();
    }
    LaunchedSource {
        state,
        cwd,
        session_id: launched.session_id,
        transcript,
    }
}

#[test]
fn switch_targets_rank_badge_and_explain_never_lossless() {
    // 0.5.11: the keychain holds no item for the folders not signed in (its check faked on
    // this thread: `security`'s item-not-found; nothing runs).
    let _no_item = juggler_platform::keychain::answer_on_this_thread(
        juggler_platform::keychain::Item::Missing,
    );
    let work = tempfile::tempdir().unwrap();
    let source = launch_source(work.path());
    let state = &source.state;

    // A second same-Provider account (signed in) and a cross-Provider
    // account on the fake harness (left logged out — the filtered-row
    // contract carries its badge + Drop list all the same).
    let account_b = set_up::set_up(
        state,
        juggler_app::features::account::create_account(state, CLAUDE_CODE_ID, "Personal", None)
            .unwrap(),
    );
    let account_c = set_up::set_up(
        state,
        juggler_app::features::account::create_account(state, FAKE_HARNESS_ID, "Zed Lab", None)
            .unwrap(),
    );
    sign_in(state, &account_b.id);
    juggler_app::features::profile::create_profile(state, &account_b.id, "Main", None, None)
        .unwrap();
    juggler_app::features::profile::create_profile(state, &account_c.id, "Main", None, None)
        .unwrap();

    let targets =
        juggler_app::features::switch::targets::switch_targets_impl(state, &source.session_id)
            .unwrap();
    assert!(
        !targets.is_empty(),
        "the ranked destinations exist: {targets:?}"
    );

    // The source's own launch settings are never a destination.
    let labels: Vec<&str> = targets
        .iter()
        .map(|target| target.account_label.as_str())
        .collect();
    assert_eq!(labels, ["Personal", "Zed Lab"], "ranked then cross");

    // Same-Provider survivor: scored, explained (top-2 factor words,
    // plus the honest headroom-unknown note when quota is missing),
    // exactly one Suggested overall.
    let row_b = targets
        .iter()
        .find(|t| t.account_label == "Personal")
        .unwrap();
    assert!(row_b.score.is_some(), "survivor carries its §Q6 score");
    assert!(!row_b.cross_provider);
    assert!(!row_b.top_factors.is_empty() && row_b.top_factors.len() <= 3);
    assert_eq!(
        targets.iter().filter(|target| target.suggested).count(),
        1,
        "suggest-only: exactly one top survivor"
    );

    // Cross-Provider: Beta ALWAYS (D-11), Drop list mandatory, honest
    // hard-filter reason visible — and never "lossless" anywhere.
    let row_c = targets
        .iter()
        .find(|t| t.account_label == "Zed Lab")
        .unwrap();
    assert!(row_c.cross_provider);
    assert!(
        row_c.badge.contains("Beta"),
        "cross-Provider badge carries Beta: {}",
        row_c.badge
    );
    assert!(!row_c.drops.is_empty(), "the badge's honest companion");
    assert_eq!(
        row_c.filtered_reason.as_deref(),
        Some("Signed out: sign in to it first")
    );
    // E210 flips cells green only from a live run: Claude → Claude passed
    // every area live (file history last, the c2c suite of 2026-11-18,
    // D-127); a pair to another tool hasn't.
    assert!(row_b.validated, "claude → claude passed every area live");
    assert!(!row_c.validated, "a cross-Provider row isn't validated");
    for target in &targets {
        assert!(
            !target.badge.to_lowercase().contains("lossless"),
            "badge never lossless: {}",
            target.badge
        );
    }

    // Determinism: same inputs → same order + same explanation.
    let again =
        juggler_app::features::switch::targets::switch_targets_impl(state, &source.session_id)
            .unwrap();
    assert_eq!(targets, again, "ranking is deterministic");
}

/// The 0.2 walk (F1): the targets came in the order the accounts were
/// added, so a held-back one could head the list. They come in the
/// ranking's order: survivors first, held-back ones last.
#[test]
fn switch_targets_come_in_the_rankings_order() {
    // 0.5.11: the keychain holds no item for the folder not signed in (its check faked on
    // this thread: `security`'s item-not-found; nothing runs).
    let _no_item = juggler_platform::keychain::answer_on_this_thread(
        juggler_platform::keychain::Item::Missing,
    );
    let work = tempfile::tempdir().unwrap();
    let source = launch_source(work.path());
    let state = &source.state;
    // Added first, but signed out: held back.
    let first = set_up::set_up(
        state,
        juggler_app::features::account::create_account(state, CLAUDE_CODE_ID, "Added first", None)
            .unwrap(),
    );
    let second = set_up::set_up(
        state,
        juggler_app::features::account::create_account(state, CLAUDE_CODE_ID, "Added second", None)
            .unwrap(),
    );
    sign_in(state, &second.id);
    juggler_app::features::profile::create_profile(state, &first.id, "Main", None, None).unwrap();
    juggler_app::features::profile::create_profile(state, &second.id, "Main", None, None).unwrap();

    let targets =
        juggler_app::features::switch::targets::switch_targets_impl(state, &source.session_id)
            .unwrap();
    let labels: Vec<&str> = targets
        .iter()
        .map(|target| target.account_label.as_str())
        .collect();
    assert_eq!(
        labels,
        ["Added second", "Added first"],
        "ranked, not as added"
    );
    assert!(targets[1].filtered_reason.is_some());
    // The preflight names the target's account, for its room (the one
    // runway the UI reads, as Home does).
    let profile = targets[0].recipe_id.clone();
    let preflight = juggler_app::features::switch::preflight::switch_preflight_impl(
        state,
        &source.session_id,
        &profile,
    )
    .unwrap();
    assert_eq!(preflight.target_account, second.id);
}

/// 0.3.4, the maintainer's walk: acme-max read "Ready", then the
/// switch refused it ("hasn't been set up"). A target the switch's own
/// launch check would refuse is held back in the list, with its words
/// and a way to finish its setup, and never suggested.
#[test]
fn a_target_whose_first_run_isnt_done_is_offered_and_the_switch_finishes_it() {
    // 0.3.5, the maintainer's walk: every profile is a Claude app
    // profile, whose Code tab never does Claude Code's terminal first run,
    // and 0.3.4 held them all back as "not set up".
    let work = tempfile::tempdir().unwrap();
    let source = launch_source(work.path());
    let state = &source.state;
    let fresh = juggler_app::features::account::create_account(
        state,
        CLAUDE_CODE_ID,
        "Claude app profile",
        None,
    )
    .unwrap();
    let ready = set_up::set_up(
        state,
        juggler_app::features::account::create_account(state, CLAUDE_CODE_ID, "Ready", None)
            .unwrap(),
    );
    let mut fresh_profile = None;
    for account in [&fresh, &ready] {
        sign_in(state, &account.id);
        let profile =
            juggler_app::features::profile::create_profile(state, &account.id, "Main", None, None)
                .unwrap();
        if account.id == fresh.id {
            fresh_profile = Some(profile);
        }
    }
    let file = config_dir_of(state, &fresh.id).join(".claude.json");
    let before = "{\n  \"numStartups\": 4,\n  \"hasCompletedOnboarding\": false\n}\n";
    std::fs::write(&file, before).unwrap();

    let targets =
        juggler_app::features::switch::targets::switch_targets_impl(state, &source.session_id)
            .unwrap();
    let offered = targets
        .iter()
        .find(|t| t.account_label == "Claude app profile")
        .unwrap();
    assert_eq!(offered.filtered_reason, None, "offered, not refused");
    assert_eq!(offered.held_back, None);
    assert!(offered.first_run, "its row says the switch finishes it");
    let fine = targets.iter().find(|t| t.account_label == "Ready").unwrap();
    assert!(!fine.first_run);
    // Checking the switch writes nothing.
    juggler_app::features::switch::preflight::switch_preflight_impl(
        state,
        &source.session_id,
        &fresh_profile.as_ref().unwrap().id,
    )
    .unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), before);
    // The switch the user starts finishes it, that key alone, and goes on.
    juggler_app::features::switch::execute::switch_execute_impl(
        state,
        &source.session_id,
        &fresh_profile.unwrap().id,
        "stop-now",
        None,
        &[],
    )
    .unwrap();
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        before.replace("false", "true")
    );
}

#[test]
fn a_target_never_signed_in_is_held_back() {
    let work = tempfile::tempdir().unwrap();
    let source = launch_source(work.path());
    let state = &source.state;
    let blank =
        juggler_app::features::account::create_account(state, CLAUDE_CODE_ID, "Blank", None)
            .unwrap();
    sign_in(state, &blank.id);
    juggler_app::features::profile::create_profile(state, &blank.id, "Main", None, None).unwrap();
    let _ = std::fs::remove_file(config_dir_of(state, &blank.id).join(".claude.json"));
    let targets =
        juggler_app::features::switch::targets::switch_targets_impl(state, &source.session_id)
            .unwrap();
    let held = targets.iter().find(|t| t.account_label == "Blank").unwrap();
    let words = held.filtered_reason.as_deref().unwrap_or_default();
    assert!(words.contains("isn't signed in"), "{words}");
    assert!(!held.first_run);
}

/// 0.4: a Claude app profile used in its Code tab signs in through the
/// app, so its folder has no terminal sign-in; it's offered, not held
/// back, its switch continues in the app, and a terminal is refused in
/// words (never a terminal that opens on a sign-in).
#[test]
fn a_claude_app_profile_signed_in_through_the_app_is_offered_and_continues_there() {
    // 0.5.11: the keychain holds no item for its terminal (its check faked on
    // this thread: `security`'s item-not-found; nothing runs).
    let _no_item = juggler_platform::keychain::answer_on_this_thread(
        juggler_platform::keychain::Item::Missing,
    );
    use juggler_app::features::places::{book, with_book};
    let work = tempfile::tempdir().unwrap();
    let source = launch_source(work.path());
    let state = &source.state;
    let code_tab =
        juggler_app::features::account::create_account(state, CLAUDE_CODE_ID, "Code tab", None)
            .unwrap();
    let profile =
        juggler_app::features::profile::create_profile(state, &code_tab.id, "Main", None, None)
            .unwrap();
    let folder = config_dir_of(state, &code_tab.id);
    std::fs::write(
        folder.join(".claude.json"),
        "{\n  \"hasCompletedOnboarding\": true\n}\n",
    )
    .unwrap();
    // No terminal sign-in at all: no .credentials.json in the folder.
    let _ = std::fs::remove_file(folder.join(".credentials.json"));
    let held =
        juggler_app::features::switch::targets::switch_targets_impl(state, &source.session_id)
            .unwrap();
    let before = held.iter().find(|t| t.account_label == "Code tab").unwrap();
    assert!(
        before.filtered_reason.is_some(),
        "without a known app profile it's held back for its sign-in"
    );

    // The Claude app profile AI Juggler knows on that folder.
    let instance = work.path().join("Profiles/code-tab");
    std::fs::create_dir_all(&instance).unwrap();
    with_book(state, |b| {
        b.places.insert(
            book::place_id("claude-app", Some(&instance)),
            book::KnownPlace {
                app_id: "claude-app".into(),
                name: "Claude".into(),
                instance: Some("code-tab".into()),
                bundle: work.path().join("Claude.app"),
                exe: work.path().join("Claude.app/Contents/MacOS/Claude"),
                given: Some(instance.clone()),
                instance_dir: Some(instance.clone()),
                account_id: Some(code_tab.id.to_string()),
                conversations: Vec::new(),
                seen_ms: 1,
                keep_alive: false,
                paused: None,
                found: false,
                users: true,
                declined: false,
            },
        );
    })
    .unwrap();

    let targets =
        juggler_app::features::switch::targets::switch_targets_impl(state, &source.session_id)
            .unwrap();
    let offered = targets
        .iter()
        .find(|t| t.account_label == "Code tab")
        .unwrap();
    assert_eq!(offered.filtered_reason, None, "offered, not held back");
    assert_eq!(offered.held_back, None);

    let preflight = juggler_app::features::switch::preflight::switch_preflight_impl(
        state,
        &source.session_id,
        &profile.id,
    )
    .unwrap();
    let where_to = &preflight.destinations;
    assert!(where_to.desktop.is_some(), "it continues in the app");
    let why = where_to.cli_why_not.as_deref().unwrap_or_default();
    assert!(why.contains("signs in through"), "{why}");

    let refused = juggler_app::features::switch::execute::switch_execute_to(
        state,
        &source.session_id,
        &profile.id,
        "stop-now",
        "cli",
    )
    .unwrap_err()
    .to_string();
    assert!(refused.contains("signs in through"), "{refused}");
}

#[test]
fn graph_renders_the_round_trip_and_hop_note() {
    let work = tempfile::tempdir().unwrap();
    let source = launch_source(work.path());
    let state = &source.state;

    let account_b = set_up::set_up(
        state,
        juggler_app::features::account::create_account(state, CLAUDE_CODE_ID, "Personal", None)
            .unwrap(),
    );
    let account_c = set_up::set_up(
        state,
        juggler_app::features::account::create_account(state, CLAUDE_CODE_ID, "Lab", None).unwrap(),
    );
    let profile_b =
        juggler_app::features::profile::create_profile(state, &account_b.id, "Main", None, None)
            .unwrap();
    let profile_c =
        juggler_app::features::profile::create_profile(state, &account_c.id, "Main", None, None)
            .unwrap();

    // A → B (transplant), B → A (switch-back), A → C: three hops.
    let switched = juggler_app::features::switch::execute::switch_execute_impl(
        state,
        &source.session_id,
        &profile_b.id,
        "stop-now",
        None,
        &[],
    )
    .unwrap();
    let b_transcript = transcript_of(
        state,
        &account_b.id,
        &source.cwd,
        "5e5e5e5e-0000-4000-8000-000000000005",
    );
    append_turn(
        &b_transcript,
        "b1",
        "user",
        "fixed the login bug",
        &source.cwd,
    );
    let returned = juggler_app::features::switch::back::switch_back_execute_impl(
        state,
        &switched.session_id,
        &[],
        true,
    )
    .unwrap();
    juggler_app::features::switch::execute::switch_execute_impl(
        state,
        &returned.session_id,
        &profile_c.id,
        "stop-now",
        None,
        &[],
    )
    .unwrap();

    let project_id = {
        let storage = state.storage.lock().unwrap();
        storage
            .projects()
            .by_root(&std::fs::canonicalize(&source.cwd).unwrap())
            .unwrap()
            .expect("project recorded")
            .id
            .to_string()
    };
    let works =
        juggler_app::features::switch::graph::switch_graph_overview_impl(state, &project_id)
            .unwrap();
    assert_eq!(works.len(), 1, "one work item");
    let timeline = &works[0];

    // The travel: out, back, out again — labelled in plain words
    // (AJ-E1535: what carried, never "transplant F1" or "switch-back ↺").
    assert_eq!(timeline.edges.len(), 3, "three hops");
    for edge in &timeline.edges {
        assert!(
            !edge.label.contains("transplant")
                && !edge.label.contains('↺')
                && !edge.label.contains("F1"),
            "plain words: {}",
            edge.label
        );
    }
    assert!(!timeline.edges[0].label.is_empty());
    assert!(
        timeline.edges[1].label.starts_with("Switched back · "),
        "the return is marked: {}",
        timeline.edges[1].label
    );
    assert!(timeline.edges[1].switch_back);
    assert!(!timeline.edges[2].label.is_empty());
    // A same-tool switch copies the whole session: no handover to open.
    assert!(
        timeline.edges.iter().all(|edge| edge.handover.is_none()),
        "no handover line on a same-tool edge"
    );

    // S-F9: the cumulative hop line informs, never blocks.
    assert!(
        timeline
            .hop_note
            .as_deref()
            .is_some_and(|note| note.contains("3 switches")),
        "hop note present: {:?}",
        timeline.hop_note
    );

    // Nodes: resumable where the transcript survives, labelled with
    // real accounts; ids stay machine-qualified-ready (D-13).
    assert!(timeline.epochs.iter().any(|node| node.resumable));
    for node in &timeline.epochs {
        assert!(!node.id.is_empty() && !node.account_label.is_empty());
        assert!(!node.provider.is_empty() && !node.kind.is_empty());
    }
    for edge in &timeline.edges {
        assert!(!edge.from.is_empty() && !edge.label.is_empty());
    }
    // No fork in a linear A→B→A→C travel: nothing collapsed.
    assert_eq!(timeline.collapsed, 0);
}

#[test]
fn pack_export_blocks_until_policy_then_strips_the_canary() {
    let work = tempfile::tempdir().unwrap();
    let source = launch_source(work.path());
    let state = &source.state;

    // The canary rides a real turn (never a live key; the E202
    // guard's own canary shape).
    append_turn(
        &source.transcript,
        "k1",
        "user",
        "rotate the key sk-live-DO-NOT-SHIP-9876543210 now",
        &source.cwd,
    );

    let account_b = set_up::set_up(
        state,
        juggler_app::features::account::create_account(state, CLAUDE_CODE_ID, "Personal", None)
            .unwrap(),
    );
    let profile_b =
        juggler_app::features::profile::create_profile(state, &account_b.id, "Main", None, None)
            .unwrap();
    juggler_app::features::switch::execute::switch_execute_impl(
        state,
        &source.session_id,
        &profile_b.id,
        "stop-now",
        None,
        &[],
    )
    .unwrap();

    // The A epoch (the source side of the recorded edge).
    let epoch_a = {
        let storage = state.storage.lock().unwrap();
        let graph = storage.switch_graph();
        let project = storage
            .projects()
            .by_root(&std::fs::canonicalize(&source.cwd).unwrap())
            .unwrap()
            .expect("project recorded");
        let work_row = graph.works_for_project(&project.id).unwrap()[0].id.clone();
        graph.edges_for_work(&work_row).unwrap()[0]
            .from_epoch
            .to_string()
    };

    // Unset GLOBAL policy blocks the standalone export — exactly like
    // switches; no default is ever applied for the user.
    let blocked =
        juggler_app::features::packs::export::pack_export_impl(state, &epoch_a).unwrap_err();
    assert!(
        blocked
            .to_string()
            .contains("Choose what happens to keys and passwords first"),
        "an unset policy blocks the export"
    );

    juggler_app::features::redaction::redaction_policy_set_global_impl(state, Some("strip"))
        .unwrap();
    let path = juggler_app::features::packs::export::pack_export_impl(state, &epoch_a)
        .unwrap()
        .path;
    let dir = PathBuf::from(&path);
    assert!(dir.is_dir(), "the pack directory is written");
    assert!(dir.join("manifest.json").is_file(), "manifest present");

    // Zero canary bytes across the WHOLE export (E202's always-on
    // guard would have refused the write otherwise — this is the
    // belt to its braces).
    let mut files = vec![dir.clone()];
    let mut scanned = 0;
    while let Some(entry) = files.pop() {
        for child in std::fs::read_dir(&entry).unwrap().flatten() {
            let child = child.path();
            if child.is_dir() {
                files.push(child);
            } else {
                scanned += 1;
                let bytes = std::fs::read(&child).unwrap();
                assert!(
                    !bytes.windows(7).any(|window| window == b"sk-live"),
                    "canary survived in {}",
                    child.display()
                );
            }
        }
    }
    assert!(scanned >= 2, "manifest + conversation scanned: {scanned}");
}

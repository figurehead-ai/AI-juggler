//! AJ-E210 app integration: the validation matrix read side
//! (Settings → Beta), the human-run dogfood-cell record path
//! (persisted, restart-pinned), and the badge flow — the ranked
//! switch targets derive their badge + validated state from the SAME
//! matrix (one source, no drift), a failing cell lowers the
//! advertised ceiling into the UI, and unknown pairs are refused
//! (cells are recorded, never invented).

// Test crates are pragmatic by policy (QUALITY.md §2: tests excepted).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]
#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::sync::Arc;

use juggler_adapter::AdapterRegistry;
use juggler_adapters::{CLAUDE_CODE_ID, ClaudeCodeAdapter, FakeHarnessAdapter};
use juggler_app::state::AppState;
#[path = "../../juggler-supervisor/tests/fixtures/stand_in.rs"]
mod stand_in;
#[path = "../../juggler-adapters/tests/zcode_fixture/mod.rs"]
mod zcode_fixture;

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

fn app_state(dir: &Path) -> Arc<AppState> {
    let stub = claude_stub(dir);
    let mut registry = AdapterRegistry::new();
    let claude = Arc::new(ClaudeCodeAdapter::with_bin(&stub));
    registry.register(claude.clone());
    registry.register_handover(claude);
    registry.register(Arc::new(FakeHarnessAdapter::new(dir.join("fake-harness"))));
    Arc::new(AppState::init_with_registry(dir.join("app-data"), registry).unwrap())
}

/// A launched claude source session with a seeded transcript (the
/// ranked-targets read side needs a real session).
fn launched_source(state: &Arc<AppState>, work: &Path) -> String {
    let project_dir = work.join("proj");
    std::fs::create_dir_all(&project_dir).unwrap();
    let cwd = project_dir.to_string_lossy().into_owned();
    let account =
        juggler_app::features::account::create_account(state, CLAUDE_CODE_ID, "Work Max", None)
            .unwrap();
    let profile =
        juggler_app::features::profile::create_profile(state, &account.id, "Main", None, None)
            .unwrap();
    let launched =
        juggler_app::features::launch::launch_profile(state, &profile.id, Some(cwd.clone()))
            .unwrap();
    let config = state
        .accounts_dir()
        .join(CLAUDE_CODE_ID)
        .join(account.id.as_str());
    let setup_args = config.join("last-args");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while !setup_args.is_file() {
        assert!(std::time::Instant::now() < deadline, "setup stub never ran");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let transcript = config
        .join("projects")
        .join(juggler_adapter::handover::mangled_dir(&cwd))
        .join("native-9.jsonl");
    std::fs::create_dir_all(transcript.parent().unwrap()).unwrap();
    std::fs::write(&transcript, String::new()).unwrap();
    {
        let storage = state.storage.lock().unwrap();
        let mut record = storage
            .sessions()
            .get(&juggler_core::model::SessionId::new(
                launched.session_id.clone(),
            ))
            .unwrap();
        record.transcript_ref = Some(juggler_core::model::TranscriptRef {
            path: transcript,
            native_id: Some("native-9".to_owned()),
        });
        storage.sessions().update(&record).unwrap();
    }
    launched.session_id
}

#[test]
fn matrix_reads_honestly_and_cells_persist_across_restart() {
    let work = tempfile::tempdir().unwrap();
    let state = app_state(work.path());

    // The read side: 17 rows (6 of them the same tool through another
    // service, AJ-E1601), everything honestly unvalidated with open beta
    // debt.
    let rows = juggler_app::features::validation::validation_matrix_impl(&state).unwrap();
    assert_eq!(rows.len(), 17);
    let claude = rows
        .iter()
        .find(|row| row.from == "claude-code" && row.to == "claude-code")
        .unwrap();
    assert!(claude.ci_green && claude.mechanism_green);
    // D-127: validated exactly when every part was decided in the lab;
    // the words never say "proven".
    let decided =
        juggler_handover::register::embedded().pair_validated("claude-code", "claude-code");
    assert_eq!(claude.validated, decided);
    assert_eq!(
        claude.badge.ends_with(" · Beta"),
        !decided,
        "{}",
        claude.badge
    );
    for row in &rows {
        assert!(!row.badge.to_lowercase().contains("lossless"));
        assert!(
            !row.badge.to_lowercase().contains("proven"),
            "{}",
            row.badge
        );
        assert!(
            !row.status.to_lowercase().contains("proven"),
            "{}",
            row.status
        );
        if !row.ci_green {
            assert!(!row.notes.is_empty(), "unproven rows say why");
        }
    }

    // The record path: unknown pairs are refused, never invented.
    let refused = juggler_app::features::validation::validation_dogfood_record_impl(
        &state,
        "claude-code",
        "made-up-cli",
        "pass",
        "2026-10-16",
        "tiny",
        "aa",
        "bb",
        "note",
    );
    assert!(refused.is_err(), "unknown pair refused");
    // Unknown verdict too.
    assert!(
        juggler_app::features::validation::validation_dogfood_record_impl(
            &state,
            "claude-code",
            "claude-code",
            "maybe",
            "2026-10-16",
            "tiny",
            "aa",
            "bb",
            "n",
        )
        .is_err()
    );

    // A FAILING cell on the real-CI row: the advertised ceiling drops
    // one level, everywhere the badge is derived.
    juggler_app::features::validation::validation_dogfood_record_impl(
        &state,
        "claude-code",
        "claude-code",
        "fail",
        "2026-10-16",
        "monorepo",
        "sha-src",
        "sha-dst",
        "S-F4: rules ring lost",
    )
    .unwrap();
    let rows = juggler_app::features::validation::validation_matrix_impl(&state).unwrap();
    let claude = rows
        .iter()
        .find(|row| row.from == "claude-code" && row.to == "claude-code")
        .unwrap();
    assert_eq!(claude.advertised, "F2", "F3 lowered one level");
    assert_eq!(
        claude.badge,
        "Same conversation, another account (a check failed) · Beta"
    );
    assert_eq!(claude.dogfood.as_ref().unwrap().verdict, "fail");
    assert!(claude.status.contains("promises one level less"));

    // Persistence: the cell is restart-pinned (same data dir, fresh
    // process state).
    let data_dir = work.path().join("app-data");
    drop(state);
    let registry = {
        let mut registry = AdapterRegistry::new();
        registry.register(Arc::new(ClaudeCodeAdapter::new()));
        registry
    };
    let reopened = Arc::new(AppState::init_with_registry(data_dir, registry).unwrap());
    let rows = juggler_app::features::validation::validation_matrix_impl(&reopened).unwrap();
    let claude = rows
        .iter()
        .find(|row| row.from == "claude-code" && row.to == "claude-code")
        .unwrap();
    assert_eq!(claude.advertised, "F2", "the fail survives the restart");
}

#[test]
fn switch_target_badges_derive_from_the_recorded_cells() {
    let work = tempfile::tempdir().unwrap();
    let state = app_state(work.path());
    let source = launched_source(&state, work.path());
    let account_b =
        juggler_app::features::account::create_account(&state, CLAUDE_CODE_ID, "Personal", None)
            .unwrap();
    std::fs::write(
        state
            .accounts_dir()
            .join(CLAUDE_CODE_ID)
            .join(account_b.id.as_str())
            .join(".credentials.json"),
        r#"{"stub":true}"#,
    )
    .unwrap();
    juggler_app::features::profile::create_profile(&state, &account_b.id, "Main", None, None)
        .unwrap();

    // D-127: a switch not decided live in every part isn't listed at all
    // (no "Not proven yet" row) until the user turns on beta switches.
    let offered = juggler_handover::validation::pair_cell("claude-code", "claude-code")
        .unwrap()
        .validated();
    let targets =
        juggler_app::features::switch::targets::switch_targets_impl(&state, &source).unwrap();
    assert_eq!(
        targets.iter().any(|t| t.account_label == "Personal"),
        offered,
        "listed exactly when validated"
    );
    if offered {
        return; // the rest is about a beta switch's words
    }
    juggler_app::settings_policy::app_setting_set_impl(
        &state,
        juggler_app::features::validation::BETA_SWITCHES_KEY,
        "1",
    )
    .unwrap();

    // Turned on: the same-provider target reads the researched badge,
    // marked Beta.
    let targets =
        juggler_app::features::switch::targets::switch_targets_impl(&state, &source).unwrap();
    let target = targets
        .iter()
        .find(|t| t.account_label == "Personal")
        .unwrap();
    assert_eq!(target.badge, "Same conversation, another account · Beta");
    assert!(!target.validated);

    // A PASSING cell on the real-CI row no longer graduates the badge
    // by itself (AJ-E808): every area must also PASS in the fidelity
    // register, on the installed versions — and today none does. The
    // ranked rows read the same matrix (one source, no drift).
    juggler_app::features::validation::validation_dogfood_record_impl(
        &state,
        "claude-code",
        "claude-code",
        "pass",
        "2026-10-16",
        "tiny",
        "sha-src",
        "sha-dst",
        "target answered the pre-switch question",
    )
    .unwrap();
    let targets =
        juggler_app::features::switch::targets::switch_targets_impl(&state, &source).unwrap();
    let target = targets
        .iter()
        .find(|t| t.account_label == "Personal")
        .unwrap();
    assert_eq!(target.badge, "Same conversation, another account · Beta");
    assert!(!target.validated, "one live cell is not the register");

    // A later FAIL replaces it: the ceiling lowers INTO the ranked
    // rows (the honest recovery — badges follow evidence).
    juggler_app::features::validation::validation_dogfood_record_impl(
        &state,
        "claude-code",
        "claude-code",
        "fail",
        "2026-10-17",
        "tiny",
        "sha-src",
        "sha-dst",
        "S-F6: target launch failed",
    )
    .unwrap();
    let targets =
        juggler_app::features::switch::targets::switch_targets_impl(&state, &source).unwrap();
    let target = targets
        .iter()
        .find(|t| t.account_label == "Personal")
        .unwrap();
    // F3 lowered one level (AJ-E1543: a same-tool transplant is F3).
    assert_eq!(
        target.badge,
        "Same conversation, another account (a check failed) · Beta"
    );
    assert!(!target.validated);
}

/// AJ-E1605 R6 (D-127's extension, rewritten 2026-11-28): a switch into
/// ZCode isn't validated live yet, so it isn't offered by default; with
/// beta switches on (Settings › Beta) it is listed, labelled Beta in plain
/// words, and never "Not proven yet".
#[test]
fn a_switch_into_zcode_is_hidden_until_beta_switches_are_on() {
    use std::os::unix::fs::PermissionsExt;
    let work = tempfile::tempdir().unwrap();
    let dir = work.path();
    let stub = claude_stub(dir);
    let runtime = dir.join("bin/ZCode");
    std::fs::create_dir_all(runtime.parent().unwrap()).unwrap();
    std::fs::write(&runtime, "#!/bin/sh\necho '0.16.9'\n").unwrap();
    std::fs::set_permissions(&runtime, std::fs::Permissions::from_mode(0o755)).unwrap();
    let engine = zcode_fixture::app(&dir.join("Applications"), "dev.zcode.app");
    let mut registry = AdapterRegistry::new();
    let claude = Arc::new(ClaudeCodeAdapter::with_bin(&stub));
    registry.register(claude.clone());
    registry.register_handover(claude);
    registry.register(Arc::new(
        juggler_adapters::ZCodeAdapter::with_engine(engine)
            .with_runtime(runtime)
            .with_home(dir.join("home")),
    ));
    let state = Arc::new(AppState::init_with_registry(dir.join("app-data"), registry).unwrap());
    let source = launched_source(&state, dir);
    let zcode = juggler_app::features::account::create_account(
        &state,
        juggler_adapters::ZCODE_ID,
        "GLM Pro",
        None,
    )
    .unwrap();
    juggler_app::features::profile::create_profile(&state, &zcode.id, "Main", None, None).unwrap();
    assert!(
        !juggler_handover::validation::pair_cell("claude-code", "zcode")
            .unwrap()
            .validated(),
        "the pair isn't validated live yet"
    );

    // Off (the default): not offered at all.
    let targets =
        juggler_app::features::switch::targets::switch_targets_impl(&state, &source).unwrap();
    assert!(
        !targets.iter().any(|t| t.account_label == "GLM Pro"),
        "an unvalidated ZCode route is hidden by default"
    );

    // On, in Settings › Beta: listed, labelled Beta, never "Not proven yet".
    juggler_app::settings_policy::app_setting_set_impl(
        &state,
        juggler_app::features::validation::BETA_SWITCHES_KEY,
        "1",
    )
    .unwrap();
    let targets =
        juggler_app::features::switch::targets::switch_targets_impl(&state, &source).unwrap();
    let target = targets
        .iter()
        .find(|t| t.account_label == "GLM Pro")
        .expect("listed once beta switches are on");
    assert!(!target.validated);
    assert!(target.badge.ends_with(" · Beta"), "{}", target.badge);
    let words = format!("{target:?}");
    assert!(!words.contains("Not proven"), "{words}");
}

use super::*;
use std::collections::HashSet;
use std::path::Path;

fn root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn every_entry_is_complete_with_a_short_stable_id() {
    let mut ids = HashSet::new();
    for entry in registry::ENTRIES {
        let id = entry.prompt.id;
        assert!(ids.insert(id), "{id}: one entry per id");
        assert!(
            !id.is_empty()
                && id.len() <= 28
                && id.bytes().all(|b| b.is_ascii_lowercase() || b == b'-'),
            "{id}: short, lowercase, dashes only (the walks' log names it)"
        );
        for (what, text) in [
            ("title", entry.title),
            ("why", entry.why),
            ("if_declined", entry.if_declined),
            ("offered_again", entry.offered_again),
            ("background", entry.background),
        ] {
            assert!(!text.trim().is_empty(), "{id}: {what} is empty");
        }
        assert!(!entry.triggers.is_empty(), "{id}: names its code paths");
        if cfg!(target_os = "macos") {
            let dialog = juggler_platform::os_prompt::dialog(entry.prompt.kind, "AI Juggler");
            assert!(dialog.is_some(), "{id}: the system's words");
        }
    }
}

/// Every gated path is named, and names a function its file has.
#[test]
fn every_trigger_names_a_function_in_its_file() {
    for entry in registry::ENTRIES {
        for trigger in entry.triggers {
            let parts = trigger.split_once(':');
            assert!(parts.is_some(), "{trigger}: file:function");
            let (file, function) = parts.unwrap();
            let text = std::fs::read_to_string(root().join(file));
            assert!(text.is_ok(), "{}: {file} is there", entry.prompt.id);
            let text = text.unwrap();
            assert!(
                text.contains(&format!("fn {function}("))
                    || text.contains(&format!("fn {function}<")),
                "{}: {file} has fn {function}",
                entry.prompt.id
            );
        }
    }
}

/// The committed registry (`docs/design/os-prompts.md`, PAT-OSP-1) lists
/// every entry with every trigger: the code and the doc never drift.
#[test]
fn the_design_doc_lists_every_entry_and_its_triggers() {
    let doc = std::fs::read_to_string(root().join("docs/design/os-prompts.md")).unwrap();
    for entry in registry::ENTRIES {
        let id = entry.prompt.id;
        assert!(doc.contains(&format!("`{id}`")), "{id} in the registry doc");
        for trigger in entry.triggers {
            assert!(doc.contains(trigger), "{id}: {trigger} in the registry doc");
        }
    }
}

/// Background work never prompts: a session that waits (or a watch, on
/// from the start) shows no notification until the entry is primed.
#[test]
fn background_notifications_wait_until_primed() {
    let ledger = juggler_platform::os_prompt::MemoryLedger::default();
    let shown = Mutex::new(0);
    let show = |_: &crate::features::notifications::Outgoing| *shown.lock().unwrap() += 1;
    let outgoing = crate::features::notifications::Outgoing {
        id: 1,
        title: "payments-api".to_owned(),
        body: "Waiting for you".to_owned(),
        sound: false,
    };
    let gate = juggler_platform::os_prompt::Gate::new(&ledger);
    assert!(!notify::deliver(gate, &outgoing, &show));
    assert_eq!(*shown.lock().unwrap(), 0, "nothing shown, so nothing asked");
    ledger.set_primed(registry::NOTIFICATIONS.id);
    assert!(notify::deliver(gate, &outgoing, &show));
    assert_eq!(*shown.lock().unwrap(), 1);
}

#[test]
fn a_program_that_isnt_ours_starts_without_the_gate() {
    let command = std::process::Command::new("/bin/echo");
    assert!(helper_may_start(&command));
}

#[test]
fn the_click_words_say_the_button_and_the_switch() {
    assert_eq!(click_words("Allow", None), "Click Allow.");
    assert_eq!(click_words("", None), "Nothing: it's a notice.");
    let to_settings = click_words(
        "Open System Settings",
        Some("System Settings › Privacy & Security › Accessibility"),
    );
    assert!(
        to_settings.starts_with("Click Open System Settings, then turn on "),
        "{to_settings}"
    );
}

#[test]
fn the_list_offers_only_what_this_setup_can_use_and_never_a_built_in_silence() {
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::bare_state(dir.path().to_path_buf());
    let list = list_impl(&state);
    assert_eq!(list.len(), registry::ENTRIES.len());
    for info in &list {
        assert!(
            ["allowed", "not_allowed", "not_asked", "asked"].contains(&info.status.as_str()),
            "{}: {}",
            info.id,
            info.status
        );
        if info.never_shown {
            assert!(!info.needed, "{}: never offered", info.id);
        }
    }
    // No project in a protected folder, no Link, no desktop app: none of
    // their prompts is offered (D-127).
    for id in [
        "documents",
        "desktop",
        "downloads",
        "app-data",
        "local-network",
        "automation-app-links",
        "automation-terminal",
    ] {
        let info = list.iter().find(|info| info.id == id).unwrap();
        assert!(!info.needed, "{id} isn't needed by an empty setup");
    }
}

#[test]
fn an_entry_built_never_to_be_shown_cant_be_primed() {
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::bare_state(dir.path().to_path_buf());
    for id in ["keychain", "first-open"] {
        let entry = registry::entry(id).unwrap();
        assert!(prime_call(&state, entry, Presence::Primed).is_err(), "{id}");
    }
}

/// Without the window's sheet installed (a test run), a click's call is
/// Not now: nothing asks, nothing is marked.
#[test]
fn not_now_without_a_window_asks_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::bare_state(dir.path().to_path_buf());
    let entry = registry::entry("automation-app-links").unwrap();
    let outcome = prime_call(&state, entry, juggler_platform::os_prompt::user()).unwrap();
    assert_eq!(outcome.result, "not_now");
    assert_eq!(
        outcome.words,
        format!("Nothing was asked. {}", entry.offered_again)
    );
}

/// 0.5.2 G33 (RW1 K3: the Notifications sheet came back after every Not
/// now, seven times): Not now is remembered for an entry offered again
/// from its setting. A use elsewhere (a reminder's Set, a watch's Watch)
/// asks nothing more and goes on; only the setting asks again. An entry
/// offered again at its next use asks there, as its words say.
#[test]
fn not_now_is_remembered_until_the_setting_asks_again() {
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::bare_state(dir.path().to_path_buf());
    let notifications = registry::entry("notifications").unwrap();
    assert_eq!(notifications.again, registry::Again::Setting);
    assert!(!said_not_now(&state, "notifications"));
    // No window in a test: the sheet's answer is Not now.
    let first = request_impl(&state, notifications, Asked::ByUse).unwrap();
    assert_eq!(first.result, "not_now");
    assert!(said_not_now(&state, "notifications"), "Not now is kept");
    assert!(
        !asks_again(notifications, Asked::ByUse, true),
        "a reminder's Set after Not now shows no sheet"
    );
    assert!(
        asks_again(notifications, Asked::FromSetting, true),
        "Settings › Notifications asks again"
    );
    let again = request_impl(&state, notifications, Asked::ByUse).unwrap();
    assert_eq!(again.result, "not_now");
    assert!(
        again.words.contains("Settings › Notifications"),
        "{}",
        again.words
    );
    let links = registry::entry("automation-app-links").unwrap();
    assert_eq!(links.again, registry::Again::NextUse);
    assert!(
        asks_again(links, Asked::ByUse, true),
        "a link's next use asks again"
    );
    assert!(asks_again(notifications, Asked::ByUse, false), "never said");
}

/// The registry's `again` and its words agree: an entry offered again
/// from its setting names the place; one offered at its next use says so.
#[test]
fn each_entry_is_offered_again_as_its_words_say() {
    for entry in registry::ENTRIES.iter().filter(|entry| !entry.never_shown) {
        let from_setting = entry.offered_again.contains("Settings ›");
        assert_eq!(
            entry.again == registry::Again::Setting,
            from_setting,
            "{}: {}",
            entry.prompt.id,
            entry.offered_again
        );
    }
}

/// 0.5.2 G36 (RW1 V4, AJ-E1555 R3): Bot's helper's first start brings no
/// dialog from the system, so its sheet promises none and draws none; a
/// helper that changed on disk may be asked about, and its sheet says so.
#[test]
fn the_helper_s_sheet_says_a_dialog_comes_only_when_one_will() {
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::bare_state(dir.path().to_path_buf());
    let first = info(&state, registry::entry("helper").unwrap());
    assert!(!first.dialog_follows);
    assert!(
        first.dialog.is_none(),
        "no picture of a dialog that won't come"
    );
    assert!(first.system_says.is_empty());
    let changed = info(&state, registry::entry("helper-changed").unwrap());
    assert!(changed.dialog_follows);
    for entry in registry::ENTRIES
        .iter()
        .filter(|entry| entry.prompt.id != "helper")
    {
        assert!(dialog_follows(entry), "{}", entry.prompt.id);
    }
}

/// 0.5.2 G36: the helper's sheet ends with what came of its start (the
/// probe), never the system's "If you allowed it… If not…".
#[test]
fn the_helper_s_outcome_says_what_happened() {
    use crate::features::ai::models::recommend::{AppleAi, HostChip, MacFacts};
    let entry = registry::entry("helper").unwrap();
    let not_yet = helper_outcome(registry::HELPER, None);
    assert!(
        not_yet
            .words
            .starts_with("Bot's helper hasn't answered yet"),
        "{}",
        not_yet.words
    );
    assert!(!not_yet.words.contains("If you allowed it"));
    let mut mac = MacFacts {
        chip: HostChip::AppleNewer,
        memory_gb: 16,
        free_disk_bytes: 1,
        apple_ai: AppleAi::On,
    };
    let started = helper_outcome(registry::HELPER, Some(&mac));
    assert_eq!(started.words, entry.after);
    mac.apple_ai = AppleAi::Blocked;
    let stopped = helper_outcome(registry::HELPER, Some(&mac));
    assert_eq!(stopped.words, entry.if_declined);
    assert!(is_helper("helper") && is_helper("helper-changed") && !is_helper("notifications"));
}

/// 0.5.1 F28: after Not now the sheet says where (or when) it's offered
/// again: one sentence, a Settings place or the next use that asks.
#[test]
fn not_now_says_where_it_is_offered_again() {
    for entry in registry::ENTRIES.iter().filter(|entry| !entry.never_shown) {
        let again = entry.offered_again;
        assert!(again.ends_with('.'), "{}: one sentence", entry.prompt.id);
        assert!(
            again.contains("Settings ›")
                || again.starts_with("It asks again the next time")
                || again.starts_with("Open the app yourself"),
            "{}: a place in Settings or the next use that asks: {again}",
            entry.prompt.id
        );
    }
    assert!(
        registry::entry("notifications")
            .unwrap()
            .offered_again
            .contains("Settings › Notifications")
    );
    assert!(
        registry::entry("helper")
            .unwrap()
            .offered_again
            .contains("Settings › AI › Models")
    );
}

/// AJ-E1555 (was AJ-E3822's rename): a helper set up before whose
/// signature changed doesn't start unannounced: its next start waits for
/// the `helper-changed` sheet, once, and priming that is enough.
#[test]
fn a_changed_helper_waits_for_its_one_sheet() {
    use juggler_platform::os_prompt::{Gate, Ledger, MemoryLedger};
    let ledger = MemoryLedger::default();
    ledger.set_primed(registry::HELPER.id);
    let gate = Gate::new(&ledger);
    assert!(helper_start_through(gate, false), "unchanged: as before");
    assert!(
        !helper_start_through(gate, true),
        "changed: the helper waits for the user to be told"
    );
    assert_eq!(helper_prompt(gate, true).id, registry::HELPER_CHANGED.id);
    ledger.set_primed(registry::HELPER_CHANGED.id);
    assert!(helper_start_through(gate, true), "told once: it starts");
    assert_eq!(helper_prompt(gate, true).id, registry::HELPER.id);
}

/// AJ-E1555 R1: the "differs" prompt is needed only when the helper's
/// signature on disk differs from the one last opened: never for a
/// helper never opened here, never because a Dev build's data folder sits
/// beside ours, and no longer once the changed one opened.
#[test]
fn helper_changed_only_when_its_signature_on_disk_differs() {
    assert!(
        !signature_changed(None, Some("team:A")),
        "never opened here"
    );
    assert!(!signature_changed(Some("team:A"), Some("team:A")));
    assert!(
        !signature_changed(Some("team:A"), None),
        "unreadable: not claimed"
    );
    assert!(signature_changed(Some("team:A"), Some("file:00ff")));

    let dir = tempfile::tempdir().unwrap();
    // A Dev build's data folder beside ours changes nothing.
    std::fs::create_dir_all(
        dir.path()
            .join(crate::edition::Edition::Dev.data_dir_name()),
    )
    .unwrap();
    let state = crate::test_support::bare_state(dir.path().join("AI Juggler Nightly"));
    let helper = dir.path().join("juggler-helper-fixture");
    std::fs::write(&helper, b"build one").unwrap();
    assert!(
        !helper_changed_at(&state, &helper),
        "never opened: the first-start entry covers it"
    );
    note_opened(&state, &helper);
    assert!(!helper_changed_at(&state, &helper), "the one last opened");
    std::fs::write(&helper, b"build two").unwrap();
    assert!(helper_changed_at(&state, &helper), "an update replaced it");
    state
        .storage
        .lock()
        .unwrap()
        .app_settings()
        .set("os_prompt_primed:helper-changed", "1")
        .unwrap();
    note_opened(&state, &helper);
    assert!(
        !helper_changed_at(&state, &helper),
        "opened: the same again"
    );
    assert_eq!(
        state
            .app_setting("os_prompt_primed:helper-changed")
            .as_deref(),
        Some("0"),
        "the next change is told again"
    );
}

/// AJ-E1555 R2: every entry's sheet words are real: its title isn't
/// repeated as its why, and no outcome body is a placeholder or a state
/// word, whatever the system says.
#[test]
fn every_sheet_says_something_real() {
    use juggler_platform::os_prompt::Status;
    const PLACEHOLDERS: &[&str] = &[
        "",
        "Asked.",
        "Asked",
        "Allowed",
        "Allowed.",
        "Not allowed.",
        "Done.",
    ];
    for entry in registry::ENTRIES {
        let id = entry.prompt.id;
        assert_ne!(entry.title.trim(), entry.why.trim(), "{id}: title repeated");
        for words in [
            entry.title,
            entry.why,
            entry.if_declined,
            entry.offered_again,
            entry.after,
        ] {
            assert!(!PLACEHOLDERS.contains(&words.trim()), "{id}: {words:?}");
        }
        for status in [
            Status::Allowed,
            Status::NotAllowed,
            Status::NotAsked,
            Status::Asked,
        ] {
            let body = outcome_words(entry, status);
            assert!(
                !PLACEHOLDERS.contains(&body.trim()),
                "{id} {status:?}: {body:?}"
            );
            assert!(
                body.split_whitespace().count() >= 4,
                "{id} {status:?}: {body:?}"
            );
            assert_ne!(
                body.trim(),
                entry.title.trim(),
                "{id}: the title as its body"
            );
        }
    }
}

/// 0.5.4 H24 (the PL1 walk): the link's sheet pictured macOS asking to
/// control "the app". Told the app a link goes to, the picture names it as
/// the system will ("Claude", with its bundle id); the registry's other
/// prompts, and an app the table doesn't have, stay as they are.
#[test]
fn the_link_s_sheet_names_the_app_it_goes_to() {
    let named = registry::to_app(registry::APP_LINKS, "claude-app");
    assert_eq!(
        named.id,
        registry::APP_LINKS.id,
        "the same entry, primed once"
    );
    assert_eq!(
        named.kind,
        Kind::Automation(juggler_platform::os_prompt::Target {
            bundle_id: "com.anthropic.claudefordesktop",
            name: "Claude",
        })
    );
    assert_eq!(
        registry::to_app(registry::APP_LINKS, "no-such-app"),
        registry::APP_LINKS
    );
    assert_eq!(
        registry::to_app(registry::TERMINAL, "claude-app"),
        registry::TERMINAL,
        "a prompt with its own app keeps it"
    );
    if !cfg!(target_os = "macos") {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::bare_state(dir.path().to_path_buf());
    let entry = registry::entry(registry::APP_LINKS.id).unwrap();
    let info = info_of(&state, entry, named);
    let dialog = info.dialog.expect("the system's dialog, pictured");
    assert!(
        dialog.title.ends_with("wants access to control “Claude”."),
        "{}",
        dialog.title
    );
    assert!(
        info.system_says.contains("“Claude”"),
        "{}",
        info.system_says
    );
    assert!(
        !info.system_says.contains("the app"),
        "{}",
        info.system_says
    );
    // The registry's own row (setup's card) is unchanged.
    assert!(
        info_of(&state, entry, entry.prompt)
            .system_says
            .contains("“the app”")
    );
}

/// 0.5.4 H24 (the PL1 walk: Not now to a move's link sheet, then its Undo
/// showed the same sheet at once): Not now holds at every use for the rest
/// of the run, an entry offered again at its next use included; its own
/// setting still asks, and the next start may offer it again.
#[test]
fn not_now_holds_for_the_rest_of_the_run() {
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::bare_state(dir.path().to_path_buf());
    let links = registry::entry(registry::APP_LINKS.id).unwrap();
    assert!(!said_not_now_this_run(&state, links.prompt.id));
    // No window in a test: the sheet's answer is Not now.
    let first = request_for(&state, links, Asked::ByUse, Some("claude-app")).unwrap();
    assert_eq!(first.result, "not_now");
    assert!(said_not_now_this_run(&state, links.prompt.id));
    assert!(
        !asks_again_now(links, Asked::ByUse, true, true),
        "Undo after Not now shows no sheet"
    );
    assert!(
        asks_again_now(links, Asked::FromSetting, true, true),
        "its setting asks"
    );
    assert!(
        asks_again_now(links, Asked::ByUse, true, false),
        "the next start offers it at its next use again"
    );
    let again = request_for(&state, links, Asked::ByUse, Some("claude-app")).unwrap();
    assert_eq!(again.result, "not_now");
    assert_eq!(
        again.words,
        format!("Nothing was asked. {}", links.offered_again)
    );
    // Another data folder (another AI Juggler) wasn't told.
    let other = tempfile::tempdir().unwrap();
    let elsewhere = crate::test_support::bare_state(other.path().to_path_buf());
    assert!(!said_not_now_this_run(&elsewhere, links.prompt.id));
}

/// 0.5.4 H30 (after H24): the sheet before Go to's, Open's and a
/// hand-off's link pictured macOS asking to control "the app": those
/// clicks sent by pid alone. Now each carries the App's id to
/// `send_app_link`: a known App is named as the system will ("Claude"),
/// and a pid whose App the desktop apps' table doesn't have keeps the
/// registry row's placeholder, honestly (never another app's name).
#[test]
fn a_click_s_link_sheet_names_its_app_or_says_the_app() {
    let entry = registry::entry(registry::APP_LINKS.id).unwrap();
    let named = app_link_prompt("claude-app");
    assert_eq!(named, registry::to_app(registry::APP_LINKS, "claude-app"));
    assert_eq!(named.id, entry.prompt.id, "the same entry, primed once");
    let unknown = app_link_prompt("no-such-app");
    assert_eq!(unknown, registry::APP_LINKS, "the row as it is");
    if cfg!(target_os = "macos") {
        let dir = tempfile::tempdir().unwrap();
        let state = crate::test_support::bare_state(dir.path().to_path_buf());
        let sheet = info_of(&state, entry, named);
        let dialog = sheet.dialog.expect("the system's dialog, pictured");
        assert!(
            dialog.title.ends_with("control “Claude”."),
            "{}",
            dialog.title
        );
        assert!(
            !sheet.system_says.contains("the app"),
            "{}",
            sheet.system_says
        );
        let fallback = info_of(&state, entry, unknown);
        let dialog = fallback.dialog.expect("the system's dialog, pictured");
        assert!(
            dialog.title.ends_with("control “the app”."),
            "{}",
            dialog.title
        );
        // What's primed, the title and why stay the row's.
        assert_eq!(sheet.id, fallback.id);
        assert_eq!(sheet.title, fallback.title);
        assert_eq!(sheet.why, fallback.why);
    }
    // No click sends a link with the placeholder: each goes through
    // `send_app_link` with its App's id (a move's link is sent in the
    // background only, after its own sheet named the App, H24).
    for (file, sends) in [
        (
            "crates/juggler-app/src/features/conversations/goto.rs",
            true,
        ),
        ("crates/juggler-app/src/features/places/handoff.rs", true),
        (
            "crates/juggler-app/src/features/places/open_session.rs",
            false,
        ),
        ("crates/juggler-app/src/features/places/reach.rs", false),
    ] {
        let text = std::fs::read_to_string(root().join(file)).unwrap();
        assert!(!text.contains("APP_LINKS"), "{file}: the placeholder row");
        assert!(
            !text.contains("os_prompt::send_link("),
            "{file}: by pid alone"
        );
        assert_eq!(
            text.contains("send_app_link(app, pid, link)"),
            sends,
            "{file}"
        );
    }
}

/// 0.5.8 RC (the guard): a project on a removable, external or network
/// volume is read by no background reader until the other-disk entry is
/// primed: the session's branch (`.git`, `HEAD`), the project's icon (its
/// folder listed, the file opened), its repository (`.git/config`) and
/// git itself. A second internal volume reads at once, with no
/// explanation. Real files are there to read in every case, so a reader
/// that skips the gate returns them and fails this test.
#[test]
fn every_background_reader_of_a_project_on_another_disk_waits_for_its_entry() {
    use juggler_platform::os_prompt::{Mount, Mounts, set_mounts_for_tests};
    // A 1x1 PNG.
    const PNG: &[u8] = &[
        0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F,
        0x15, 0xC4, 0x89, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00,
        0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49,
        0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
    ];
    fn project_on(disk: &Path) -> std::path::PathBuf {
        let project = disk.join("shop");
        std::fs::create_dir_all(project.join(".git")).unwrap();
        std::fs::create_dir_all(project.join("build")).unwrap();
        std::fs::write(project.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
        std::fs::write(
            project.join(".git/config"),
            "[remote \"origin\"]\n\turl = git@github.com:acme/shop.git\n",
        )
        .unwrap();
        std::fs::write(project.join("build/icon.png"), PNG).unwrap();
        project
    }
    let reads = |project: &Path| {
        (
            crate::worktree::branch_of(project),
            crate::features::projects::icon::find_icon_cached(project).is_some(),
            crate::features::projects::backfill::repo_identity(project).is_some(),
        )
    };
    let read_all = (Some("main".to_owned()), true, true);
    let nothing = (None, false, false);

    let external = tempfile::tempdir().unwrap();
    let network = tempfile::tempdir().unwrap();
    let inside = tempfile::tempdir().unwrap();
    let on_external = project_on(external.path());
    let on_network = project_on(network.path());
    let on_inside = project_on(inside.path());
    // A real repository on the removable disk, for git's status.
    let repo = external.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    let init = crate::worktree::git_command()
        .unwrap()
        .arg("-C")
        .arg(&repo)
        .args(["init", "-q"])
        .output()
        .unwrap();
    assert!(init.status.success(), "the fixture's git init runs");
    let mount = |at: &Path, name: &str, held: bool, network: bool| Mount {
        at: at.to_path_buf(),
        name: name.to_owned(),
        held,
        network,
    };
    set_mounts_for_tests(Some(Mounts::Known(vec![
        mount(Path::new("/"), "Macintosh HD", false, false),
        mount(external.path(), "Dev", true, false),
        mount(network.path(), "projects", true, true),
        mount(inside.path(), "Inside", false, false),
    ])));

    // Nothing primed (no ledger installed in a test): held, nothing read.
    for project in [&on_external, &on_network] {
        assert_eq!(reads(project), nothing, "{}", project.display());
        assert!(!may_read(project));
        assert_eq!(crate::worktree::repo_root(project), None, "git waits too");
    }
    // git's status waits too, and the held answer isn't remembered.
    assert_eq!(crate::worktree::refresh_status(&repo), None);
    // A second internal volume: read at once.
    assert_eq!(
        reads(&on_inside),
        read_all,
        "an internal volume never waits"
    );

    // Primed: every reader reads.
    let ledger = juggler_platform::os_prompt::MemoryLedger::default();
    ledger.set_primed(registry::REMOVABLE_VOLUMES.id);
    struct NotNow;
    impl juggler_platform::os_prompt::Primer for NotNow {
        fn ask(&self, _: Prompt) -> Answer {
            Answer::NotNow
        }
        fn told(&self, _: Prompt, _: &Outcome) {}
    }
    os_prompt::install(Box::new(ledger), Box::new(NotNow));
    for project in [&on_external, &on_network] {
        assert!(may_read(project));
        assert_eq!(reads(project), read_all, "{}", project.display());
    }
    // Without a restart: read again at once (within the 2 s a status is
    // kept), the status is there, so the held one wasn't kept.
    assert!(
        crate::worktree::refresh_status(&repo).is_some(),
        "primed: git's status fills in at once"
    );
    set_mounts_for_tests(None);
}

/// The other-disk explanation names its disks, plainly.
#[test]
fn the_other_disk_words_name_the_disks() {
    let why = registry::ENTRIES
        .iter()
        .find(|entry| entry.prompt.id == registry::REMOVABLE_VOLUMES.id)
        .unwrap()
        .why;
    assert!(why.starts_with("AI Juggler reads your projects on another disk ({disks})"));
    assert!(
        disk_why(why, &["Dev"])
            .starts_with("AI Juggler reads your projects on another disk (Dev):")
    );
    assert!(disk_why(why, &["Dev", "Work", "NAS"]).contains("another disk (Dev, Work and NAS):"));
    assert!(disk_why(why, &[]).starts_with("AI Juggler reads your projects on another disk:"));
    assert!(
        why.ends_with("{system} will ask once."),
        "the system named at run time"
    );
    assert!(
        disk_why(why, &["Dev"]).ends_with(&format!(
            "{} will ask once.",
            juggler_platform::computer::system_word()
        )),
        "never the placeholder on screen"
    );
}

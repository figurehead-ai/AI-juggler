use super::*;
use std::path::Path;
use std::sync::Mutex;

type Kept = MemoryLedger;

/// A primer that answers `answer` and logs, in order, what happened.
struct Sheet {
    answer: Answer,
    log: Mutex<Vec<String>>,
}

impl Sheet {
    fn new(answer: Answer) -> Self {
        Self {
            answer,
            log: Mutex::new(Vec::new()),
        }
    }

    fn note(&self, line: String) {
        self.log.lock().unwrap().push(line);
    }

    fn log(&self) -> Vec<String> {
        self.log.lock().unwrap().clone()
    }
}

impl Primer for Sheet {
    fn ask(&self, prompt: Prompt) -> Answer {
        self.note(format!("sheet {}", prompt.id));
        self.answer
    }

    fn told(&self, prompt: Prompt, outcome: &Outcome) {
        self.note(format!("told {} {}", prompt.id, outcome.status.as_str()));
    }
}

/// A ledger with nothing primed and a sheet that answers `answer`.
fn fresh(answer: Answer) -> (Kept, Sheet) {
    (Kept::default(), Sheet::new(answer))
}

const ACCESS: Prompt = Prompt {
    id: "accessibility",
    kind: Kind::Accessibility,
};

#[test]
fn the_sheet_comes_before_the_call_and_the_outcome_after() {
    let (ledger, sheet) = fresh(Answer::Continue);
    let gated = Gate::new(&ledger).through(
        ACCESS,
        Presence::User(&sheet),
        &|| {
            (!sheet.log().iter().any(|l| l == "call"))
                .then_some(Status::NotAsked)
                .or(Some(Status::NotAllowed))
        },
        || sheet.note("call".to_owned()),
    );
    assert_eq!(
        sheet.log(),
        [
            "sheet accessibility",
            "call",
            "told accessibility not_allowed"
        ]
    );
    assert!(matches!(gated, Gated::Called { .. }));
    assert!(ledger.primed("accessibility"), "Continue primes the entry");
}

#[test]
fn not_now_never_calls_and_never_primes() {
    let (ledger, sheet) = fresh(Answer::NotNow);
    let gated = Gate::new(&ledger).through(ACCESS, Presence::User(&sheet), &|| None, || {
        sheet.note("call".to_owned());
    });
    assert_eq!(gated, Gated::NotNow);
    assert_eq!(sheet.log(), ["sheet accessibility"]);
    assert!(!ledger.primed("accessibility"));
}

#[test]
fn background_work_never_prompts_until_primed() {
    let ledger = Kept::default();
    let called = std::cell::Cell::new(0);
    let gate = Gate::new(&ledger);
    let first = gate.through(
        ACCESS,
        Presence::Background,
        &|| Some(Status::NotAsked),
        || {
            called.set(called.get() + 1);
        },
    );
    assert_eq!(first, Gated::Waiting);
    assert_eq!(called.get(), 0, "nothing was called without the user");
    // Primed in front of the user (the setup's card), background may go on.
    ledger.set_primed("accessibility");
    let later = gate.through(
        ACCESS,
        Presence::Background,
        &|| Some(Status::NotAsked),
        || {
            called.set(called.get() + 1);
        },
    );
    assert!(matches!(later, Gated::Called { .. }));
    assert_eq!(called.get(), 1);
}

#[test]
fn an_entry_the_system_already_allows_needs_no_sheet() {
    let (ledger, sheet) = fresh(Answer::NotNow);
    let gated = Gate::new(&ledger).through(
        ACCESS,
        Presence::User(&sheet),
        &|| Some(Status::Allowed),
        || 7,
    );
    assert_eq!(gated.value(), Some(7));
    assert!(sheet.log().is_empty(), "nothing will be asked, so no sheet");
    let background = Gate::new(&ledger).through(
        ACCESS,
        Presence::Background,
        &|| Some(Status::Allowed),
        || 8,
    );
    assert_eq!(background.value(), Some(8));
}

#[test]
fn an_entry_the_system_already_declined_gets_no_sheet_since_no_dialog_follows() {
    let (ledger, sheet) = fresh(Answer::Continue);
    let gated = Gate::new(&ledger).through(
        ACCESS,
        Presence::User(&sheet),
        &|| Some(Status::NotAllowed),
        || 3,
    );
    assert!(
        sheet.log().is_empty(),
        "a sheet with no dialog after it is never shown"
    );
    assert!(
        matches!(&gated, Gated::Called { value: 3, outcome } if outcome.status == Status::NotAllowed),
        "the call is made (it can't ask), and the outcome says not allowed"
    );
}

#[test]
fn not_now_is_never_a_decline_for_good_and_continue_is_never_asked_twice() {
    let ledger = Kept::default();
    let gate = Gate::new(&ledger);
    let no = Sheet::new(Answer::NotNow);
    assert_eq!(
        gate.through(ACCESS, Presence::User(&no), &|| None, || ()),
        Gated::NotNow
    );
    // The next click asks again.
    let yes = Sheet::new(Answer::Continue);
    assert!(matches!(
        gate.through(ACCESS, Presence::User(&yes), &|| None, || ()),
        Gated::Called { .. }
    ));
    assert_eq!(yes.log()[0], "sheet accessibility");
    // Once said yes to, the same sheet never shows again.
    let again = Sheet::new(Answer::NotNow);
    assert!(matches!(
        gate.through(ACCESS, Presence::User(&again), &|| None, || ()),
        Gated::Called { .. }
    ));
    assert!(again.log().is_empty());
}

#[test]
fn a_priming_card_primes_then_calls_without_a_second_sheet() {
    let ledger = Kept::default();
    let gated = Gate::new(&ledger).through(ACCESS, Presence::Primed, &|| None, || 1);
    assert_eq!(gated.value(), Some(1));
    assert!(ledger.primed("accessibility"));
}

#[test]
fn the_outcome_says_granted_or_declined_with_the_way_back() {
    assert_eq!(
        Outcome::of(Kind::Accessibility, Some(Status::Allowed)).words,
        "Allowed."
    );
    let declined = Outcome::of(Kind::Accessibility, Some(Status::NotAllowed));
    assert_eq!(declined.status, Status::NotAllowed);
    let unknown = Outcome::of(Kind::Notifications, None);
    assert_eq!(unknown.status, Status::Asked);
    if cfg!(target_os = "macos") {
        assert_eq!(
            declined.words,
            "Not allowed. Nothing else changes. You can change it later in System Settings › Privacy & Security › Accessibility."
        );
        assert!(
            unknown.words.ends_with("System Settings › Notifications."),
            "{}",
            unknown.words
        );
    }
}

#[test]
fn before_the_app_installs_its_ledger_everything_waits() {
    // No install in this test binary: nothing is primed, Not now is said.
    let gated = gate().through(ACCESS, Presence::Background, &|| None, || ());
    assert_eq!(gated, Gated::Waiting);
    let gated = gate().through(ACCESS, user(), &|| None, || ());
    assert_eq!(gated, Gated::NotNow);
}

#[test]
fn every_kind_has_the_systems_words_and_its_button() {
    let kinds = [
        Kind::Accessibility,
        Kind::Automation(Target {
            bundle_id: "com.apple.systemevents",
            name: "System Events",
        }),
        Kind::Notifications,
        Kind::LoginItem,
        Kind::ScreenRecording,
        Kind::LocalNetwork,
        Kind::Folder(Folder::Documents),
        Kind::RemovableVolume,
        Kind::NetworkVolume,
        Kind::AppData,
        Kind::Differs,
        Kind::Keychain,
        Kind::FirstOpen,
    ];
    for kind in kinds {
        let found = dialog(kind, "AI Juggler");
        assert_eq!(found.is_some(), cfg!(target_os = "macos"), "{kind:?}");
        let Some(dialog) = found else {
            continue;
        };
        assert!(!dialog.title.is_empty(), "{kind:?}");
        assert!(
            dialog.click.is_empty() && dialog.style == Style::Banner
                || dialog.buttons.contains(&dialog.click),
            "{kind:?}: the button to click is one of its buttons"
        );
    }
}

#[test]
fn protected_folders_and_other_apps_data_are_told_apart() {
    let home = Path::new("/Users/someone");
    let on_mac = cfg!(target_os = "macos");
    assert_eq!(
        protected_folder(&home.join("Documents/payments-api"), home),
        on_mac.then_some(Folder::Documents)
    );
    assert_eq!(
        protected_folder(&home.join("code/payments-api"), home),
        None
    );
    assert_eq!(protected_folder(&home.join("DocumentsOld"), home), None);
    assert_eq!(
        other_apps_data(&home.join("Library/Containers/com.example.app/Data"), home),
        on_mac
    );
    assert!(!other_apps_data(
        &home.join("Library/Application Support/Claude"),
        home
    ));
}

#[test]
fn a_download_never_approved_to_open_is_refused_not_opened() {
    // 0x0083: downloaded, quarantined, never opened; 0x00c3: opened once.
    assert!(first_open_pending(0x0083));
    assert!(!first_open_pending(0x00c3));
    assert!(!first_open_pending(0x01c1));
}

/// 0.5.8 RC: a projects folder that is an external disk mounted at `~/Dev`
/// made the system ask "would like to access files on a removable volume"
/// with nothing told first. The system asks for removable or external
/// volumes and network volumes, never for this Mac's own disk (a second
/// internal volume included); what can't be told is held.
#[test]
fn removable_external_and_network_volumes_are_held_and_this_macs_own_disk_never() {
    use super::{Mounts, held_mount, mount_line, mounts_from};
    let table: Vec<_> = [
        "/dev/disk3s1s1 on / (apfs, sealed, local, read-only, journaled)",
        "/dev/disk3s5 on /System/Volumes/Data (apfs, local, journaled, nobrowse, protect)",
        "/dev/disk7s1 on /Users/a/Dev (apfs, local, nodev, nosuid, journaled)",
        "/dev/disk3s7 on /Volumes/Inside (apfs, local, journaled)",
        "/dev/disk9s1 on /Volumes/Stick (msdos, local, nodev, nosuid, noowners)",
        "//a@nas/projects on /Volumes/projects (smbfs, nodev, nosuid, mounted by a)",
        "/dev/disk3s9 on /Volumes/Hidden thing (apfs, local, journaled, nobrowse)",
        "map auto_home on /System/Volumes/Data/home (autofs, automounted, nobrowse)",
    ]
    .iter()
    .filter_map(|line| mount_line(line))
    .collect();
    assert_eq!(
        table.len(),
        8,
        "every line read, a space in a mount point too"
    );
    assert_eq!(table[6], ("/Volumes/Hidden thing".into(), true));
    assert_eq!(
        table[5],
        ("/Volumes/projects".into(), false),
        "a network share isn't local"
    );
    // What `sysinfo` describes: the local, visible volumes.
    let described = vec![
        ("/".into(), "Macintosh HD".to_owned(), false),
        ("/Users/a/Dev".into(), "Dev".to_owned(), true),
        ("/Volumes/Inside".into(), "Inside".to_owned(), false),
        ("/Volumes/Stick".into(), "Stick".to_owned(), true),
    ];
    let mounts = Mounts::Known(mounts_from(&table, &described));
    let held =
        |path: &str| held_mount(std::path::Path::new(path), &mounts).map(|m| (m.name, m.network));
    assert_eq!(
        held("/Users/a/Dev/shop"),
        Some(("Dev".to_owned(), false)),
        "an external disk at ~/Dev"
    );
    assert_eq!(
        held("/Users/a/Dev"),
        Some(("Dev".to_owned(), false)),
        "its mount point too"
    );
    assert_eq!(held("/Volumes/Stick/x"), Some(("Stick".to_owned(), false)));
    assert_eq!(
        held("/Volumes/projects/web"),
        Some(("projects".to_owned(), true)),
        "a network volume"
    );
    assert_eq!(
        held("/Volumes/Hidden thing/x"),
        Some(("Hidden thing".to_owned(), false)),
        "can't tell: held"
    );
    assert_eq!(
        held("/Volumes/Inside/x"),
        None,
        "a second internal volume reads at once"
    );
    assert_eq!(
        held("/Users/a/Developer/x"),
        None,
        "a prefix of the name isn't the folder"
    );
    assert_eq!(held("/Users/a/Documents/x"), None, "this Mac's own disk");
    assert_eq!(
        held("/System/Volumes/Data/home/a"),
        None,
        "the start-up disk's group"
    );
    // `/` is never held, however it is described; an unreadable table holds all.
    let odd = Mounts::Known(mounts_from(&[], &[("/".into(), String::new(), true)]));
    assert_eq!(held_mount(std::path::Path::new("/Users/a/x"), &odd), None);
    assert!(
        held_mount(std::path::Path::new("/Users/a/x"), &Mounts::Unknown).is_some(),
        "can't tell: held"
    );
}

/// 0.5.8 RC: a volume mounted after the table was read (an external
/// drive plugged in, a share mounted, a disk that mounts itself at
/// `~/Dev`) is never taken for this Mac's own disk: its path is under
/// `/` by its words, but its device isn't the start-up disk's, so it is
/// held until the table is read again, and then held as what it is.
#[test]
fn a_volume_mounted_after_the_table_was_read_is_held_until_primed() {
    use std::path::PathBuf;
    let boot = vec![
        (PathBuf::from("/"), true),
        (PathBuf::from("/System/Volumes/Data"), true),
    ];
    let boot_devices = [16_777_233, 16_777_234];
    // A path on this Mac's own disk needs no description: an empty one
    // would read anything off it as not held, so a wrong path shows.
    let asked = std::cell::Cell::new(0);
    let undescribed = || {
        asked.set(asked.get() + 1);
        Mounts::Known(Vec::new())
    };
    // This Mac's own disk: read at once, by the table and its device.
    assert_eq!(
        verdict(
            Path::new("/Users/a/shop"),
            Some(16_777_234),
            &boot,
            &boot_devices,
            undescribed
        ),
        Verdict::Read
    );
    // Mounted since: the old table puts it under `/`; its device says not.
    for path in ["/Volumes/USB/shop", "/Users/a/Dev/shop"] {
        assert_eq!(
            verdict(
                Path::new(path),
                Some(16_777_250),
                &boot,
                &boot_devices,
                undescribed
            ),
            Verdict::Unseen,
            "{path}"
        );
    }
    assert_eq!(asked.get(), 0, "never described on the start-up disk");
    // A device that can't be looked up: held (can't tell, so held).
    assert_eq!(
        verdict(
            Path::new("/Users/a/shop"),
            None,
            &boot,
            &boot_devices,
            undescribed
        ),
        Verdict::Unseen
    );
    // The table read again shows it: held as the removable volume it is.
    let mut fresh = boot.clone();
    fresh.push((PathBuf::from("/Users/a/Dev"), true));
    let described = || {
        Mounts::Known(vec![Mount {
            at: PathBuf::from("/Users/a/Dev"),
            name: "Dev".to_owned(),
            held: true,
            network: false,
        }])
    };
    assert_eq!(
        verdict(
            Path::new("/Users/a/Dev/shop"),
            Some(16_777_250),
            &fresh,
            &boot_devices,
            described
        ),
        Verdict::Held(Mount {
            at: PathBuf::from("/Users/a/Dev"),
            name: "Dev".to_owned(),
            held: true,
            network: false,
        })
    );
    // Held either way, so `may_read` reads it only once primed
    // (`held_volume(path).is_none() || primed`; the app's guard test).
}

/// D-52: only macOS asks before an app reads another disk, so elsewhere no
/// path is held, an external or network mount included; a test's mount
/// table still applies (the app's guard test runs on every system).
#[test]
fn a_test_mount_table_holds_on_every_system_and_only_macos_holds_without_one() {
    use std::path::PathBuf;
    let external = Path::new("/media/usb/Dev/shop");
    set_mounts_for_tests(Some(Mounts::Known(vec![
        Mount {
            at: PathBuf::from("/"),
            name: "System".to_owned(),
            held: false,
            network: false,
        },
        Mount {
            at: PathBuf::from("/media/usb/Dev"),
            name: "Dev".to_owned(),
            held: true,
            network: false,
        },
    ])));
    assert_eq!(
        held_volume(external).map(|mount| mount.name),
        Some("Dev".to_owned())
    );
    set_mounts_for_tests(None);
    if !cfg!(target_os = "macos") {
        assert_eq!(held_volume(external), None);
        assert_eq!(held_volume(Path::new("/mnt/share/projects/shop")), None);
    }
}

//! AJ-E1547 (PAT-OSP): the one gate every system prompt AI Juggler can
//! cause goes through. The maintainer's rule: AI Juggler never raises a
//! system prompt the user wasn't told about first ("users will think it's
//! a bug or their Mac is crashing").
//!
//! - **What a prompt is** ([`Kind`]): the system's own dialog, with its
//!   words ([`dialog`]) and where its answer can be changed later
//!   ([`settings_place`]). The registry of every prompt the app can cause
//!   (its ids, why, what triggers each) is the app's
//!   (`juggler-app/src/os_prompts`), written out in
//!   `docs/design/os-prompts.md`.
//! - **The gate** ([`Gate::through`]): an entry not primed yet gets the
//!   user's word first ([`Primer::ask`]: our sheet, "the system will now
//!   ask… click X", Continue or Not now); the call is made only after
//!   Continue; then the outcome is read back and said ([`Outcome`]).
//!   Background work ([`Presence::Background`]) never prompts: an entry
//!   not primed (and not already allowed) waits ([`Gated::Waiting`]).
//! - **The calls** that raise a prompt live here and nowhere else
//!   (`scripts/os_prompt_lint.py`): the Accessibility ask, `AppleScript`
//!   and Apple events to another app, Screen Recording, the login item,
//!   an app's first open. Each comes in its gated form only.
//! - **Never** a privacy reset: no `tccutil`, no write to the system's
//!   privacy database. Those are the user's security settings.
//!
//! Per platform: macOS has every kind today. Windows (UAC's elevation,
//! `SmartScreen`'s "Windows protected your PC") and Linux (portals, polkit)
//! get their kinds and words when those ports start (PAT-OSP-6, D-52);
//! until then [`dialog`] has none there and every probe says unknown.

use std::sync::OnceLock;

#[cfg(target_os = "macos")]
mod mac;
mod words;

pub use words::{dialog, settings_place};

/// An app another app's Apple events go to, as the system names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Target {
    /// Its bundle identifier; empty when the app is only known at the
    /// moment of the call (a link sent to whichever app keeps a session).
    pub bundle_id: &'static str,
    /// Its name as the system's dialog shows it.
    pub name: &'static str,
}

/// A protected folder in the user's home (the system asks once per app).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Folder {
    /// `~/Documents`.
    Documents,
    /// `~/Desktop`.
    Desktop,
    /// `~/Downloads`.
    Downloads,
}

impl Folder {
    /// Every protected folder.
    pub const ALL: [Self; 3] = [Self::Documents, Self::Desktop, Self::Downloads];

    /// Its name in the home folder (and in the system's dialog).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Documents => "Documents",
            Self::Desktop => "Desktop",
            Self::Downloads => "Downloads",
        }
    }
}

/// The kind of system prompt: what the system shows, whatever triggered it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Control this computer with accessibility features.
    Accessibility,
    /// Send Apple events to (script) another app, asked once per app.
    Automation(Target),
    /// Send notifications.
    Notifications,
    /// Open at login: the system's "login item added" notice.
    LoginItem,
    /// Record the screen.
    ScreenRecording,
    /// Find and connect to devices on the local network.
    LocalNetwork,
    /// Read files in a protected folder.
    Folder(Folder),
    /// Read files on a removable or external volume (an external drive, a
    /// disk image), wherever it is mounted (0.5.8 RC: a projects folder
    /// that is an external disk mounted at `~/Dev`).
    RemovableVolume,
    /// Read files on a network volume.
    NetworkVolume,
    /// Read another app's data (its container).
    AppData,
    /// A helper whose signer differs from the one opened before ("differs
    /// from previously opened versions").
    Differs,
    /// Use a keychain item another signature created.
    Keychain,
    /// Open an app downloaded from the internet the first time.
    FirstOpen,
}

/// What the system says of a prompt now, without asking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Allowed.
    Allowed,
    /// Asked, and the answer was no (or it's off in the settings).
    NotAllowed,
    /// The system hasn't asked yet.
    NotAsked,
    /// Asked; the system won't say what was answered.
    Asked,
}

impl Status {
    /// Its word on the wire.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Allowed => "allowed",
            Self::NotAllowed => "not_allowed",
            Self::NotAsked => "not_asked",
            Self::Asked => "asked",
        }
    }
}

/// How the system shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// A dialog that waits for an answer.
    Alert,
    /// A notice in the corner of the screen (a notification).
    Banner,
}

/// The system's dialog, in its own words, so our sheet can draw a picture
/// of it and say which button to click.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dialog {
    /// An alert or a banner.
    pub style: Style,
    /// Its title line.
    pub title: String,
    /// Its text under the title.
    pub body: String,
    /// Its buttons, left to right.
    pub buttons: Vec<&'static str>,
    /// The button that says yes (one of `buttons`; empty for a notice
    /// that asks nothing).
    pub click: &'static str,
}

/// One entry the gate guards: the registry's id and the kind of prompt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Prompt {
    /// The registry's short, stable id (the walks' dialog log names it).
    pub id: &'static str,
    /// What the system shows.
    pub kind: Kind,
}

/// What came of a call through the gate, said plainly.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// What the system says now.
    pub status: Status,
    /// The words for it: granted, or declined with how to change it later.
    pub words: String,
}

impl Outcome {
    /// The outcome for `kind` when the system now says `status` (`None`:
    /// it won't say).
    #[must_use]
    pub fn of(kind: Kind, status: Option<Status>) -> Self {
        let place = settings_place(kind);
        let later = |lead: &str| match place {
            Some(place) => format!("{lead} You can change it later in {place}."),
            None => lead.to_owned(),
        };
        match status {
            Some(Status::Allowed) => Self {
                status: Status::Allowed,
                words: "Allowed.".to_owned(),
            },
            Some(Status::NotAllowed) => Self {
                status: Status::NotAllowed,
                words: later("Not allowed. Nothing else changes."),
            },
            Some(Status::NotAsked) => Self {
                status: Status::NotAsked,
                words: "The system will ask the first time it's needed.".to_owned(),
            },
            Some(Status::Asked) | None => Self {
                status: Status::Asked,
                words: later("Asked."),
            },
        }
    }
}

/// The user's word on our sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// Go ahead: the system may ask now.
    Continue,
    /// Not now: nothing is asked.
    NotNow,
}

/// Whether each entry has been primed (the user was told and said go),
/// kept per entry by the app.
pub trait Ledger: Send + Sync {
    /// Whether `id` has been primed.
    fn primed(&self, id: &str) -> bool;
    /// Records that `id` has been primed.
    fn set_primed(&self, id: &str);
}

/// Asks the user first: the app's sheet ("the system will now ask… here's
/// why, click X", Continue and Not now), and says the outcome after.
pub trait Primer: Send + Sync {
    /// Shows the sheet for `prompt` and waits for the user's answer.
    fn ask(&self, prompt: Prompt) -> Answer;
    /// Says what came of the call the user said go to.
    fn told(&self, prompt: Prompt, outcome: &Outcome);
}

/// Who is there when the call would be made.
#[derive(Clone, Copy)]
pub enum Presence<'a> {
    /// The user, at a click: an entry not primed gets the sheet first.
    User(&'a dyn Primer),
    /// The user, at a click on a priming card that already showed the
    /// system's dialog and what to click (setup's step): primes, then calls.
    Primed,
    /// Nobody (a tick, keep-alive, a resume at launch): never prompts.
    Background,
}

/// What the gate did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Gated<T> {
    /// The call was made.
    Called {
        /// What it returned.
        value: T,
        /// What the system says now.
        outcome: Outcome,
    },
    /// The user said Not now: nothing was called.
    NotNow,
    /// Nobody was there and the entry isn't primed: nothing was called.
    Waiting,
}

impl<T> Gated<T> {
    /// The call's value, when it was made.
    pub fn value(self) -> Option<T> {
        match self {
            Self::Called { value, .. } => Some(value),
            Self::NotNow | Self::Waiting => None,
        }
    }
}

/// The gate over one [`Ledger`].
#[derive(Clone, Copy)]
pub struct Gate<'a> {
    ledger: &'a dyn Ledger,
}

impl<'a> Gate<'a> {
    /// The gate over `ledger`.
    #[must_use]
    pub const fn new(ledger: &'a dyn Ledger) -> Self {
        Self { ledger }
    }

    /// Whether `id` has been primed.
    #[must_use]
    pub fn primed(&self, id: &str) -> bool {
        self.ledger.primed(id)
    }

    /// Makes `call` for `prompt` only when the user was told first: it is
    /// primed already, the system already decided (`status` says allowed
    /// or not allowed: no dialog will follow, so no sheet either, PAT-USE
    /// (6)), or the user is there and says Continue on the sheet (then it
    /// is primed). Not now primes nothing: the next click asks again, so
    /// it is never a decline for good. Background work never prompts.
    /// After the call, `status` is read again and the outcome said.
    pub fn through<T>(
        &self,
        prompt: Prompt,
        presence: Presence<'_>,
        status: &dyn Fn() -> Option<Status>,
        call: impl FnOnce() -> T,
    ) -> Gated<T> {
        let mut asked = false;
        let decided = matches!(status(), Some(Status::Allowed | Status::NotAllowed));
        if !decided && !self.ledger.primed(prompt.id) {
            match presence {
                Presence::Background => return Gated::Waiting,
                Presence::User(primer) => {
                    if primer.ask(prompt) == Answer::NotNow {
                        return Gated::NotNow;
                    }
                    asked = true;
                }
                Presence::Primed => {}
            }
            self.ledger.set_primed(prompt.id);
        }
        let value = call();
        let outcome = Outcome::of(prompt.kind, status());
        if asked && let Presence::User(primer) = presence {
            primer.told(prompt, &outcome);
        }
        Gated::Called { value, outcome }
    }
}

/// A ledger kept in memory only (a test, or a run with no storage).
#[derive(Debug, Default)]
pub struct MemoryLedger(std::sync::Mutex<std::collections::HashSet<String>>);

impl Ledger for MemoryLedger {
    fn primed(&self, id: &str) -> bool {
        self.0.lock().is_ok_and(|primed| primed.contains(id))
    }

    fn set_primed(&self, id: &str) {
        if let Ok(mut primed) = self.0.lock() {
            primed.insert(id.to_owned());
        }
    }
}

/// Nothing primed, and nothing kept: what the gate uses before the app
/// installed its own ledger (every prompt waits).
struct NoLedger;

impl Ledger for NoLedger {
    fn primed(&self, _id: &str) -> bool {
        false
    }

    fn set_primed(&self, _id: &str) {}
}

/// Says Not now to everything: before the app installed its own primer.
struct NoPrimer;

impl Primer for NoPrimer {
    fn ask(&self, _prompt: Prompt) -> Answer {
        Answer::NotNow
    }

    fn told(&self, _prompt: Prompt, _outcome: &Outcome) {}
}

struct Installed {
    ledger: Box<dyn Ledger>,
    primer: Box<dyn Primer>,
}

static INSTALLED: OnceLock<Installed> = OnceLock::new();

/// Installs the app's ledger and primer, once, at start. Before (and in a
/// run that never installs one) nothing is primed and every prompt waits.
pub fn install(ledger: Box<dyn Ledger>, primer: Box<dyn Primer>) {
    let _ = INSTALLED.set(Installed { ledger, primer });
}

/// The process's gate (the installed ledger, or none).
#[must_use]
pub fn gate() -> Gate<'static> {
    static NONE: NoLedger = NoLedger;
    Gate::new(INSTALLED.get().map_or(&NONE as &dyn Ledger, |i| &*i.ledger))
}

/// The installed primer (one that says Not now before install).
#[must_use]
pub fn primer() -> &'static dyn Primer {
    static NONE: NoPrimer = NoPrimer;
    INSTALLED.get().map_or(&NONE as &dyn Primer, |i| &*i.primer)
}

/// The user, at a click, with the installed primer.
#[must_use]
pub fn user() -> Presence<'static> {
    Presence::User(primer())
}

// --- What the system says, never asking --------------------------------

/// Whether the system lets AI Juggler use accessibility features (never
/// asks).
#[must_use]
pub fn accessibility_status() -> Status {
    #[cfg(target_os = "macos")]
    {
        if mac::accessibility_trusted() {
            Status::Allowed
        } else {
            Status::NotAsked
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        Status::NotAsked
    }
}

/// Whether AI Juggler may send Apple events to the app `bundle_id`, read
/// with an event that never asks (`None`: the app isn't running, or it
/// can't be told).
#[must_use]
pub fn automation_status(bundle_id: &str) -> Option<Status> {
    #[cfg(target_os = "macos")]
    {
        if bundle_id.is_empty() {
            return None;
        }
        mac::automation_status(bundle_id)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = bundle_id;
        None
    }
}

/// Whether the system lets AI Juggler record the screen (never asks).
#[must_use]
pub fn screen_recording_status() -> Status {
    #[cfg(target_os = "macos")]
    {
        if mac::screen_recording_allowed() {
            Status::Allowed
        } else {
            Status::NotAsked
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        Status::NotAsked
    }
}

/// Whether AI Juggler opens at login, as the system keeps it (never asks).
#[must_use]
pub fn login_item_status() -> juggler_login_item::LoginItem {
    juggler_login_item::status()
}

/// The protected folder `path` lies in, under `home` (`None`: none).
#[must_use]
pub fn protected_folder(path: &std::path::Path, home: &std::path::Path) -> Option<Folder> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    Folder::ALL
        .into_iter()
        .find(|folder| path.starts_with(home.join(folder.name())))
}

/// A mounted volume as the gate sees it (0.5.8 RC): the system asks before
/// an app reads files on a removable or external volume, and on a network
/// volume; never on this Mac's own disk, a second internal volume
/// included.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mount {
    /// Its mount point.
    pub at: std::path::PathBuf,
    /// Its name as Finder shows it ("Dev"), for the explanation's words.
    pub name: String,
    /// The system asks before an app reads files on it, or whether it does
    /// can't be told (then it is held all the same: an explanation too
    /// many beats a dialog nobody was told about).
    pub held: bool,
    /// A network volume (the system's words differ: "on a network volume").
    pub network: bool,
}

/// The mount list, or that it couldn't be read: then every path is held.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mounts {
    /// This Mac's mounted volumes.
    Known(Vec<Mount>),
    /// The mount table couldn't be read.
    Unknown,
}

/// The volume `path` lies on, when the system asks before reading it
/// (pure: the selftest): the mount whose point is the longest prefix of
/// `path`. Decided from the path's words and the mount list only, so
/// asking never touches the path itself. `/` is never held; with the
/// list unknown every path is.
#[must_use]
pub fn held_mount(path: &std::path::Path, mounts: &Mounts) -> Option<Mount> {
    let Mounts::Known(mounts) = mounts else {
        return Some(Mount {
            at: std::path::PathBuf::from("/"),
            name: String::new(),
            held: true,
            network: false,
        });
    };
    mounts
        .iter()
        .filter(|mount| path.starts_with(&mount.at))
        .max_by_key(|mount| mount.at.as_os_str().len())
        .filter(|mount| mount.held && mount.at != std::path::Path::new("/"))
        .cloned()
}

/// The volumes of this Mac's own start-up disk group (never held).
fn boot_group(at: &std::path::Path) -> bool {
    at == std::path::Path::new("/") || at.starts_with("/System/Volumes")
}

/// One line of the system's mount table (`/sbin/mount`), as (mount point,
/// local): "/dev/disk7s1 on /Users/a/Dev (apfs, local, nodev, journaled)"
/// (pure: the selftest).
#[must_use]
pub fn mount_line(line: &str) -> Option<(std::path::PathBuf, bool)> {
    let (left, flags) = line.rsplit_once(" (")?;
    let flags = flags.strip_suffix(')')?;
    let (_, at) = left.split_once(" on ")?;
    let local = flags.split(", ").any(|flag| flag == "local");
    Some((std::path::PathBuf::from(at), local))
}

/// The mounts from the system's table and `sysinfo`'s description of each
/// local volume it shows (pure: the selftest). `described`: (mount point,
/// name, removable or not internal) for the local volumes `sysinfo`
/// lists; it leaves out network and hidden volumes, which the table has.
#[must_use]
pub fn mounts_from(
    table: &[(std::path::PathBuf, bool)],
    described: &[(std::path::PathBuf, String, bool)],
) -> Vec<Mount> {
    let mut out: Vec<Mount> = described
        .iter()
        .map(|(at, name, removable)| Mount {
            at: at.clone(),
            name: name.clone(),
            held: *removable && !boot_group(at),
            network: false,
        })
        .collect();
    for (at, local) in table {
        if out.iter().any(|mount| &mount.at == at) || boot_group(at) {
            continue;
        }
        let name = at
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
        // A network volume, or a local one nothing described: held.
        out.push(Mount {
            at: at.clone(),
            name,
            held: true,
            network: !local,
        });
    }
    out
}

/// How long the mount table is kept before it is read again (a disk
/// plugged in is seen within this; reading it is one short command, about
/// 4 ms).
const MOUNTS_FOR: std::time::Duration = std::time::Duration::from_secs(5);

/// Mounts a test sets in place of this Mac's ([`set_mounts_for_tests`]).
/// AJ-E823: in tests only (this crate's, and a dependent's through the
/// `test-support` feature, which only dev-dependencies turn on): a shipped
/// build holds no switch that changes what the gate holds.
#[cfg(any(test, feature = "test-support"))]
static MOUNTS_FOR_TESTS: std::sync::Mutex<Option<Mounts>> = std::sync::Mutex::new(None);

/// Tests: the gate reads `mounts` instead of this Mac's (`None`: this
/// Mac's again).
#[cfg(any(test, feature = "test-support"))]
pub fn set_mounts_for_tests(mounts: Option<Mounts>) {
    if let Ok(mut slot) = MOUNTS_FOR_TESTS.lock() {
        *slot = mounts;
    }
}

/// The system's mount table: (mount point, local) per mount.
type Table = Vec<(std::path::PathBuf, bool)>;

/// The table as read, with the device ids of the start-up disk group's
/// volumes (only theirs are looked up: this Mac's own disk, never a
/// network share that may not answer).
#[derive(Clone)]
struct Read {
    table: Table,
    boot_devices: Vec<u64>,
}

/// When the table was last read, and what it said.
static KEPT_TABLE: std::sync::Mutex<Option<(std::time::Instant, Option<Read>)>> =
    std::sync::Mutex::new(None);

/// The mount table, read at most every [`MOUNTS_FOR`]; `None` when it
/// can't be read.
fn table() -> Option<Read> {
    let Ok(mut kept) = KEPT_TABLE.lock() else {
        return read_table();
    };
    if let Some((at, read)) = kept.as_ref()
        && at.elapsed() < MOUNTS_FOR
    {
        return read.clone();
    }
    let read = read_table();
    *kept = Some((std::time::Instant::now(), read.clone()));
    read
}

/// Reads the table again on a thread of its own (a volume it didn't show
/// was seen): the hot path never waits for it, and the read that found it
/// is held meanwhile. At most one at a time, and not more than once a
/// second.
fn refresh_table_soon() {
    static RUNNING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    let fresh = KEPT_TABLE.lock().is_ok_and(|kept| {
        kept.as_ref()
            .is_some_and(|(at, _)| at.elapsed() < std::time::Duration::from_secs(1))
    });
    if fresh || RUNNING.swap(true, std::sync::atomic::Ordering::AcqRel) {
        return;
    }
    let spawned = std::thread::Builder::new()
        .name("mount-table".to_owned())
        .spawn(|| {
            let read = read_table();
            if let Ok(mut kept) = KEPT_TABLE.lock() {
                *kept = Some((std::time::Instant::now(), read));
            }
            RUNNING.store(false, std::sync::atomic::Ordering::Release);
        });
    if spawned.is_err() {
        RUNNING.store(false, std::sync::atomic::Ordering::Release);
    }
}

fn read_table() -> Option<Read> {
    let out = crate::process::helper("/sbin/mount").output().ok()?;
    if !out.status.success() {
        return None;
    }
    let table: Table = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(mount_line)
        .collect();
    if table.is_empty() {
        return None;
    }
    let boot_devices = table
        .iter()
        .filter(|(at, _)| boot_group(at))
        .filter_map(|(at, _)| device_of(at))
        .collect();
    Some(Read {
        table,
        boot_devices,
    })
}

/// The device id of `path`, or of its nearest folder that exists (one
/// metadata look-up each, as `exists` makes: the system asks before an
/// app reads a volume's files, not their metadata).
fn device_of(path: &std::path::Path) -> Option<u64> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        path.ancestors()
            .find_map(|dir| std::fs::metadata(dir).ok())
            .map(|meta| meta.dev())
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        None
    }
}

/// What the gate does with a path, from the table as last read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// On this Mac's own disk: read at once.
    Read,
    /// On a volume the system asks for.
    Held(Mount),
    /// On a volume the table as last read doesn't show (mounted since):
    /// held, and the table is read again.
    Unseen,
}

/// The gate's verdict for `path` (pure: the selftest). `device`: the
/// path's device id (`None`: couldn't be looked up); `table` and
/// `boot_devices`: the mount table as last read and the start-up disk
/// group's device ids; `mounts`: the table's mounts described, asked only
/// for a path off the start-up disk. The table says which mount a path
/// is under by its words; a path under the start-up disk's group whose
/// device isn't one of that group's is on a volume mounted since the
/// table was read, never taken for this Mac's own disk.
pub fn verdict(
    path: &std::path::Path,
    device: Option<u64>,
    table: &[(std::path::PathBuf, bool)],
    boot_devices: &[u64],
    mounts: impl FnOnce() -> Mounts,
) -> Verdict {
    let under_boot = table
        .iter()
        .filter(|(at, _)| path.starts_with(at))
        .max_by_key(|(at, _)| at.as_os_str().len())
        .is_none_or(|(at, _)| boot_group(at));
    if under_boot {
        return match device {
            Some(device) if boot_devices.contains(&device) => Verdict::Read,
            _ => Verdict::Unseen,
        };
    }
    held_mount(path, &mounts()).map_or(Verdict::Read, Verdict::Held)
}

/// The mounts of `table`, each local volume described by `sysinfo`
/// (removable, ejectable or not internal). The description takes about
/// 20 ms (200 ms the first time), so it is read again only when the
/// table's mount points change: once per disk plugged in or out.
fn described(table: &Table) -> Mounts {
    static KEPT: std::sync::Mutex<Option<(Vec<std::path::PathBuf>, Vec<Mount>)>> =
        std::sync::Mutex::new(None);
    let points: Vec<std::path::PathBuf> = table.iter().map(|(at, _)| at.clone()).collect();
    let Ok(mut kept) = KEPT.lock() else {
        return Mounts::Unknown;
    };
    if let Some((seen, mounts)) = kept.as_ref()
        && *seen == points
    {
        return Mounts::Known(mounts.clone());
    }
    let described: Vec<(std::path::PathBuf, String, bool)> =
        sysinfo::Disks::new_with_refreshed_list()
            .list()
            .iter()
            .map(|disk| {
                (
                    disk.mount_point().to_path_buf(),
                    disk.name().to_string_lossy().into_owned(),
                    disk.is_removable(),
                )
            })
            .collect();
    let mounts = mounts_from(table, &described);
    *kept = Some((points, mounts.clone()));
    Mounts::Known(mounts)
}

/// The volume `path` is on when the system asks before reading it
/// (removable, external or network; `None`: this Mac's own disk, or not
/// on macOS). A path on the start-up disk's group is told from the mount
/// table and its device id alone, so the gate costs a hot path (an
/// agent's call) nothing more; only a path on another mount needs its
/// description. A volume mounted since the table was read is held until
/// the table, read again off the hot path, shows it.
#[must_use]
pub fn held_volume(path: &std::path::Path) -> Option<Mount> {
    // A test's mount table applies on every system, so the guard test
    // proves every reader asks the gate wherever it runs (D-52).
    #[cfg(any(test, feature = "test-support"))]
    if let Some(mounts) = MOUNTS_FOR_TESTS.lock().ok().and_then(|slot| slot.clone()) {
        return held_mount(path, &mounts);
    }
    // Only macOS asks before an app reads another disk: elsewhere nothing
    // is held.
    if !cfg!(target_os = "macos") {
        return None;
    }
    let Some(read) = table() else {
        return held_mount(path, &Mounts::Unknown);
    };
    match verdict(
        path,
        device_of(path),
        &read.table,
        &read.boot_devices,
        || described(&read.table),
    ) {
        Verdict::Read => None,
        Verdict::Held(mount) => Some(mount),
        Verdict::Unseen => {
            refresh_table_soon();
            Some(Mount {
                at: path.to_path_buf(),
                name: String::new(),
                held: true,
                network: false,
            })
        }
    }
}

/// Whether `path` is another app's data under `home` (its container),
/// which the system guards ("would like to access data from other apps").
#[must_use]
pub fn other_apps_data(path: &std::path::Path, home: &std::path::Path) -> bool {
    cfg!(target_os = "macos")
        && (path.starts_with(home.join("Library/Containers"))
            || path.starts_with(home.join("Library/Group Containers")))
}

/// Whether reading `path` may happen now without a prompt nobody was
/// told about: it isn't in a protected folder or another app's data, or
/// its entry (`folder_id` names the registry's id for each folder) has
/// been primed. For background readers (scans, ticks).
#[must_use]
pub fn may_read(
    path: &std::path::Path,
    home: &std::path::Path,
    folder_id: &dyn Fn(Folder) -> &'static str,
    app_data_id: &str,
    other_disk_id: &str,
) -> bool {
    if other_apps_data(path, home) {
        return gate().primed(app_data_id);
    }
    if !protected_folder(path, home).is_none_or(|folder| gate().primed(folder_id(folder))) {
        return false;
    }
    held_volume(path).is_none() || gate().primed(other_disk_id)
}

// --- The calls that ask: gated only -------------------------------------

/// Asks for Accessibility (the system's dialog that adds AI Juggler to
/// the list), through the gate.
#[must_use]
pub fn ask_accessibility(prompt: Prompt, presence: Presence<'_>) -> Gated<bool> {
    gate().through(prompt, presence, &|| Some(accessibility_status()), || {
        #[cfg(target_os = "macos")]
        {
            mac::accessibility_ask()
        }
        #[cfg(not(target_os = "macos"))]
        {
            false
        }
    })
}

/// Asks for Screen Recording, through the gate.
#[must_use]
pub fn ask_screen_recording(prompt: Prompt, presence: Presence<'_>) -> Gated<bool> {
    gate().through(
        prompt,
        presence,
        &|| Some(screen_recording_status()),
        || {
            #[cfg(target_os = "macos")]
            {
                mac::screen_recording_ask()
            }
            #[cfg(not(target_os = "macos"))]
            {
                false
            }
        },
    )
}

/// Runs `source` (`AppleScript`) with `args` through the gate: the first
/// script to an app makes the system ask whether AI Juggler may control
/// it. The script's output, or its error words.
#[must_use]
pub fn script(
    prompt: Prompt,
    presence: Presence<'_>,
    source: &str,
    args: &[&str],
) -> Gated<Result<String, String>> {
    gate().through(prompt, presence, &|| automation_of(prompt), || {
        run_script(source, args)
    })
}

/// What the system says of an Automation prompt now (never asks).
fn automation_of(prompt: Prompt) -> Option<Status> {
    match prompt.kind {
        Kind::Automation(target) => automation_status(target.bundle_id),
        _ => None,
    }
}

fn run_script(source: &str, args: &[&str]) -> Result<String, String> {
    #[cfg(target_os = "macos")]
    {
        mac::osascript(source, args)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (source, args);
        Err(crate::unsupported("scripting another app").to_string())
    }
}

/// Sends `link` to process `pid` through the gate: the first link to an
/// app makes the system ask whether AI Juggler may send it events. Once
/// primed, a click may let the system ask; background work only ever
/// sends quietly ([`crate::apps::send_link_quietly`]).
///
/// # Errors
///
/// As [`crate::apps::send_link`].
#[must_use]
pub fn send_link(
    prompt: Prompt,
    presence: Presence<'_>,
    pid: u32,
    link: &str,
) -> Gated<std::io::Result<()>> {
    gate().through(prompt, presence, &|| automation_of(prompt), || {
        crate::apps::send_link(pid, link)
    })
}

/// Turns opening at login on through the gate (the system shows its
/// "login item added" notice).
///
/// # Errors
///
/// The system's own words when it refuses.
#[must_use]
pub fn login_item_on(
    prompt: Prompt,
    presence: Presence<'_>,
) -> Gated<Result<juggler_login_item::LoginItem, String>> {
    let status = || match juggler_login_item::status() {
        juggler_login_item::LoginItem::On => Some(Status::Allowed),
        juggler_login_item::LoginItem::NeedsApproval => Some(Status::NotAllowed),
        juggler_login_item::LoginItem::Off | juggler_login_item::LoginItem::Unavailable => None,
    };
    gate().through(prompt, presence, &status, || juggler_login_item::set(true))
}

/// Turns opening at login off: the system asks nothing.
///
/// # Errors
///
/// The system's own words when it refuses.
pub fn login_item_off() -> Result<juggler_login_item::LoginItem, String> {
    juggler_login_item::set(false)
}

/// Why the app at `bundle` mustn't be started for the user (`Some`): it
/// was downloaded from the internet and never opened, so the system would
/// ask "Are you sure you want to open it?". The user opens it once
/// themselves; AI Juggler never makes that dialog appear.
#[must_use]
pub fn first_open_refusal(bundle: &std::path::Path) -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        let flags = mac::quarantine_flags(bundle)?;
        first_open_pending(flags).then(|| {
            let name = bundle
                .file_stem()
                .map_or_else(|| "it".to_owned(), |n| n.to_string_lossy().into_owned());
            format!(
                "Open {name} yourself once first: it came from the internet, and the system checks such an app the first time it opens."
            )
        })
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = bundle;
        None
    }
}

/// Whether a download's quarantine `flags` say it was never approved to
/// open (the system's "user approved" flag, `0x40`, isn't set).
#[must_use]
pub const fn first_open_pending(flags: u32) -> bool {
    flags & 0x40 == 0
}

#[cfg(test)]
mod tests;

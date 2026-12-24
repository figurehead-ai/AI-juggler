//! The system keychain, through one door (0.4.1). A run whose `HOME` isn't
//! this user's home (a lab, a replica, the Floor harness, a test), or a
//! debug or test build started with `AIJ_NO_KEYCHAIN=1`, never touches a
//! keychain: no `SecItem`
//! call and no `security` process. macOS looks for the login keychain under
//! `HOME`; finding none, it starts `SecurityAgent` and offers to create or
//! reset one, which once nearly reset the maintainer's real keychain.
//!
//! Every keychain use in the workspace goes through here or honours
//! [`off`] (`scripts/keychain_lint.py` holds it): the tools' sign-in
//! probes ([`item_exists`]) and AI Juggler's own secrets (the app keeps
//! them in private files when [`off`]).

use std::path::Path;
use std::sync::OnceLock;

/// Forces the no-keychain mode for a whole run (`AIJ_NO_KEYCHAIN=1`), in a
/// build that honours it ([`ENV_OFF_HONOURED`]).
pub const ENV_OFF: &str = "AIJ_NO_KEYCHAIN";

/// Whether this build honours [`ENV_OFF`]: debug and test builds only. A
/// shipped (release) build never reads it (0.5.4 H50): with it, a variable
/// in the launch environment moved AI Juggler's own secrets (the device
/// token, the vault key, service keys, the Fleet identity) out of the
/// Keychain into plain owner-only files. A lab, a replica or the Floor
/// harness still keeps away from the keychain by its own `HOME`.
pub const ENV_OFF_HONOURED: bool = cfg!(debug_assertions);

/// [`ENV_OFF`]'s value as this build takes it: read (by `read`) only when
/// `honoured`, else `None` without reading it.
fn forced_value(honoured: bool, read: impl FnOnce() -> Option<String>) -> Option<String> {
    if honoured { read() } else { None }
}

/// Why this run must not touch a keychain, given its environment.
#[must_use]
pub fn off_because(
    forced: Option<&str>,
    home: Option<&Path>,
    record_home: Option<&Path>,
) -> Option<&'static str> {
    if forced.is_some_and(|value| !value.is_empty() && value != "0") {
        return Some("AIJ_NO_KEYCHAIN is set");
    }
    let canonical =
        |path: &Path| std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    match (home, record_home) {
        (Some(home), Some(record)) if canonical(home) == canonical(record) => None,
        _ => Some("HOME isn't this user's home"),
    }
}

/// Why this run keeps away from every keychain, or `None` when it may use
/// the user's. Decided once, from `AIJ_NO_KEYCHAIN` (debug and test builds
/// only, [`ENV_OFF_HONOURED`]), `HOME` and the user record.
#[must_use]
pub fn off() -> Option<&'static str> {
    static OFF: OnceLock<Option<&'static str>> = OnceLock::new();
    *OFF.get_or_init(|| {
        let forced = forced_value(ENV_OFF_HONOURED, || std::env::var(ENV_OFF).ok());
        let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
        off_because(
            forced.as_deref(),
            home.as_deref(),
            crate::user::record_home().as_deref(),
        )
    })
}

/// 0.5.11: the words for a sign-in read the Keychain couldn't answer.
pub const CANT_TELL_REASON: &str = "the Mac's Keychain couldn't be asked just now";

/// What the keychain says of a generic password item, by its service and
/// account only (its secret is never asked for).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    /// It's there.
    Found,
    /// It isn't: the only definite "no".
    Missing,
    /// 0.5.11: this run couldn't tell (the keychain is [`off`], locked or
    /// refusing to ask, the tool didn't start or didn't answer in time).
    /// Never a "no": a sign-in read on it isn't a sign-out.
    CantTell,
}

/// Whether the keychain holds a generic password item for `service` (and
/// `account`, when given), without reading its secret (`-w` is never
/// passed). `false` when the keychain is [`off`] or can't tell: nothing is
/// run when it's off. A caller for whom "no" moves or unlinks something
/// reads [`item`] instead.
#[must_use]
pub fn item_exists(service: &str, account: Option<&str>) -> bool {
    item(service, account) == Item::Found
}

/// [`item_exists`], three ways: [`Item::CantTell`] when the keychain is
/// [`off`] (nothing is run) or the check fails.
#[must_use]
pub fn item(service: &str, account: Option<&str>) -> Item {
    item_with(off(), || item_on_system(service, account))
}

/// [`item`]'s rule: `off` says nothing is run; a test's faked answer on
/// this thread ([`answer_on_this_thread`]) stands first.
fn item_with(off: Option<&'static str>, run: impl FnOnce() -> Item) -> Item {
    #[cfg(any(test, feature = "test-support"))]
    if let Some(item) = FAKE.with(std::cell::Cell::get) {
        return item;
    }
    if off.is_some() {
        return Item::CantTell;
    }
    run()
}

/// Whether a test's answer stands on this thread
/// (`answer_on_this_thread`, test builds only): a cache of answers
/// neither reads nor keeps one then. Always `false` in a shipped build.
#[must_use]
pub fn faked_here() -> bool {
    #[cfg(any(test, feature = "test-support"))]
    {
        FAKE.with(std::cell::Cell::get).is_some()
    }
    #[cfg(not(any(test, feature = "test-support")))]
    {
        false
    }
}

#[cfg(any(test, feature = "test-support"))]
thread_local! {
    static FAKE: std::cell::Cell<Option<Item>> = const { std::cell::Cell::new(None) };
}

/// Test only (the `test-support` feature, dev-dependencies alone turn it
/// on): until the guard drops, every check on this thread answers `item`,
/// running nothing and reaching no keychain (`Missing` is `security`'s
/// item-not-found, exit 44).
#[cfg(any(test, feature = "test-support"))]
pub fn answer_on_this_thread(item: Item) -> Answering {
    Answering(FAKE.with(|fake| fake.replace(Some(item))))
}

/// [`answer_on_this_thread`]'s guard: the answer before it comes back.
#[cfg(any(test, feature = "test-support"))]
#[derive(Debug)]
#[must_use = "the faked answer ends when this is dropped"]
pub struct Answering(Option<Item>);

#[cfg(any(test, feature = "test-support"))]
impl Drop for Answering {
    fn drop(&mut self) {
        FAKE.with(|fake| fake.set(self.0));
    }
}

/// How a `security find-generic-password` run ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ran {
    /// It exited with this code (`None`: stopped by a signal).
    Exited(Option<i32>),
    /// It didn't start.
    NotStarted,
    /// It didn't answer within [`WAIT`] (it was stopped).
    TimedOut,
}

/// `security`'s exit code when the item isn't there. `security` exits
/// with the low byte of the `OSStatus` it got; its man page doesn't list
/// codes, so this is from `Security.framework/Headers/SecBase.h`:
/// `errSecItemNotFound = -25300`, and `-25300 & 0xFF == 44`. Every other
/// failure is "couldn't tell", e.g. `errSecInteractionNotAllowed`
/// (-25308, exit 36: a locked keychain that may not ask) and
/// `errSecAuthFailed` (-25293, exit 51).
const ITEM_NOT_FOUND: i32 = 44;

/// The longest a check may take: a keychain that hangs is "couldn't
/// tell", never a hung read.
#[cfg(target_os = "macos")]
const WAIT: std::time::Duration = std::time::Duration::from_secs(5);

/// What a run's end says.
const fn item_of(ran: Ran) -> Item {
    match ran {
        Ran::Exited(Some(0)) => Item::Found,
        Ran::Exited(Some(ITEM_NOT_FOUND)) => Item::Missing,
        Ran::Exited(_) | Ran::NotStarted | Ran::TimedOut => Item::CantTell,
    }
}

#[cfg(target_os = "macos")]
fn item_on_system(service: &str, account: Option<&str>) -> Item {
    let mut command = crate::process::helper(SECURITY);
    command.args(["find-generic-password", "-s", service]);
    if let Some(account) = account {
        command.args(["-a", account]);
    }
    let child = command
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
    let Ok(mut child) = child else {
        return item_of(Ran::NotStarted);
    };
    let deadline = std::time::Instant::now() + WAIT;
    let ran = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Ran::Exited(status.code()),
            Ok(None) if std::time::Instant::now() < deadline => {
                // poll: waits for `security` to answer, bounded by WAIT (5 s).
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            Ok(None) | Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                break Ran::TimedOut;
            }
        }
    };
    item_of(ran)
}

/// Off macOS there's no such keychain item to look for: a definite "no"
/// (a sign-in read there is the files' alone).
#[cfg(not(target_os = "macos"))]
fn item_on_system(_service: &str, _account: Option<&str>) -> Item {
    Item::Missing
}

/// macOS's keychain tool, by absolute path (existence probes only).
#[cfg(target_os = "macos")]
const SECURITY: &str = "/usr/bin/security";

#[cfg(test)]
mod tests {
    use super::*;

    /// 0.5.11: only `security`'s item-not-found exit is a "no"; any other
    /// failure, a tool that didn't start or answer, and a keychain kept
    /// off (nothing run) are "couldn't tell". No real keychain is asked.
    #[test]
    fn only_item_not_found_says_an_item_isnt_there() {
        assert_eq!(item_of(Ran::Exited(Some(0))), Item::Found);
        assert_eq!(item_of(Ran::Exited(Some(44))), Item::Missing);
        for code in [Some(36), Some(51), Some(1), Some(128), None] {
            assert_eq!(item_of(Ran::Exited(code)), Item::CantTell, "{code:?}");
        }
        assert_eq!(item_of(Ran::NotStarted), Item::CantTell);
        assert_eq!(item_of(Ran::TimedOut), Item::CantTell);
        let mut ran = false;
        let off = item_with(Some("AIJ_NO_KEYCHAIN is set"), || {
            ran = true;
            Item::Found
        });
        assert_eq!((off, ran), (Item::CantTell, false));
        assert_eq!(item_with(None, || Item::Missing), Item::Missing);
        // A test's faked answer stands first, and ends with its guard.
        {
            let _fake = answer_on_this_thread(Item::Missing);
            assert_eq!(item_with(Some("off"), || Item::Found), Item::Missing);
        }
        assert_eq!(item_with(Some("off"), || Item::Found), Item::CantTell);
        // Off macOS, "no item" stays definite.
        #[cfg(not(target_os = "macos"))]
        assert_eq!(item_on_system("svc", None), Item::Missing);
    }

    #[test]
    fn a_lab_or_a_forced_run_never_reaches_the_keychain() {
        let real = Path::new("/Users/someone");
        let replica = Path::new("/tmp/aij-replica");
        assert_eq!(
            off_because(None, Some(replica), Some(real)),
            Some("HOME isn't this user's home")
        );
        assert_eq!(
            off_because(None, None, Some(real)),
            Some("HOME isn't this user's home")
        );
        assert_eq!(
            off_because(None, Some(real), None),
            Some("HOME isn't this user's home")
        );
        assert_eq!(
            off_because(Some("1"), Some(real), Some(real)),
            Some("AIJ_NO_KEYCHAIN is set")
        );
        assert_eq!(off_because(Some("0"), Some(real), Some(real)), None);
        assert_eq!(off_because(None, Some(real), Some(real)), None);
    }

    /// 0.5.4 H50: a release build ignores `AIJ_NO_KEYCHAIN`. It doesn't
    /// even read it, so the user's own run keeps its secrets in the
    /// Keychain; a debug or test build reads it as before.
    #[test]
    fn a_release_build_ignores_aij_no_keychain() {
        assert_eq!(ENV_OFF_HONOURED, cfg!(debug_assertions));
        let real = Path::new("/Users/someone");
        // Release: not read, so the user's own home uses the keychain.
        let mut read = false;
        let forced = forced_value(false, || {
            read = true;
            Some("1".to_owned())
        });
        assert!(!read, "a release build read AIJ_NO_KEYCHAIN");
        assert_eq!(forced, None);
        assert_eq!(off_because(forced.as_deref(), Some(real), Some(real)), None);
        // Debug and test builds: read, and it turns the keychain off.
        let forced = forced_value(true, || Some("1".to_owned()));
        assert_eq!(
            off_because(forced.as_deref(), Some(real), Some(real)),
            Some("AIJ_NO_KEYCHAIN is set")
        );
    }
}

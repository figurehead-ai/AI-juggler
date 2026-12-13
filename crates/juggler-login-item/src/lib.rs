//! Open AI Juggler at login (AJ-E1509 Req.4; decision D-26, 2026-10-22,
//! the maintainer's approval of `SMAppService` through
//! `objc2-service-management` 0.3.2).
//!
//! THE AUDIT: macOS's own way to open an app at login is `SMAppService`
//! (macOS 13 and later; AI Juggler needs 14). Every call to it is `unsafe`
//! in its Rust bindings, for the generated bindings' blanket reason, not
//! for any pointer or lifetime the caller manages: each takes only its
//! receiver, and the error out-parameter is turned into a `Result` by the
//! binding. This crate makes exactly those four calls, each with its
//! SAFETY note, and gives the app a safe API: [`status`] and [`set`].
//!
//! What this crate is NOT: a general unsafe escape hatch. It exists so the
//! workspace law `unsafe_code = "forbid"` stays absolute for every other
//! crate; it doesn't inherit the workspace lint baseline (see
//! `Cargo.toml`). Any other `unsafe` anywhere needs a new recorded
//! decision.
//!
//! Registering only works for the installed, signed app: a development
//! build (no bundle) reads [`LoginItem::Unavailable`].
//!
//! Must not know: anything of AI Juggler: it is an audited shim.
#![deny(missing_docs, unsafe_op_in_unsafe_fn)]
#![cfg_attr(target_os = "macos", allow(unsafe_code))] // D-26: the four audited calls

use std::sync::{Mutex, mpsc};
use std::time::Duration;

/// Whether AI Juggler opens at login.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoginItem {
    /// It opens at login.
    On,
    /// It doesn't.
    Off,
    /// Registered, but waiting for the user's approval in System Settings
    /// › General › Login Items.
    NeedsApproval,
    /// Not here: a development build, or another system.
    Unavailable,
}

/// How long [`status`] waits for the system's answer.
pub const STATUS_WAIT: Duration = Duration::from_secs(2);

/// Whether AI Juggler opens at login now, as the system says within
/// [`STATUS_WAIT`]; past it, the last answer known ([`LoginItem::Unavailable`]
/// before the first).
///
/// WHY (0.5.9): `-[SMAppService status]` is a synchronous XPC request to
/// macOS's `smd` with no time limit; on 2026-12-13 `smd` didn't answer and
/// This Mac's read (`own::measure`) blocked for 33 minutes. One read runs
/// at a time: a late one is waited on again by the next ask, never asked
/// twice.
#[must_use]
pub fn status() -> LoginItem {
    static ASKING: Mutex<Asking> = Mutex::new(Asking::new());
    answer_within(imp::status, STATUS_WAIT, &ASKING)
}

/// The read in flight, and the last answer it gave.
struct Asking {
    pending: Option<mpsc::Receiver<LoginItem>>,
    last: LoginItem,
}

impl Asking {
    const fn new() -> Self {
        Self {
            pending: None,
            last: LoginItem::Unavailable,
        }
    }
}

fn answer_within(read: fn() -> LoginItem, wait: Duration, asking: &Mutex<Asking>) -> LoginItem {
    let mut asking = asking
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let answer = if let Some(pending) = asking.pending.take() {
        pending
    } else {
        let (tell, answer) = mpsc::sync_channel(1);
        let started = std::thread::Builder::new()
            .name("login-item-status".to_owned())
            .spawn(move || {
                let _ = tell.send(read());
            });
        if started.is_err() {
            return asking.last;
        }
        answer
    };
    match answer.recv_timeout(wait) {
        Ok(now) => {
            asking.last = now;
            now
        }
        Err(mpsc::RecvTimeoutError::Timeout) => {
            asking.pending = Some(answer);
            asking.last
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => asking.last,
    }
}

/// Turns opening at login on or off; returns how it stands after.
///
/// # Errors
///
/// The system's own words when it refuses (an unsigned build, the user's
/// own setting).
pub fn set(on: bool) -> Result<LoginItem, String> {
    imp::set(on)
}

#[cfg(target_os = "macos")]
mod imp {
    use objc2_service_management::{SMAppService, SMAppServiceStatus};

    use super::LoginItem;

    fn service() -> objc2::rc::Retained<SMAppService> {
        // SAFETY (D-26 audit): `+[SMAppService mainAppService]` is a class
        // method with no arguments that returns the calling app's own
        // service object, retained; it has no preconditions on macOS 13+
        // (AI Juggler requires 14).
        unsafe { SMAppService::mainAppService() }
    }

    pub fn status() -> LoginItem {
        let service = service();
        // SAFETY (D-26 audit): `-status` only reads the service's
        // registration state; it takes no arguments and changes nothing.
        let raw = unsafe { service.status() };
        match raw {
            SMAppServiceStatus::Enabled => LoginItem::On,
            SMAppServiceStatus::NotRegistered => LoginItem::Off,
            SMAppServiceStatus::RequiresApproval => LoginItem::NeedsApproval,
            _ => LoginItem::Unavailable,
        }
    }

    pub fn set(on: bool) -> Result<LoginItem, String> {
        let service = service();
        let done = if on {
            // SAFETY (D-26 audit): `-registerAndReturnError:` takes only
            // the receiver; the binding owns the error out-parameter and
            // returns it as `Err`. It may show the system's notice; it has
            // no memory-safety preconditions.
            unsafe { service.registerAndReturnError() }
        } else {
            // SAFETY (D-26 audit): as `register`, for `-unregisterAndReturnError:`.
            unsafe { service.unregisterAndReturnError() }
        };
        done.map_err(|error| error.localizedDescription().to_string())?;
        Ok(status())
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    use super::LoginItem;

    pub fn status() -> LoginItem {
        LoginItem::Unavailable
    }

    pub fn set(_on: bool) -> Result<LoginItem, String> {
        Err("Opening at login is only on macOS.".to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static LATE_READS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    fn late_on() -> LoginItem {
        LATE_READS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(400));
        LoginItem::On
    }

    fn at_once_off() -> LoginItem {
        LoginItem::Off
    }

    /// 0.5.9: a system that doesn't answer in time gives the last answer
    /// known at the wait, never a hang; the next ask waits on the same
    /// read (never a second one), and takes its answer once it comes.
    #[test]
    fn a_late_answer_never_hangs_and_is_never_asked_twice() {
        let asking = Mutex::new(Asking::new());
        let wait = Duration::from_millis(50);
        let started = std::time::Instant::now();
        assert_eq!(
            answer_within(late_on, wait, &asking),
            LoginItem::Unavailable
        );
        assert!(
            started.elapsed() < Duration::from_millis(300),
            "it waited {:?}",
            started.elapsed()
        );
        assert_eq!(
            answer_within(late_on, wait, &asking),
            LoginItem::Unavailable
        );
        assert_eq!(
            LATE_READS.load(std::sync::atomic::Ordering::SeqCst),
            1,
            "one read in flight"
        );
        assert_eq!(
            answer_within(late_on, Duration::from_secs(2), &asking),
            LoginItem::On
        );
        assert_eq!(answer_within(at_once_off, wait, &asking), LoginItem::Off);
    }

    /// A development build has no bundle to register: the status says
    /// so, and asking never pretends it worked.
    #[test]
    fn an_unbundled_build_reads_unavailable_or_off_and_never_claims_on() {
        let now = status();
        assert_ne!(now, LoginItem::On, "a test binary never opens at login");
    }
}

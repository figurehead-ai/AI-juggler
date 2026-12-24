//! The wall clock every crate reads ([`now_ms`], behind
//! [`crate::Timestamp::now`]), and its pin for tests.
//!
//! 0.5.11 (D-200, the Bot gate made reproducible): two runs of one build
//! gave the model different requests, so the same build passed 79 cases
//! one run and 107 the next. The clock was most of it: `<now>`, "since
//! 5:33 AM", "resets at 3:31 AM", quiet hours and the next report all
//! moved with the hour the run started; and records written in the same
//! millisecond took their order from random ids. A test pins, for its
//! own thread only (`pin`):
//! - **the time**: the first read gives the pinned instant and each read
//!   after it one millisecond more, so the run's reads come out the same
//!   every run and two writes never share a time unless one read is used
//!   for both (as a batch does);
//! - **the zone** the app reads its local time in ([`pinned_zone`]);
//! - **ids**: a store that would add random bits to an id (to keep ids
//!   written in the same millisecond apart) takes the next number of a
//!   count instead ([`pinned_serial`]), so their order is the order they
//!   were written in;
//! - **waits**: a wait that gives up on a loaded machine (an embedding's
//!   1.5 s, a tool's time-out, a turn's 45 s budget) lasts
//!   [`PINNED_WAIT`] at least ([`patient`]), so how busy the machine is
//!   never changes the path a turn takes; the gate times every turn
//!   itself and fails one over 60 s.
//!
//! The pin is test-only: this crate's own tests, and another crate's
//! through the `pinned-clock` feature, which only a dev-dependency turns
//! on. A build can't pin, so what users get reads the real clock.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The least a wait lasts on a thread whose clock is pinned ([`patient`]).
pub const PINNED_WAIT: Duration = Duration::from_secs(300);

/// Now, epoch milliseconds: the wall clock (the epoch if the system clock
/// is before 1970; saturated if it is absurdly far ahead), or the pinned
/// clock's next reading on a thread that pinned it.
#[must_use]
pub fn now_ms() -> i64 {
    #[cfg(any(test, feature = "pinned-clock"))]
    if let Some(at) = pinned::read() {
        return at;
    }
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or_default()
}

/// The IANA zone this thread's pin names, if it pinned one (never in a
/// build: the app reads the zone the system sets).
#[cfg(any(test, feature = "pinned-clock"))]
#[must_use]
pub fn pinned_zone() -> Option<String> {
    pinned::zone()
}

/// The zone a pin names: never, in a build.
#[cfg(not(any(test, feature = "pinned-clock")))]
#[must_use]
pub const fn pinned_zone() -> Option<String> {
    None
}

/// The next number of this thread's pinned count, for an id that would
/// otherwise take random bits (`None` when nothing is pinned, and always
/// in a build).
#[cfg(any(test, feature = "pinned-clock"))]
#[must_use]
pub fn pinned_serial() -> Option<u64> {
    pinned::serial()
}

/// A pinned serial: never, in a build.
#[cfg(not(any(test, feature = "pinned-clock")))]
#[must_use]
pub const fn pinned_serial() -> Option<u64> {
    None
}

/// Whether this thread's clock is pinned (never in a build).
#[cfg(any(test, feature = "pinned-clock"))]
#[must_use]
pub fn is_pinned() -> bool {
    pinned::is_pinned()
}

/// How long a wait of `wait` lasts: `wait`, or at least [`PINNED_WAIT`] on
/// a thread whose clock is pinned (never in a build).
#[must_use]
pub fn patient(wait: Duration) -> Duration {
    // A measured run (`AIJ_REAL_WAITS`, the reviewer's 2026-12-23
    // timings) keeps every wait as a build has it, its clock pinned or not.
    #[cfg(any(test, feature = "pinned-clock"))]
    if pinned::is_pinned() && std::env::var_os("AIJ_REAL_WAITS").is_none() {
        return wait.max(PINNED_WAIT);
    }
    wait
}

#[cfg(any(test, feature = "pinned-clock"))]
pub use pinned::{Pinned, pin};

#[cfg(any(test, feature = "pinned-clock"))]
mod pinned {
    use std::cell::{Cell, RefCell};

    /// One thread's pin: whose it is, the next reading, the zone, the next
    /// serial.
    #[derive(Clone, Debug)]
    struct Pin {
        id: u64,
        next_ms: i64,
        zone: Option<String>,
        serial: u64,
    }

    thread_local! {
        static PIN: RefCell<Option<Pin>> = const { RefCell::new(None) };
        static PINS: Cell<u64> = const { Cell::new(0) };
    }

    /// Holds this thread's pin; dropped while it is still the newest, the
    /// wall clock is back (the newest pin wins: one made after it and
    /// still held stays).
    #[derive(Debug)]
    #[must_use = "the pin ends when this is dropped"]
    pub struct Pinned {
        id: u64,
    }

    impl Drop for Pinned {
        fn drop(&mut self) {
            PIN.with(|pin| {
                let mut pin = pin.borrow_mut();
                if pin.as_ref().is_some_and(|p| p.id == self.id) {
                    *pin = None;
                }
            });
        }
    }

    /// Pins this thread's clock at `at_ms` (its first reading) and its zone
    /// at `zone` (an IANA name; `None` keeps the system's), and starts the
    /// serials at 1, until the guard is dropped.
    pub fn pin(at_ms: i64, zone: Option<&str>) -> Pinned {
        let id = PINS.with(|n| {
            n.set(n.get().wrapping_add(1));
            n.get()
        });
        PIN.with(|pin| {
            *pin.borrow_mut() = Some(Pin {
                id,
                next_ms: at_ms,
                zone: zone.map(str::to_owned),
                serial: 1,
            });
        });
        Pinned { id }
    }

    pub(super) fn read() -> Option<i64> {
        PIN.with(|pin| {
            pin.borrow_mut().as_mut().map(|pin| {
                let at = pin.next_ms;
                pin.next_ms = at.saturating_add(1);
                at
            })
        })
    }

    pub(super) fn is_pinned() -> bool {
        PIN.with(|pin| pin.borrow().is_some())
    }

    pub(super) fn zone() -> Option<String> {
        PIN.with(|pin| pin.borrow().as_ref().and_then(|pin| pin.zone.clone()))
    }

    pub(super) fn serial() -> Option<u64> {
        PIN.with(|pin| {
            pin.borrow_mut().as_mut().map(|pin| {
                let n = pin.serial;
                pin.serial = n.saturating_add(1);
                n
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::{PINNED_WAIT, now_ms, patient, pin, pinned_serial, pinned_zone};

    #[test]
    fn a_pinned_clock_reads_the_same_every_run_and_never_twice_alike() {
        let wall = now_ms();
        assert!(wall > 1_700_000_000_000, "the wall clock: {wall}");
        assert_eq!(pinned_zone(), None);
        assert_eq!(pinned_serial(), None);
        let second = Duration::from_secs(1);
        assert_eq!(patient(second), second);
        let pinned = pin(1_000, Some("Europe/Lisbon"));
        assert_eq!(patient(second), PINNED_WAIT);
        assert_eq!((now_ms(), now_ms(), now_ms()), (1_000, 1_001, 1_002));
        assert_eq!(crate::Timestamp::now().millis(), 1_003);
        assert_eq!(pinned_zone().as_deref(), Some("Europe/Lisbon"));
        assert_eq!((pinned_serial(), pinned_serial()), (Some(1), Some(2)));
        // Another thread reads the wall clock.
        let there = std::thread::spawn(|| (now_ms(), pinned_zone()))
            .join()
            .unwrap();
        assert!(there.0 >= wall && there.1.is_none(), "{there:?}");
        // A newer pin wins, and starts again; the older one dropped leaves it.
        let newer = pin(50, None);
        assert_eq!(
            (now_ms(), pinned_zone(), pinned_serial()),
            (50, None, Some(1))
        );
        drop(pinned);
        assert_eq!(now_ms(), 51);
        drop(newer);
        assert!(now_ms() >= wall);
        assert_eq!(patient(second), second);
        assert_eq!(pinned_zone(), None);
    }

    /// A store opened on a pinned clock makes a project's default pool at
    /// the project's own time, never SQLite's real clock.
    #[test]
    fn a_pinned_store_stamps_default_pools_with_the_apps_clock() {
        let _pinned = pin(1_765_000_000_000, None);
        let storage = crate::storage::Storage::open_in_memory().unwrap();
        let project = storage
            .projects()
            .ensure(std::path::Path::new("/tmp/pinned-clock-project"))
            .unwrap();
        let (pool, joined): (i64, i64) = storage
            .raw_conn()
            .query_row(
                "SELECT p.created_at, m.joined_at FROM pools p JOIN pool_members m ON m.pool_id = p.id
                 WHERE p.project = ?1",
                [project.id.as_str()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        let made: i64 = storage
            .raw_conn()
            .query_row(
                "SELECT created_at FROM projects WHERE id = ?1",
                [project.id.as_str()],
                |row| row.get(0),
            )
            .unwrap();
        assert!(
            (1_765_000_000_000..1_765_000_100_000).contains(&made),
            "{made}"
        );
        assert_eq!((pool, joined), (made, made));
    }
}

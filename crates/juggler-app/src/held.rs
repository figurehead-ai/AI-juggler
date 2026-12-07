//! 0.5.7: the storage lock, timed. Everything the app reads or writes
//! goes through one lock, so one long hold stalls every screen at once
//! (Dev on 2026-12-07: every command waited 6 s after a start, and no
//! command or tick was the one holding it). [`Held`] is a `Mutex` that
//! remembers where each hold was taken (`#[track_caller]`) and, once a
//! hold over [`HOLD_BUDGET`] is let go, logs its length, that place and
//! its thread. Nothing else changes: the same lock, the same poisoning.

use std::ops::{Deref, DerefMut};
use std::panic::Location;
use std::sync::{LockResult, Mutex, MutexGuard, PoisonError, TryLockError, TryLockResult};
use std::time::{Duration, Instant};

/// A hold longer than this is logged when it ends.
pub const HOLD_BUDGET: Duration = Duration::from_secs(1);

/// A `Mutex` whose long holds are logged with where they were taken.
#[derive(Debug, Default)]
pub struct Held<T> {
    inner: Mutex<T>,
}

/// A hold of [`Held`]: derefs to the value; logs a long hold when dropped.
#[derive(Debug)]
pub struct HeldGuard<'a, T> {
    guard: Option<MutexGuard<'a, T>>,
    since: Instant,
    at: &'static Location<'static>,
}

impl<T> Held<T> {
    /// Holds `value`.
    pub const fn new(value: T) -> Self {
        Self {
            inner: Mutex::new(value),
        }
    }

    /// Takes the lock, as [`Mutex::lock`].
    ///
    /// # Errors
    ///
    /// The lock is poisoned (a thread panicked holding it); the hold is
    /// still inside the error, as `Mutex`'s is.
    #[track_caller]
    pub fn lock(&self) -> LockResult<HeldGuard<'_, T>> {
        let at = Location::caller();
        match self.inner.lock() {
            Ok(guard) => Ok(HeldGuard::new(guard, at)),
            Err(poisoned) => Err(PoisonError::new(HeldGuard::new(poisoned.into_inner(), at))),
        }
    }

    /// Takes the lock if it is free, as [`Mutex::try_lock`].
    ///
    /// # Errors
    ///
    /// It is held elsewhere, or poisoned.
    #[track_caller]
    pub fn try_lock(&self) -> TryLockResult<HeldGuard<'_, T>> {
        let at = Location::caller();
        match self.inner.try_lock() {
            Ok(guard) => Ok(HeldGuard::new(guard, at)),
            Err(TryLockError::WouldBlock) => Err(TryLockError::WouldBlock),
            Err(TryLockError::Poisoned(poisoned)) => Err(TryLockError::Poisoned(PoisonError::new(
                HeldGuard::new(poisoned.into_inner(), at),
            ))),
        }
    }
}

impl<T> Held<T> {
    /// Clears a poisoned lock, as [`Mutex::clear_poison`].
    pub fn clear_poison(&self) {
        self.inner.clear_poison();
    }
}

impl<'a, T> HeldGuard<'a, T> {
    fn new(guard: MutexGuard<'a, T>, at: &'static Location<'static>) -> Self {
        Self {
            guard: Some(guard),
            since: Instant::now(),
            at,
        }
    }
}

impl<T> Deref for HeldGuard<'_, T> {
    type Target = T;

    #[expect(
        clippy::expect_used,
        reason = "the guard is taken only in drop: present for every deref"
    )]
    fn deref(&self) -> &T {
        self.guard.as_deref().expect("held until dropped")
    }
}

impl<T> DerefMut for HeldGuard<'_, T> {
    #[expect(
        clippy::expect_used,
        reason = "the guard is taken only in drop: present for every deref"
    )]
    fn deref_mut(&mut self) -> &mut T {
        self.guard.as_deref_mut().expect("held until dropped")
    }
}

impl<T> Drop for HeldGuard<'_, T> {
    fn drop(&mut self) {
        let held = self.since.elapsed();
        // Let go first: the log never lengthens the hold.
        drop(self.guard.take());
        if held > HOLD_BUDGET {
            tracing::warn!(
                target: "juggler::storage",
                "storage held {} ms at {}:{} on {}",
                held.as_millis(),
                self.at.file(),
                self.at.line(),
                std::thread::current().name().unwrap_or("an unnamed thread"),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hold_derefs_and_lets_go() {
        let held = Held::new(1);
        {
            let mut guard = held.lock().unwrap();
            *guard += 1;
            assert!(held.try_lock().is_err(), "held");
        }
        assert_eq!(*held.try_lock().unwrap(), 2, "let go when dropped");
    }

    #[test]
    fn a_hold_remembers_where_it_was_taken() {
        let held = Held::new(());
        let guard = held.lock().unwrap();
        assert_eq!(guard.at.file(), file!());
    }
}

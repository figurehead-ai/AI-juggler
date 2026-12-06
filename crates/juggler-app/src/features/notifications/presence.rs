//! 0.5.7 (D-175): whether the user is at this Mac. **Away means away from
//! the computer**: no keyboard or mouse input for [`super::AWAY_MS`], the
//! screen locked or the Mac asleep. It never means "AI Juggler's window
//! isn't in front": AI Juggler sits behind the user's apps all day, and
//! counting that as away held every Bot report back (the maintainer's
//! Nightly wrote none in a day).
//!
//! The system's idle time is read from the I/O registry (`HIDIdleTime`,
//! through `ioreg`: no permission, no system prompt, nothing of another
//! process's). Input is counted only on an unlocked screen, so a Mac that
//! slept or sat locked is away once the gap reaches [`super::AWAY_MS`], and
//! the first input after it is the return that makes one report cover the
//! window (ADR-0042 §2.2's return rule, unchanged). AI Juggler's window
//! coming to the front is input too, so a Mac whose idle time can't be
//! read still knows the user is there when they use AI Juggler.

use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use super::AWAY_MS;
use crate::state::AppState;

/// The user's last input at this Mac, as far as AI Juggler knows it.
#[derive(Debug)]
pub struct Presence {
    last_input_ms: AtomicI64,
}

impl Presence {
    /// Present at `now_ms` (the app starts with the user there).
    #[must_use]
    pub const fn new(now_ms: i64) -> Self {
        Self {
            last_input_ms: AtomicI64::new(now_ms),
        }
    }

    /// Input `idle_ms` before `now_ms` on an unlocked screen. `true` when
    /// it ends an absence of [`AWAY_MS`] or more: the user came back.
    pub fn input(&self, now_ms: i64, idle_ms: i64) -> bool {
        let at = now_ms - idle_ms.max(0);
        let before = self.last_input_ms.fetch_max(at, Ordering::Relaxed);
        at > before && at - before >= AWAY_MS
    }

    /// A test's last input (to start away).
    #[cfg(test)]
    pub fn set_last_input_for_test(&self, at_ms: i64) {
        self.last_input_ms.store(at_ms, Ordering::Relaxed);
    }

    /// No input for [`AWAY_MS`] or more at `now_ms`.
    #[must_use]
    pub fn away(&self, now_ms: i64) -> bool {
        now_ms - self.last_input_ms.load(Ordering::Relaxed) >= AWAY_MS
    }
}

/// The presence check on the app's 30 s tick: the system's idle time and
/// the lock read, the return told to the report's trigger state. Nothing
/// when the idle time can't be read (AI Juggler's own focus stands in).
pub fn tick(state: &Arc<AppState>) {
    let now = crate::commands::now_millis();
    let Some(idle) = idle_ms() else {
        return;
    };
    // No input since the last look worth a lock read: nothing to count.
    if idle >= AWAY_MS {
        return;
    }
    // A lock state that can't be read counts as unlocked: a report
    // written while the user is away harms nothing; one held back does.
    if crate::focus::screen_locked().unwrap_or(false) {
        return;
    }
    if state.notifier.presence().input(now, idle) {
        crate::features::digest::runtime::returned(state, now);
    }
}

/// The time since the last keyboard or mouse input, from the I/O
/// registry's `HIDIdleTime` (nanoseconds); `None` off macOS or when it
/// can't be read.
#[must_use]
pub fn idle_ms() -> Option<i64> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    let out = juggler_adapter::process::helper("/usr/sbin/ioreg")
        .args(["-c", "IOHIDSystem", "-r", "-d", "1", "-k", "HIDIdleTime"])
        .output()
        .ok()
        .filter(|out| out.status.success())?;
    idle_of(&String::from_utf8_lossy(&out.stdout))
}

/// The first `"HIDIdleTime" = <ns>` in `ioreg`'s text, in milliseconds.
fn idle_of(text: &str) -> Option<i64> {
    let rest = text.split("\"HIDIdleTime\"").nth(1)?;
    let digits: String = rest
        .trim_start()
        .strip_prefix('=')?
        .trim_start()
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse::<i64>().ok().map(|ns| ns / 1_000_000)
}

#[cfg(test)]
#[path = "presence_tests.rs"]
mod tests;

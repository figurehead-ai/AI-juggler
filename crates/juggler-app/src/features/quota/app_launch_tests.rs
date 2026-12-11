//! 0.5.9 (D-197): the hidden launch's watch, on a scripted Mac.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

use super::*;

/// A scripted Mac: how the app looks at each look, and what was quit.
struct Script {
    /// From which look on the app shows itself / is in front.
    shown_from: Option<u32>,
    active_from: Option<u32>,
    looks: AtomicU32,
    quit: Mutex<Vec<u32>>,
    alive: bool,
}

impl Script {
    fn new() -> Self {
        Self {
            shown_from: None,
            active_from: None,
            looks: AtomicU32::new(0),
            quit: Mutex::new(Vec::new()),
            alive: true,
        }
    }
    fn quit_pids(&self) -> Vec<u32> {
        self.quit.lock().unwrap().clone()
    }
}

impl Starter for Script {
    fn trusted(&self, _: &Path) -> Result<(), String> {
        Ok(())
    }
    fn start(&self, _: &crate::features::places::start::Launch) -> Result<(), String> {
        Ok(())
    }
    fn detached(&self, _: u32, _: Option<i64>) -> bool {
        false
    }
    fn quit(&self, pid: u32) -> Result<(), String> {
        self.quit.lock().unwrap().push(pid);
        Ok(())
    }
    fn alive(&self, _: u32, _: Option<i64>) -> bool {
        self.alive && self.quit.lock().unwrap().is_empty()
    }
}

impl Watch for Script {
    fn not_now(&self) -> Option<&'static str> {
        None
    }
    fn find(&self, _: &HostRegistry, _: &str, _: &Path, _: i64) -> Option<(u32, Option<i64>)> {
        Some((42, Some(1)))
    }
    fn runs(&self, _: &HostRegistry, _: &str, _: &Path) -> bool {
        false
    }
    fn seen(&self, _: u32) -> Option<Seen> {
        let look = self.looks.fetch_add(1, Ordering::SeqCst);
        Some(Seen {
            hidden: self.shown_from.is_none_or(|from| look < from),
            active: self.active_from.is_some_and(|from| look >= from),
        })
    }
    fn pause(&self, _: Duration) {}
}

#[test]
fn the_reading_arriving_quits_only_our_process() {
    let mac = Script::new();
    let looks = AtomicU32::new(0);
    let outcome = watch(&mac, 42, Some(1), || {
        looks.fetch_add(1, Ordering::SeqCst) >= 3
    });
    assert_eq!(outcome, "refreshed");
    assert_eq!(mac.quit_pids(), [42]);
}

#[test]
fn no_reading_by_the_cap_is_quit_as_no_change() {
    let mac = Script::new();
    assert_eq!(watch(&mac, 42, Some(1), || false), "no_change");
    assert_eq!(mac.quit_pids(), [42]);
    // Looked about every half second for 30 seconds, then stopped.
    let looks = mac.looks.load(Ordering::SeqCst);
    assert!((55..=65).contains(&looks), "{looks}");
}

#[test]
fn a_window_that_shows_is_closed_at_once_and_recorded() {
    let mut mac = Script::new();
    mac.shown_from = Some(2);
    assert_eq!(watch(&mac, 42, Some(1), || false), "window_shown");
    assert_eq!(mac.quit_pids(), [42]);
}

/// The lab (aij-test, 2026-12-11): the Claude app came to the front by
/// itself within a second. Its own activation can't be told from the
/// user's, so an app in front is quit at once: nothing is left in front.
#[test]
fn one_that_comes_forward_is_quit_at_once() {
    let mut mac = Script::new();
    mac.active_from = Some(1);
    assert_eq!(watch(&mac, 42, Some(1), || false), "came_forward");
    assert_eq!(mac.quit_pids(), [42]);
}

#[test]
fn one_that_ended_on_its_own_is_not_quit() {
    let mut mac = Script::new();
    mac.alive = false;
    assert_eq!(watch(&mac, 42, Some(1), || true), "refreshed");
    assert_eq!(watch(&mac, 42, Some(1), || false), "no_change");
    assert!(mac.quit_pids().is_empty());
}

#[test]
fn the_lid_is_read_from_ioreg() {
    let closed = "+-o AppleACPIPlatformExpert\n    |   \"AppleClamshellState\" = Yes\n";
    let open = "    |   \"AppleClamshellState\" = No\n";
    assert!(clamshell_closed(closed));
    assert!(!clamshell_closed(open));
    assert!(!clamshell_closed(""));
}

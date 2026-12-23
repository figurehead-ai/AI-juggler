//! 0.5.11: a look whose record can't be kept is no look: with the running
//! Apps' lock poisoned, removing an Account and forgetting a project are
//! refused as not checked, never taken for "nothing running"; and a
//! process table without this app in it is no look at this Mac. (The
//! guards' end-to-end cases, each over a scripted process table:
//! `tests/remove_guard_looks_now.rs`.)

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::features::conversations::procs::Table;
use crate::features::conversations::scan::Os;
use crate::manage::{self, CopyFolder, Mac};

/// A Mac with nothing running.
struct NothingRuns;

impl Os for NothingRuns {
    fn table(&self) -> Table {
        Table::new()
    }
    fn some(&self, _pids: &[u32]) -> Table {
        Table::new()
    }
    fn open_files(&self, _pid: u32) -> Option<Vec<PathBuf>> {
        None
    }
}

#[test]
fn a_poisoned_look_at_the_running_apps_keeps_the_account_and_the_project() {
    let dir = tempfile::tempdir().unwrap();
    let dir = dir.path().canonicalize().unwrap();
    let state = crate::test_support::claude_state(&dir, false);
    let folder = state.accounts_dir().join("work");
    std::fs::create_dir_all(&folder).unwrap();
    let work = crate::test_support::account(
        "acct-work",
        juggler_adapters::CLAUDE_CODE_ID,
        "work",
        folder,
    );
    state
        .storage
        .lock()
        .unwrap()
        .accounts()
        .insert(&work)
        .unwrap();
    let held = Arc::clone(&state);
    let poisoned = std::thread::spawn(move || {
        let _last = held.places.presence.lock().unwrap();
        std::panic::resume_unwind(Box::new("a look that never finished"));
    })
    .join();
    assert!(poisoned.is_err());
    let mac = Mac {
        os: &NothingRuns,
        home: &dir,
    };
    let moved = Cell::new(0);
    let trash = |_: &Path| {
        moved.set(moved.get() + 1);
        Ok(())
    };
    let words =
        manage::account_remove_on(&state, "acct-work", CopyFolder::Trash, &trash, &mac, &|| {})
            .unwrap_err()
            .wire()
            .user_message;
    assert_eq!(
        words,
        "Couldn't check whether anything is open on “work” (what is open couldn't be read), \
         so it stays. Try again in a moment"
    );
    assert_eq!(moved.get(), 0);
    let repo = dir.join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    let project = state
        .storage
        .lock()
        .unwrap()
        .projects()
        .ensure(&repo)
        .unwrap();
    let words = manage::project_forget_on(&state, project.id.as_str(), true, &mac)
        .unwrap_err()
        .wire()
        .user_message;
    assert!(
        words.starts_with("Couldn't check whether a chat is open in repo"),
        "{words}"
    );
}

/// The real Mac's table always holds this app; an empty one (the listing
/// failed) is no look, and this Mac's look now is one.
#[test]
fn a_table_without_this_app_is_no_look_at_this_mac() {
    use crate::features::conversations::procs::Proc;
    let me = std::process::id();
    assert!(!super::sees(&Table::new(), me));
    let mut table = Table::new();
    table.insert(
        me,
        Proc {
            pid: me,
            ppid: Some(1),
            exe: None,
            args: Vec::new(),
            start: None,
        },
    );
    assert!(super::sees(&table, me));
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::claude_state(dir.path(), false);
    let mac = super::ThisMac::of(&state);
    assert!(state.places.made_up.get().is_none());
    assert!(super::sees(&mac.table(), me));
    assert!(!mac.blind());
}

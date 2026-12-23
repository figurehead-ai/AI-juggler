//! 0.5.11: a look whose record can't be kept is no look: with the running
//! Apps' lock poisoned, removing an Account and forgetting a project are
//! refused as not checked, never taken for "nothing running". (The guards'
//! end-to-end cases, each over a scripted process table:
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
        panic!("a look that never finished");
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

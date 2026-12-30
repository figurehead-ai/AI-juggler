//! 0.5.9 (D-197): Codex is asked for its usage only while no Codex holds
//! its folder open, on a scripted process table.

use std::path::{Path, PathBuf};

use super::*;
use crate::features::conversations::procs::{Table, fixture};

/// A process table as a read that worked gives it: this app, and a Codex
/// session (pid 500).
fn with_a_codex() -> Table {
    [
        fixture(
            std::process::id(),
            1,
            "/Applications/AI Juggler.app/Contents/MacOS/juggler-app",
            &["juggler-app"],
        ),
        fixture(500, 1, "/usr/local/bin/codex", &["codex"]),
    ]
    .into_iter()
    .collect()
}

/// The open files a process has: the Codex session's are `files`, any
/// other process's none.
fn open_files(files: Option<Vec<PathBuf>>) -> impl Fn(u32) -> Option<Vec<PathBuf>> {
    move |pid| {
        if pid == 500 {
            files.clone()
        } else {
            Some(Vec::new())
        }
    }
}

fn codex() -> juggler_adapters::CodexAdapter {
    juggler_adapters::CodexAdapter::new()
}

fn folder() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().canonicalize().unwrap();
    (dir, home)
}

fn inside(home: &Path) -> Option<Vec<PathBuf>> {
    Some(vec![home.join("sessions/rollout.jsonl")])
}

#[test]
fn codex_waits_while_a_codex_has_its_folder_open() {
    let (_dir, home) = folder();
    assert!(must_wait(
        &codex(),
        &home,
        &with_a_codex(),
        &open_files(inside(&home))
    ));
}

#[test]
fn codex_is_asked_while_no_codex_has_its_folder_open() {
    let (_dir, home) = folder();
    let elsewhere = Some(vec![PathBuf::from("/private/var/elsewhere/file")]);
    assert!(!must_wait(
        &codex(),
        &home,
        &with_a_codex(),
        &open_files(elsewhere)
    ));
}

/// A Codex whose open files can't be read counts as holding the folder.
#[test]
fn a_codex_whose_open_files_cant_be_read_counts_as_holding() {
    let (_dir, home) = folder();
    assert!(must_wait(
        &codex(),
        &home,
        &with_a_codex(),
        &open_files(None)
    ));
}

/// A tool whose service renews nothing is asked beside its own sessions.
#[test]
fn a_tool_that_needs_no_free_folder_never_waits() {
    let (_dir, home) = folder();
    assert!(!must_wait(
        &juggler_adapters::ClaudeCodeAdapter::new(),
        &home,
        &with_a_codex(),
        &open_files(inside(&home))
    ));
}

/// A process listing that failed (empty: this app isn't in it) is no look
/// at what holds the folder: Codex waits. Red until the wait reads it as
/// not known, as the live look does (`procs::sees`).
#[test]
fn a_failed_process_listing_counts_as_holding() {
    let (_dir, home) = folder();
    assert!(must_wait(&codex(), &home, &Table::new(), &open_files(None)));
}

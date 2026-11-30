//! AJ-E3708: Claude Code's task list as it keeps it beside a session.
//!
//! Its task tools (`TaskCreate`, `TaskUpdate`, `TaskList`, which replace
//! `TodoWrite` on current models) keep one JSON file per task in
//! `<config>/tasks/<list>/<n>.json` (`{id, subject, description, status,
//! blocks, blockedBy}`, beside a `.lock`), the list named by the session
//! by default (`docs/research/switching-capabilities.md`; the shape
//! checked on the lab profile's folder, keys only, 2026-11-30). A list
//! named otherwise (`CLAUDE_CODE_TASK_LIST_ID`) is set in the session's
//! environment, which AI Juggler never reads (D-37), so only the
//! session's own list is read.
//!
//! Read-only and bounded: regular files only (never a link), at most
//! [`FILES_MAX`] of them, each at most [`FILE_MAX`] bytes, only their
//! `status` kept.

use std::path::{Path, PathBuf};

use juggler_adapter::excerpts::TaskTally;

use crate::task_lists::DONE;

/// The most task files one read looks at.
pub const FILES_MAX: usize = 500;

/// The largest task file read.
pub const FILE_MAX: u64 = 64 * 1024;

/// The list folder of the session whose transcript is `transcript`
/// (`<config>/projects/<folder>/<session>.jsonl`); `None` for any other
/// path (a subagent's transcript, a store's link).
#[must_use]
pub fn list_folder(transcript: &Path) -> Option<PathBuf> {
    if transcript.extension()? != "jsonl" {
        return None;
    }
    let session = transcript.file_stem()?.to_str()?;
    let plain = !session.is_empty()
        && session
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    let projects = transcript.parent()?.parent()?;
    if !plain || projects.file_name()? != "projects" {
        return None;
    }
    Some(projects.parent()?.join("tasks").join(session))
}

/// The session's task list as it stands now; `None` when it has none
/// (no folder, no task in it).
#[must_use]
pub fn list_of(transcript: &Path) -> Option<TaskTally> {
    let folder = list_folder(transcript)?;
    let mut statuses = Vec::new();
    for entry in std::fs::read_dir(folder).ok()?.flatten().take(FILES_MAX) {
        let path = entry.path();
        let Ok(meta) = std::fs::symlink_metadata(&path) else {
            continue;
        };
        if !meta.is_file()
            || meta.len() > FILE_MAX
            || path.extension().is_none_or(|ext| ext != "json")
        {
            continue;
        }
        let Some(status) = std::fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
            .and_then(|task| task.get("status")?.as_str().map(str::to_owned))
        else {
            continue;
        };
        statuses.push(status);
    }
    TaskTally::of(statuses.iter().map(String::as_str), |status| status == DONE)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(dir: &Path, n: u32, status: &str) {
        std::fs::write(
            dir.join(format!("{n}.json")),
            serde_json::json!({
                "id": n.to_string(), "subject": format!("task {n}"), "description": "",
                "status": status, "blocks": [], "blockedBy": [],
            })
            .to_string(),
        )
        .unwrap();
    }

    /// Every file of `dir` with its bytes.
    fn snapshot(dir: &Path) -> Vec<(PathBuf, Option<Vec<u8>>)> {
        let mut files: Vec<_> = std::fs::read_dir(dir)
            .unwrap()
            .flatten()
            .map(|e| (e.path(), std::fs::read(e.path()).ok()))
            .collect();
        files.sort();
        files
    }

    #[test]
    fn a_sessions_own_list_is_counted_read_only_and_nothing_else_is_read() {
        let root = tempfile::tempdir().unwrap();
        let config = root.path().join("claude-work");
        let session = "0b1c2d3e-0000-4000-8000-000000000001";
        let transcript = config.join(format!("projects/-w-app/{session}.jsonl"));
        std::fs::create_dir_all(transcript.parent().unwrap()).unwrap();
        std::fs::write(&transcript, "{}\n").unwrap();
        assert_eq!(list_of(&transcript), None, "no folder, no list");
        let list = config.join("tasks").join(session);
        std::fs::create_dir_all(&list).unwrap();
        assert_eq!(list_of(&transcript), None, "an empty list says nothing");
        task(&list, 1, "completed");
        task(&list, 2, "in_progress");
        task(&list, 3, "pending");
        std::fs::write(list.join(".lock"), "").unwrap();
        std::fs::write(list.join("4.json"), "not json").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(list.join("1.json"), list.join("5.json")).unwrap();
        let before = snapshot(&list);
        assert_eq!(list_of(&transcript), Some(TaskTally { done: 1, total: 3 }));
        assert_eq!(snapshot(&list), before, "the read changed nothing");
        // A subagent's transcript and a path that isn't a session's are
        // never matched to a list.
        let sub = config.join(format!(
            "projects/-w-app/{session}/subagents/agent-a1.jsonl"
        ));
        assert_eq!(list_folder(&sub), None);
        assert_eq!(list_folder(&config.join("projects/-w-app/..jsonl")), None);
        assert_eq!(list_folder(Path::new("/w/db.sqlite#ses_1")), None);
    }
}

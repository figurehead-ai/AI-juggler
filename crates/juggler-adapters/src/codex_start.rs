//! AJ-E3706: the commit a Codex thread's folder was at when the thread
//! started (`state_5.sqlite`'s `threads.git_sha`, written by Codex with
//! `git_branch` and `git_origin_url`), so "the commits since it started"
//! is the exact range `<git_sha>..HEAD`, not a time guess
//! (`docs/research/home-feed/git-and-pr-sources.md`). Read-only: the
//! store is opened through `sqlite::open_tool_store` (nothing written
//! beside it), one row by the thread's id.

use std::path::Path;

/// The start commit of thread `thread` in the Codex home `home`, when
/// Codex recorded one in a commit's shape (7 to 40 hex digits); `None`
/// otherwise (no store, no row, no repository then).
#[must_use]
pub fn start_commit(home: &Path, thread: &str) -> Option<String> {
    let conn =
        crate::common::sqlite::open_tool_store(&home.join("state_5.sqlite"), "Codex").ok()?;
    let sha: Option<String> = conn
        .query_row(
            "SELECT git_sha FROM threads WHERE id = ?1",
            [thread],
            |row| row.get(0),
        )
        .ok()?;
    sha.map(|sha| sha.trim().to_ascii_lowercase())
        .filter(|sha| (7..=40).contains(&sha.len()) && sha.chars().all(|c| c.is_ascii_hexdigit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_start_commit_is_read_from_the_thread_row_only() {
        let home = tempfile::tempdir().unwrap();
        let db = juggler_core::storage::open_hardened(home.path().join("state_5.sqlite")).unwrap();
        db.execute_batch(
            "CREATE TABLE threads (id TEXT PRIMARY KEY, git_sha TEXT, git_branch TEXT);
             INSERT INTO threads VALUES ('t1', 'A1B2C3D4E5F6', 'main');
             INSERT INTO threads VALUES ('t2', NULL, NULL);
             INSERT INTO threads VALUES ('t3', 'not a sha', 'main');",
        )
        .unwrap();
        drop(db);
        assert_eq!(
            start_commit(home.path(), "t1").as_deref(),
            Some("a1b2c3d4e5f6")
        );
        assert_eq!(start_commit(home.path(), "t2"), None);
        assert_eq!(start_commit(home.path(), "t3"), None);
        assert_eq!(start_commit(home.path(), "missing"), None);
        assert_eq!(start_commit(&home.path().join("nowhere"), "t1"), None);
    }
}

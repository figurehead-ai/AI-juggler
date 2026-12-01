//! AJ-E3403: the composer's `@` list: the files of a session's project
//! folder, the ones changed lately first (suggested, then all), narrowed
//! by what was typed after the `@`.
//!
//! Read-only: git is asked with `--no-optional-locks` (it never writes
//! its index for us) for the tracked and untracked-but-not-ignored files
//! and for what changed; a folder that isn't a git repository is walked,
//! bounded (depth, count, never into hidden or build folders). Nothing is
//! kept.

use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use super::dto::FileHitInfo;

/// The most files listed or walked.
const FILES_MAX: usize = 50_000;
/// The most changed files offered first.
const SUGGESTED_MAX: usize = 8;
/// The most hits one answer carries.
pub const HITS_MAX: usize = 30;
/// How long git gets.
const GIT_WAIT: Duration = Duration::from_secs(3);
/// How deep a walk goes.
const DEPTH_MAX: usize = 8;
/// Folders a walk never enters.
const SKIP: [&str; 6] = [
    "node_modules",
    "target",
    "dist",
    "build",
    "vendor",
    "__pycache__",
];

/// `git -C folder <args>`, its output's NUL-separated paths; `None` when
/// git isn't there, the folder isn't a repository, or it took too long.
fn git_paths(folder: &Path, args: &[&str]) -> Option<Vec<String>> {
    // The system's git, found by `system_tools::git` (a trusted path, and
    // never `/usr/bin/git` without the developer tools, where it would open
    // Apple's install dialog), run as any of AI Juggler's helpers (its own
    // PATH and an allowlisted environment): it reads the folder, nothing else.
    let git = juggler_adapter::system_tools::git()?;
    let mut child = juggler_adapter::process::helper(git)
        .arg("--no-optional-locks")
        .arg("-C")
        .arg(folder)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut stdout = child.stdout.take()?;
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut out = Vec::new();
        let _ =
            std::io::Read::read_to_end(&mut std::io::Read::take(&mut stdout, 64 << 20), &mut out);
        let _ = tx.send(out);
    });
    let Ok(out) = rx.recv_timeout(GIT_WAIT) else {
        let _ = child.kill();
        let _ = child.wait();
        return None;
    };
    let status = child.wait().ok()?;
    status.success().then(|| {
        out.split(|byte| *byte == 0)
            .filter(|path| !path.is_empty())
            .take(FILES_MAX)
            .map(|path| String::from_utf8_lossy(path).into_owned())
            .collect()
    })
}

/// The folder's files, walked (no git), bounded.
fn walked(folder: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut stack = vec![(folder.to_path_buf(), 0usize)];
    while let Some((dir, depth)) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            if out.len() >= FILES_MAX {
                return out;
            }
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with('.') {
                continue;
            }
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            if kind.is_dir() {
                if depth < DEPTH_MAX && !SKIP.contains(&name.as_ref()) {
                    stack.push((path, depth + 1));
                }
            } else if kind.is_file()
                && let Ok(rel) = path.strip_prefix(folder)
            {
                out.push(rel.to_string_lossy().into_owned());
            }
        }
    }
    out.sort();
    out
}

/// The changed files git names (`status --porcelain -z`), newest kinds
/// first as git lists them.
fn changed(folder: &Path) -> Vec<String> {
    let Some(entries) = git_paths(
        folder,
        &["status", "--porcelain=v1", "-z", "--untracked-files=normal"],
    ) else {
        return Vec::new();
    };
    // Each entry is `XY path`; a rename's old path follows it bare.
    entries
        .into_iter()
        .filter(|entry| entry.as_bytes().get(2) == Some(&b' '))
        .filter_map(|entry| entry.get(3..).map(str::to_owned))
        .filter(|path| !path.ends_with('/'))
        .take(SUGGESTED_MAX)
        .collect()
}

/// How well `path` answers `query` (lower is better); `None` when it
/// doesn't hold it.
fn rank(path: &str, query: &str) -> Option<u8> {
    if query.is_empty() {
        return Some(2);
    }
    let lower = path.to_lowercase();
    let name = Path::new(&lower)
        .file_name()
        .map_or(lower.as_str(), |name| name.to_str().unwrap_or(&lower));
    if name.starts_with(query) {
        Some(0)
    } else if name.contains(query) {
        Some(1)
    } else if lower.contains(query) {
        Some(2)
    } else {
        None
    }
}

/// The files of `folder` that answer `query`: changed ones first, then
/// the best matches, at most [`HITS_MAX`].
#[must_use]
pub fn files_in(folder: &Path, query: &str) -> Vec<FileHitInfo> {
    if !folder.is_dir() {
        return Vec::new();
    }
    let query = query.trim().to_lowercase();
    let all = git_paths(
        folder,
        &[
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ],
    )
    .unwrap_or_else(|| walked(folder));
    let suggested = changed(folder);
    let mut hits: Vec<FileHitInfo> = suggested
        .iter()
        .filter(|path| rank(path, &query).is_some())
        .map(|path| FileHitInfo {
            path: path.clone(),
            suggested: true,
        })
        .collect();
    let mut ranked: Vec<(u8, &String)> = all
        .iter()
        .filter(|path| !suggested.contains(path))
        .filter_map(|path| rank(path, &query).map(|score| (score, path)))
        .collect();
    ranked.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then(a.1.len().cmp(&b.1.len()))
            .then(a.1.cmp(b.1))
    });
    hits.extend(ranked.into_iter().map(|(_, path)| FileHitInfo {
        path: path.clone(),
        suggested: false,
    }));
    hits.truncate(HITS_MAX);
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_folder_is_walked_and_narrowed_names_first() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("src/cart")).unwrap();
        std::fs::create_dir_all(root.join("node_modules/x")).unwrap();
        std::fs::create_dir_all(root.join(".hidden")).unwrap();
        for file in [
            "src/cart/total.ts",
            "src/totals.md",
            "README.md",
            "node_modules/x/total.js",
            ".hidden/total",
        ] {
            std::fs::write(root.join(file), "x").unwrap();
        }
        let hits = files_in(root, "TOTAL");
        let paths: Vec<&str> = hits.iter().map(|hit| hit.path.as_str()).collect();
        assert_eq!(paths, ["src/totals.md", "src/cart/total.ts"]);
        assert!(
            hits.iter().all(|hit| !hit.suggested),
            "no git, nothing changed to suggest"
        );
        assert_eq!(files_in(root, "").len(), 3);
        assert!(files_in(&root.join("missing"), "x").is_empty());
    }

    #[test]
    fn a_name_that_starts_with_the_words_ranks_first() {
        assert_eq!(rank("src/cart/total.ts", "tot"), Some(0));
        assert_eq!(rank("src/subtotal.ts", "tot"), Some(1));
        assert_eq!(rank("total/x.ts", "tot"), Some(2));
        assert_eq!(rank("src/x.ts", "tot"), None);
    }
}

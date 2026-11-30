//! AJ-E2329: a move step that adds one line of the tool's own
//! bookkeeping after a history's last byte (`MoveStep::AppendLine`):
//! where it was before, the bytes it adds, the write itself, and the
//! check after the apps ran for a line a repair added in place.

use std::io::Write as _;
use std::path::{Path, PathBuf};

use juggler_adapter::moving::MoveStep;

use super::state::{self, State};
use super::{Report, Transaction};

/// AJ-E2329: a line a move adds to a history, as bytes: the line and its
/// line end.
pub(super) fn line_bytes(line: &str) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(line.len() + 1);
    bytes.extend_from_slice(line.as_bytes());
    bytes.push(b'\n');
    bytes
}

/// AJ-E2329: adds `bytes` to the end of the history at `path`, which is
/// `size` bytes long and ends a line (a history whose last line is cut
/// short is left as it is), then syncs it.
pub(super) fn append_line(path: &Path, size: u64, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::{Read as _, Seek as _};
    let mut file = std::fs::OpenOptions::new()
        .read(true)
        .append(true)
        .open(path)?;
    if file.metadata()?.len() != size {
        return Err(std::io::Error::other("it changed since the backup"));
    }
    if size > 0 {
        let mut last = [0_u8; 1];
        file.seek(std::io::SeekFrom::Start(size - 1))?;
        file.read_exact(&mut last)?;
        if last[0] != b'\n' {
            return Err(std::io::Error::other("its last line is cut short"));
        }
    }
    file.write_all(bytes)?;
    file.sync_all()
}

impl Transaction {
    /// AJ-E2329: the file a history at `to` was before the move: the
    /// backup of the rename that put it there, else (a repair, R10: no
    /// rename) its own backup.
    pub(super) fn moved_file(&self, to: &Path) -> Option<&state::FileState> {
        let renamed = self.manifest.plan.steps.iter().find_map(|step| match step {
            MoveStep::Rename { from, to: at, .. } if at == to => Some(from.as_path()),
            _ => None,
        });
        match self.before(renamed.unwrap_or(to)) {
            Some(State::File(file)) => Some(file),
            _ => None,
        }
    }

    /// AJ-E2329 R10: the histories a line is added to that no step
    /// renamed (a repair's), with their state before.
    fn appended_in_place(&self) -> Vec<(PathBuf, state::FileState, Vec<u8>)> {
        self.manifest
            .plan
            .steps
            .iter()
            .filter_map(|step| match step {
                MoveStep::AppendLine { path, line } => Some((path, line)),
                _ => None,
            })
            .filter(|(path, _)| {
                !self
                    .manifest
                    .plan
                    .steps
                    .iter()
                    .any(|s| matches!(s, MoveStep::Rename { to, .. } if to == *path))
            })
            .filter_map(|(path, line)| match self.before(path) {
                Some(State::File(file)) => Some((path.clone(), file.clone(), line_bytes(line))),
                _ => None,
            })
            .collect()
    }

    /// AJ-E2329: the bytes the plan adds to the end of the history at
    /// `to` (its line and line end), when it adds any.
    pub(super) fn added_to(&self, to: &Path) -> Option<Vec<u8>> {
        self.manifest.plan.steps.iter().find_map(|step| match step {
            MoveStep::AppendLine { path, line } if path == to => Some(line_bytes(line)),
            _ => None,
        })
    }

    /// R10: the check after the apps ran of each history a repair added
    /// a line to in place.
    pub(super) fn check_in_place(&self, report: &mut Report) {
        // AJ-E2329 R10: a history a repair added a line to in place still
        // has its old bytes, then that line (the app's own after it).
        for (path, file, ours) in self.appended_in_place() {
            let added = state::starts_with(&path, &file);
            report.check(
                format!("{} still starts with every byte it had", path.display()),
                added.is_some(),
            );
            if let Some(after) = added {
                report.check(
                    format!("{} still has the line the move added", path.display()),
                    after.starts_with(&ours),
                );
            }
        }
    }
}

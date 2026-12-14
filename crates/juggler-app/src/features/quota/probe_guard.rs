//! 0.5.9 (usage freshness, the never-a-prompt guard): the probe runs the
//! tool's own local usage command, never a model turn. If a run ever says
//! it went to the model (a future build no longer runs `/usage` locally in
//! `-p` mode, [`juggler_adapter::ToolQuota::limits_probe_went_to_model`]),
//! that build of the tool is never asked again: neither on the cadence nor
//! from "Measure now". A new build (an update changes the program file) is
//! tried once more. At most one such run ever reaches the model per build.

use std::path::Path;
use std::sync::Arc;

use crate::state::AppState;

/// The build the guard stopped, by its program's fingerprint.
pub const SPENT_KEY: &str = "limits_probe_spent";

/// The program's build, as its file is: its path, size and time written.
/// `None` when it can't be read (then nothing is stopped by it).
#[must_use]
pub fn fingerprint(program: &Path) -> Option<String> {
    let meta = std::fs::metadata(program).ok()?;
    let written = meta
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs();
    Some(format!("{}|{}|{written}", program.display(), meta.len()))
}

/// Whether the guard stopped the build at `program`.
#[must_use]
pub fn stopped(state: &Arc<AppState>, program: &Path) -> bool {
    let Some(print) = fingerprint(program) else {
        return false;
    };
    state.storage.lock().is_ok_and(|storage| {
        storage
            .app_settings()
            .get(SPENT_KEY)
            .ok()
            .flatten()
            .is_some_and(|kept| kept == print)
    })
}

/// Stops the build at `program`: a run on it went to the model.
pub fn stop(state: &Arc<AppState>, program: &Path) {
    let Some(print) = fingerprint(program) else {
        return;
    };
    if let Ok(storage) = state.storage.lock() {
        let _ = storage.app_settings().set(SPENT_KEY, &print);
    }
    tracing::warn!(
        "a usage probe run reached the model; this build of the tool is not asked again"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stopped_build_stays_stopped_until_it_changes() {
        let (dir, state) = {
            let dir = tempfile::tempdir().unwrap();
            let state = crate::test_support::bare_state(dir.path().to_path_buf());
            (dir, state)
        };
        let program = dir.path().join("claude");
        std::fs::write(&program, "one build").unwrap();
        assert!(!stopped(&state, &program));
        stop(&state, &program);
        assert!(stopped(&state, &program));
        // An update writes a new program file.
        std::fs::write(&program, "the next build, longer").unwrap();
        assert!(!stopped(&state, &program));
        assert!(!stopped(&state, &dir.path().join("missing")));
    }
}

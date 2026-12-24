//! How a session's state counts in the tree of who works for whom: the
//! one place this feature reads it. The state itself is decided where a
//! session's state is (`features::conversations`), never here.

/// The states that count as working now, in the words the UI reads
/// (`conversations::scan::State::word`).
///
/// "Working in background" (its reply ended, a command or a watcher it
/// started still runs) belongs here once a session's state can say it:
/// add its word, here and in `ui/src/lib/session-standing.ts`.
pub const WORKING: &[&str] = &["working"];

/// The state of a session that waits on the user.
const ASKS_YOU: &str = "asks_you";

/// Whether a session in `state` works now (one that isn't open has none).
#[must_use]
pub fn works(state: Option<&str>) -> bool {
    state.is_some_and(|word| WORKING.contains(&word))
}

/// Whether a session in `state` waits on the user.
#[must_use]
pub fn waits(state: Option<&str>) -> bool {
    state == Some(ASKS_YOU)
}

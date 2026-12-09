//! D-181: the one log line the limits probe writes, when a profile's
//! outcome changes (its first run included): the profile's id and the
//! outcome's word, never anything the run printed or the records hold.
//! Kept apart from the probe, whose module logs nothing it reads
//! (`claude_limits::tests::the_limit_readers_log_nothing`).

/// Logs that `account`'s probe outcome is now `outcome` (one of
/// `probe::ProbeStatusInfo::last_outcome`'s words).
pub(crate) fn outcome_changed(account: &str, outcome: &'static str) {
    tracing::info!(
        account,
        outcome,
        "the limits probe: {}",
        outcome_words(outcome)
    );
}

/// The outcome in words.
fn outcome_words(outcome: &str) -> &'static str {
    match outcome {
        "refreshed" => "a newer reading came in",
        "no_change" => "it ran, and no newer reading came in",
        "signed_out" => "the tool's own sign-in in this folder has ended",
        "timed_out" => "it took too long and was stopped",
        "not_started" => "it couldn't be started",
        _ => "it failed",
    }
}

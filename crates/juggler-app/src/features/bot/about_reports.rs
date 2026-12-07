//! 0.5.7 (class E of the persona bank: "is it working or what?" on Bot
//! reports was answered "I'm not sure if it's working", "what did you say
//! in your last report" with a session's state, and "do you send my stuff
//! anywhere?" / "does talking to you use up my claude" with "I couldn't
//! find anything on that"): two more of `about_bot`'s code-written line
//! sets ([`super::about`]), read-only:
//!
//! - the reports' **history**: the last ones, posted or not (and why not),
//!   what the newest posted one said, and when the next can come;
//! - **privacy**: where this answer runs, what Bot reads (Last messages
//!   only while that is on), what it keeps (never a secret) and sends.

use std::sync::Arc;

use crate::state::AppState;

/// The most reports the history names.
const LAST: usize = 4;
/// The most sentences of the newest posted report quoted.
const QUOTED: usize = 3;

/// Why a report didn't post, in the user's words (also the reports
/// header's last check).
pub(crate) fn why_not(code: Option<&str>) -> &'static str {
    match code {
        Some("check") => {
            "it failed its check (a fact didn't match the records), so nothing went out"
        }
        Some("engine") => "the AI engine couldn't write it",
        Some("budget") => "the AI had reached its limit for reports",
        Some("interrupted") => "it was interrupted before it finished",
        _ => "it was held back",
    }
}

/// The reports' history and the next one, at `now_ms`.
pub fn history_lines(state: &Arc<AppState>, now_ms: i64, out: &mut Vec<String>) {
    let time = |at: i64| super::environment::time_words(at, now_ms);
    let rows = state
        .storage
        .lock()
        .ok()
        .and_then(|storage| storage.bot_reports().page(None, now_ms, LAST).ok())
        .unwrap_or_default();
    if rows.is_empty() {
        out.push("- I haven't posted a report yet.".to_owned());
    } else {
        // Oldest first, as the day went.
        let said: Vec<String> = rows
            .iter()
            .rev()
            .map(|r| {
                let at = time(r.posted_ms.unwrap_or(r.created_ms));
                if r.state == "posted" {
                    format!("{at}: posted")
                } else {
                    format!(
                        "{at}: not posted, because {}",
                        why_not(r.refusal.as_deref())
                    )
                }
            })
            .collect();
        out.push(format!("- My last reports: {}.", said.join("; ")));
        if let Some(newest) = rows.iter().find(|r| r.state == "posted") {
            let sentences: Vec<String> =
                serde_json::from_str::<Vec<serde_json::Value>>(&newest.sentences)
                    .unwrap_or_default()
                    .iter()
                    .filter_map(|s| s.get("text").and_then(serde_json::Value::as_str))
                    .take(QUOTED)
                    .map(|t| format!("\u{201c}{}\u{201d}", super::written::neutral(t)))
                    .collect();
            if !sentences.is_empty() {
                out.push(format!(
                    "- My last posted report ({}) said: {}",
                    time(newest.posted_ms.unwrap_or(newest.created_ms)),
                    sentences.join(" ")
                ));
            }
        }
    }
    let next = crate::features::reports::next::next(state, now_ms);
    let at = next.next_ms.map(time).unwrap_or_default();
    out.push(match (next.state.as_str(), next.waits.as_str()) {
        ("off", _) => {
            "- My reports are switched off, so no report comes until you turn them on.".to_owned()
        }
        ("battery", _) => "- The next report waits: the battery is low.".to_owned(),
        ("away", _) => format!(
            "- The next report comes when you're back at the {}, covering what you missed.",
            juggler_platform::system::computer_noun().0
        ),
        ("quiet", _) if !at.is_empty() => {
            format!("- The next report comes after quiet hours end ({at}).")
        }
        (_, "change") if !at.is_empty() => {
            format!("- The next report can come at {at}, if something changes by then.")
        }
        (_, _) if !at.is_empty() => format!("- The next report comes at {at}."),
        _ => "- The next report comes when something breaks or a lot gets done.".to_owned(),
    });
}

/// Where this answer runs, and what Bot reads, keeps and sends.
pub fn privacy_lines(state: &Arc<AppState>, on_device: bool, out: &mut Vec<String>) {
    // The vendor's noun for this computer ("Mac" on macOS; D-52's seam).
    let here = juggler_platform::system::computer_noun().0;
    out.push(if on_device {
        format!("- This answer runs on this {here}: what you ask me and what I read are not sent anywhere, and talking to me uses none of your Claude, ChatGPT or other plans.")
    } else {
        format!("- This answer runs on the AI service set in Settings, not on this {here}: what I read to answer is sent to it, and it counts toward that service's plan or bill.")
    });
    let last_messages = crate::features::conversations::last_messages::enabled(state);
    out.push(if last_messages {
        "- I read your sessions' records (names, states, times, their questions) and their last messages, because Last messages is on in Settings.".to_owned()
    } else {
        "- I read your sessions' records (names, states, times, their questions), not their messages: Last messages is off in Settings.".to_owned()
    });
    let learning = state
        .storage
        .lock()
        .is_ok_and(|storage| crate::features::learning::enabled(&storage));
    out.push(format!(
        "- I keep only what you tell me to remember{}, on this {here}, and never anything that looks like a password or key; you can see or forget all of it on What Bot remembers.",
        if learning {
            " and what I notice from what you do"
        } else {
            ""
        }
    ));
}

#[cfg(test)]
mod tests {
    use super::{history_lines, privacy_lines};

    /// No report yet: said so, with when the next can come; privacy says
    /// where the answer runs and that Last messages is read only while on.
    #[test]
    fn no_report_yet_and_where_the_answer_runs_are_said() {
        let (_dir, state) = crate::features::bot::tests::state();
        let mut out = Vec::new();
        history_lines(&state, 1_700_000_000_000, &mut out);
        assert_eq!(out[0], "- I haven't posted a report yet.");
        assert!(out[1].starts_with("- "), "{out:?}");
        let mut out = Vec::new();
        privacy_lines(&state, true, &mut out);
        assert!(out[0].contains("uses none of your Claude"), "{out:?}");
        assert!(out[1].contains("Last messages"), "{out:?}");
        assert!(
            out[2].contains("never anything that looks like a password"),
            "{out:?}"
        );
    }
}

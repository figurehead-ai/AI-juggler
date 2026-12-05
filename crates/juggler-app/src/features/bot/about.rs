//! 0.5.6: what Bot itself is, as code-written lines read from the app
//! (the `about_bot` tool's reads, through `tools::app_reads`, and the
//! smart context's about-Bot retrieval): Bot's memory tiers and counts,
//! its reports (times, triggers, quiet hours, preferences, how one is
//! built) and the model each Bot job runs on. Reads only.

use std::sync::Arc;

use crate::state::AppState;

/// The newest stated memories quoted.
const NEWEST: u32 = 5;

/// "9:00 AM", "6:30 PM".
fn clock(hour: u8, minute: u8) -> String {
    let (h, half) = match hour {
        0 => (12, "AM"),
        1..=11 => (hour, "AM"),
        12 => (12, "PM"),
        _ => (hour - 12, "PM"),
    };
    format!("{h}:{minute:02} {half}")
}

fn joined(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [head @ .., last] => format!("{} and {last}", head.join(", ")),
    }
}

/// The lines for `topic`, read from the app now.
#[must_use]
pub fn lines(state: &Arc<AppState>, topic: &str, on_device: bool) -> Vec<String> {
    let all = topic == "all";
    let mut out = Vec::new();
    if all || topic == "memory" {
        memory_lines(state, on_device, &mut out);
    }
    if all || topic == "reports" {
        report_lines(state, &mut out);
    }
    if all || topic == "model" {
        model_lines(state, &mut out);
    }
    out
}

fn memory_lines(state: &Arc<AppState>, on_device: bool, out: &mut Vec<String>) {
    use juggler_core::storage::memory::Kind;
    let Ok(storage) = state.storage.lock() else {
        out.push("- Bot's memory couldn't be read just now.".to_owned());
        return;
    };
    let store = storage.memory();
    let count = |kind: Kind| {
        store
            .current_of_kind(kind, None, 10_000)
            .map_or(0, |r| r.len())
    };
    let turns = storage.chat().count().map_or(0, |c| c.turns);
    out.push(format!(
        "- Short-term: the last turns of this conversation go with every question; Bot's history keeps {turns} questions in all."
    ));
    let notes = count(Kind::Note);
    let prefs = count(Kind::Preference);
    let standing = count(Kind::StandingRequest);
    out.push(format!(
        "- Long-term, what the user told Bot: {notes} notes, {prefs} preferences, {standing} standing requests (watches and report wishes)."
    ));
    let learning = crate::features::learning::enabled(&storage);
    let observed = count(Kind::Observed);
    out.push(format!(
        "- Long-term, what Bot noticed from what the user does: {observed} (Learn from what I do is {}).",
        if learning { "on" } else { "off" }
    ));
    let world_nodes = storage.world().nodes().unwrap_or(0);
    out.push(format!(
        "- The world model: {world_nodes} nodes linking the user's records, memories and what Bot learned; each question brings in the most related ones."
    ));
    let mut newest: Vec<(i64, String)> = Vec::new();
    for kind in [Kind::Note, Kind::Preference] {
        if let Ok(records) = store.current_of_kind(kind, None, NEWEST) {
            newest.extend(records.into_iter().map(|r| (r.created_ms, r.text)));
        }
    }
    newest.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    for (_, text) in newest.into_iter().take(NEWEST as usize) {
        out.push(format!("  Told: \u{201c}{text}\u{201d}"));
    }
    if on_device && let Ok(records) = store.current_of_kind(Kind::Observed, None, 3) {
        for record in records {
            out.push(format!("  Noticed: \u{201c}{}\u{201d}", record.text));
        }
    }
    out.push(
        "- The user sees, edits and forgets each memory in Bot's memory list; a forgotten one leaves the world model too."
            .to_owned(),
    );
}

fn report_lines(state: &Arc<AppState>, out: &mut Vec<String>) {
    use crate::features::digest::scheduler as sched;
    let prefs = state
        .storage
        .lock()
        .ok()
        .and_then(|storage| crate::features::reports::prefs::read(&storage).ok())
        .unwrap_or_default();
    let times: Vec<String> = if prefs.times.is_empty() {
        crate::features::reports::slots::DEFAULT_TIMES.to_vec()
    } else {
        prefs.times.clone()
    }
    .iter()
    .map(|t| clock(t.hour, t.minute))
    .collect();
    let t = prefs.triggers;
    out.push(format!(
        "- Times of day: {}{}{}.",
        joined(&times),
        if prefs.weekdays {
            ", weekdays only"
        } else {
            ", every day"
        },
        if t.scheduled {
            ""
        } else {
            " (time-of-day reports are off)"
        }
    ));
    out.push(format!(
        "- Also when something important happens ({}) and when enough progress adds up ({}: {} points; a finished turn 1, a closed task or a done session 3, a merged pull request 5).",
        if t.important { "on" } else { "off" },
        if t.progress { "on" } else { "off" },
        t.progress_points,
    ));
    out.push(format!(
        "- At most {} reports a day, never two within {} minutes; a time of day within {} minutes of a report folds into it; nothing new posts nothing.",
        t.daily_cap,
        sched::MIN_GAP_MS / 60_000,
        sched::SLOT_FOLD_MS / 60_000,
    ));
    if let Ok(n) = crate::settings_policy::notification_prefs_get_impl(state) {
        out.push(if n.quiet_start == n.quiet_end {
            "- Quiet hours: none.".to_owned()
        } else {
            format!(
                "- No reports in quiet hours, {} to {}.",
                clock(u8::try_from(n.quiet_start).unwrap_or(0), 0),
                clock(u8::try_from(n.quiet_end).unwrap_or(0), 0)
            )
        });
    }
    if let Some((from, to)) = prefs.active {
        out.push(format!(
            "- Active hours: {} to {}.",
            clock(from.hour, from.minute),
            clock(to.hour, to.minute)
        ));
    }
    out.push(
        "- How one is built: code reads what changed since the last report (sessions, tasks, Accounts) and writes one line of facts per project and a runway line when an Account is low; the model words each line; each sentence is checked against its records before it posts."
            .to_owned(),
    );
    for (_, label) in &prefs.rows {
        out.push(format!("  The user asked: {label}"));
    }
    if prefs.rows.is_empty() {
        out.push("- No report preferences stated: the defaults apply.".to_owned());
    }
}

fn model_lines(state: &Arc<AppState>, out: &mut Vec<String>) {
    use crate::features::ai::dto::{AiJob, AiJobState};
    let Ok((jobs, _)) = crate::features::ai::service::jobs_now(state) else {
        out.push("- The models couldn't be read just now.".to_owned());
        return;
    };
    for info in jobs {
        let job = match info.job {
            AiJob::Bot => "Bot's answers",
            AiJob::Report => "Bot reports",
            _ => continue,
        };
        let line = match (info.state, info.model_name) {
            (AiJobState::Ready | AiJobState::Waiting, Some(model)) => format!("- {job}: {model}."),
            (AiJobState::NoEngine, _) => format!("- {job}: no AI set up."),
            _ => format!("- {job}: off."),
        };
        out.push(line);
    }
}

/// What each topic is, as words a question is matched against (0.5.6:
/// retrieval, never routing: a matched topic's lines join the step's
/// context; the tools offered stay the same).
const TOPIC_LABELS: [(&str, &str); 3] = [
    (
        "memory",
        "Bot's memory: what Bot remembers, knows and learned about the user, short-term and long-term, notes, preferences, memories",
    ),
    (
        "reports",
        "Bot's reports: report schedule, times, triggers, quiet hours, how a report is built or written",
    ),
    ("model", "Bot's model: the AI engine or model Bot runs on"),
];

/// Words too common to match a topic by.
const COMMON: [&str; 24] = [
    "what", "whats", "your", "yours", "with", "that", "this", "have", "about", "there", "their",
    "which", "does", "tell", "show", "from", "into", "when", "where", "much", "many", "will",
    "would", "could",
];

fn content_words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric() && c != '\'')
        .map(|w| w.replace('\'', "").to_lowercase())
        .filter(|w| w.chars().count() >= 4 && !COMMON.contains(&w.as_str()))
        .collect()
}

/// Two words match when one starts the other's first five letters
/// ("report" and "reports", "remember" and "remembers").
fn same_word(a: &str, b: &str) -> bool {
    let stem = |w: &str| w.chars().take(5).collect::<String>();
    stem(a) == stem(b)
}

/// The topics `question` matches by its words.
#[must_use]
pub fn topics_matched(question: &str) -> Vec<&'static str> {
    let asked = content_words(question);
    TOPIC_LABELS
        .iter()
        .filter(|(_, label)| {
            let label = content_words(label);
            asked.iter().any(|a| label.iter().any(|l| same_word(a, l)))
        })
        .map(|(topic, _)| *topic)
        .collect()
}

/// The `about_bot` lines a question's words bring into the step's
/// context, each with why it came in.
#[must_use]
pub fn retrieved(state: &Arc<AppState>, question: &str, on_device: bool) -> Vec<String> {
    let mut out = Vec::new();
    for topic in topics_matched(question) {
        for line in lines(state, topic, on_device) {
            let line = line.trim_start_matches("- ").trim();
            out.push(format!(
                "About Bot ({topic}): {line} (why: about Bot, matches your words)"
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::topics_matched;

    /// The maintainer's questions bring Bot's own facts in by their
    /// words; a question about records brings none.
    #[test]
    fn a_question_about_bot_brings_its_topic_in() {
        assert_eq!(topics_matched("What's in your memory?"), ["memory"]);
        assert_eq!(
            topics_matched("Tell me about your short and long term memory"),
            ["memory"]
        );
        assert_eq!(
            topics_matched("How are reports built and what is their schedule?"),
            ["reports"]
        );
        assert_eq!(topics_matched("Which model do you run on?"), ["model"]);
        assert!(topics_matched("How many pools are there?").is_empty());
        assert!(topics_matched("what is 3+5").is_empty());
    }
}

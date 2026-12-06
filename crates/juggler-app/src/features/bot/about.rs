//! 0.5.6: what Bot itself is, as code-written lines read from the app
//! (the `about_bot` tool's reads, through `tools::app_reads`, and the
//! smart context's about-Bot retrieval): Bot's memory tiers and counts,
//! its reports (times, triggers, quiet hours, preferences, how one is
//! built) and the model each Bot job runs on. Reads only.

use std::fmt::Write as _;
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
        out.push("- My memory couldn't be read just now.".to_owned());
        return;
    };
    let store = storage.memory();
    let count = |kind: Kind| {
        store
            .current_of_kind(kind, None, 10_000)
            .map_or(0, |r| r.len())
    };
    // 0.5.6 (the coordinator's bar): Bot's own words, "I" to "you", no
    // zero recited, the things kept named.
    out.push("- Short term, I keep this conversation.".to_owned());
    let told = count(Kind::Note) + count(Kind::Preference);
    let mut newest: Vec<(i64, String)> = Vec::new();
    for kind in [Kind::Note, Kind::Preference] {
        if let Ok(records) = store.current_of_kind(kind, None, NEWEST) {
            newest.extend(records.into_iter().map(|r| (r.created_ms, r.text)));
        }
    }
    newest.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    if told == 0 {
        out.push(
            "- Long term, nothing yet. Tell me something to keep in mind and I'll remember it."
                .to_owned(),
        );
    } else {
        let things = if told == 1 { "thing" } else { "things" };
        let said: Vec<String> = newest
            .into_iter()
            .take(NEWEST as usize)
            .map(|(_, text)| format!("\u{201c}{text}\u{201d}"))
            .collect();
        out.push(format!(
            "- Long term, you've asked me to remember {told} {things}: {}.",
            joined(&said)
        ));
    }
    let standing = count(Kind::StandingRequest);
    if standing > 0 {
        out.push(format!(
            "- I also keep {standing} standing requests of yours (watches and report wishes)."
        ));
    }
    let observed = count(Kind::Observed);
    if !crate::features::learning::enabled(&storage) {
        out.push("- Learning from how you work is off.".to_owned());
    } else if observed > 0 {
        let mut line = format!("- From how you work I've learned {observed} things");
        if on_device && let Ok(records) = store.current_of_kind(Kind::Observed, None, 3) {
            let noticed: Vec<String> = records
                .into_iter()
                .map(|r| format!("\u{201c}{}\u{201d}", r.text))
                .collect();
            let _ = write!(line, ", such as {}", joined(&noticed));
        }
        line.push('.');
        out.push(line);
    }
}

fn report_lines(state: &Arc<AppState>, out: &mut Vec<String>) {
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
    // 0.5.6 (the gate's bar): three short lines in Bot's own words, what
    // is off or unset left out.
    let mut when: Vec<String> = Vec::new();
    if t.scheduled {
        when.push(format!(
            "at {}{}",
            joined(&times),
            if prefs.weekdays {
                " on weekdays"
            } else {
                " every day"
            }
        ));
    }
    if t.important {
        when.push("when something important happens".to_owned());
    }
    if t.progress {
        when.push("when enough progress adds up".to_owned());
    }
    let quiet = crate::settings_policy::notification_prefs_get_impl(state)
        .ok()
        .filter(|n| n.quiet_start != n.quiet_end)
        .map(|n| {
            format!(
                ", never between {} and {} (quiet hours)",
                clock(u8::try_from(n.quiet_start).unwrap_or(0), 0),
                clock(u8::try_from(n.quiet_end).unwrap_or(0), 0)
            )
        })
        .unwrap_or_default();
    let active = prefs
        .active
        .map(|(from, to)| {
            format!(
                ", only between {} and {} (active hours)",
                clock(from.hour, from.minute),
                clock(to.hour, to.minute)
            )
        })
        .unwrap_or_default();
    out.push(if when.is_empty() {
        "- My reports are off.".to_owned()
    } else {
        format!("- I post a report {}{quiet}{active}.", joined(&when))
    });
    out.push(
        "- To build one, I read what changed since my last report and write a short line per project, each checked against its records before it posts."
            .to_owned(),
    );
    for (_, label) in &prefs.rows {
        out.push(format!("- You asked: {label}"));
    }
}

fn model_lines(state: &Arc<AppState>, out: &mut Vec<String>) {
    use crate::features::ai::dto::{AiJob, AiJobState};
    let Ok((jobs, _)) = crate::features::ai::service::jobs_now(state) else {
        out.push("- The models couldn't be read just now.".to_owned());
        return;
    };
    // The model this answer runs on is the step's given line; the
    // reports' own model is said apart, in Bot's words.
    for info in jobs.into_iter().filter(|info| info.job == AiJob::Report) {
        out.push(match (info.state, info.model_name) {
            (AiJobState::Ready | AiJobState::Waiting, Some(model)) => {
                format!("- I write my reports on {model}.")
            }
            (AiJobState::NoEngine, _) => "- My reports have no AI set up.".to_owned(),
            _ => "- My reports are off.".to_owned(),
        });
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
                "About you, Bot ({topic}), in your own words: {line}"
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

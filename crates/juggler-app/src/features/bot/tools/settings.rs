//! 0.5.5 J22 (`docs/research/bot-capability-context.md` §4):
//! **`settings_read`**, Bot's read of the user's settings, from an
//! allowed list only (the maintainer, 2026-12-03): switches, hours and
//! levels, one code-written line each, never a path, a key, an Account's
//! sign-in or anything secret. Read-only: it changes nothing.

use serde::Deserialize;

use crate::features::ai::tools::{Cost, ToolCx, ToolError, ToolOutput, ToolSpec, TypedTool, shape};
use crate::features::bot::dto::BotLang;

/// The areas it reads.
pub const AREAS: [&str; 4] = ["all", "notifications", "privacy", "ai"];

/// `settings_read`'s arguments.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct SettingsArgs {
    /// Which area.
    pub area: String,
}

impl Default for SettingsArgs {
    fn default() -> Self {
        Self {
            area: "all".to_owned(),
        }
    }
}

/// `settings_read`.
pub struct SettingsRead;

const SETTINGS: ToolSpec = ToolSpec::read(
    "settings_read",
    "The user's settings: notifications and quiet hours, privacy switches, which AI features are on.",
    || {
        shape::object(
            "SettingsRead",
            &[(
                "area",
                "Which settings.",
                shape::one_of("SettingsArea", &AREAS),
            )],
        )
    },
    Cost::Cheap,
    160,
);

impl TypedTool for SettingsRead {
    type Args = SettingsArgs;

    fn spec(&self) -> &ToolSpec {
        &SETTINGS
    }

    fn run(&self, args: SettingsArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        super::area_read(
            &AREAS,
            &args.area,
            "all, notifications, privacy or ai",
            "read_settings",
            |area| {
                let lines = cx.reads.settings(area)?;
                Ok(match cx.lang {
                    BotLang::En => lines,
                    BotLang::De => lines.iter().map(|line| in_german(line)).collect(),
                })
            },
        )
    }
}

/// J22's second read: a German question's settings, read in German.
/// Apple's model, given the English lines, answered "Welche Einstellungen
/// habe ich?" in English twice, or in German that said "Uhren" for
/// Watches and "eine Sitzung wartet nach 5 Minuten". Code says each
/// line's label and value in German; the names Settings shows
/// (Last messages, the AI jobs) stay as the app has them, in quotes.
fn in_german(line: &str) -> String {
    let Some((label, value)) = line.strip_prefix("- ").and_then(|l| l.split_once(": ")) else {
        return match line {
            "- The AI jobs, as Settings \u{203a} AI \u{203a} Models has them:" => {
                "- Die KI-Aufgaben, wie Settings \u{203a} AI \u{203a} Models sie zeigt:".to_owned()
            }
            other => other.to_owned(),
        };
    };
    let label = match label {
        "Quiet hours" => "Ruhezeiten".to_owned(),
        "A session waiting on you is notified after" => {
            "Eine Sitzung, die auf dich wartet, wird gemeldet nach".to_owned()
        }
        "Usage warnings at" => "Nutzungswarnungen bei".to_owned(),
        "Last messages (agents' words in the feed and Bot)" => {
            "\u{201e}Last messages\u{201c} (die Worte der Agenten im Feed und in Bot)".to_owned()
        }
        other => format!("\u{201e}{other}\u{201c}"),
    };
    format!("- {label}: {}", value_in_german(value))
}

/// A settings value in German: on/off, hours on the 24-hour clock,
/// minutes and percentages.
fn value_in_german(value: &str) -> String {
    let (state, model) = value
        .split_once(", on ")
        .map_or((value, None), |(state, model)| (state, Some(model)));
    let state = match state {
        "on" => "an".to_owned(),
        "off" => "aus".to_owned(),
        "none" => "keine".to_owned(),
        "no AI set up" => "keine KI eingerichtet".to_owned(),
        other => {
            if let Some((from, to)) = other.split_once(" to ") {
                format!("{} bis {} Uhr", clock(from), clock(to))
            } else {
                other
                    .replace(" min", " Minuten")
                    .replace("% and ", " % und ")
                    .replace("% of a window", " % eines Fensters")
            }
        }
    };
    match model {
        Some(model) => format!("{state}, mit {model}"),
        None => state,
    }
}

/// "10 PM" → "22", "7 AM" → "7", "12 AM" → "0".
fn clock(at: &str) -> String {
    let (hour, half) = at.split_once(' ').unwrap_or((at, ""));
    let Ok(hour) = hour.parse::<u32>() else {
        return at.to_owned();
    };
    match (half, hour) {
        ("AM", 12) => "0".to_owned(),
        ("PM", 1..=11) => (hour + 12).to_string(),
        _ => hour.to_string(),
    }
}

/// One settings line read back: its label (no quotes) and its value.
fn label_value(line: &str) -> Option<(String, &str)> {
    let (label, value) = line.strip_prefix("- ")?.split_once(": ")?;
    let label = label
        .trim_matches(['\u{201e}', '\u{201c}', '\u{201d}', '"'])
        .split('\u{201c}')
        .next()
        .unwrap_or_default()
        .trim()
        .to_owned();
    Some((label, value))
}

/// on/an, off/aus, or none.
fn on_or_off(value: &str) -> Option<bool> {
    let first = value.split([',', ' ', '(']).next().unwrap_or_default();
    match first {
        "on" | "an" => Some(true),
        "off" | "aus" => Some(false),
        _ => None,
    }
}

/// J22's second read ("Is Last messages on?" answered "yes, the newest
/// message shows 'last messages …: on'"): a yes/no question about one
/// setting the reads hold is code's sentence.
#[must_use]
pub fn is_it_on(question: &str, read: &[String], lang: BotLang) -> Option<String> {
    let asked = question
        .trim()
        .trim_end_matches(['?', '.', ' '])
        .to_lowercase();
    let name = asked
        .strip_prefix("is ")
        .or_else(|| asked.strip_prefix("ist "))?;
    let name = name
        .strip_suffix(" on")
        .or_else(|| name.strip_suffix(" off"))
        .or_else(|| name.strip_suffix(" an"))
        .or_else(|| name.strip_suffix(" aus"))?
        .trim();
    if name.is_empty() {
        return None;
    }
    let (label, on) = read
        .iter()
        .flat_map(|part| part.lines())
        .filter_map(label_value)
        .find_map(|(label, value)| {
            let lower = label.to_lowercase();
            (lower == name || lower.starts_with(&format!("{name} (")))
                .then_some(())
                .and_then(|()| on_or_off(value).map(|on| (label.clone(), on)))
        })?;
    let label = label.split(" (").next().unwrap_or(&label).to_owned();
    Some(match (lang, on) {
        (BotLang::En, true) => format!("Yes, \u{201c}{label}\u{201d} is on."),
        (BotLang::En, false) => format!("No, \u{201c}{label}\u{201d} is off."),
        (BotLang::De, true) => format!("Ja, \u{201e}{label}\u{201c} ist an."),
        (BotLang::De, false) => format!("Nein, \u{201e}{label}\u{201c} ist aus."),
    })
}

/// The AI jobs a question names, by the words it uses for them.
const JOB_WORDS: [(&str, &str); 7] = [
    ("summar", "Feed summaries"),
    ("zusammenfass", "Feed summaries"),
    ("review", "Turn reviews"),
    ("digest", "The digest"),
    ("watch", "Watches"),
    ("report", "Bot reports"),
    ("bericht", "Bot reports"),
];

/// A job's name in quotes, the language's own.
fn quote(label: &str, lang: BotLang) -> String {
    match lang {
        BotLang::En => format!("\u{201c}{label}\u{201d}"),
        BotLang::De => format!("\u{201e}{label}\u{201c}"),
    }
}

/// The model after ", on " (or the German ", mit ").
fn model_of(value: &str) -> Option<String> {
    value
        .split_once(", on ")
        .or_else(|| value.split_once(", mit "))
        .map(|(_, model)| model.to_owned())
}

/// Whether `line` is the AI jobs' heading.
fn jobs_heading(line: &str) -> bool {
    line.starts_with("- The AI jobs") || line.starts_with("- Die KI-Aufgaben")
}

/// The AI jobs Settings › AI › Models names.
const JOBS: [&str; 6] = [
    "Bot's answers (Bot)",
    "Feed summaries",
    "Turn reviews",
    "The digest",
    "Watches",
    "Bot reports",
];

/// The read's listed lines ("- …", each without its mark) that start with
/// one of `starts`.
#[must_use]
pub fn listed_lines<'a>(read: &'a [String], starts: &[&str]) -> Vec<&'a str> {
    read.iter()
        .flat_map(|part| part.lines())
        .filter_map(|line| line.strip_prefix("- "))
        .filter(|line| starts.iter().any(|start| line.starts_with(start)))
        .collect()
}

/// The AI jobs' lines after their heading (each read line is its own
/// string): a job Settings names, or a job's key (J22's second read: a
/// cost read's lines after them were taken for jobs).
fn job_lines(read: &[String]) -> Vec<(String, String)> {
    read.iter()
        .flat_map(|part| part.lines())
        .skip_while(|line| !jobs_heading(line))
        .skip(1)
        .map_while(|line| {
            label_value(line).filter(|(label, _)| {
                JOBS.contains(&label.as_str())
                    || label.chars().all(|c| c.is_ascii_lowercase() || c == '_')
            })
        })
        .map(|(label, value)| (label, value.to_owned()))
        .collect()
}

/// The settings' own labels, as read and in German.
const SETTING_LABELS: [&str; 10] = [
    "Quiet hours",
    "A session waiting on you is notified after",
    "Usage warnings at",
    "Last messages",
    "Learn from what I do",
    "Ruhezeiten",
    "Eine Sitzung, die auf dich wartet, wird gemeldet nach",
    "Nutzungswarnungen bei",
    "\u{201e}Last messages",
    "\u{201e}Learn from what I do",
];

/// The words of a question that asks for every setting and nothing more.
const EVERY_SETTING: [&str; 26] = [
    "which",
    "what",
    "welche",
    "was",
    "show",
    "zeige",
    "zeig",
    "list",
    "settings",
    "einstellungen",
    "do",
    "i",
    "have",
    "habe",
    "hab",
    "ich",
    "my",
    "meine",
    "are",
    "sind",
    "me",
    "mir",
    "all",
    "alle",
    "the",
    "die",
];

/// J22's second read ("Welche Einstellungen habe ich?" answered with the
/// AI jobs only): a question for every setting gets every setting read,
/// in code's words.
#[must_use]
pub fn settings_answer(question: &str, read: &[String], lang: BotLang) -> Option<String> {
    let words = super::super::check::words(question);
    let every = words
        .iter()
        .any(|w| w == "settings" || w == "einstellungen")
        && words.iter().all(|w| EVERY_SETTING.contains(&w.as_str()));
    if !every {
        return None;
    }
    let lines = listed_lines(read, &SETTING_LABELS);
    let jobs = job_lines(read);
    if lines.is_empty() && jobs.is_empty() {
        return None;
    }
    let mut said = match lang {
        BotLang::En => format!("Your settings: {}.", lines.join("; ")),
        BotLang::De => format!("Deine Einstellungen: {}.", lines.join("; ")),
    };
    if !jobs.is_empty() {
        said.push(' ');
        said.push_str(&every_job(&jobs, lang));
    }
    Some(said)
}

/// J22's second read ("Which AI jobs are on?" left Bot reports out; "Which
/// model writes my summaries?" listed every job): which model does which
/// AI job, as Settings › AI › Models has it, is code's sentence: the jobs
/// the question names, or every job by its state and model.
#[must_use]
pub fn jobs_answer(question: &str, read: &[String], lang: BotLang) -> Option<String> {
    let lines = job_lines(read);
    if lines.is_empty() {
        return None;
    }
    let words = super::super::check::words(question);
    let bot = words
        .iter()
        .any(|w| w == "bot" || w == "bot's" || w == "bots");
    let named: Vec<String> = lines
        .iter()
        .filter(|(label, _)| {
            JOB_WORDS
                .iter()
                .any(|(stem, job)| job == label && words.iter().any(|w| w.starts_with(stem)))
                || (bot && label.starts_with("Bot's answers"))
        })
        .map(|(label, value)| {
            let label = quote(label, lang);
            match (lang, on_or_off(value), model_of(value)) {
                (BotLang::En, Some(true), Some(m)) => format!("{label} is on, on {m}."),
                (BotLang::En, Some(true), None) => format!("{label} is on."),
                (BotLang::En, Some(false), _) => format!("{label} is off."),
                (BotLang::En, None, _) => format!("{label} has no AI set up."),
                (BotLang::De, Some(true), Some(m)) => format!("{label} ist an, mit {m}."),
                (BotLang::De, Some(true), None) => format!("{label} ist an."),
                (BotLang::De, Some(false), _) => format!("{label} ist aus."),
                (BotLang::De, None, _) => format!("{label} hat keine KI eingerichtet."),
            }
        })
        .collect();
    if named.is_empty() {
        Some(every_job(&lines, lang))
    } else {
        Some(named.join(" "))
    }
}

/// Every AI job by its state, the ones on grouped by their model.
fn every_job(lines: &[(String, String)], lang: BotLang) -> String {
    let and = match lang {
        BotLang::En => "and",
        BotLang::De => "und",
    };
    let listed = |labels: &[&str]| {
        let quoted: Vec<String> = labels.iter().map(|l| quote(l, lang)).collect();
        match quoted.split_last() {
            Some((last, rest)) if !rest.is_empty() => format!("{} {and} {last}", rest.join(", ")),
            Some((last, _)) => last.clone(),
            None => String::new(),
        }
    };
    let mut models: Vec<(Option<String>, Vec<&str>)> = Vec::new();
    let mut off = Vec::new();
    let mut none = Vec::new();
    for (label, value) in lines {
        match on_or_off(value) {
            Some(true) => {
                let model = model_of(value);
                match models.iter_mut().find(|(m, _)| *m == model) {
                    Some((_, jobs)) => jobs.push(label),
                    None => models.push((model, vec![label])),
                }
            }
            Some(false) => off.push(label.as_str()),
            None => none.push(label.as_str()),
        }
    }
    let mut said = vec![match lang {
        BotLang::En => "The AI jobs, as Settings \u{203a} AI \u{203a} Models has them.".to_owned(),
        BotLang::De => {
            "Die KI-Aufgaben, wie Settings \u{203a} AI \u{203a} Models sie zeigt.".to_owned()
        }
    }];
    for (model, jobs) in &models {
        said.push(match (lang, model) {
            (BotLang::En, Some(m)) => format!("On, on {m}: {}.", listed(jobs)),
            (BotLang::En, None) => format!("On: {}.", listed(jobs)),
            (BotLang::De, Some(m)) => format!("An, mit {m}: {}.", listed(jobs)),
            (BotLang::De, None) => format!("An: {}.", listed(jobs)),
        });
    }
    if !off.is_empty() {
        said.push(match lang {
            BotLang::En => format!("Off: {}.", listed(&off)),
            BotLang::De => format!("Aus: {}.", listed(&off)),
        });
    }
    if !none.is_empty() {
        said.push(match lang {
            BotLang::En => format!("No AI set up: {}.", listed(&none)),
            BotLang::De => format!("Keine KI eingerichtet: {}.", listed(&none)),
        });
    }
    said.join(" ")
}

#[cfg(test)]
mod tests {
    use super::{BotLang, in_german, is_it_on, jobs_answer};

    fn read() -> Vec<String> {
        vec![
            [
                "- Quiet hours: 10 PM to 7 AM",
                "- Last messages (agents' words in the feed and Bot): on",
                "- Learn from what I do: off",
                "- The AI jobs, as Settings \u{203a} AI \u{203a} Models has them:",
                "- Feed summaries: on, on Apple's on-device model",
                "- Turn reviews: on, on Apple's on-device model",
                "- Bot's answers (Bot): on, on Apple's on-device model",
                "- The digest: off",
                "- Watches: no AI set up",
                "- Bot reports: on, on Apple's on-device model",
            ]
            .join("\n"),
        ]
    }

    #[test]
    fn the_jobs_stop_where_another_read_starts() {
        let mut lines: Vec<String> = read()[0].lines().map(str::to_owned).collect();
        lines.push("- Usage estimate at the AI providers' list prices: $0.14".to_owned());
        let said = jobs_answer("What models does AI Juggler use?", &lines, BotLang::En).unwrap();
        assert!(!said.contains("Usage estimate"), "{said}");
        assert!(said.contains("\u{201c}Bot reports\u{201d}"), "{said}");
    }

    #[test]
    fn every_setting_asked_is_codes_sentence() {
        let german: Vec<String> = read()[0].lines().map(in_german).collect();
        let said = super::settings_answer(
            "Welche Einstellungen habe ich?",
            &[german.join("\n")],
            BotLang::De,
        )
        .unwrap();
        assert!(
            said.starts_with("Deine Einstellungen: Ruhezeiten: 22 bis 7 Uhr; "),
            "{said}"
        );
        assert!(said.contains("Die KI-Aufgaben"), "{said}");
        assert!(super::settings_answer("What settings do I have?", &read(), BotLang::En).is_some());
        assert!(
            super::settings_answer(
                "Which settings do I have for notifications?",
                &read(),
                BotLang::En
            )
            .is_none()
        );
        assert!(
            super::settings_answer("What are my quiet hours settings?", &read(), BotLang::En)
                .is_none()
        );
    }

    #[test]
    fn a_setting_asked_on_or_off_is_codes_sentence() {
        assert_eq!(
            is_it_on("Is Last messages on?", &read(), BotLang::En).as_deref(),
            Some("Yes, \u{201c}Last messages\u{201d} is on.")
        );
        assert_eq!(
            is_it_on("Is learn from what I do on?", &read(), BotLang::En).as_deref(),
            Some("No, \u{201c}Learn from what I do\u{201d} is off.")
        );
        assert_eq!(is_it_on("Is Bot's AI on?", &read(), BotLang::En), None);
        assert_eq!(
            is_it_on("What are my quiet hours?", &read(), BotLang::En),
            None
        );
    }

    #[test]
    fn which_model_does_which_job_is_codes_sentence() {
        assert_eq!(
            jobs_answer("Which model writes my summaries?", &read(), BotLang::En).as_deref(),
            Some("\u{201c}Feed summaries\u{201d} is on, on Apple's on-device model.")
        );
        assert_eq!(
            jobs_answer("Is Bot's AI on?", &read(), BotLang::En).as_deref(),
            Some("\u{201c}Bot's answers (Bot)\u{201d} is on, on Apple's on-device model.")
        );
        assert_eq!(
            jobs_answer("Which AI jobs are on?", &read(), BotLang::En).as_deref(),
            Some(
                "The AI jobs, as Settings \u{203a} AI \u{203a} Models has them. On, on Apple's on-device model: \u{201c}Feed summaries\u{201d}, \u{201c}Turn reviews\u{201d}, \u{201c}Bot's answers (Bot)\u{201d} and \u{201c}Bot reports\u{201d}. Off: \u{201c}The digest\u{201d}. No AI set up: \u{201c}Watches\u{201d}."
            )
        );
        let german: Vec<String> = read()[0].lines().map(in_german).collect();
        assert_eq!(
            jobs_answer(
                "Welches Modell schreibt meine Zusammenfassungen?",
                &[german.join("\n")],
                BotLang::De
            )
            .as_deref(),
            Some("\u{201e}Feed summaries\u{201c} ist an, mit Apple's on-device model.")
        );
        assert_eq!(
            jobs_answer(
                "What are my quiet hours?",
                &["- Quiet hours: none".to_owned()],
                BotLang::En
            ),
            None
        );
    }

    #[test]
    fn a_german_question_reads_its_settings_in_german() {
        let said: Vec<String> = [
            "- Quiet hours: 10 PM to 7 AM",
            "- Quiet hours: none",
            "- A session waiting on you is notified after: 5 min",
            "- Usage warnings at: 80% and 95% of a window",
            "- Last messages (agents' words in the feed and Bot): on",
            "- Learn from what I do: off",
            "- The AI jobs, as Settings \u{203a} AI \u{203a} Models has them:",
            "- Feed summaries: on, on Apple's on-device model",
            "- Watches: no AI set up",
        ]
        .iter()
        .map(|line| in_german(line))
        .collect();
        assert_eq!(
            said,
            [
                "- Ruhezeiten: 22 bis 7 Uhr",
                "- Ruhezeiten: keine",
                "- Eine Sitzung, die auf dich wartet, wird gemeldet nach: 5 Minuten",
                "- Nutzungswarnungen bei: 80 % und 95 % eines Fensters",
                "- \u{201e}Last messages\u{201c} (die Worte der Agenten im Feed und in Bot): an",
                "- \u{201e}Learn from what I do\u{201c}: aus",
                "- Die KI-Aufgaben, wie Settings \u{203a} AI \u{203a} Models sie zeigt:",
                "- \u{201e}Feed summaries\u{201c}: an, mit Apple's on-device model",
                "- \u{201e}Watches\u{201c}: keine KI eingerichtet",
            ]
        );
    }
}

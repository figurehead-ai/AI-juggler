//! 0.5.6: what Bot itself is, as code-written lines read from the app
//! (the `about_bot` tool's reads, through `tools::app_reads`, and the
//! smart context's about-Bot retrieval): Bot's memory tiers and counts,
//! its reports (times, triggers, quiet hours, preferences, how one is
//! built, and 0.5.7: the last reports and the next), what Bot reads and
//! sends (privacy) and the model each Bot job runs on. Reads only.

use std::fmt::Write as _;
use std::sync::Arc;

use super::cost::joined;
use crate::state::AppState;

/// The newest stated memories quoted.
const NEWEST: u32 = 5;

/// What the user has of each kind now, by the world model's kind word
/// (`account`, `session`, …): what Bot's map of their work is said
/// against ("8 of your 13 accounts"). Empty: no totals known.
pub type Totals = [(&'static str, usize)];

/// The lines for `topic`, read from the app at `now_ms`.
#[must_use]
pub fn lines(
    state: &Arc<AppState>,
    topic: &str,
    on_device: bool,
    now_ms: i64,
    totals: &Totals,
) -> Vec<String> {
    let all = topic == "all";
    let mut out = Vec::new();
    if all || topic == "memory" {
        let mut tagged = Vec::new();
        memory_lines(state, on_device, totals, &mut tagged);
        out.extend(tagged.into_iter().map(|(_, line)| line));
    }
    if all || topic == "reports" {
        // 0.5.7 (the control run, must 6: "is it working or what?" had
        // which reports went out 4th and 5th of 7, under the schedule):
        // what happened to them first, then how they are made.
        super::about_reports::history_lines(state, now_ms, &mut out);
        report_lines(state, now_ms, &mut out);
    }
    if all || topic == "privacy" {
        super::about_reports::privacy_lines(state, on_device, &mut out);
    }
    if all || topic == "model" {
        model_lines(state, &mut out);
    }
    out
}

fn plural(n: u64, one: &str, many: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {many}")
    }
}

/// "8 of your 13 accounts and your 5 sessions": what the world model
/// holds of the user's records, each said against what they have now.
/// 0.5.7 (D-184): never "linked to what we talked about": the map holds
/// every record the upkeep synced, talked about or not.
fn map_line(held: &[(String, u64)], totals: &Totals) -> Option<String> {
    const KINDS: [(&str, &str, &str); 6] = [
        ("account", "account", "accounts"),
        ("session", "session", "sessions"),
        ("project", "project", "projects"),
        ("task", "task", "tasks"),
        ("pool", "pool", "pools"),
        ("app", "App", "Apps"),
    ];
    let parts: Vec<String> = KINDS
        .iter()
        .filter_map(|(kind, one, many)| {
            let nodes = held.iter().find(|(k, _)| k == kind).map(|(_, n)| *n)?;
            // Pools are said by whose they are, never as "your 7 pools"
            // (the bank, rosa 2: that counted the automatic ones as hers,
            // and the answer repeating it went back for who made them).
            if *kind == "pool" {
                return (nodes > 0).then(|| "the pools you and AI Juggler made".to_owned());
            }
            let total = totals
                .iter()
                .find(|(k, _)| k == kind)
                .map(|(_, n)| u64::try_from(*n).unwrap_or(u64::MAX));
            match total {
                Some(0) => None,
                Some(total) if nodes < total => Some(format!("{nodes} of your {total} {many}")),
                Some(total) => Some(format!("your {}", plural(total, one, many))),
                None => Some(plural(nodes, one, many)),
            }
        })
        .collect();
    (!parts.is_empty()).then(|| {
        format!(
            "- I keep a map of {} and how they connect, to bring the right ones into an answer.",
            joined(&parts)
        )
    })
}

/// Where a line of Bot's own facts came from, as the smart context labels
/// it (the bank, rosa 2 and 3: under one shared "About you, Bot" label,
/// told items were said back as noticed, "I noticed you follow …"): each
/// source has words of its own, so the model can't merge them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// What the user told Bot (notes and preferences).
    Told,
    /// What Bot noticed from what the user does.
    Noticed,
    /// How Bot works and what it keeps besides.
    Bot,
    /// Bot's map of the user's work.
    Map,
    /// Bot's reports, privacy or model, said as Bot's own words (D-184,
    /// the bank3 ablation: under "How Bot works", in the third person,
    /// rosa 6 lost "mostly" and items 22 and 36 what Bot reads).
    Topic,
}

/// The label each source's lines carry: the memory's in the third person,
/// so told and noticed stay apart; the other topics to Bot as "you".
pub const LABELS: [&str; 4] = [
    "You told Bot",
    "Bot noticed",
    "How Bot works",
    "About you, Bot",
];

/// What a [`Source::Topic`] line's label ends with: the model says it as
/// its own (the bank3 ablation: without it, it summarised the lines).
pub const OWN_WORDS: &str = ", in your own words";

/// How a line of Bot's own `topic` starts ("About you, Bot (reports), in
/// your own words:").
#[must_use]
pub fn topic_lead(topic: &str) -> String {
    format!("{} ({topic}){OWN_WORDS}:", LABELS[3])
}

impl Source {
    /// Its label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Told => LABELS[0],
            Self::Noticed => LABELS[1],
            Self::Bot | Self::Map => LABELS[2],
            Self::Topic => LABELS[3],
        }
    }
}

/// 0.5.7 (the maintainer: "Whats in your memory?" got a generic line):
/// what Bot actually keeps, by where it came from, in Bot's own words
/// ("I" to "you"), most useful first, no zero recited: what the user told
/// it (kept until they change or forget it, the newest quoted), what it
/// noticed, the questions it keeps as short summaries, the facts it
/// learned, its map of the user's work, then this conversation.
fn memory_lines(
    state: &Arc<AppState>,
    on_device: bool,
    totals: &Totals,
    out: &mut Vec<(Source, String)>,
) {
    use juggler_core::storage::memory::Kind;
    let Ok(storage) = state.storage.lock() else {
        out.push((
            Source::Bot,
            "- My memory couldn't be read just now.".to_owned(),
        ));
        return;
    };
    let store = storage.memory();
    // 0.5.10 (AJ-E3886, Bot memory v2 §13.9): counted, never loaded.
    let count = |kind: Kind| store.count_current(kind).unwrap_or(0);
    let told = count(Kind::Note) + count(Kind::Preference);
    let mut newest: Vec<(i64, String)> = Vec::new();
    for kind in [Kind::Note, Kind::Preference] {
        if let Ok(records) = store.current_of_kind(kind, None, NEWEST) {
            newest.extend(records.iter().map(|r| (r.created_ms, told_words(r))));
        }
    }
    newest.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    let learning = crate::features::learning::enabled(&storage);
    let observed = if learning { count(Kind::Observed) } else { 0 };
    // 0.5.7 (class F, must-pass 1): what Bot keeps, grouped by where it
    // came from, said to "you": what you told me, then what I noticed from
    // what you do; an empty memory says why, with one thing to try.
    // 0.5.10 (run 8, case 227: "You told Bot (memory): My memory is
    // empty" read as something told): when nothing was told, the line is
    // Bot's own, not under "You told Bot".
    let source = if told == 0 { Source::Bot } else { Source::Told };
    out.push((source, told_line(told, observed, learning, newest)));
    // 0.5.9 (complaints audit, 42: the example, the tail of a long line,
    // was dropped by a small model): what to try is a line of its own.
    if told == 0 && observed == 0 {
        out.push((Source::Bot, TRY_SAYING.to_owned()));
    }
    if learning {
        // 0.5.7 (class F, must 1 and 3: an empty memory without why, "what
        // have you learned" without how long): how long learning has run.
        out.push((
            Source::Noticed,
            learning_line(&storage, crate::commands::now_millis()),
        ));
    } else {
        out.push((
            Source::Noticed,
            "- I noticed: nothing, because learning from what you do is off.".to_owned(),
        ));
    }
    if learning && observed > 0 {
        let mut line = format!(
            "- I noticed {} from what you do",
            plural(observed, "thing", "things")
        );
        if on_device && let Ok(records) = store.current_of_kind(Kind::Observed, None, 3) {
            let noticed: Vec<String> = records
                .into_iter()
                .map(|r| format!("\u{201c}{}\u{201d}", r.text))
                .collect();
            let _ = write!(line, ": {}", joined(&noticed));
        }
        line.push_str(". What you tell me always wins over what I notice.");
        out.push((Source::Noticed, line));
    }
    // The final bank, must 1: a reply of four sentences cut the pointer
    // when it came last; it follows what was told and noticed.
    out.push((
        Source::Bot,
        "- You can see, change or forget all of it on What Bot remembers.".to_owned(),
    ));
    let installed = storage.world().installed();
    kept_lines(&storage, installed, out);
    if installed {
        out.extend(sorts_line(&storage.world()).map(|line| (Source::Bot, line)));
    }
    let held = if installed {
        let entities: Vec<&str> = crate::features::ai::world::pack::entity_kinds().collect();
        storage
            .memory_screen()
            .record_nodes(&entities)
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    out.extend(map_line(&held, totals).map(|line| (Source::Map, line)));
    let standing = count(Kind::StandingRequest);
    if standing > 0 {
        out.push((
            Source::Bot,
            format!(
                "- I also keep {} you gave me.",
                plural(
                    standing,
                    "watch or report wish",
                    "watches and report wishes"
                )
            ),
        ));
    }
    out.push((
        Source::Bot,
        "- I also remember this conversation while it lasts.".to_owned(),
    ));
}

/// What Bot keeps of the memory screen: short summaries of earlier
/// questions and the facts it learned.
fn kept_lines(
    storage: &juggler_core::storage::Storage,
    installed: bool,
    out: &mut Vec<(Source, String)>,
) {
    let (asked, facts) = if installed {
        super::memory_screen::kept_counts(storage)
    } else {
        (0, 0)
    };
    if asked > 0 {
        out.push((
            Source::Bot,
            if asked == 1 {
                "- I keep a short summary of 1 earlier question of yours.".to_owned()
            } else {
                format!("- I keep short summaries of {asked} of your earlier questions.")
            },
        ));
    }
    if facts > 0 {
        out.push((
            Source::Bot,
            format!(
                "- I keep {} I learned about your work.",
                plural(facts, "fact", "facts and rules")
            ),
        ));
    }
}

/// 0.5.10 (Bot memory v2 §10a, §13.9): what Bot keeps of what happened
/// and what holds, per memory sort, each counted by SQLite (`COUNT(*)`,
/// never loaded): "I keep 4 patterns, 9 events and 2 facts from what
/// happened in your work." None when it keeps none.
fn sorts_line(reader: &juggler_core::storage::memory::world::WorldReader<'_>) -> Option<String> {
    use crate::features::ai::world::{memories, pack};
    let said: Vec<String> = memories::MEMORY_SORTS
        .iter()
        .filter_map(|sort| {
            let kind = pack::kind(sort.node_kind()?)?;
            let n = reader.count(kind.name).ok().filter(|n| *n > 0)?;
            Some(plural(n, &kind.word.to_lowercase(), kind.plural))
        })
        .collect();
    (!said.is_empty()).then(|| {
        format!(
            "- From what happened and what you set, I keep {}.",
            joined(&said)
        )
    })
}

/// How long learning from what the user does has run: since the first act
/// it kept, in days; none kept yet, so.
fn learning_line(storage: &juggler_core::storage::Storage, now_ms: i64) -> String {
    const DAY_MS: i64 = 86_400_000;
    let first = storage
        .observations()
        .since(0, 1)
        .ok()
        .and_then(|seen| seen.first().map(|o| o.at_ms));
    match first {
        None => "- Learning from what you do is on; it has just started, so there is nothing to notice yet.".to_owned(),
        Some(at) => {
            let days = u64::try_from((now_ms - at).max(0) / DAY_MS + 1).unwrap_or(1);
            format!(
                "- Learning from what you do is on: I've watched for {} so far.",
                plural(days, "day", "days")
            )
        }
    }
}

/// One thing to try with an empty memory (0.5.7, class F, must-pass 1).
const TRY_SAYING: &str = "- To have me keep something, try saying: \u{201c}remember that I review pull requests in the morning\u{201d}.";

/// What the user told Bot, newest first; an empty memory says why
/// ([`TRY_SAYING`] follows it).
fn told_line(told: u64, observed: u64, learning: bool, newest: Vec<(i64, String)>) -> String {
    if told == 0 && observed == 0 {
        return format!(
            "- You have told Bot nothing to remember yet{}. My memory is empty so far.",
            if learning {
                ", and Bot has noticed nothing from what you do yet"
            } else {
                ""
            }
        );
    }
    if told == 0 {
        return "- You have told Bot nothing to remember yet. Say \u{201c}remember \u{2026}\u{201d} and I'll keep it."
            .to_owned();
    }
    let said: Vec<String> = newest
        .into_iter()
        .take(NEWEST as usize)
        .map(|(_, text)| text)
        .collect();
    format!(
        "- You told me {}, and I keep {} until you change or forget {}: {}.",
        plural(told, "thing", "things"),
        if told == 1 { "it" } else { "them" },
        if told == 1 { "it" } else { "them" },
        joined(&said)
    )
}

/// One thing the user told Bot, as Bot says it back: a name they gave a
/// record says what it names ("your name “the stripe one” for
/// “checkout-tests”": no comma inside, so a list of them reads as one
/// item each; class F, must 2 split one in two), what matters most says
/// so, a note is quoted.
fn told_words(record: &juggler_core::storage::memory::Record) -> String {
    let info = super::memory::info_of(record, 0);
    match (info.slot.as_str(), info.about.as_deref()) {
        ("alias", Some(about)) => format!(
            "your name \u{201c}{}\u{201d} for \u{201c}{about}\u{201d}",
            info.text
        ),
        ("focus", Some(about)) => format!("\u{201c}{about}\u{201d} matters most"),
        _ => format!("\u{201c}{}\u{201d}", info.text),
    }
}

/// The reports' schedule as their feature node reads it now
/// ([`super::features::report_facts`]: the scheduler's own rows, the
/// window each covers, only when something new happened, the progress
/// note), then how one is built and the user's report choices.
fn report_lines(state: &Arc<AppState>, now_ms: i64, out: &mut Vec<String>) {
    out.extend(
        super::features::report_facts(state, now_ms, false)
            .into_iter()
            .map(|fact| format!("- {fact}.")),
    );
    out.push(
        "- To build one, I read what changed since my last report and write a short line per project, each checked against what AI Juggler knows before it posts."
            .to_owned(),
    );
    let prefs = state
        .storage
        .lock()
        .ok()
        .and_then(|storage| crate::features::reports::prefs::read(&storage).ok())
        .unwrap_or_default();
    for (_, label) in &prefs.rows {
        out.push(format!("- The user asked: {label}"));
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

/// Bot's own topics as smart context sections (0.5.6: retrieval, never
/// routing: a matched topic's lines join the step's context; the tools
/// offered stay the same), seeded like every section ([`super::seed`]).
pub(crate) const TOPICS: [super::seed::Section; 4] = [
    super::seed::Section {
        key: "memory",
        label: "Bot's memory: what Bot remembers, knows and learned about the user, short-term and long-term, notes, preferences, memories",
        screens: &[],
    },
    super::seed::Section {
        key: "reports",
        // "schedule", never "times": "what time is it" is no question
        // about reports (gate runs 51 and 52).
        // 0.5.9 (AJ-E3872, the maintainer: "How often do you create bot
        // reports?"): how often they come and when one is created.
        label: "Bot's reports: report schedule, how often reports come and when Bot creates one, the next report, triggers, quiet hours, how a report is built or written, the last report, whether reports are working",
        screens: &[],
    },
    // 0.5.7 (class E, must-pass 21 and 22): what Bot reads, keeps and
    // sends, and whether talking to it uses the user's plans.
    super::seed::Section {
        key: "privacy",
        label: "Bot's privacy: whether Bot sends data anywhere, what it reads and keeps, whether talking to Bot uses up a Claude or ChatGPT plan",
        screens: &[],
    },
    super::seed::Section {
        key: "model",
        label: "Bot's model: the AI engine or model Bot runs on",
        screens: &[],
    },
];

/// The topics `question` matches by its words.
#[must_use]
pub fn topics_matched(question: &str) -> Vec<&'static str> {
    topics_meant(question, None)
}

/// The topics `question` matches, by its meaning (0.5.7, when the engine
/// has embeddings) and its words.
#[must_use]
pub fn topics_meant(
    question: &str,
    meaning: Option<&super::meaning::Meaning>,
) -> Vec<&'static str> {
    // 0.5.10 (AJ-E3886's walk: "who is working in Release 3.2?" brought
    // a dozen lines about Bot's reports by "working" alone): by words
    // alone, a topic about Bot itself needs more than half of the
    // question's words; one word of two needs the meaning too, as it does
    // with an engine that has one.
    TOPICS
        .iter()
        .filter(|topic| {
            super::seed::seeded_by(topic, question, super::seed::Here::default(), meaning).is_some()
                && (meaning.is_some()
                    || super::seed::score(topic, question, None) > super::seed::RANKS)
        })
        .map(|topic| topic.key)
        .collect()
}

/// The `about_bot` lines a question's words bring into the step's
/// context, each with why it came in.
#[must_use]
pub fn retrieved(
    state: &Arc<AppState>,
    question: &str,
    on_device: bool,
    now_ms: i64,
    totals: &Totals,
    meaning: Option<&super::meaning::Meaning>,
) -> Vec<String> {
    let mut out = Vec::new();
    let topics = topics_meant(question, meaning);
    // The map of the user's work comes in only when the question is about
    // what Bot keeps (privacy's meaning, "what it reads and keeps"), not
    // for "what do you remember about me" (the bank, rosa 2: "I keep a
    // map …" padded the told and noticed lines).
    let keeps = topics.contains(&"privacy");
    for topic in topics {
        let tagged: Vec<(Source, String)> = if topic == "memory" {
            let mut tagged = Vec::new();
            memory_lines(state, on_device, totals, &mut tagged);
            tagged
        } else {
            // 0.5.10 (AJ-E3888, must 69): a clock time the question names
            // about Bot's reports, read against them first.
            let asked = (topic == "reports")
                .then(|| super::about_reports::asked_time_line(state, question, now_ms))
                .flatten();
            asked
                .into_iter()
                .chain(lines(state, topic, on_device, now_ms, totals))
                .map(|line| (Source::Topic, line))
                .collect()
        };
        for (source, line) in tagged {
            if source == Source::Map && !keeps {
                continue;
            }
            let line = line.trim_start_matches("- ").trim();
            out.push(if source == Source::Topic {
                format!("{} {line}", topic_lead(topic))
            } else {
                format!("{} ({topic}): {line}", source.label())
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::topics_matched;

    /// The bank, rosa 2: the map says whose the pools are, never "your 7
    /// pools", which counted the automatic ones as the user's.
    #[test]
    fn the_map_says_whose_the_pools_are() {
        let held = [("account".to_owned(), 5), ("pool".to_owned(), 7)];
        let line = super::map_line(&held, &[("account", 5), ("pool", 7)]).unwrap();
        assert_eq!(
            line,
            "- I keep a map of your 5 accounts and the pools you and AI Juggler made and how they connect, to bring the right ones into an answer."
        );
    }

    /// The maintainer's questions bring Bot's own facts in by their
    /// words; a question about records brings none.
    #[test]
    fn a_question_about_bot_brings_its_topic_in() {
        assert_eq!(topics_matched("What's in your memory?"), ["memory"]);
        // 0.5.10: one shared word of two is no question about Bot.
        assert!(topics_matched("who is working in Release 3.2?").is_empty());
        // 0.5.7: the maintainer's other phrasings of the same question.
        assert_eq!(topics_matched("What do you remember about me?"), ["memory"]);
        assert_eq!(
            topics_matched("What have you learned about me?"),
            ["memory"]
        );
        assert_eq!(
            topics_matched("Tell me about your short and long term memory"),
            ["memory"]
        );
        assert_eq!(
            topics_matched("How are reports built and what is their schedule?"),
            ["reports"]
        );
        assert_eq!(topics_matched("Which model do you run on?"), ["model"]);
        // 0.5.9 (AJ-E3872): the maintainer's own words reach the reports'
        // live facts (their times and what starts one).
        assert!(topics_matched("How often do you create bot reports?").contains(&"reports"));
        assert!(topics_matched("When do Bot reports come?").contains(&"reports"));
        assert!(topics_matched("How many pools are there?").is_empty());
        assert!(topics_matched("what is 3+5").is_empty());
        assert!(topics_matched("what time is it").is_empty());
    }

    /// 0.5.7 (the maintainer's bar): Bot's memory said to "you", what was
    /// told first, nothing recited as zero, the conversation last.
    #[test]
    fn its_memory_is_said_to_you_with_what_it_holds() {
        #![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]
        let (_dir, state) = crate::features::bot::tests::state();
        let totals = [("account", 3), ("session", 2)];
        let said = super::lines(&state, "memory", true, 0, &totals);
        // 0.5.7 (class F, must-pass 1, Sam): an empty memory says why,
        // with one thing to try, and where all of it is.
        assert_eq!(
            said.first().map(String::as_str),
            Some(
                "- You have told Bot nothing to remember yet, and Bot has noticed nothing from what you do yet. My memory is empty so far."
            )
        );
        assert_eq!(said.get(1).map(String::as_str), Some(super::TRY_SAYING));
        assert!(said.contains(&"- I also remember this conversation while it lasts.".to_owned()));
        // Why it is empty: learning has just started.
        assert!(
            said.iter().any(|l| l.contains("it has just started")),
            "{said:?}"
        );
        // The pointer follows what was told and noticed, before the rest.
        let pointer = said
            .iter()
            .position(|l| l.contains("What Bot remembers"))
            .unwrap();
        let rest = said
            .iter()
            .position(|l| l.contains("this conversation"))
            .unwrap();
        assert!(pointer < rest, "{said:?}");
        assert!(
            said.iter()
                .all(|l| !l.contains(" 0 ") && !l.contains("the user")),
            "{said:?}"
        );
        tell_one(&state);
        let said = super::lines(&state, "memory", true, 0, &totals);
        assert!(
            said[0].starts_with(
                "- You told me 1 thing, and I keep it until you change or forget it: \u{201c}"
            ) && said[0].contains("short answers"),
            "{said:?}"
        );
    }

    /// The user tells Bot one thing to keep.
    fn tell_one(state: &std::sync::Arc<super::AppState>) {
        #![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]
        let world = crate::features::bot::world::gather(state).unwrap();
        crate::features::bot::memory::remember(state, &world, "I like short answers", "t1")
            .unwrap()
            .unwrap();
    }

    /// Run 8, case 227 ("what did I ask you to remember?" answered "You
    /// asked to remember something"): an empty memory was labelled "You
    /// told Bot (memory)". Nothing told, nothing under that label.
    #[test]
    fn an_empty_memory_is_not_labelled_as_told() {
        #![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]
        let (_dir, state) = crate::features::bot::tests::state();
        let mut tagged = Vec::new();
        super::memory_lines(&state, true, &[], &mut tagged);
        assert!(
            tagged
                .iter()
                .all(|(source, _)| *source != super::Source::Told),
            "{tagged:?}"
        );
        assert!(
            tagged[0]
                .1
                .starts_with("- You have told Bot nothing to remember yet"),
            "{tagged:?}"
        );
        tell_one(&state);
        let mut tagged = Vec::new();
        super::memory_lines(&state, true, &[], &mut tagged);
        assert_eq!(tagged[0].0, super::Source::Told, "{tagged:?}");
    }
}

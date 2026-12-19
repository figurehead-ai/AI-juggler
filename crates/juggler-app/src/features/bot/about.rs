//! 0.5.6: what Bot itself is, as facts read from the app
//! (the `about_bot` tool's reads, through `tools::app_reads`, and the
//! smart context's about-Bot retrieval): Bot's memory tiers and counts,
//! its reports (times, triggers, quiet hours, preferences, how one is
//! built, and 0.5.7: the last reports and the next), what Bot reads and
//! sends (privacy) and the model each Bot job runs on. Reads only.
//!
//! Bot v3 (principle 2: context is data, not answers): every line is one
//! short plain fact about Bot in the third person ("Bot keeps 0 things the
//! user told it, 3 it noticed and 8 patterns."), never a first-person
//! sentence for the model to recite, never a `key=value` field (the gate
//! on slices 2-4: Apple's model copied "learning is on, but `days_watched`
//! is 0" into answers), and never one saying Bot's memory is empty.

use std::sync::Arc;

use crate::state::AppState;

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

/// "Bot's map holds 8 of 13 accounts and 5 sessions.": what the world model holds of the
/// user's records, each against what they have now. 0.5.7 (D-184): never
/// "linked to what we talked about": the map holds every record the
/// upkeep synced, talked about or not.
fn map_line(held: &[(String, u64)], totals: &Totals) -> Option<String> {
    const KINDS: [(&str, &str); 6] = [
        ("account", "accounts"),
        ("session", "sessions"),
        ("project", "projects"),
        ("task", "tasks"),
        ("pool", "pools"),
        ("app", "apps"),
    ];
    let parts: Vec<String> = KINDS
        .iter()
        .filter_map(|(kind, many)| {
            let nodes = held.iter().find(|(k, _)| k == kind).map(|(_, n)| *n)?;
            // Pools are said by whose they are, never as "your 7 pools"
            // (the bank, rosa 2: that counted the automatic ones as hers,
            // and the answer repeating it went back for who made them).
            if *kind == "pool" {
                return (nodes > 0).then(|| format!("{many} made by the user and AI Juggler"));
            }
            let total = totals
                .iter()
                .find(|(k, _)| k == kind)
                .map(|(_, n)| u64::try_from(*n).unwrap_or(u64::MAX));
            match total {
                Some(0) => None,
                Some(total) if nodes < total => Some(format!("{nodes} of {total} {many}")),
                Some(total) => Some(format!("{total} {many}")),
                None => Some(format!("{nodes} {many}")),
            }
        })
        .collect();
    (!parts.is_empty()).then(|| {
        format!(
            "- Bot's map holds {}, and how they connect.",
            super::cost::joined(&parts)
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
    /// The user's own acts, as Bot noticed them (said to "you": "You
    /// acted on …").
    Acts,
    /// How Bot works and what it keeps besides.
    Bot,
    /// Bot's map of the user's work.
    Map,
    /// Bot's reports, privacy or model, said as Bot's own words (D-184,
    /// the bank3 ablation: under "How Bot works", in the third person,
    /// rosa 6 lost "mostly" and items 22 and 36 what Bot reads).
    Topic,
}

/// The label each source's lines carry, so told and noticed stay apart
/// (and the user's own acts read as theirs); the other topics to Bot as
/// "you".
pub const LABELS: [&str; 5] = [
    "You told Bot",
    "Bot noticed",
    "How Bot works",
    "About you, Bot",
    "Your own acts, as Bot noticed them",
];

/// How a line of Bot's own `topic` starts ("About you, Bot (reports):").
/// Bot v3: no "in your own words": the lines are fields, nothing to
/// recite.
#[must_use]
pub fn topic_lead(topic: &str) -> String {
    format!("{} ({topic}):", LABELS[3])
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
            Self::Acts => LABELS[4],
        }
    }
}

/// Bot v3 §3.4 (the five-angle review: the memory topic said only
/// counts, "patterns=26", while "what do you know about me" needed what
/// they are): the strongest things Bot noticed and the latest that
/// happened, each named, with how often, when and how sure Bot is; the
/// user's own acts said to "you" under their own label. What it learned
/// from what the user does is said apart (`memory_lines`).
fn noticed_lines(storage: &juggler_core::storage::Storage, out: &mut Vec<(Source, String)>) {
    use super::user_card::{clause, own_act};
    let world = super::world::World {
        now_ms: crate::commands::now_millis(),
        ..super::world::World::default()
    };
    let noticed = super::user_card::noticed(storage, &world, false);
    let said = |sentence: &str, lately: bool| {
        let sentence = sentence.trim().trim_end_matches('.');
        if own_act(sentence) {
            (Source::Acts, format!("- {sentence}."))
        } else if lately {
            (Source::Noticed, format!("- Lately, {}.", clause(sentence)))
        } else {
            (Source::Noticed, format!("- {sentence}."))
        }
    };
    out.extend(noticed.items.iter().map(|item| said(item, false)));
    out.extend(noticed.happened.iter().map(|event| said(event, true)));
}

/// Each thing told, newest first, a line of its own, every one; then how
/// long it is kept or, with nothing told, how to have Bot keep something.
fn told_lines(
    told: &[juggler_core::storage::memory::Record],
    now: i64,
    out: &mut Vec<(Source, String)>,
) {
    out.extend(told.iter().map(|record| {
        (
            Source::Told,
            format!(
                "- {} ({})",
                told_words(record),
                crate::features::ai::world::resolve::age_words(now, record.created_ms)
            ),
        )
    }));
    if told.is_empty() {
        // 0.5.9 (complaints audit, 42): how to have Bot keep something,
        // a line of its own.
        out.push((
            Source::Bot,
            "- The user hasn't told Bot anything to keep yet.".to_owned(),
        ));
        out.push((Source::Bot, TRY_SAYING.to_owned()));
    } else {
        out.push((
            Source::Bot,
            "- What the user told is kept until they change or forget it.".to_owned(),
        ));
    }
}

/// 0.5.7 (the maintainer: "Whats in your memory?" got a generic line):
/// what Bot actually keeps, by where it came from. Bot v3 (the
/// maintainer's "I have no memory of what you've done", 2026-12-18: "My
/// memory is empty so far." stood in the context whenever nothing was
/// told, while the graph held patterns and events): every count is said,
/// the zeros too, in one plain third-person sentence, each thing told or
/// noticed a line of its own under its source's label, and no line says
/// the memory is empty. Bot v3 (the control run, rows 1–3 and 42 on the
/// long-running fixture: the count said 14 things told, 7 reached the
/// request): **every** thing told, newest first, before anything noticed;
/// what Bot noticed with how sure it is, and that what the user tells
/// wins; where each item is seen, corrected or forgotten; and, with
/// nothing kept, that nothing is, why, and what the user can tell Bot.
fn memory_lines(
    state: &Arc<AppState>,
    on_device: bool,
    totals: &Totals,
    out: &mut Vec<(Source, String)>,
) {
    use super::user_card::{TOLD_READ, learned_line, told_records};
    use juggler_core::storage::memory::Kind;
    let Ok(storage) = state.storage.lock() else {
        out.push((
            Source::Bot,
            "- Bot's memory couldn't be read just now.".to_owned(),
        ));
        return;
    };
    let store = storage.memory();
    let now = crate::commands::now_millis();
    // 0.5.10 (AJ-E3886, Bot memory v2 §13.9): counted, never loaded; every
    // thing told read once, up to far more than anyone tells Bot.
    let count = |kind: Kind| store.count_current(kind).unwrap_or(0);
    let told_items = told_records(&storage, TOLD_READ);
    let told = if told_items.len() < usize::try_from(TOLD_READ).unwrap_or(usize::MAX) {
        u64::try_from(told_items.len()).unwrap_or(u64::MAX)
    } else {
        count(Kind::Note) + count(Kind::Preference)
    };
    let learning = crate::features::learning::enabled(&storage);
    let observed = if learning { count(Kind::Observed) } else { 0 };
    let installed = storage.world().installed();
    let standing = count(Kind::StandingRequest);
    let sorts = if installed {
        sorts_counts(&storage.world())
    } else {
        Vec::new()
    };
    out.push((
        Source::Bot,
        kept_line(&storage, (told, observed, standing), &sorts),
    ));
    let first_act = learning_since(&storage);
    if told == 0 && observed == 0 && sorts.is_empty() {
        out.push((Source::Bot, nothing_kept_line(learning, first_act)));
    }
    told_lines(&told_items, now, out);
    // 0.5.7 (class F, must 1 and 3): how long learning has run.
    out.push((
        Source::Noticed,
        if learning {
            learning_line(first_act, now)
        } else {
            "- Learning from what the user does is off.".to_owned()
        },
    ));
    let before = out.len();
    if installed {
        noticed_lines(&storage, out);
    }
    if learning
        && observed > 0
        && on_device
        && let Ok(records) = store.current_of_kind(Kind::Observed, None, 3)
    {
        out.extend(
            records
                .iter()
                .map(|r| (Source::Noticed, format!("- {}.", learned_line(r, now)))),
        );
    }
    if out.len() > before || observed > 0 {
        out.push((
            Source::Bot,
            "- What the user tells Bot always wins over what Bot noticed.".to_owned(),
        ));
    }
    // The final bank, must 1: the pointer follows what was told and
    // noticed. Where it is, as the app names it (Bot's ⋯ menu and the Bot
    // page's tab, "What Bot remembers"; each item's Correct and Forget).
    out.push((Source::Bot, WHERE_LINE.to_owned()));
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
    out.push((
        Source::Bot,
        "- This conversation is kept while it lasts.".to_owned(),
    ));
}

/// Where the user sees, corrects and forgets what Bot keeps, as the app
/// names it: "What Bot remembers", in Bot's More menu (⋯) and as a tab of
/// the Bot page, each item there with Correct and Forget
/// (`ui/src/components/bot/BotHead.tsx`, `BotPage.tsx`,
/// `memory/MemoryList.tsx`).
pub const WHERE_LINE: &str = "- Each item can be seen, corrected or forgotten on What Bot remembers, in Bot's More menu (\u{22ef}) or as a tab of the Bot page, with Correct and Forget on each.";

/// With nothing kept at all, that nothing is, and why: nothing told yet,
/// and learning from what the user does just started, found nothing yet,
/// or is turned off.
fn nothing_kept_line(learning: bool, first_act: Option<i64>) -> String {
    let why = match (learning, first_act) {
        (false, _) => "learning from what they do is turned off",
        (true, None) => "learning from what they do has just started",
        (true, Some(_)) => "learning from what they do has found nothing to keep yet",
    };
    format!("- Bot keeps nothing about the user yet: they haven't told it anything, and {why}.")
}

/// What Bot keeps, every sort counted, in one plain sentence (0.5.7,
/// class F: grouped by where it came from; v3: the zeros too, under Bot's
/// own label: run 8, case 227 read a line under "You told Bot" as
/// something told): `(told, observed, standing)` counted by the caller.
fn kept_line(
    storage: &juggler_core::storage::Storage,
    (told, observed, standing): (u64, u64, u64),
    sorts: &[(String, u64)],
) -> String {
    let things = |n: u64| if n == 1 { "thing" } else { "things" };
    let mut kept = vec![
        format!("{told} {} the user told it", things(told)),
        format!(
            "{observed} {} it noticed from what they do",
            things(observed)
        ),
    ];
    kept.extend(
        sorts
            .iter()
            .map(|(sort, n)| format!("{n} {}", sort.replace('_', " "))),
    );
    let (asked, facts) = if storage.world().installed() {
        super::memory_screen::kept_counts(storage)
    } else {
        (0, 0)
    };
    if asked > 0 {
        kept.push(format!("short summaries of {asked} earlier questions"));
    }
    if facts > 0 {
        kept.push(format!("{facts} facts learned about the user's work"));
    }
    if standing > 0 {
        kept.push(format!("{standing} watches and report wishes"));
    }
    format!("- Bot keeps {}.", super::cost::joined(&kept))
}

/// 0.5.10 (Bot memory v2 §10a, §13.9): what Bot keeps of what happened
/// and what holds, per memory sort, each counted by SQLite (`COUNT(*)`,
/// never loaded), as fields (`patterns`, 4): only the sorts it keeps.
fn sorts_counts(
    reader: &juggler_core::storage::memory::world::WorldReader<'_>,
) -> Vec<(String, u64)> {
    use crate::features::ai::world::{memories, pack};
    memories::MEMORY_SORTS
        .iter()
        .filter_map(|sort| {
            let kind = pack::kind(sort.node_kind()?)?;
            let n = reader.count(kind.name).ok().filter(|n| *n > 0)?;
            Some((kind.plural.to_lowercase().replace(' ', "_"), n))
        })
        .collect()
}

/// When learning kept its first act of the user's (none yet: `None`).
fn learning_since(storage: &juggler_core::storage::Storage) -> Option<i64> {
    storage
        .observations()
        .since(0, 1)
        .ok()
        .and_then(|seen| seen.first().map(|o| o.at_ms))
}

/// How long learning from what the user does has run, a plain sentence:
/// since the first act it kept (`first`), in days (none kept yet: just
/// started).
fn learning_line(first: Option<i64>, now_ms: i64) -> String {
    const DAY_MS: i64 = 86_400_000;
    let days = first.map_or(0, |at| {
        u64::try_from((now_ms - at).max(0) / DAY_MS + 1).unwrap_or(1)
    });
    match days {
        0 => "- Learning from what the user does is on and has just started, with nothing kept from it yet.".to_owned(),
        1 => "- Learning from what the user does is on and has watched for 1 day so far.".to_owned(),
        _ => format!("- Learning from what the user does is on and has watched for {days} days so far."),
    }
}

/// How to have Bot keep something (0.5.7, class F, must-pass 1), a plain
/// sentence.
const TRY_SAYING: &str = "- To have Bot keep something, the user says so, for example \u{201c}remember that I review pull requests in the morning\u{201d}.";

/// One thing the user told Bot, in words when it names something: a
/// name they gave a record (`name “the stripe one” for “checkout-tests”`),
/// what matters most (`“web” matters most`), else the note quoted.
pub(crate) fn told_words(record: &juggler_core::storage::memory::Record) -> String {
    let info = super::memory::info_of(record, 0);
    match (info.slot.as_str(), info.about.as_deref()) {
        ("alias", Some(about)) => format!(
            "name \u{201c}{}\u{201d} for \u{201c}{about}\u{201d}",
            info.text
        ),
        ("focus", Some(about)) => format!("\u{201c}{about}\u{201d} matters most"),
        _ => format!("\u{201c}{}\u{201d}", info.text),
    }
}

/// The reports' schedule as their feature node reads it now
/// ([`super::features::report_facts`]: the scheduler's own rows, the
/// window each covers, only when something new happened, the progress
/// note), then how one is built and the user's report choices, a plain
/// sentence each.
fn report_lines(state: &Arc<AppState>, now_ms: i64, out: &mut Vec<String>) {
    out.extend(
        super::features::report_facts(state, now_ms, false)
            .into_iter()
            .map(|fact| format!("- {fact}.")),
    );
    out.push(
        "- A report is built from what changed since the last one, a short line per project, each checked against what AI Juggler knows before it posts."
            .to_owned(),
    );
    let prefs = state
        .storage
        .lock()
        .ok()
        .and_then(|storage| crate::features::reports::prefs::read(&storage).ok())
        .unwrap_or_default();
    for (_, label) in &prefs.rows {
        out.push(format!("- The user asked this of reports: {label}."));
    }
}

fn model_lines(state: &Arc<AppState>, out: &mut Vec<String>) {
    use crate::features::ai::dto::{AiJob, AiJobState};
    let Ok((jobs, _)) = crate::features::ai::service::jobs_now(state) else {
        out.push("- The models couldn't be read just now.".to_owned());
        return;
    };
    // The model this answer runs on is the step's given line; the
    // reports' own model is a field apart.
    for info in jobs.into_iter().filter(|info| info.job == AiJob::Report) {
        out.push(match (info.state, info.model_name) {
            (AiJobState::Ready | AiJobState::Waiting, Some(model)) => {
                format!("- Reports are written on {model}.")
            }
            (AiJobState::NoEngine, _) => "- Reports have no AI set up.".to_owned(),
            _ => "- Reports are off.".to_owned(),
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
/// context, each with why it came in. Bot v3 §3.4: a question whose
/// meaning is about the user (`about_user`, by embeddings, never a word
/// list) brings Bot's memory topic in too, first: what they told Bot and
/// what it noticed.
#[must_use]
pub fn retrieved(
    state: &Arc<AppState>,
    question: &str,
    (on_device, about_user): (bool, bool),
    now_ms: i64,
    totals: &Totals,
    meaning: Option<&super::meaning::Meaning>,
) -> Vec<String> {
    let mut out = Vec::new();
    let mut topics = topics_meant(question, meaning);
    if about_user && !topics.contains(&"memory") {
        topics.insert(0, "memory");
    }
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
            "- Bot's map holds 5 accounts and pools made by the user and AI Juggler, and how they connect."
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

    /// Bot v3 (the maintainer's "I have no memory of what you've done",
    /// 2026-12-18): Bot's memory reaches the model as fields, the counts
    /// first, each thing told a line of its own, the conversation last;
    /// never a line saying the memory is empty, nor a first-person
    /// sentence to recite.
    #[test]
    fn its_memory_is_fields_never_an_empty_memory_line() {
        #![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]
        let (_dir, state) = crate::features::bot::tests::state();
        let totals = [("account", 3), ("session", 2)];
        let said = super::lines(&state, "memory", true, 0, &totals);
        // Nothing told or noticed: the counts say so, that nothing is kept
        // yet and why, with how to have Bot keep something, and where all
        // of it is.
        assert!(
            said[0].starts_with("- Bot keeps 0 things the user told it and 0 things it noticed"),
            "{said:?}"
        );
        assert_eq!(
            said.get(1).map(String::as_str),
            Some(
                "- Bot keeps nothing about the user yet: they haven't told it anything, and learning from what they do has just started."
            )
        );
        assert!(said.contains(&super::TRY_SAYING.to_owned()), "{said:?}");
        assert!(said.contains(&super::WHERE_LINE.to_owned()), "{said:?}");
        assert!(
            said.iter()
                .any(|l| l
                    .starts_with("- Learning from what the user does is on and has just started")),
            "{said:?}"
        );
        assert_eq!(
            said.last().map(String::as_str),
            Some("- This conversation is kept while it lasts.")
        );
        let pointer = said
            .iter()
            .position(|l| l.contains("What Bot remembers"))
            .unwrap();
        assert!(pointer < said.len() - 1, "{said:?}");
        for line in said.iter().filter(|l| l.as_str() != super::TRY_SAYING) {
            assert!(!line.to_lowercase().contains("empty"), "{line}");
            assert!(
                !line.contains(" I ") && !line.contains(" my ") && !line.contains("I'"),
                "{line}"
            );
            // Plain sentences, never a field to copy.
            assert!(!line.contains('='), "{line}");
        }
        tell_one(&state);
        let said = super::lines(&state, "memory", true, 0, &totals);
        assert!(
            said[0].starts_with("- Bot keeps 1 thing the user told it and 0 things"),
            "{said:?}"
        );
        assert!(
            said[1].starts_with("- \u{201c}") && said[1].contains("short answers"),
            "{said:?}"
        );
        assert!(
            said.contains(
                &"- What the user told is kept until they change or forget it.".to_owned()
            ),
            "{said:?}"
        );
    }

    /// With nothing kept, why: learning turned off, just started, or
    /// nothing found yet; never a line saying the memory is empty.
    #[test]
    fn nothing_kept_says_why() {
        let off = super::nothing_kept_line(false, None);
        assert!(
            off.ends_with("learning from what they do is turned off."),
            "{off}"
        );
        let new = super::nothing_kept_line(true, None);
        assert!(new.ends_with("has just started."), "{new}");
        let none = super::nothing_kept_line(true, Some(1));
        assert!(none.ends_with("has found nothing to keep yet."), "{none}");
        for line in [off, new, none] {
            assert!(!line.to_lowercase().contains("empty"), "{line}");
        }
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
    /// told Bot (memory)". Nothing told, nothing under that label: the
    /// counts are Bot's own; each thing told is under it.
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
            tagged[0].1.starts_with("- Bot keeps 0 things"),
            "{tagged:?}"
        );
        tell_one(&state);
        let mut tagged = Vec::new();
        super::memory_lines(&state, true, &[], &mut tagged);
        assert_eq!(tagged[0].0, super::Source::Bot, "{tagged:?}");
        assert_eq!(tagged[1].0, super::Source::Told, "{tagged:?}");
    }
}

//! 0.5.9 (AJ-E3872 req. 2, north star §2): AI Juggler's own features as
//! world-model nodes, each with its live facts. A feature node holds no
//! state: like a record's, its facts are read **now** from the module and
//! store that owns them (the report schedule's rows on the one scheduler,
//! the settings, the watches' store), so "How often do you create Bot
//! reports?" is answered from what this app is set to, never a guess.
//!
//! Each node has a [`Section`]: its own description, which the question is
//! ranked against by meaning and words like every section (retrieval,
//! never routing: it decides what the model sees, never the answer). Its
//! facts come through `status_read`'s reads ([`super::status::lines`],
//! `feature:<key>`), so Bot stays read-only.
//!
//! Beside the nodes, the facets of a record's line ([`FACETS`]): what a
//! question can ask of a record (its branch, its project, when it started,
//! a pool's tasks), so the world section puts the fact a question is about
//! first ([`facet_scores`]).

use std::sync::Arc;

use super::seed::Section;
use crate::state::AppState;

/// A feature node: its section, its name, where it is changed and its
/// reader. 0.5.10 (AJ-E3872 req. 2): the reader is the node's own data
/// (kinds are data), so a new feature adds a node, never an arm.
#[derive(Clone, Copy)]
pub struct Feature {
    /// What it is, ranked against the question (its key is the node's).
    pub section: Section,
    /// Its name, as the app calls it.
    pub name: &'static str,
    /// Where the user changes it, in the app's own words.
    pub changed_in: &'static str,
    /// How the user opens it, in the guide's words, when it is a place of
    /// its own and not only settings (0.5.10, case 152: with only
    /// `changed_in`, Apple's model said the Floor opens in Settings).
    pub opened_by: Option<&'static str>,
    /// Its facts now, each a short line, read from the module that owns
    /// them (none when it can't be read).
    pub facts: fn(&Arc<AppState>, i64) -> Vec<String>,
    /// The acts that change it, per language code, as
    /// [`crate::features::ai::world::pack::ActForms`] (the reviewer's
    /// ruling, must 66: "I can't directly control how often Bot reports"
    /// against a node Bot changes when told): what §3.6's checks read as
    /// an act on it.
    pub acts: &'static [(
        &'static str,
        &'static [crate::features::ai::world::pack::ActForms],
    )],
    /// What a fact of it holds, per language code: a fact's words ("report
    /// days: every day") and the words of what it holds ("weekends"), so a
    /// sentence denying one of them is held to the fact (the reviewer's
    /// ruling, must 66: "I don't create reports on weekends anymore").
    pub holds: &'static [(&'static str, &'static str, &'static [&'static str])],
}

impl std::fmt::Debug for Feature {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Feature")
            .field("key", &self.section.key)
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

/// Bot reports: the schedule, the window each covers, when one is written
/// and the next. Its section is Bot's own reports topic
/// (`about::TOPICS`), already ranked with every section.
pub const REPORTS: Feature = Feature {
    section: super::about::TOPICS[1],
    name: "Bot reports",
    // 0.5.10 (run 8, case 138: "Only web-app in my reports, and no
    // reports before 9" was answered "I can't filter reports"): what
    // telling Bot changes, `draft_report_prefs`' slots.
    changed_in: "by telling Bot (\u{201c}only at 6 PM\u{201d}): the times, active hours, length, what starts one, and a project, App or pool to report only or skip; I show a card, and nothing changes until you press Save; the times are listed in Settings \u{203a} Advanced \u{203a} Scheduled work",
    opened_by: None,
    // The progress note is its own node.
    facts: |state, now_ms| {
        let mut facts = report_facts(state, now_ms, true);
        if facts.len() > 1 && facts.last() == Some(&progress_note_fact(state)) {
            facts.pop();
        }
        // 0.5.11 (no keyword routing): the set times and days as data
        // lines, what a time the user asks about is held against.
        if let Some(schedule) = report_schedule(state) {
            facts.extend(schedule_lines(Some(&schedule)));
        }
        // 0.5.11 (the gate, must 29): the reports written so far.
        let newest = super::about_reports::newest_line(state, now_ms);
        if !newest.is_empty() {
            facts.push(newest);
        }
        facts
    },
    acts: &[
        (
            "en",
            &[
                ("change", "changed", "changing"),
                ("control", "controlled", "controlling"),
                ("set", "set", "setting"),
                ("adjust", "adjusted", "adjusting"),
            ],
        ),
        (
            "de",
            &[
                ("ändern", "geändert", ""),
                ("steuern", "gesteuert", ""),
                ("einstellen", "eingestellt", ""),
                ("anpassen", "angepasst", ""),
            ],
        ),
    ],
    holds: &[
        (
            "en",
            "report days: every day",
            &[
                "weekend",
                "weekends",
                "saturday",
                "saturdays",
                "sunday",
                "sundays",
            ],
        ),
        (
            "de",
            "report days: every day",
            &[
                "wochenende",
                "wochenenden",
                "samstag",
                "samstags",
                "sonntag",
                "sonntags",
            ],
        ),
    ],
};

/// Watches.
pub const WATCHES: Feature = Feature {
    section: Section {
        key: "feature_watches",
        label: "Watches: how many watches the user has, what a watch watches for and tells, whether watches tell during quiet hours",
        screens: &["Watches"],
    },
    name: "Watches",
    changed_in: "on the Watches screen; quiet hours in Settings \u{203a} Notifications",
    opened_by: None,
    facts: |state, _| watch_facts(state),
    acts: &[],
    holds: &[],
};

/// How fresh the Accounts' usage readings are kept.
pub const USAGE_READINGS: Feature = Feature {
    section: Section {
        key: "feature_usage_readings",
        label: "Usage readings: how fresh or old the usage figures are, how often each account's usage is read or refreshed, reading a closed app profile's usage",
        screens: &[],
    },
    name: "Usage readings",
    changed_in: "Settings \u{203a} Accounts \u{203a} Usage readings",
    opened_by: None,
    facts: |state, _| usage_facts(state),
    acts: &[],
    holds: &[],
};

/// The progress note asked before a report.
pub const PROGRESS_NOTE: Feature = Feature {
    section: Section {
        key: "feature_progress_note",
        label: "Progress notes: whether Bot asks each agent for a short progress note before a report",
        screens: &[],
    },
    name: "Progress notes",
    changed_in: "Settings \u{203a} AI \u{203a} Bot reports (\u{201c}Ask each agent for a progress note\u{201d})",
    opened_by: None,
    facts: |state, _| vec![progress_note_fact(state)],
    acts: &[],
    holds: &[],
};

/// 0.5.11 (no keyword routing: the look-up's `unknown` cue said these
/// from the question's words): what AI Juggler doesn't record, a node of
/// Bot's own ranked by meaning like every node, its facts data lines.
pub const NOT_RECORDED: Feature = Feature {
    section: Section {
        key: "feature_not_recorded",
        label: "What AI Juggler doesn't record: how long tests take, test results, what a session or task cost, who wrote which code or commit",
        screens: &[],
    },
    name: "What AI Juggler records",
    // Nothing changes it: no clause says where.
    changed_in: "",
    opened_by: None,
    facts: |_, _| NOT_RECORDED_FACTS.map(str::to_owned).to_vec(),
    acts: &[],
    holds: &[],
};

/// [`NOT_RECORDED`]'s facts, data lines.
pub const NOT_RECORDED_FACTS: [&str; 5] = [
    "not recorded: how long tests take",
    "not recorded: test results",
    "not recorded: what a session or task cost",
    "not recorded: who wrote which code",
    "where costs are seen: plan prices and usage, on Usage",
];

/// Every feature node: Bot's own five here, then AI Juggler's screens and
/// settings ([`super::feature_nodes`]), each over the answer-ready section
/// that already named it (one section a feature: two as near in meaning
/// would cancel each other's margin).
pub const FEATURES: [Feature; 11] = [
    REPORTS,
    WATCHES,
    USAGE_READINGS,
    PROGRESS_NOTE,
    NOT_RECORDED,
    super::feature_nodes::FLOOR,
    super::feature_nodes::CLEANUP,
    super::feature_nodes::ALERTS,
    super::feature_nodes::BACKUPS,
    super::feature_nodes::AI_MODELS,
    super::feature_nodes::NOTIFICATION_SETTINGS,
];

/// 223 (the misses audit: "what changed most recently" had no section):
/// what changed lately across the user's records, each kind's newest
/// change, brought in by meaning when the question asks about recent
/// change.
pub const RECENT: Section = Section {
    key: "recent_changes",
    label: "What changed lately: the most recent change, what happened last, what changed or is new lately, the newest activity",
    screens: &[],
};

/// A fact of a record's line: what a question can ask of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Facet {
    /// Working, waiting on the user, stuck, blocked, ready or done.
    State,
    /// A session's branch.
    Branch,
    /// The project it is in, or a project's sessions.
    Project,
    /// The App or profile a session runs in.
    App,
    /// When a session started.
    Started,
    /// When it was last active.
    Active,
    /// A pool's tasks, or a task's pool.
    Pool,
    /// An Account's usage, its reading's age and resets.
    Usage,
}

/// Each facet and its section (its own description).
pub const FACETS: [(Facet, Section); 8] = [
    (
        Facet::State,
        Section {
            key: "facet_state",
            label: "State: whether it is working, waiting on you, stuck, blocked, ready or done now",
            screens: &[],
        },
    ),
    (
        Facet::Branch,
        Section {
            key: "facet_branch",
            label: "Branch: the git branch a session is on",
            screens: &[],
        },
    ),
    (
        Facet::Project,
        Section {
            key: "facet_project",
            label: "Project: which project a session or task is in, a project's sessions",
            screens: &[],
        },
    ),
    (
        Facet::App,
        Section {
            key: "facet_app",
            label: "App: which app or profile a session runs in",
            screens: &[],
        },
    ),
    (
        Facet::Started,
        Section {
            key: "facet_started",
            label: "Start: when a session started, which started first or last, the order they began",
            screens: &[],
        },
    ),
    (
        Facet::Active,
        Section {
            key: "facet_active",
            label: "Last activity: when it was last active, changed or updated",
            screens: &[],
        },
    ),
    (
        Facet::Pool,
        Section {
            key: "facet_pool",
            label: "Pool contents: a pool's tasks and their states, how many tasks a pool has, which pool a task is in",
            screens: &[],
        },
    ),
    (
        Facet::Usage,
        Section {
            key: "facet_usage",
            label: "Usage: how much of an account's window is used or left, when it resets, how old its reading is",
            screens: &[],
        },
    ),
];

/// The sections this module adds to the question's meaning
/// ([`super::meaning::join`]): the feature nodes' own (the reports topic
/// and the answer-ready sections are already among the base sections),
/// what changed lately, and the facets.
#[must_use]
pub fn sections() -> Vec<&'static Section> {
    let base: Vec<&'static str> = super::seed::sections().iter().map(|s| s.key).collect();
    let mut all: Vec<&'static Section> = FEATURES
        .iter()
        .filter(|f| !base.contains(&f.section.key))
        .map(|f| &f.section)
        .collect();
    all.push(&RECENT);
    all.extend(FACETS.iter().map(|(_, s)| s));
    all
}

/// How much `question` asks about each facet (0 to 1 and over), by its
/// meaning and its words: what the world section puts first.
#[must_use]
pub fn facet_scores(
    question: &str,
    meaning: Option<&super::meaning::Meaning>,
) -> Vec<(Facet, f32)> {
    FACETS
        .iter()
        .map(|(facet, section)| (*facet, super::seed::score(section, question, meaning)))
        .collect()
}

/// The area `status_read` reads a feature's facts by.
#[must_use]
pub fn area(feature: &Feature) -> String {
    format!("feature:{}", feature.section.key)
}

/// A feature node's facts now (the `feature:<key>` area), each a short
/// line, the last saying where it is changed; none for a key it doesn't
/// know.
#[must_use]
pub fn facts(state: &Arc<AppState>, key: &str, now_ms: i64) -> Vec<String> {
    let Some(feature) = FEATURES.iter().find(|f| f.section.key == key) else {
        return Vec::new();
    };
    let mut out = (feature.facts)(state, now_ms);
    if !out.is_empty() && !feature.changed_in.is_empty() {
        let changed = if let Some(rest) = feature.changed_in.strip_prefix(BY_TELLING_BOT) {
            // 0.5.10 (AJ-E3888, must 68 on the real model: "can you report
            // less often" was answered "I can't directly control how often
            // Bot reports"): a node of Bot's own says its facts in Bot's
            // voice ("I post a report …"), so how it is changed does too;
            // "Bot reports is changed by telling Bot" read as someone
            // else's feature.
            format!("you change them {BY_TELLING_ME}{rest}")
        } else {
            format!(
                "{} is changed {}",
                feature.name,
                if ["by ", "on ", "in "]
                    .iter()
                    .any(|lead| feature.changed_in.starts_with(lead))
                {
                    feature.changed_in.to_owned()
                } else {
                    format!("in {}", feature.changed_in)
                }
            )
        };
        // 0.5.9 (must 66, the maintainer's complaint: "How often do you
        // create Bot reports?" must say she can change the times; Apple's
        // model gave the times and dropped this from the line's end): how
        // it is changed comes right after its first fact, the setting
        // itself.
        //
        // 0.5.11 (the maintainer: "How often do you create bot reports?"
        // came back as one ~130-word paragraph of facts joined by "; "):
        // each clause of how it is changed is its own fact, so the model
        // is handed short separate lines, never one joined line to copy.
        let at = 1.min(out.len());
        for (i, clause) in changed
            .split("; ")
            .map(str::trim)
            .filter(|c| !c.is_empty())
            .enumerate()
        {
            out.insert(at + i, clause.to_owned());
        }
        // How it opens leads, so "how do I open it" never reads the
        // settings' place as the way in.
        if let Some(opened) = feature.opened_by {
            out.insert(0, format!("{} is opened with {opened}", feature.name));
        }
    }
    out
}

/// How a [`Feature::changed_in`] of Bot's own begins: the user changes
/// it by telling Bot, said in Bot's voice ([`facts`]).
const BY_TELLING_BOT: &str = "by telling Bot";

/// How a feature of Bot's own is changed, in Bot's voice (§3.6's denial
/// check reads it as a route).
pub const BY_TELLING_ME: &str = "by telling me";

/// Whether `line` is a feature node's ([`node_line`]).
#[must_use]
pub fn is_node_line(line: &str) -> bool {
    line.contains(NODE_MARK)
}

/// What every node line says after its name.
const NODE_MARK: &str = ", a feature of AI Juggler, now (read by code,";

/// A feature node's line for the model: its name, that it is AI
/// Juggler's own feature read just now, why it came in, then its facts,
/// one per indented line (0.5.11, the maintainer's complaint: one line
/// of facts joined by "; " came back as one run-on paragraph; the
/// context's own world list puts "- " before the head).
#[must_use]
pub fn node_line(feature: &Feature, why: &str, facts: &[String]) -> String {
    let mut line = format!("{}{NODE_MARK} why: {why}):", feature.name);
    for fact in facts {
        let fact = fact.trim().trim_end_matches(['.', ';']);
        if fact.is_empty() {
            continue;
        }
        line.push_str(NODE_FACT);
        // Bot v3: a field (`key=value`) stays as it is.
        if is_field(fact) {
            line.push_str(fact);
            continue;
        }
        // 0.5.11: each fact a sentence of its own, capitalised (the
        // persona bank's real run copied "you change them by telling me"
        // as it stood).
        let mut chars = fact.chars();
        if let Some(first) = chars.next() {
            line.extend(first.to_uppercase());
            line.push_str(chars.as_str());
        }
        line.push('.');
    }
    line
}

/// Whether `fact` is a field (`set_times=…`, Bot v3 principle 2): a
/// lower-case key with no space before its `=`.
#[must_use]
pub fn is_field(fact: &str) -> bool {
    fact.split_once('=').is_some_and(|(key, _)| {
        !key.is_empty() && key.chars().all(|c| c.is_ascii_lowercase() || c == '_')
    })
}

/// What starts each fact of a [`node_line`]: a line of its own, indented
/// under the node's head in the context's world list.
pub const NODE_FACT: &str = "\n  - ";

/// 0.5.11 (no keyword routing): the reports' set times and days as data
/// lines (`schedule`: [`report_schedule`]'s, none when reports are off
/// or no time is set), shared by the reports node and `about_bot`'s `at`.
#[must_use]
pub fn schedule_lines(
    schedule: Option<&crate::features::ai::tools::reads::ReportSchedule>,
) -> Vec<String> {
    let Some(schedule) = schedule else {
        return vec!["set report times: none (reports off, or no time set)".to_owned()];
    };
    let times: Vec<String> = schedule.times.iter().map(|(h, m)| clock(*h, *m)).collect();
    vec![
        format!("set report times: {}", times.join(", ")),
        format!(
            "report days: {}",
            if schedule.every_day {
                "every day"
            } else {
                "weekdays"
            }
        ),
    ]
}

/// "9:00 AM", "6:30 PM".
pub(super) fn clock(hour: u8, minute: u8) -> String {
    let (h, half) = match hour {
        0 => (12, "AM"),
        1..=11 => (hour, "AM"),
        12 => (12, "PM"),
        _ => (hour - 12, "PM"),
    };
    format!("{h}:{minute:02} {half}")
}

/// The report's times of day now, from its live rows on the one scheduler
/// (paused and ended ones aside), soonest in the day first, and whether
/// they run on weekdays only. Before the scheduler made its rows (the
/// app's first start), the times the preferences ask for, else the
/// defaults: those are the rows it makes.
/// 0.5.9 (must 66): the set times and days [`report_facts`] says, that
/// what Bot says of its own schedule is held to; none when reports are
/// off or no time is set.
#[must_use]
pub fn report_schedule(
    state: &Arc<AppState>,
) -> Option<crate::features::ai::tools::reads::ReportSchedule> {
    let (on, scheduled) = state.storage.lock().ok().map(|storage| {
        (
            crate::features::digest::runtime::enabled(&storage),
            crate::features::reports::prefs::read(&storage)
                .unwrap_or_default()
                .triggers
                .scheduled,
        )
    })?;
    let (times, weekdays) = report_times(state);
    (on && scheduled && !times.is_empty()).then_some(
        crate::features::ai::tools::reads::ReportSchedule {
            times,
            every_day: !weekdays,
            written: super::about_reports::written(state, crate::commands::now_millis()),
        },
    )
}

/// 0.5.10 (AJ-E3888, must 67 on Maya's Home: the node said "3 a day, at
/// 9:00 AM, 1:00 PM and 6:00 PM" and the next-report line "when something
/// breaks", as the scheduler had made no rows yet): the next of the set
/// times [`report_times`] says, after `now_ms`, on this computer's clock.
#[must_use]
pub(crate) fn next_set_time(state: &Arc<AppState>, now_ms: i64) -> Option<i64> {
    let (times, weekdays) = report_times(state);
    let zone = crate::features::schedule::zone::local();
    let now = jiff::Timestamp::from_millisecond(now_ms)
        .ok()?
        .to_zoned(zone);
    (0..8)
        .filter_map(|days| now.date().checked_add(jiff::Span::new().days(days)).ok())
        .filter(|day| {
            !weekdays
                || !matches!(
                    day.weekday(),
                    jiff::civil::Weekday::Saturday | jiff::civil::Weekday::Sunday
                )
        })
        .flat_map(|day| {
            let mut at: Vec<i64> = times
                .iter()
                .filter_map(|(h, m)| {
                    day.at(i8::try_from(*h).ok()?, i8::try_from(*m).ok()?, 0, 0)
                        .to_zoned(now.time_zone().clone())
                        .ok()
                        .map(|z| z.timestamp().as_millisecond())
                })
                .collect();
            at.sort_unstable();
            at
        })
        .find(|at| *at > now_ms)
}

fn report_times(state: &Arc<AppState>) -> (Vec<(u8, u8)>, bool) {
    use crate::features::schedule::trigger::{CalendarRule, Trigger};
    let Ok(storage) = state.storage.lock() else {
        return (Vec::new(), false);
    };
    let rows = storage
        .schedules()
        .of_handler(
            crate::features::reports::slots::OWNER,
            crate::features::reports::slots::HANDLER,
        )
        .unwrap_or_default();
    let made = storage
        .app_settings()
        .get(crate::features::reports::slots::MADE_KEY)
        .ok()
        .flatten()
        .is_some();
    if rows.is_empty() && !made {
        let prefs = crate::features::reports::prefs::read(&storage).unwrap_or_default();
        let times = if prefs.times.is_empty() {
            crate::features::reports::slots::DEFAULT_TIMES.to_vec()
        } else {
            prefs.times
        };
        return (
            times.iter().map(|t| (t.hour, t.minute)).collect(),
            prefs.weekdays,
        );
    }
    let mut weekdays = true;
    let mut times: Vec<(u8, u8)> = rows
        .iter()
        .filter(|row| !row.paused && row.ended_ms.is_none())
        .filter_map(
            |row| match serde_json::from_str::<Trigger>(&row.trigger).ok()? {
                Trigger::Calendar {
                    rule: CalendarRule::Daily { at },
                } => {
                    weekdays = false;
                    Some((at.hour, at.minute))
                }
                Trigger::Calendar {
                    rule: CalendarRule::Weekdays { at },
                } => Some((at.hour, at.minute)),
                _ => None,
            },
        )
        .collect();
    times.sort_unstable();
    times.dedup();
    let weekdays = weekdays && !times.is_empty();
    (times, weekdays)
}

/// The reports' schedule now, one short plain sentence a fact, never
/// first person and never a `key=value` field (the gate on slices 2-4:
/// Apple's model copied fields and "Label: value" lines into answers as
/// they stood, "Current times: … Active hours: …"): its times of day and
/// days, what else posts one, the window each covers, that one is written
/// only when something new happened, quiet and active hours, the next one
/// (`next`: Bot's reports topic says it in its verdict already) and the
/// progress note.
#[must_use]
pub fn report_facts(state: &Arc<AppState>, now_ms: i64, next: bool) -> Vec<String> {
    let mut out = Vec::new();
    let on = state
        .storage
        .lock()
        .is_ok_and(|storage| crate::features::digest::runtime::enabled(&storage));
    if !on {
        out.push("Reports are off, and none comes until they are turned on".to_owned());
        return out;
    }
    let prefs = state
        .storage
        .lock()
        .ok()
        .and_then(|storage| crate::features::reports::prefs::read(&storage).ok())
        .unwrap_or_default();
    let (times, weekdays) = report_times(state);
    let said: Vec<String> = times.iter().map(|(h, m)| clock(*h, *m)).collect();
    if prefs.triggers.scheduled && !said.is_empty() {
        out.push(format!(
            "Reports come {} times a day, at {}",
            said.len(),
            super::cost::joined(&said)
        ));
        // 0.5.9 (must 66, Rosa, who once said "I don't want reports on
        // weekends", kept as a note only): Apple's model read "every day"
        // beside her note and answered "except weekends, as you asked".
        // The schedule says which days, both ways, in full.
        out.push(
            if weekdays {
                "They come on weekdays only, none on Saturday or Sunday"
            } else {
                "They come every day, weekends included"
            }
            .to_owned(),
        );
        // 0.5.10 (AJ-E3888, must 69 on the real model: "why did I get a
        // report at 7:40" blamed the 7:58 one, the other triggers four
        // facts further on): what else posts one comes right after the
        // set times.
        out.extend(other_triggers(&prefs.triggers));
        // Each covers what changed since the one before it.
        if let [.., last] = said.as_slice() {
            let mut covers = Vec::new();
            for (at, time) in said.iter().enumerate() {
                let from = if at == 0 {
                    format!("{last} the day before")
                } else {
                    said.get(at - 1).cloned().unwrap_or_default()
                };
                covers.push(format!("the {time} one from {from}"));
            }
            out.push(format!(
                "Each covers what changed since the one before ({})",
                super::cost::joined(&covers)
            ));
        }
        out.push(
            "One is written only when something new happened since the last, so a set time with nothing new posts nothing"
                .to_owned(),
        );
    } else {
        out.push("No reports come at set times".to_owned());
        out.extend(other_triggers(&prefs.triggers));
    }
    if let Ok(n) = crate::settings_policy::notification_prefs_get_impl(state)
        && n.quiet_start != n.quiet_end
    {
        out.push(format!(
            "Quiet hours run from {} to {}, and no report comes during them",
            clock(u8::try_from(n.quiet_start).unwrap_or(0), 0),
            clock(u8::try_from(n.quiet_end).unwrap_or(0), 0)
        ));
    }
    if let Some((from, to)) = prefs.active {
        out.push(format!(
            "Reports come only between {} and {}",
            clock(from.hour, from.minute),
            clock(to.hour, to.minute)
        ));
    }
    if next {
        let time = |at: i64| super::environment::time_words(at, now_ms);
        out.push(super::about_reports::next_sentence(state, now_ms, &time));
    }
    out.push(progress_note_fact(state));
    out
}

/// 0.5.11: what else posts a report besides its set times ("when
/// something important happens …"), as the reports' preferences say;
/// `None` when nothing does.
#[must_use]
pub fn report_triggers(state: &Arc<AppState>) -> Option<&'static str> {
    let prefs = state
        .storage
        .lock()
        .ok()
        .and_then(|storage| crate::features::reports::prefs::read(&storage).ok())?;
    triggers_what(&prefs.triggers)
}

/// What else posts a report, as the preferences say: `None` when nothing
/// does.
const fn triggers_what(t: &crate::features::digest::scheduler::Prefs) -> Option<&'static str> {
    match (t.important, t.progress) {
        (true, true) => Some("when something important happens or enough progress adds up"),
        (true, false) => Some("when something important happens"),
        (false, true) => Some("when enough progress adds up"),
        (false, false) => None,
    }
}

/// What posts a report besides its set times, a sentence.
fn other_triggers(t: &crate::features::digest::scheduler::Prefs) -> Option<String> {
    triggers_what(t).map(|what| format!("One also comes {what}"))
}

/// The progress note's setting, a sentence.
fn progress_note_fact(state: &Arc<AppState>) -> String {
    let on = state
        .storage
        .lock()
        .is_ok_and(|storage| crate::features::reports::notes::enabled(&storage));
    if on {
        "Before a report, each agent that worked since the last one is asked for a short progress note".to_owned()
    } else {
        "Agents aren't asked for a progress note before a report".to_owned()
    }
}

/// The watches now: how many, and quiet hours.
fn watch_facts(state: &Arc<AppState>) -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(summary) = crate::features::watches::commands::watches_summary_impl(state) {
        out.push(format!(
            "You have {} watching and {} paused (at most {} at once); {} told you today",
            summary.watching, summary.paused, summary.limit, summary.told_today
        ));
        let quiet = crate::settings_policy::notification_prefs_get_impl(state)
            .ok()
            .filter(|n| n.quiet_start != n.quiet_end)
            .map(|n| {
                format!(
                    "{} to {}",
                    clock(u8::try_from(n.quiet_start).unwrap_or(0), 0),
                    clock(u8::try_from(n.quiet_end).unwrap_or(0), 0)
                )
            });
        out.push(match quiet {
            Some(hours) => format!(
                "A watch waits out quiet hours ({hours}) unless its \u{201c}Even during quiet hours\u{201d} is on: {} of yours have it on",
                summary.even_in_quiet_hours
            ),
            None => "No quiet hours are set, so a watch tells you whenever it fires".to_owned(),
        });
    }
    out
}

/// How fresh the usage readings are kept, and the closed-profile reading.
fn usage_facts(state: &Arc<AppState>) -> Vec<String> {
    let Ok(storage) = state.storage.lock() else {
        return Vec::new();
    };
    let setting_on = |key: &str| {
        storage
            .app_settings()
            .get(key)
            .ok()
            .flatten()
            .is_none_or(|v| v != "off")
    };
    let probe = setting_on(crate::features::quota::probe::ALLOWED_KEY);
    let launch = setting_on(crate::features::quota::app_launch::SETTING_KEY);
    let minutes = crate::features::quota::probe::EVERY_MS / 60_000;
    vec![
        if probe {
            format!(
                "Each account's usage is kept under {minutes} minutes old by asking each tool itself; reading it never uses your plan's limits"
            )
        } else {
            "Asking each tool for its usage is switched off, so a figure is only as fresh as the tool's own last report".to_owned()
        },
        format!(
            "A closed Claude app profile is opened briefly while you're away to read its usage: {}",
            if launch { "on" } else { "off" }
        ),
        "A figure from an older reading says how old it is, never as now".to_owned(),
    ]
}

#[cfg(test)]
mod tests {
    /// The reports node reads its times from the scheduler's rows: the
    /// defaults before they are made, then the rows as they are (one
    /// paused drops out), each window said, "only when something new".
    #[test]
    fn the_reports_node_reads_its_schedule_live() {
        #![allow(clippy::unwrap_used, reason = "a test")]
        let (_dir, state) = crate::features::bot::tests::state();
        let said = super::report_facts(&state, 1_700_000_000_000, true).join("\n");
        // Plain sentences, never first person and never a field.
        assert!(
            said.contains("Reports come 3 times a day, at 9:00 AM, 1:00 PM and 6:00 PM\nThey come every day, weekends included"),
            "{said}"
        );
        assert!(!said.contains("I post"), "{said}");
        assert!(
            said.contains("the 1:00 PM one from 9:00 AM")
                && said.contains("6:00 PM the day before"),
            "{said}"
        );
        assert!(
            said.contains("One is written only when something new happened"),
            "{said}"
        );
        assert!(said.contains("asked for a short progress note"), "{said}");
        assert!(!said.lines().any(super::is_field), "{said}");
        crate::features::reports::slots::ensure_from_prefs(
            &state,
            &crate::features::schedule::handlers(),
        );
        {
            let storage = state.storage.lock().unwrap();
            let rows = storage
                .schedules()
                .of_handler(
                    crate::features::reports::slots::OWNER,
                    crate::features::reports::slots::HANDLER,
                )
                .unwrap();
            assert_eq!(rows.len(), 3);
            let one = rows
                .iter()
                .find(|r| r.trigger.contains("\"hour\":13"))
                .unwrap();
            storage.schedules().set_paused(&one.id, true, 1).unwrap();
        }
        let said = super::report_facts(&state, 1_700_000_000_000, true).join("\n");
        assert!(
            said.contains("2 times a day, at 9:00 AM and 6:00 PM"),
            "{said}"
        );
        let all = super::facts(&state, "reports", 1_700_000_000_000);
        // 0.5.11: each clause of how it is changed is its own fact, in
        // order, right after the times.
        assert!(
            all[3].contains("Scheduled work"),
            "where it is changed comes right after the times: {all:?}"
        );
        assert_eq!(
            all[2],
            "I show a card, and nothing changes until you press Save"
        );
        assert!(all.iter().all(|f| f.matches("; ").count() < 2), "{all:?}");
        // Run 8, case 138 ("Only web-app in my reports, and no reports
        // before 9" was answered "I can't filter reports"): what telling
        // Bot changes, beyond the times.
        assert!(
            all[1].starts_with("you change them by telling me")
                && all[1].contains("active hours")
                && all[1].contains("a project, App or pool to report only or skip"),
            "{all:?}"
        );
        assert!(super::facts(&state, "nothing", 0).is_empty());
    }

    /// The other nodes say their settings as they are now.
    #[test]
    fn the_feature_nodes_say_their_settings() {
        let (_dir, state) = crate::features::bot::tests::state();
        let usage = super::facts(&state, "feature_usage_readings", 0).join("\n");
        assert!(usage.contains("under 15 minutes old"), "{usage}");
        assert!(
            usage.contains("while you're away to read its usage: on"),
            "{usage}"
        );
        let note = super::facts(&state, "feature_progress_note", 0).join("\n");
        assert!(note.contains("asked for a short progress note"), "{note}");
        let watches = super::facts(&state, "feature_watches", 0).join("\n");
        assert!(watches.contains("You have 0 watching"), "{watches}");
    }
}

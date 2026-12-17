//! ADR-0042 §9's one-day synthetic fleet, replayed on a fake clock from
//! 7:00 AM to 8:00 PM through the report's real trigger state. Generic
//! names only: projects api, web-app and docs; three Accounts; seven
//! agents. About 120 turns ending, two failures and one crash, an L3 at
//! 10:40, an L2 left unanswered at 2:10 PM, Account 2 out at 3:05 PM, nine
//! tasks closed and one linked pull request merged, a quiet hour over
//! lunch and a burst of 15 finishes within 4 minutes; four sessions
//! finish their work (8:30 AM, 11:50 AM, 4:20 PM, 6:40 PM).
//!
//! Each window's facts are code's, per agent: turns ended, its suite's
//! tests passed or failed with their counts, files changed, a task closed,
//! a merge, a restart, a need opened (ADR-0042 §1, amended: outcomes).
//!
//! Each report the triggers make is written by a [`Drafter`] (a fake in
//! the unit tests, Apple's model in the real-model gate) and kept on an
//! in-memory store, with the seed it was written from.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test fixture: a failed step fails the test"
)]

use std::collections::BTreeMap;

use jiff::tz::TimeZone;
use juggler_core::storage::Storage;

use super::check::Scope;
use super::outcome::Outcome;
use super::writer::{Drafter, Seed, Written, write};
use crate::features::ai::memory::RedactionSecrets;
use crate::features::ai::tools::Row;
use crate::features::bot::dto::{BotRowKind, BotState};
use crate::features::bot::world::tests_support::row;
use crate::features::digest::rollup::{DigestInfo, DigestLineInfo};
use crate::features::digest::scheduler::{Due, Heard, Prefs, Scheduler};

pub const MIN: i64 = 60_000;
pub const HOUR: i64 = 60 * MIN;
/// A progress report's window from `start_ms` to `end_ms` over `rows`'
/// agents, with nothing important in it.
pub fn progress_due(start_ms: i64, end_ms: i64, rows: &[Row]) -> Due {
    Due {
        start_ms,
        end_ms,
        agents: rows.iter().map(|r| r.id.clone()).collect(),
        trigger: crate::features::digest::scheduler::Trigger::Progress,
        important: Vec::new(),
        long: false,
    }
}

/// The replayed day's midnight (UTC; the fixture's zone is UTC).
pub const DAY: i64 = 400 * 24 * HOUR;

/// The seven agents: (session id, name, project id, Account folder).
pub const AGENTS: [(&str, &str, &str, &str); 7] = [
    ("a1", "Port the settings parser", "p-api", "acct-1"),
    ("a2", "Fix the login redirect", "p-web", "acct-1"),
    ("a3", "Cart endpoints", "p-api", "acct-2"),
    ("a4", "Docs search", "p-docs", "acct-3"),
    ("a5", "Weekly notes", "p-docs", "acct-3"),
    ("a6", "Release checks", "p-web", "acct-2"),
    ("a7", "Billing webhooks", "p-api", "acct-2"),
];

/// Each agent's test suite (tests a turn runs; none for notes).
pub const SUITE: [u32; 7] = [148, 212, 96, 40, 0, 64, 131];

/// The tests a failing turn fails.
pub const FAILING: u32 = 3;

/// The question the 2:10 PM need asks (the agent's own words).
pub const QUESTION_ASKED: &str = "Keep the old /login path for bookmarks?";

/// The day's Important events: (agent, minute of the day).
pub const IMPORTANT: [(&str, i64); 3] = [
    ("a1", 10 * 60 + 40),
    ("a2", 14 * 60 + 10),
    ("a7", 15 * 60 + 5),
];

/// "Only web-app" (§9 case 9).
#[must_use]
pub fn only_web_app() -> Scope {
    Scope {
        only: vec!["p-web".to_owned()],
        skip: Vec::new(),
    }
}

/// The report after each Important event, by its agent (none: no report
/// came after it).
#[must_use]
pub fn next_after(made: &[Made]) -> Vec<(&'static str, Option<&Made>)> {
    IMPORTANT
        .iter()
        .map(|(agent, at)| {
            let minute = |m: &&Made| (m.seed.due.end_ms - DAY) % (24 * HOUR) / MIN;
            (*agent, made.iter().find(|m| minute(m) >= *at))
        })
        .collect()
}

/// The Apps' names, by Account folder.
pub fn account_name(folder: &str) -> &'static str {
    match folder {
        "acct-1" => "Account 1",
        "acct-2" => "Account 2",
        _ => "Account 3",
    }
}

/// The project names, by id.
pub fn project_name(id: &str) -> &'static str {
    match id {
        "p-api" => "api",
        "p-web" => "web-app",
        _ => "docs",
    }
}

/// What happens at a minute.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// A turn ended well.
    Turn,
    /// A turn's tests failed (a change, not a stop).
    TestsFailed,
    /// The session failed: L3.
    Failed,
    /// It crashed and was started again.
    Crashed,
    /// It asks the user: L2.
    Asks,
    /// Its Account is out.
    Out,
    /// A task it held was closed.
    TaskDone,
    /// A linked pull request was merged.
    Merged,
    /// It finished (its session done).
    Finished,
}

/// The day's events, in order: (minute of the day, agent index, event).
#[must_use]
pub fn timeline() -> Vec<(i64, usize, Event)> {
    let mut out = Vec::new();
    // Turns: every agent ends one about every 45 minutes, offset by its
    // place, from 7:10 to 7:00 PM, none over the lunch hour.
    for (i, _) in AGENTS.iter().enumerate() {
        let mut at = 7 * 60 + 10 + i64::try_from(i).unwrap() * 6;
        while at < 19 * 60 {
            if !(12 * 60..13 * 60).contains(&at) {
                out.push((at, i, Event::Turn));
            }
            at += 45;
        }
    }
    out.extend([
        (9 * 60 + 30, 3, Event::TestsFailed),
        (10 * 60 + 40, 0, Event::Failed),
        (11 * 60 + 15, 2, Event::Crashed),
        (14 * 60 + 10, 1, Event::Asks),
        (15 * 60 + 5, 6, Event::Out),
        (16 * 60 + 30, 5, Event::Merged),
        (16 * 60 + 45, 3, Event::TestsFailed),
    ]);
    for (n, at) in [
        8 * 60 + 20,
        9 * 60 + 50,
        10 * 60 + 5,
        11 * 60 + 30,
        13 * 60 + 40,
        14 * 60 + 55,
        15 * 60 + 40,
        16 * 60 + 10,
        18 * 60 + 15,
    ]
    .iter()
    .enumerate()
    {
        out.push((*at, n % 7, Event::TaskDone));
    }
    // The burst: 15 finishes within 4 minutes, from 5:00 PM.
    for k in 0..15_i64 {
        out.push((
            17 * 60 + k * 4 / 15,
            usize::try_from(k).unwrap() % 7,
            Event::Turn,
        ));
    }
    out.extend([
        (8 * 60 + 30, 3, Event::Finished),
        (8 * 60 + 45, 5, Event::TaskDone),
        (11 * 60 + 50, 1, Event::Finished),
        (16 * 60 + 20, 5, Event::Finished),
        (18 * 60 + 40, 4, Event::Finished),
    ]);
    out.sort_by_key(|(at, i, _)| (*at, *i));
    out
}

/// What the trigger state hears of an event.
const fn heard(event: Event) -> Heard {
    match event {
        Event::Turn => Heard::Progress(crate::features::digest::scheduler::POINTS_TURN),
        Event::TaskDone => Heard::Progress(crate::features::digest::scheduler::POINTS_TASK),
        Event::Merged => Heard::Progress(crate::features::digest::scheduler::POINTS_MERGED),
        Event::Finished => Heard::Progress(crate::features::digest::scheduler::POINTS_SESSION),
        Event::Failed | Event::Crashed | Event::Out => Heard::Stopped,
        Event::Asks => Heard::Need { cared: false },
        Event::TestsFailed => Heard::Change,
    }
}

/// An agent's state after an event.
const fn state_after(event: Event, was: BotState) -> BotState {
    match event {
        Event::Failed => BotState::Failed,
        Event::Asks => BotState::AsksYou,
        Event::Out => BotState::Limit,
        Event::Crashed | Event::Turn | Event::TestsFailed => match was {
            BotState::Failed | BotState::AsksYou | BotState::Limit => was,
            _ => BotState::Working,
        },
        Event::Finished => BotState::Finished,
        Event::TaskDone | Event::Merged => was,
    }
}

/// One report the day made: its seed and how it ended.
#[derive(Clone, Debug)]
pub struct Made {
    /// What it was written from.
    pub seed: Seed,
    /// Its id.
    pub id: String,
    /// How it ended.
    pub written: Written,
}

/// What a day's replay asks for.
#[derive(Clone, Debug, Default)]
pub struct Day {
    /// The stated scope.
    pub scope: Scope,
    /// No report before this hour (active hours), when set.
    pub not_before_hour: Option<i64>,
    /// "More on failures".
    pub more_on_failures: bool,
    /// The preferences' lines in the writer's instructions.
    pub prefs_lines: Vec<String>,
    /// The cared-about projects.
    pub cared: Vec<String>,
    /// The feed groups the user skips (observed).
    pub dislikes: Vec<String>,
    /// The day, as days after [`DAY`].
    pub day: i64,
    /// The user away from the Mac over these minutes of the day (from,
    /// back), when set: no input, so nothing is written for no one.
    pub away: Option<(i64, i64)>,
}

fn rows(agents: &[String], states: &BTreeMap<usize, (BotState, i64)>, scope: &Scope) -> Vec<Row> {
    AGENTS
        .iter()
        .enumerate()
        .filter(|(_, (id, ..))| agents.iter().any(|a| a == id))
        .map(|(i, (id, name, project, folder))| {
            let (state, at) = states.get(&i).copied().unwrap_or((BotState::Working, DAY));
            let mut r = row(BotRowKind::Session, name, Some(state));
            r.id = (*id).to_owned();
            r.project_id = Some((*project).to_owned());
            r.project = Some(project_name(project).to_owned());
            r.app_label = Some(account_name(folder).to_owned());
            r.at_ms = Some(at);
            r
        })
        .filter(|r| scope.holds(r))
        .collect()
}

/// An agent's window facts as the rollup's line: its turns and their
/// tests, files, a task closed, a restart, and its state now (a need's
/// level and whether it opened in this window).
fn line(i: usize, r: &Row, window: &[(i64, usize, Event)], end_ms: i64) -> DigestLineInfo {
    let mine: Vec<Event> = window
        .iter()
        .filter(|(_, a, _)| *a == i)
        .map(|e| e.2)
        .collect();
    let count = |event: Event| u32::try_from(mine.iter().filter(|e| **e == event).count()).unwrap();
    let turns = count(Event::Turn) + count(Event::TestsFailed);
    let (state, level) = match r.state {
        Some(BotState::Failed) => ("failed", 3),
        Some(BotState::AsksYou) => ("asks", 2),
        Some(BotState::Limit) => ("limit", 2),
        Some(BotState::Stuck) => ("stuck", 2),
        Some(BotState::Finished) => ("finished", 1),
        _ => ("working", 1),
    };
    let opened = mine
        .iter()
        .any(|e| matches!(e, Event::Failed | Event::Asks | Event::Out));
    let suite = SUITE[i];
    let failing = mine
        .iter()
        .rev()
        .find(|e| matches!(e, Event::Turn | Event::TestsFailed))
        == Some(&Event::TestsFailed);
    let ran = turns > 0 && suite > 0;
    DigestLineInfo {
        session_id: r.id.clone(),
        name: r.title.clone(),
        level,
        state: state.to_owned(),
        notable: opened || state == "finished" || mine.contains(&Event::TaskDone),
        restarted: mine.contains(&Event::Crashed),
        task: mine
            .contains(&Event::TaskDone)
            .then_some(crate::features::observe::TaskState::Done),
        turns: (turns > 0).then_some(turns),
        files: (turns > 0).then_some(turns * 2),
        tests: ran.then(|| if failing { "failed" } else { "passed" }.to_owned()),
        passed: ran.then_some(if failing { suite - FAILING } else { suite }),
        failed: (ran && failing).then_some(FAILING),
        quote: (state == "asks").then(|| QUESTION_ASKED.to_owned()),
        quote_kind: (state == "asks").then(|| "asks".to_owned()),
        at_ms: r.at_ms.unwrap_or(end_ms),
        ..DigestLineInfo::default()
    }
}

/// Replays the day through the trigger state, writing each report due
/// with `drafter` onto `storage`.
pub fn replay(storage: &Storage, drafter: &dyn Drafter, day: &Day) -> Vec<Made> {
    let base = DAY + day.day * 24 * HOUR;
    let events = timeline();
    let mut scheduler = Scheduler::new(Prefs::default());
    let mut states: BTreeMap<usize, (BotState, i64)> = BTreeMap::new();
    let mut made = Vec::new();
    let mut at = 0;
    for minute in 7 * 60..=20 * 60 {
        let now = base + minute * MIN;
        while at < events.len() && events[at].0 == minute {
            let (_, i, event) = events[at];
            let was = states.get(&i).map_or(BotState::Working, |s| s.0);
            states.insert(i, (state_after(event, was), now));
            scheduler.heard(AGENTS[i].0, heard(event), now);
            at += 1;
        }
        // The answer to the 2:10 PM question never comes; the L3 is left.
        scheduler.set_quiet(
            day.not_before_hour
                .filter(|h| minute < h * 60)
                .map(|h| base + h * HOUR),
        );
        scheduler.set_away(
            day.away
                .is_some_and(|(from, back)| (from..back).contains(&minute)),
            now,
        );
        if [9 * 60, 13 * 60, 18 * 60].contains(&minute) {
            scheduler.slot(now);
        }
        let Some(due) = scheduler.take(now, base) else {
            continue;
        };
        let window: Vec<(i64, usize, Event)> = events
            .iter()
            .filter(|(m, ..)| base + m * MIN > due.start_ms && base + m * MIN <= now)
            .copied()
            .collect();
        let seed = seed(&due, &states, &window, day, now)
            .since(super::writer::previous(storage, now).unwrap());
        let id = format!("d{}-{}", day.day, made.len());
        let written = write(
            storage,
            drafter,
            &seed,
            &TimeZone::UTC,
            &RedactionSecrets,
            &id,
            now,
        )
        .unwrap();
        if written == Written::Nothing {
            scheduler.nothing_new(now);
        }
        made.push(Made { seed, id, written });
    }
    made
}

fn seed(
    due: &Due,
    states: &BTreeMap<usize, (BotState, i64)>,
    window: &[(i64, usize, Event)],
    day: &Day,
    now: i64,
) -> Seed {
    let rows = rows(&due.agents, states, &day.scope);
    let lines: Vec<DigestLineInfo> = rows
        .iter()
        .map(|r| {
            let i = AGENTS.iter().position(|a| a.0 == r.id).unwrap();
            line(i, r, window, now)
        })
        .collect();
    let outcomes = lines
        .iter()
        .zip(&rows)
        .map(|(l, r)| {
            let i = AGENTS.iter().position(|a| a.0 == r.id).unwrap();
            let mut o = Outcome::of(l, Some(r));
            o.merged = window.iter().any(|e| e.1 == i && e.2 == Event::Merged);
            o.need_new = o.is_need()
                && window
                    .iter()
                    .any(|e| e.1 == i && matches!(e.2, Event::Failed | Event::Asks | Event::Out));
            o
        })
        .collect();
    Seed {
        due: due.clone(),
        rollup: DigestInfo {
            end_ms: now,
            lines,
            ..DigestInfo::default()
        },
        outcomes,
        before: Vec::new(),
        notes: Vec::new(),
        // The fleet's days keep no language: an English reader.
        reader: super::reader::Reader::default(),
        docs: std::collections::HashMap::new(),
        notes_next: 0,
        progress: std::collections::HashMap::new(),
        rows,
        scope: day.scope.clone(),
        more_on_failures: day.more_on_failures,
        sentences: 3,
        prefs_lines: day.prefs_lines.clone(),
        cared: day.cared.clone(),
        dislikes: day.dislikes.clone(),
        openers: Vec::new(),
        digest_subject: None,
        folders: AGENTS
            .iter()
            .map(|(id, _, _, folder)| ((*id).to_owned(), (*folder).to_owned()))
            .collect(),
    }
}

/// Every shown sentence cites only its own report's records (zero
/// invented facts is structural: each passed Bot's check and the
/// report's). The cites outside, by report.
#[must_use]
pub fn cites_outside(storage: &Storage, made: &[Made]) -> Vec<String> {
    let mut out = Vec::new();
    for m in made {
        let Some(kept) = storage.bot_reports().get(&m.id).unwrap() else {
            continue;
        };
        let cites: Vec<super::writer::ReportCite> =
            serde_json::from_str(&kept.cites).unwrap_or_default();
        for cite in cites {
            if !m.seed.rows.iter().any(|r| r.id == cite.id) {
                out.push(format!("{}: {}", m.id, cite.id));
            }
        }
    }
    out
}

/// The cited `(record, state)` set of a posted report.
fn cited_states(storage: &Storage, id: &str) -> Option<Vec<(String, String)>> {
    let row = storage.bot_reports().get(id).unwrap()?;
    let cites: Vec<super::writer::ReportCite> = serde_json::from_str(&row.cites).ok()?;
    let mut set: Vec<(String, String)> = cites
        .into_iter()
        .map(|c| (c.id, c.state.unwrap_or_default()))
        .collect();
    set.sort();
    set.dedup();
    Some(set)
}

/// The amended §9 rules over a day's posted reports (2026-12-03): no two
/// in a row cite the same news in the same states (0.5.9: a need restated
/// from before the window is a briefing's verdict, not news); a report
/// whose window finished something says so in at least one sentence about
/// it; nothing that did nothing in the window gets a sentence (a session
/// that only ended turns is a briefing's evidence since AJ-E3878). Added 2026-12-04: no session that needs the user is told without
/// its state ([`unnamed_need`]), and no clause runs through the day's
/// sentences ([`repeated`]). What breaks them, by report.
#[must_use]
pub fn gate(storage: &Storage, made: &[Made]) -> Vec<String> {
    use super::outcome::{Claim, claims};
    let mut out = Vec::new();
    let mut texts: Vec<String> = Vec::new();
    let mut last: Option<Vec<(String, String)>> = None;
    for m in made
        .iter()
        .filter(|m| matches!(m.written, Written::Posted(_)))
    {
        // Its news: a need restated from before its window is a
        // briefing's standing verdict (D-196), not something new.
        let news: Vec<String> = m.seed.news().iter().map(|o| o.id.clone()).collect();
        let mut set = cited_states(storage, &m.id).unwrap_or_default();
        set.retain(|(id, _)| news.contains(id));
        if last.as_ref() == Some(&set) {
            out.push(format!(
                "{}: cites what the report before did, in the same states",
                m.id
            ));
        }
        last = Some(set);
        let row = storage.bot_reports().get(&m.id).unwrap().unwrap();
        let sentences: Vec<super::writer::ReportSentence> =
            serde_json::from_str(&row.sentences).unwrap_or_default();
        let cites: Vec<super::writer::ReportCite> =
            serde_json::from_str(&row.cites).unwrap_or_default();
        let outcome = |n: &u32| {
            let cite = cites.get(usize::try_from(*n).ok()?)?;
            m.seed.outcomes.iter().find(|o| o.id == cite.id)
        };
        let finished = m
            .seed
            .news()
            .iter()
            .any(|o| o.holds(Claim::Finished) || o.holds(Claim::Closed));
        // A time of day's report tells every project it writes out
        // (D-196: a group a project, 1 to 3 sentences, which superseded
        // the outline's opening and runway lines): each written group with
        // news is cited by one of its sentences.
        if super::outline::full(&m.seed) {
            let cited: Vec<&str> = sentences
                .iter()
                .flat_map(|s| &s.cites)
                .filter_map(|n| cites.get(usize::try_from(*n).ok()?))
                .map(|c| c.id.as_str())
                .collect();
            let news = super::single::records(&m.seed);
            for group in m.seed.groups().iter().filter(|g| g.written) {
                let has_news = group
                    .records
                    .iter()
                    .any(|id| news.iter().any(|(o, _)| o.id == *id));
                if has_news && !group.records.iter().any(|id| cited.contains(&id.as_str())) {
                    out.push(format!(
                        "{}: a time of day's report leaves out {}",
                        m.id,
                        group.key.label()
                    ));
                }
            }
        }
        let said = sentences.iter().any(|s| {
            s.cites
                .iter()
                .filter_map(outcome)
                .any(|o| o.holds(Claim::Finished) || o.holds(Claim::Closed))
                && claims(&s.text)
                    .iter()
                    .any(|c| matches!(c, Claim::Finished | Claim::Closed | Claim::Passed))
        });
        if finished && !said {
            out.push(format!(
                "{}: something finished and no sentence says so",
                m.id
            ));
        }
        // AJ-E3878: a session that worked in the window (turns, or its
        // agent's note) is a briefing's evidence; one with nothing in the
        // window is never a sentence's.
        if sentences
            .iter()
            .flat_map(|s| s.cites.iter().filter_map(outcome))
            .any(|o| o.still_working() && !o.moved())
        {
            out.push(format!(
                "{}: a sentence about a session that only went on working",
                m.id
            ));
        }
        let working = m.seed.still_working();
        if working > 0 && !row.needs.contains("\"working\"") {
            out.push(format!(
                "{}: {working} still working and no rollup line",
                m.id
            ));
        }
        for s in &sentences {
            let states: Vec<&str> = s
                .cites
                .iter()
                .filter_map(|n| cites.get(usize::try_from(*n).ok()?)?.state.as_deref())
                .collect();
            if let Some(state) = unnamed_need(&s.text, &states) {
                out.push(format!(
                    "{}: a {state} session told as progress without its state: {}",
                    m.id, s.text
                ));
            }
        }
        texts.extend(sentences.into_iter().map(|s| s.text));
    }
    if let Some((opener, n)) = opener_overused(&texts) {
        out.push(format!(
            "the day: {n} of its {} sentences start \"{opener}\"",
            texts.len()
        ));
    }
    if let Some((clause, n)) = repeated(&texts) {
        out.push(format!(
            "the day: \"{clause}\" in {n} of its {} sentences",
            texts.len()
        ));
    }
    out
}

/// The most sentences of a day one clause may be in: 30% (2026-12-04).
pub const REPEAT_SHARE: (usize, usize) = (3, 10);

/// The words a clause is counted in (2026-12-04).
pub const CLAUSE_WORDS: usize = 8;

/// (a) Repetition: the day's [`most_repeated`] clause, when more than
/// [`REPEAT_SHARE`] of its posted sentences hold it: the day reads as one
/// template.
#[must_use]
pub fn repeated(texts: &[String]) -> Option<(String, usize)> {
    most_repeated(texts)
        .filter(|(_, n)| *n > 1 && n * REPEAT_SHARE.1 > texts.len() * REPEAT_SHARE.0)
}

/// The clause of [`CLAUSE_WORDS`] words, names and numbers taken out,
/// that the most of `texts` hold, and how many hold it.
#[must_use]
pub fn most_repeated(texts: &[String]) -> Option<(String, usize)> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for text in texts {
        let words = super::outcome::skeleton(text);
        let mut seen: Vec<String> = words.windows(CLAUSE_WORDS).map(|w| w.join(" ")).collect();
        seen.sort();
        seen.dedup();
        for clause in seen {
            *counts.entry(clause).or_default() += 1;
        }
    }
    counts.into_iter().max_by_key(|(_, n)| *n)
}

/// A day's posted sentences, in order.
#[must_use]
pub fn day_texts(storage: &Storage, made: &[Made]) -> Vec<String> {
    made.iter()
        .filter(|m| matches!(m.written, Written::Posted(_)))
        .filter_map(|m| storage.bot_reports().get(&m.id).unwrap())
        .flat_map(|row| {
            serde_json::from_str::<Vec<super::writer::ReportSentence>>(&row.sentences)
                .unwrap_or_default()
        })
        .map(|s| s.text)
        .collect()
}

/// The most sentences of a day one opener may start: 25% (2026-12-04).
pub const OPENER_SHARE: (usize, usize) = (1, 4);

/// Each opener of a day's sentences (its first two words, names and
/// numbers taken out) and how many start with it, the most first.
#[must_use]
pub fn openers(texts: &[String]) -> Vec<(String, usize)> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for text in texts {
        let opener = super::outcome::opener(text);
        *counts.entry(opener).or_default() += 1;
    }
    let mut out: Vec<(String, usize)> = counts.into_iter().collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    out
}

/// (a) Repetition, its openers: the opener more than [`OPENER_SHARE`] of
/// a day's sentences start with ("Over in", "In “…”,").
#[must_use]
pub fn opener_overused(texts: &[String]) -> Option<(String, usize)> {
    openers(texts)
        .into_iter()
        .next()
        .filter(|(_, n)| *n > 1 && n * OPENER_SHARE.1 > texts.len() * OPENER_SHARE.0)
}

/// (b) Progress honesty: the state of a cited session that needs the user
/// (failed, asks, limit, stuck) that a sentence leaves unnamed, as when a
/// failed session is counted as "moved forward" or told as "closed a
/// task" alone.
#[must_use]
pub fn unnamed_need<'s>(text: &str, states: &[&'s str]) -> Option<&'s str> {
    states
        .iter()
        .find(|state| !super::outcome::names_state(text, state))
        .copied()
}

#[cfg(test)]
#[path = "fleet_tests.rs"]
mod tests;

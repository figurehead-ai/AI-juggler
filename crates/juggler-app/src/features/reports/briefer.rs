//! The briefing drafter (docs/design/bot-briefings.md §7, steps 2 and 5):
//! a report as one briefing per project. Code groups and ranks the
//! window's news by project ([`super::groups`]); each group written out
//! (at most six) is briefed by the model on its own facts, through the
//! agent loop first (the north star: the loop is never switched off),
//! then one structured call ([`super::briefing`]) when the loop gives
//! nothing that holds, retried once with what missed; a group whose
//! briefing still doesn't hold gets code's own line for its most urgent
//! record, true by construction. Every sentence then passes the report's
//! check in the writer, each with its group's code line to fall back on
//! (D-172), so nothing unchecked is posted.

use std::cell::RefCell;
use std::time::Instant;

use super::briefing::{self, Brief, Project, RECORDS_MAX};
use super::check::Sentence;
use super::groups::Group;
use super::outcome::{Outcome, pick, quote};
use super::writer::{Draft, Drafted, Drafter, Seed};
use crate::features::ai::broker::Lane;
use crate::features::ai::engine::Stop;
use crate::features::ai::tools::Row;
use crate::features::bot::model::BotModel;
use crate::features::bot::written;

/// A project briefed through the agent loop: its draft, or none when the
/// loop gave nothing to check.
pub type Looper<'a> = dyn Fn(&Project<'_>) -> Option<Draft> + 'a;

/// What a project's docs say it is for (digests), for its facts.
pub type About<'a> = dyn Fn(&Group) -> Vec<String> + 'a;

/// How a group was written, for the log and the gate: `loop`, `model`
/// (the structured call) or `code`.
pub type Routes = Vec<(String, &'static str)>;

/// The drafter.
pub struct Briefer<'a> {
    model: &'a dyn BotModel,
    lane: Lane,
    zone: jiff::tz::TimeZone,
    looper: Option<&'a Looper<'a>>,
    about: Option<&'a About<'a>>,
    /// Each group's route, in order (never stored).
    pub routes: RefCell<Routes>,
    /// Each project's checked "left" sentence ([`Self::noted_left`]), kept
    /// for the report drafted again: the caller's, when its drafter
    /// outlives one draft (the runtime builds a briefer per draft).
    lefts: Lefts,
    kept: Option<&'a Lefts>,
}

/// Checked "left" sentences by project name and records.
pub type Lefts = std::sync::Mutex<std::collections::BTreeMap<String, Sentence>>;

impl<'a> Briefer<'a> {
    /// A drafter on `model`, its structured calls in `lane`.
    #[must_use]
    pub fn new(model: &'a dyn BotModel, lane: Lane) -> Self {
        Self {
            model,
            lane,
            zone: crate::features::schedule::zone::local(),
            looper: None,
            about: None,
            routes: RefCell::new(Vec::new()),
            lefts: Lefts::default(),
            kept: None,
        }
    }

    /// The same, its checked "left" sentences kept in `lefts`, which
    /// outlive it.
    #[must_use]
    pub fn keeping(mut self, lefts: &'a Lefts) -> Self {
        self.kept = Some(lefts);
        self
    }

    /// The checked "left" sentence of `project`, when one was kept.
    fn kept_left(&self, project: &Project<'_>) -> Option<Sentence> {
        let lefts = self.kept.unwrap_or(&self.lefts);
        lefts
            .lock()
            .ok()
            .and_then(|lefts| lefts.get(&left_key(project)).cloned())
    }

    /// The same, its code lines' time words in `zone`.
    #[must_use]
    pub fn in_zone(mut self, zone: jiff::tz::TimeZone) -> Self {
        self.zone = zone;
        self
    }

    /// The same, each project briefed through `looper` first.
    #[must_use]
    pub fn with_loop(mut self, looper: &'a Looper<'a>) -> Self {
        self.looper = Some(looper);
        self
    }

    /// The same, each project's facts with what its docs say.
    #[must_use]
    pub fn with_about(mut self, about: &'a About<'a>) -> Self {
        self.about = Some(about);
        self
    }

    /// What a project's agent said is left, from the model's structured
    /// briefing (its `left` field, written in the reader's language), as
    /// a sentence citing the records whose agent gave a note. 0.5.10 (the
    /// blind scorers, Rosa's German report): asked in the loop's question,
    /// the "left" was told or not by chance, and told in German it can't
    /// be checked by any English words; the shape's own field says it.
    fn noted_left(&self, project: &Project<'_>) -> Option<Sentence> {
        if !project.records.iter().any(|(o, _)| o.noted) {
            return None;
        }
        if let Some(left) = self.kept_left(project) {
            return Some(left);
        }
        let facts = super::facts::Facts::of_project(project);
        let mut note: Option<String> = None;
        for retry in 0..2 {
            let request = briefing::request(project, note.as_deref(), retry);
            let stop = Stop::at(Instant::now() + written::DEADLINE * 2);
            let generated = self
                .model
                .generate_in(&request, &stop, Some(self.lane))
                .ok()?;
            if !generated.draft.calls.is_empty() {
                note = Some("Call no tool: answer only in the shape asked for.".into());
                continue;
            }
            let Some(brief) = briefing::parse(&generated.draft) else {
                note = Some("Answer in the shape asked for, every field filled.".into());
                continue;
            };
            let left = briefing::sentences(&brief, project)
                .into_iter()
                .find(|s| s.text == brief.left && !s.text.is_empty())?;
            let figure = Brief {
                verdict: project.group.verdict,
                progress: left.text.clone(),
                left: String::new(),
                decisions: Vec::new(),
                records: Vec::new(),
            };
            let holds = briefing::figures_hold(&figure, project)
                && facts.says(&left.text, &left.rows, project.lang);
            if holds && let Ok(mut lefts) = self.kept.unwrap_or(&self.lefts).lock() {
                lefts.insert(left_key(project), left.clone());
            }
            return holds.then_some(left);
        }
        None
    }

    /// The loop's sentences with the note's "left" after the first, when
    /// they hold and don't already say it.
    fn with_noted_left(&self, said: &mut Vec<Sentence>, project: &Project<'_>) {
        if loop_holds(said, project)
            && let Some(left) = self.noted_left(project)
        {
            let before: Vec<&str> = said.iter().map(|s| s.text.as_str()).collect();
            if !crate::features::bot::repeats::all_said(&left.text, &before) {
                said.insert(1.min(said.len()), left);
            }
        }
    }

    /// A structured brief's sentences with the "left" an earlier draft of
    /// this report checked in place of its own (0.5.10, Rosa's German
    /// report: the first draft's loop told the note's "left" and passed;
    /// drafted again for two other sentences, the structured call told it
    /// in other words no fact of the note's holds, and it was dropped).
    fn sentences_of(&self, brief: &Brief, project: &Project<'_>) -> Vec<Sentence> {
        let mut sentences = briefing::sentences(brief, project);
        let Some(kept) = self.kept_left(project) else {
            return sentences;
        };
        match sentences
            .iter()
            .position(|s| !brief.left.is_empty() && s.text == brief.left)
        {
            Some(at) => sentences[at] = kept,
            None => sentences.insert(1.min(sentences.len()), kept),
        }
        sentences
    }

    /// One project's sentences, how they were written, and whether the
    /// loop read agents' own words; `Err` when the engine failed.
    fn brief(&self, project: &Project<'_>, told: Option<&str>) -> Result<Briefed, ()> {
        // The loop first, on every engine (a retry goes straight to the
        // structured call: the loop isn't tried twice).
        // 0.5.10 (AJ-E3878 step 6, Apple's model recorded): the loop's
        // answer is a plain reply, its sentences cited by the records they
        // name; one that names only the project was refused whole, and the
        // project fell to the structured call. Each sentence is now kept
        // or dropped on its own ([`loop_sentences`]), and code's line
        // tells what it left out.
        if told.is_none()
            && let Some(looper) = self.looper
            && let Some(draft) = looper(project)
        {
            let mut said = loop_sentences(draft.sentences, project);
            // A measured project's figure is told: code's line for it
            // leads when no kept sentence gives it (Apple's loop said
            // "12 measured tasks done", dropped as no measured figure).
            if loop_holds(&said, project)
                && let Some((done, total)) = project.measured()
                && !said
                    .iter()
                    .any(|s| super::check::stated_parts(&s.text).contains(&(done, total)))
                && let Some(line) = measured_line(project)
            {
                said.insert(0, line);
                said.truncate(1 + briefing::DECISIONS_MAX);
            }
            self.with_noted_left(&mut said, project);
            if loop_holds(&said, project) {
                let texts: Vec<&String> = said.iter().map(|s| &s.text).collect();
                let mut missing = briefing::unnamed_evidence(&texts, &[], project);
                // Its first sentence is the progress, the rest its decisions.
                let decisions = said.len().saturating_sub(1);
                let (sentences, untold) = briefing::told_once(said, decisions, &missing, project);
                missing.extend(untold);
                return Ok(Briefed {
                    sentences,
                    route: "loop",
                    agent_words: draft.has_agent_words,
                    missing,
                });
            }
        }
        let attempt = u32::from(told.is_some());
        let mut note = told.map(str::to_owned);
        // A brief that held to everything but its evidence: kept, with
        // code's own lines for what it left out (0.5.9, the report-day
        // gate: "12 of 14 tasks done" was lost with the brief that didn't
        // name the session that closed a task).
        let mut partial: Option<Brief> = None;
        for retry in 0..2 {
            let request = briefing::request(project, note.as_deref(), attempt * 2 + retry);
            let stop = Stop::at(Instant::now() + written::DEADLINE * 2);
            let generated = self
                .model
                .generate_in(&request, &stop, Some(self.lane))
                .map_err(|_| ())?;
            // An act, structurally (AJ-E3878): the call offered no tool, so
            // a generation that calls one is never kept, whatever it says.
            if !generated.draft.calls.is_empty() {
                note = Some("Call no tool: answer only in the shape asked for.".into());
                continue;
            }
            match briefing::parse(&generated.draft) {
                None => note = Some("Answer in the shape asked for, every field filled.".into()),
                Some(brief) => match briefing::holds(&brief, project) {
                    Ok(()) => {
                        let (sentences, missing) = briefing::told_once(
                            self.sentences_of(&brief, project),
                            brief.decisions.len(),
                            &[],
                            project,
                        );
                        return Ok(Briefed {
                            sentences,
                            route: "model",
                            agent_words: false,
                            missing,
                        });
                    }
                    Err(miss) => {
                        // Kept for its sentences when what it got wrong is
                        // only its evidence or an invented ask (dropped).
                        let trimmed = briefing::without_invented_asks(&brief, project);
                        // 0.5.10: one that tells no fact in a sentence is
                        // kept too: the report's check drops that sentence
                        // and code's line takes its place.
                        if matches!(
                            briefing::holds(&trimmed, project),
                            Ok(()) | Err(briefing::Miss::Evidence | briefing::Miss::NoFact)
                        ) {
                            partial = Some(trimmed);
                        }
                        note = Some(miss.told(project));
                    }
                },
            }
        }
        if let Some(brief) = partial {
            let mut missing =
                briefing::unnamed_evidence(&briefing::texts(&brief), &brief.records, project);
            let (sentences, untold) = briefing::told_once(
                self.sentences_of(&brief, project),
                brief.decisions.len(),
                &missing,
                project,
            );
            missing.extend(untold);
            return Ok(Briefed {
                sentences,
                route: "model",
                agent_words: false,
                missing,
            });
        }
        Ok(Briefed {
            sentences: Vec::new(),
            route: "code",
            agent_words: false,
            missing: Vec::new(),
        })
    }
}

/// A project's key for its kept "left": its name and its records.
fn left_key(project: &Project<'_>) -> String {
    let ids: Vec<&str> = project.records.iter().map(|(_, r)| r.id.as_str()).collect();
    format!("{}\u{1f}{}", project.name(), ids.join("\u{1f}"))
}

/// One project as it was briefed.
struct Briefed {
    sentences: Vec<Sentence>,
    route: &'static str,
    agent_words: bool,
    /// Records (places in the project's) the brief left out, each given
    /// code's own line after its sentences.
    missing: Vec<usize>,
}

/// The loop's sentences, as kept (0.5.10): each with its handles taken
/// out and the project's names in their curly quotation marks; a sentence
/// that cites nothing cites the records it names as written, or, naming
/// only the project, all of its records (the run was given only this
/// project's); dropped when it cites another project's record, gives a
/// figure that isn't the measured one, or tells no fact
/// ([`super::facts`]); at most a group's 1 to 3.
fn loop_sentences(said: Vec<Sentence>, project: &Project<'_>) -> Vec<Sentence> {
    let facts = super::facts::Facts::of_project(project);
    let ours = |row: &Row| project.records.iter().any(|(_, r)| r.id == row.id);
    let mut kept: Vec<Sentence> = Vec::new();
    for sentence in said {
        let text = curly_names(
            &crate::features::bot::agent::given::without_handles(&sentence.text),
            project,
        );
        let rows = if sentence.rows.is_empty() {
            let named: Vec<Row> = project
                .records
                .iter()
                .filter(|(o, r)| {
                    [r.title.as_str(), o.name.as_str()]
                        .iter()
                        .any(|n| n.trim().chars().count() >= 3 && text.contains(n))
                })
                .map(|(_, r)| r.clone())
                .collect();
            // One that names only the project, or nothing (Rosa's day:
            // "The agent notes … the checkout page's images left"), is
            // about the project: the run was given only its records.
            if named.is_empty() {
                project.records.iter().map(|(_, r)| r.clone()).collect()
            } else {
                named
            }
        } else {
            sentence.rows
        };
        let figure = Brief {
            verdict: project.group.verdict,
            progress: text.clone(),
            left: String::new(),
            decisions: Vec::new(),
            records: Vec::new(),
        };
        if rows.is_empty()
            || !rows.iter().all(ours)
            || !briefing::figures_hold(&figure, project)
            || !facts.says(&text, &rows, project.lang)
            || kept.iter().any(|k| k.text == text)
        {
            continue;
        }
        kept.push(Sentence { text, rows });
    }
    kept.truncate(1 + briefing::DECISIONS_MAX);
    kept
}

/// `text` with each of the project's names (its own, its sessions') that
/// stands in straight quotation marks put in the curly ones a briefing
/// names them in ("tidewater-admin" becomes “tidewater-admin”).
fn curly_names(text: &str, project: &Project<'_>) -> String {
    let mut out = text.to_owned();
    let names = std::iter::once(project.name()).chain(
        project
            .records
            .iter()
            .flat_map(|(o, r)| [o.name.clone(), r.title.clone()]),
    );
    for name in names.filter(|n| !n.trim().is_empty()) {
        for straight in [format!("\"{name}\""), format!("'{name}'")] {
            out = out.replace(&straight, &quote(&name));
        }
    }
    out
}

/// The loop's kept sentences brief the project: at least one, each
/// citing its records only (by [`loop_sentences`]).
fn loop_holds(said: &[Sentence], project: &Project<'_>) -> bool {
    let ours = |row: &Row| project.records.iter().any(|(_, r)| r.id == row.id);
    // Its progress, the note's "left" and its decisions: the structured
    // brief's own shape (`briefing::sentences`).
    !said.is_empty()
        && said.len() <= 2 + briefing::DECISIONS_MAX
        && said
            .iter()
            .all(|s| !s.rows.is_empty() && s.rows.iter().all(ours))
}

/// Code's lines for the group (§2: 1 to 3): its first records in the
/// report's rank, the most urgent need always among them (it takes the
/// last place when it ranks past), each true of its record by
/// construction.
/// One line for finished sessions a brief left out, cited by each
/// ("4 more sessions finished.").
fn more_finished(places: &[usize], project: &Project<'_>) -> Sentence {
    let rows: Vec<Row> = places
        .iter()
        .filter_map(|at| project.records.get(*at).map(|(_, row)| row.clone()))
        .collect();
    let n = rows.len();
    let text = if project.lang == crate::features::bot::dto::BotLang::De {
        format!("{n} weitere Sitzungen sind fertig.")
    } else {
        format!("{n} more sessions finished.")
    };
    Sentence { text, rows }
}

fn code_lines(project: &Project<'_>, used: &mut Vec<String>, minute: i64) -> Vec<Sentence> {
    let measured = measured_line(project);
    let cap = 1 + briefing::DECISIONS_MAX - usize::from(measured.is_some());
    let mut chosen: Vec<&(Outcome, Row)> = project.records.iter().take(cap).collect();
    if let Some(urgent) = project
        .records
        .iter()
        .filter(|(o, _)| super::single::urgency(o).is_some())
        .min_by_key(|(o, _)| super::single::urgency(o))
        && !chosen.iter().any(|(o, _)| o.id == urgent.0.id)
        && let Some(last) = chosen.last_mut()
    {
        *last = urgent;
    }
    let lines: Vec<Sentence> = measured
        .into_iter()
        .chain(chosen.into_iter().filter_map(|(outcome, row)| {
            Some(Sentence {
                text: line_for(outcome, project, used, minute)?,
                rows: vec![row.clone()],
            })
        }))
        .collect();
    if !lines.is_empty() {
        return lines;
    }
    // AJ-E3878: a project that only worked in the window gets one line
    // for its first session that did.
    let worked: Vec<Sentence> = project
        .records
        .iter()
        .find_map(|(outcome, row)| {
            Some(Sentence {
                text: if project.lang == crate::features::bot::dto::BotLang::De {
                    worked_de(outcome)?
                } else {
                    worked(outcome, used)?
                },
                rows: vec![row.clone()],
            })
        })
        .into_iter()
        .collect();
    if !worked.is_empty() {
        return worked;
    }
    // 0.5.10 (the maintainer's 7:00 report): with no measured progress and
    // nothing its records did to tell, what its agent's note or its docs
    // say; with neither, no line: the group shows its verdict and link.
    said_line(project).into_iter().collect()
}

/// 0.5.10: code's line for a project whose records tell nothing: the first
/// sentence of its agent's note, as theirs, else of what its docs say it
/// is for, citing its records. The words are the agent's or the docs',
/// data: the report's check reads them as any sentence (an order or a
/// claim in them drops the line).
fn said_line(project: &Project<'_>) -> Option<Sentence> {
    let de = project.lang == crate::features::bot::dto::BotLang::De;
    let name = if de {
        super::outcome::quote_de(&project.name())
    } else {
        quote(&project.name())
    };
    let (lead, words) = if let Some(note) = project.notes.first() {
        (
            if de {
                format!("Laut dem Agenten von {name}: ")
            } else {
                format!("For {name}, its agent says: ")
            },
            note.as_str(),
        )
    } else {
        (
            if de {
                format!("{name} laut seinen Dokumenten: ")
            } else {
                format!("{name}, from its docs: ")
            },
            project.about.first()?.as_str(),
        )
    };
    let first = first_sentence(words)?;
    Some(Sentence {
        text: format!("{lead}{first}"),
        rows: project.records.iter().map(|(_, row)| row.clone()).collect(),
    })
}

/// The first sentence of `text` that isn't a heading, at most 200
/// characters, ending in its stop; none when there is none.
fn first_sentence(text: &str) -> Option<String> {
    const MAX: usize = 200;
    let line = text
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with('#') && l.chars().any(char::is_alphabetic))?;
    let end = line
        .char_indices()
        .find(|(at, c)| {
            matches!(c, '.' | '!' | '?')
                && line[at + c.len_utf8()..]
                    .chars()
                    .next()
                    .is_none_or(char::is_whitespace)
        })
        .map_or(line.len(), |(at, c)| at + c.len_utf8());
    let sentence = line[..end].trim();
    if sentence.chars().count() > MAX || sentence.chars().count() < 12 {
        return None;
    }
    let mut out = sentence.to_owned();
    if !out.ends_with(['.', '!', '?']) {
        out.push('.');
    }
    Some(out)
}

/// 0.5.9 (the report-day gate: "12 of 14" was lost with a dropped
/// sentence): a measured project's code line for its measured figure,
/// true by construction, citing its records that don't wait on the user
/// (one that waits is told in its own state); none when unmeasured or
/// every record waits.
fn measured_line(project: &Project<'_>) -> Option<Sentence> {
    let (done, total) = project.measured()?;
    let rows: Vec<Row> = project
        .records
        .iter()
        .filter(|(o, _)| !o.is_need())
        .map(|(_, row)| row.clone())
        .collect();
    if rows.is_empty() {
        return None;
    }
    let percent = super::groups::percent_of((done, total));
    let name = project.name();
    let text = if project.lang == crate::features::bot::dto::BotLang::De {
        format!(
            "{} hat {done} von {total} Aufgaben erledigt ({percent} %).",
            super::outcome::quote_de(&name)
        )
    } else {
        format!(
            "{} has {done} of its {total} tasks done ({percent}%).",
            super::outcome::quote(&name)
        )
    };
    Some(Sentence { text, rows })
}

/// Code's line for `outcome` in the project's reader's language: the
/// day's least used English form, or (0.5.9) its German line.
fn line_for(
    outcome: &Outcome,
    project: &Project<'_>,
    used: &mut Vec<String>,
    minute: i64,
) -> Option<String> {
    if project.lang == crate::features::bot::dto::BotLang::De {
        return outcome.line_de();
    }
    pick(outcome, used, minute).map(|(text, _)| text)
}

/// 0.5.9: [`worked`]'s line for a German reader ("„lazy-images“ in
/// „fernleaf-shop“ hat 3 Runden beendet.").
fn worked_de(outcome: &Outcome) -> Option<String> {
    use super::outcome::quote_de;
    let turns = outcome.turns?;
    let noun = if turns == 1 { "Runde" } else { "Runden" };
    let name = quote_de(&outcome.name);
    Some(match outcome.project.as_deref() {
        Some(p) => format!("{name} in {} hat {turns} {noun} beendet.", quote_de(p)),
        None => format!("{name} hat {turns} {noun} beendet."),
    })
}

/// AJ-E3878: code's line for a record that only worked in the window,
/// true by construction ("“lazy-images” in “fernleaf-shop” ended 3
/// turns."), led by the form the day has used least (`used`, its opener
/// added).
fn worked(outcome: &Outcome, used: &mut Vec<String>) -> Option<String> {
    use super::outcome::{opener, quote};
    let turns = outcome.turns?;
    let noun = if turns == 1 { "turn" } else { "turns" };
    let name = quote(&outcome.name);
    let forms: Vec<String> = match outcome.project.as_deref().map(quote) {
        Some(p) => vec![
            format!("{name} in {p} ended {turns} {noun}."),
            format!("In {p}, {name} ended {turns} {noun}."),
            format!("On {p}, {name} ended {turns} {noun}."),
            format!("{name} ended {turns} {noun} in {p}."),
        ],
        None => vec![format!("{name} ended {turns} {noun}.")],
    };
    let text = forms
        .into_iter()
        .min_by_key(|f| used.iter().filter(|u| **u == opener(f)).count())?;
    used.push(opener(&text));
    Some(text)
}

/// The group's records: its news in the report's order, then its
/// sessions that wait on the user from before the window (code's verdict
/// counts them, so its facts carry them), then (AJ-E3878) its sessions
/// that only worked in the window or whose agent answered its progress
/// note (a project moving through turns and a note is briefed from
/// them), at most [`RECORDS_MAX`].
fn records_of(group: &Group, news: &[(Outcome, Row)], seed: &Seed) -> Vec<(Outcome, Row)> {
    let of = |keep: &dyn Fn(&Outcome) -> bool| -> Vec<(Outcome, Row)> {
        group
            .records
            .iter()
            .filter(|id| !news.iter().any(|(o, _)| o.id == **id))
            .filter_map(|id| {
                let outcome = seed.outcomes.iter().find(|o| o.id == *id)?;
                let outcome = Outcome {
                    noted: outcome.noted || seed.noted(id),
                    ..outcome.clone()
                };
                let row = seed.rows.iter().find(|r| r.id == *id)?;
                keep(&outcome).then(|| (outcome, row.clone()))
            })
            .collect()
    };
    let waiting = of(&|o| o.is_need());
    let moved = of(&|o| !o.is_need() && o.moved());
    news.iter()
        .filter(|(o, _)| group.records.contains(&o.id))
        .cloned()
        .chain(waiting)
        .chain(moved)
        .take(RECORDS_MAX)
        .collect()
}

impl Drafter for Briefer<'_> {
    fn draft(&self, seed: &Seed, told: Option<&str>) -> Drafted {
        // No early return on no news (NA1, 12:29): the writer writes a
        // window whose agent answered its note (D-196), and its groups
        // brief what only moved or was noted (`records_of`); returning
        // here posted nothing and refused the report.
        let news = super::single::records(seed);
        let minute = seed.due.end_ms / 60_000;
        let mut used = seed.openers.clone();
        let mut sentences = Vec::new();
        let mut fallbacks = Vec::new();
        let mut routes = Vec::new();
        let mut agent_words = false;
        // NA1 (12:11): what the briefing read, each record once: the
        // window's news, each group's records and the sessions whose note
        // it read. A window briefed from a note alone said "checked 0
        // records" beside its citation.
        let mut read: std::collections::BTreeSet<String> =
            news.iter().map(|(outcome, _)| outcome.id.clone()).collect();
        for group in seed.groups().iter().filter(|g| g.written) {
            let records = records_of(group, &news, seed);
            if records.is_empty() {
                continue;
            }
            read.extend(records.iter().map(|(outcome, _)| outcome.id.clone()));
            read.extend(
                seed.notes
                    .iter()
                    .filter(|n| n.answer.is_some() && group.records.contains(&n.line.session_id))
                    .map(|n| n.line.session_id.clone()),
            );
            let mut today = seed.openers.clone();
            today.extend(
                sentences
                    .iter()
                    .map(|s: &Sentence| super::outcome::opener(&s.text)),
            );
            let project = Project {
                group,
                records,
                about: self.about.map(|about| about(group)).unwrap_or_default(),
                avoid: briefing::most_used(&today),
                notes: seed.notes_of(group),
                lang: seed.reader.lang,
            };
            let code = code_lines(&project, &mut used, minute);
            let Ok(briefed) = self.brief(&project, told) else {
                return Drafted::Failed("engine");
            };
            agent_words |= briefed.agent_words || !project.notes.is_empty();
            let (mut said, route) = (briefed.sentences, briefed.route);
            // Code's own line for each record the brief left out, true by
            // construction; finished sessions past the first are one
            // counted line (a persona world: five "… finished." in a row).
            let (finished, rest): (Vec<usize>, Vec<usize>) =
                briefed.missing.into_iter().partition(|at| {
                    project.records.get(*at).is_some_and(|(o, _)| {
                        !o.is_need() && o.holds(super::outcome::Claim::Finished)
                    })
                });
            let folded = finished.len() > 2;
            let first = if folded {
                &finished[..1]
            } else {
                &finished[..]
            };
            for at in rest.iter().chain(first) {
                if let Some((outcome, row)) = project.records.get(*at)
                    && let Some(text) = line_for(outcome, &project, &mut used, minute)
                {
                    said.push(Sentence {
                        text,
                        rows: vec![row.clone()],
                    });
                }
            }
            if folded {
                said.push(more_finished(&finished[1..], &project));
            }
            let (said, route) = if said.is_empty() {
                (code.clone(), "code")
            } else {
                (said, route)
            };
            routes.push((project.name(), route));
            // Each sentence falls back to code's line in its place, or to
            // itself past code's lines (one that fails is then dropped).
            for (at, sentence) in said.into_iter().enumerate() {
                fallbacks.push(code.get(at).cloned().unwrap_or_else(|| sentence.clone()));
                sentences.push(sentence);
            }
        }
        let by_model = routes.iter().any(|(_, route)| *route != "code");
        *self.routes.borrow_mut() = routes;
        read.extend(
            sentences
                .iter()
                .flat_map(|s| s.rows.iter().map(|row| row.id.clone())),
        );
        Drafted::Draft(Draft {
            records_checked: u32::try_from(read.len()).unwrap_or(u32::MAX),
            // The model by its id when it wrote any group; code's lines
            // alone are posted with no model named (D-182).
            model: by_model
                .then(|| {
                    let status = self.model.status();
                    status.model_id.or(status.model_name)
                })
                .flatten(),
            has_agent_words: agent_words,
            job_id: None,
            sentences,
            unchecked: 0,
            fallbacks,
        })
    }
}

#[cfg(test)]
#[path = "briefer_tests.rs"]
mod tests;

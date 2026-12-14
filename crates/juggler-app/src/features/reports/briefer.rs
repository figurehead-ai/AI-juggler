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
use super::outcome::{Outcome, pick};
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
}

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
        }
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

    /// One project's sentences, how they were written, and whether the
    /// loop read agents' own words; `Err` when the engine failed.
    fn brief(&self, project: &Project<'_>, told: Option<&str>) -> Result<Briefed, ()> {
        // The loop first, on every engine (a retry goes straight to the
        // structured call: the loop isn't tried twice).
        if told.is_none()
            && let Some(looper) = self.looper
            && let Some(draft) = looper(project).filter(|d| loop_holds(&d.sentences, project))
        {
            // Its first sentence is the progress, the rest its decisions.
            let decisions = draft.sentences.len().saturating_sub(1);
            let (sentences, missing) =
                briefing::told_once(draft.sentences, decisions, &[], project);
            return Ok(Briefed {
                sentences,
                route: "loop",
                agent_words: draft.has_agent_words,
                missing,
            });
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
                            briefing::sentences(&brief, project),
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
                        if matches!(
                            briefing::holds(&trimmed, project),
                            Ok(()) | Err(briefing::Miss::Evidence)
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
                briefing::sentences(&brief, project),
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

/// One project as it was briefed.
struct Briefed {
    sentences: Vec<Sentence>,
    route: &'static str,
    agent_words: bool,
    /// Records (places in the project's) the brief left out, each given
    /// code's own line after its sentences.
    missing: Vec<usize>,
}

/// The loop's sentences hold to the project: each cites only its
/// records, every figure is its measured one, and each session that
/// finished, closed or waits is named.
fn loop_holds(said: &[Sentence], project: &Project<'_>) -> bool {
    let Some((first, rest)) = said.split_first() else {
        return false;
    };
    let ours = |row: &Row| project.records.iter().any(|(_, r)| r.id == row.id);
    let brief = Brief {
        verdict: project.group.verdict,
        progress: first.text.clone(),
        left: String::new(),
        decisions: rest.iter().map(|s| s.text.clone()).collect(),
        records: Vec::new(),
    };
    said.len() <= 1 + briefing::DECISIONS_MAX
        && said
            .iter()
            .all(|s| !s.rows.is_empty() && s.rows.iter().all(ours))
        && briefing::figures_hold(&brief, project)
        && briefing::names_its_evidence(&said.iter().map(|s| &s.text).collect::<Vec<_>>(), project)
}

/// Code's lines for the group (§2: 1 to 3): its first records in the
/// report's rank, the most urgent need always among them (it takes the
/// last place when it ranks past), each true of its record by
/// construction.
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
    project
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
        .collect()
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
            // construction.
            for at in briefed.missing {
                if let Some((outcome, row)) = project.records.get(at)
                    && let Some(text) = line_for(outcome, &project, &mut used, minute)
                {
                    said.push(Sentence {
                        text,
                        rows: vec![row.clone()],
                    });
                }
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

//! The report writer (ADR-0042 §4 and §5): one report per window, its
//! needs lines code-written from the rollup, its summary Bot's words from
//! a [`Drafter`] (the agent loop in the app, a fake in tests), every
//! sentence checked ([`super::check`]) before anything is shown.
//!
//! **An unchecked report is never posted** (§5.3): a draft that fails is
//! retried once with the reasons in plain words; sentences that still
//! fail are dropped, never rewritten; when no sentence passes, more than
//! half were dropped, the emphasis asked for isn't held, or the engine
//! fails, the report is refused. A refused report keeps none of its words:
//! the Bot reports filter shows the quiet gap line in its place, written
//! by code ("No report for 1:00 PM · what happened is under All"), and the
//! window carries forward. The refusal is logged with codes and counts.

use jiff::tz::TimeZone;
use juggler_core::error::CoreError;
use juggler_core::storage::Storage;
use juggler_core::storage::memory::reports::{NewReport, PostedReport};
use juggler_core::storage::memory::{Actor, NewEvent, SecretScan, Stream};
use serde::Serialize;

use super::check::{self, Rules, Scope, Sentence, Verdict};
use crate::features::ai::tools::Row;
use crate::features::bot::dto::BotRowKind;
use crate::features::digest::rollup::DigestInfo;
use crate::features::digest::scheduler::Due;

/// The writer's prompt version (`bot_reports.prompt_version`).
pub const PROMPT_VERSION: i64 = 1;

/// What a report is written from.
#[derive(Clone, Debug)]
pub struct Seed {
    /// The window and what fired it.
    pub due: Due,
    /// The window's facts, as the rollup holds them (its needs lines and
    /// the evidence).
    pub rollup: DigestInfo,
    /// The window's records, as rows a sentence may cite.
    pub rows: Vec<Row>,
    /// The stated scope.
    pub scope: Scope,
    /// "More on failures" is stated.
    pub more_on_failures: bool,
    /// The summary's sentence cap (the `length` preference: 1, 3 or 5).
    pub sentences: usize,
    /// The stated preferences and the top observed ones, code-rendered
    /// into the run's instructions (§4.2), at most a few short lines.
    pub prefs_lines: Vec<String>,
    /// The projects the user cares about (an observed "cares about" of
    /// medium confidence or more, §7.3): their records lead.
    pub cared: Vec<String>,
    /// The window's digest record (its evidence), by subject key.
    pub digest_subject: Option<String>,
    /// Each session's Account folder, for the cites (the App facet).
    pub folders: std::collections::HashMap<String, String>,
}

impl Seed {
    /// The goal in the app's own words (§4.1), never the user's or an
    /// agent's.
    #[must_use]
    pub fn goal(&self, zone: &TimeZone) -> String {
        let at = |ms: i64| {
            crate::features::schedule::trigger::local(ms, zone)
                .map(|dt| format!("{:02}:{:02}", dt.hour(), dt.minute()))
                .unwrap_or_default()
        };
        let mut goal = format!(
            "Report on {} to {}; trigger: {}. Write at most {} sentences, each citing the records it rests on.",
            at(self.due.start_ms),
            at(self.due.end_ms),
            self.due.trigger.word(),
            self.sentences.clamp(1, 5)
        );
        for line in self.prefs_lines.iter().take(6) {
            goal.push_str(" The user: ");
            goal.push_str(line);
            goal.push('.');
        }
        goal
    }

    /// The window holds a failure the needs lines don't carry: with more
    /// on failures stated, the first sentence must.
    fn failure_first(&self) -> bool {
        self.more_on_failures
            && self.needs().is_empty()
            && self.rows.iter().any(|row| {
                matches!(
                    row.state,
                    Some(
                        crate::features::bot::dto::BotState::Failed
                            | crate::features::bot::dto::BotState::Stuck
                    )
                )
            })
    }

    /// The code-written needs lines (§1, ADR-0036 §1.5 rule 1): an L2 or
    /// L3 line of the rollup gets no model words.
    #[must_use]
    pub fn needs(&self) -> Vec<NeedLine> {
        self.rollup
            .lines
            .iter()
            .filter(|line| line.level >= 2)
            .filter(|line| {
                self.rows
                    .iter()
                    .find(|row| row.id == line.session_id)
                    .is_none_or(|row| self.scope.holds(row))
            })
            .map(|line| NeedLine {
                key: line.state.clone(),
                session_id: line.session_id.clone(),
                name: line.name.clone(),
                at_ms: line.at_ms,
            })
            .collect()
    }
}

/// One code-written needs line: a template key and its record.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, serde::Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct NeedLine {
    /// The template: `asks`, `failed`, `limit`, `stuck`.
    pub key: String,
    /// The session it is about (its link).
    pub session_id: String,
    /// Its name, as its row names it (agent-written: shown as a name).
    pub name: String,
    /// When.
    #[ts(type = "number")]
    pub at_ms: i64,
}

/// A record a sentence cites, kept with the report.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, serde::Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct ReportCite {
    /// `session`, `task`, `account`, `pool`.
    pub kind: String,
    /// Its id (the link).
    pub id: String,
    /// Its name then.
    pub name: String,
    /// Its project's id (a report shows under that project's facet).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub project: Option<String>,
    /// Its Account folder (`accounts.id`: a report shows under that App's
    /// facet).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub folder: Option<String>,
}

/// A checked sentence as kept: its words and its cites (indexes into the
/// report's cites).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, serde::Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct ReportSentence {
    /// Bot's words.
    pub text: String,
    /// The records it rests on, as indexes into the cites.
    pub cites: Vec<u32>,
}

/// A draft from the drafter.
#[derive(Clone, Debug, Default)]
pub struct Draft {
    /// The sentences, each passed Bot's answer check, with their rows.
    pub sentences: Vec<Sentence>,
    /// Distinct records read.
    pub records_checked: u32,
    /// The model's id.
    pub model: Option<String>,
    /// It read agents' words.
    pub has_agent_words: bool,
    /// The run that wrote it.
    pub job_id: Option<String>,
    /// Sentences Bot's answer check already dropped (they count against
    /// the report as the report's own drops do, §5.3).
    pub unchecked: usize,
}

/// What a drafter gave.
#[derive(Clone, Debug)]
pub enum Drafted {
    /// A draft.
    Draft(Draft),
    /// No draft: `engine` or `budget`.
    Failed(&'static str),
}

/// Writes the summary's sentences.
pub trait Drafter {
    /// A draft for `seed`; `told` holds the reasons the last draft failed
    /// (its one retry).
    fn draft(&self, seed: &Seed, told: Option<&str>) -> Drafted;
}

/// How a report ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Written {
    /// Posted, checked.
    Posted(String),
    /// Refused (the gap line): its id and code.
    Refused(String, &'static str),
}

fn kind_word(kind: BotRowKind) -> &'static str {
    match kind {
        BotRowKind::Session => "session",
        BotRowKind::Task => "task",
        BotRowKind::Account => "account",
        BotRowKind::Pool => "pool",
        BotRowKind::Memory => "memory",
        BotRowKind::FeedItem => "feed_item",
    }
}

/// The kept sentences and their cites, in first-cited order.
fn kept(
    sentences: &[Sentence],
    folders: &std::collections::HashMap<String, String>,
) -> (Vec<ReportSentence>, Vec<ReportCite>) {
    let mut cites: Vec<ReportCite> = Vec::new();
    let out = sentences
        .iter()
        .map(|sentence| ReportSentence {
            text: sentence.text.clone(),
            cites: sentence
                .rows
                .iter()
                .map(|row| {
                    let kind = kind_word(row.kind);
                    let at = cites
                        .iter()
                        .position(|c| c.kind == kind && c.id == row.id)
                        .unwrap_or_else(|| {
                            cites.push(ReportCite {
                                kind: kind.to_owned(),
                                id: row.id.clone(),
                                name: row.title.clone(),
                                project: row.project_id.clone(),
                                folder: folders.get(&row.id).cloned(),
                            });
                            cites.len() - 1
                        });
                    u32::try_from(at).unwrap_or(u32::MAX)
                })
                .collect(),
        })
        .collect();
    (out, cites)
}

/// The store a report is kept in, reached one short step at a time: the
/// app's storage lock is never held while the run drafts (its tools read
/// the store too).
pub trait Store {
    /// Runs `step` on the store.
    ///
    /// # Errors
    ///
    /// The step's own; the store can't be reached.
    fn with(
        &self,
        step: &mut dyn FnMut(&Storage) -> Result<(), CoreError>,
    ) -> Result<(), CoreError>;
}

impl Store for Storage {
    fn with(
        &self,
        step: &mut dyn FnMut(&Storage) -> Result<(), CoreError>,
    ) -> Result<(), CoreError> {
        step(self)
    }
}

/// Writes one report for `seed` as `id`: drafted, checked, retried once,
/// then posted or refused. Never posts what didn't pass.
///
/// # Errors
///
/// Storage.
#[allow(
    clippy::too_many_arguments,
    reason = "the report's parts, each named at the call"
)]
pub fn write(
    store: &dyn Store,
    drafter: &dyn Drafter,
    seed: &Seed,
    zone: &TimeZone,
    secrets: &dyn SecretScan,
    id: &str,
    now_ms: i64,
) -> Result<Written, CoreError> {
    let trigger_ids = serde_json::to_string(&seed.due.important).unwrap_or_else(|_| "[]".into());
    store.with(&mut |storage| {
        let topic = storage
            .chat()
            .reports_topic(now_ms)
            .map_err(|error| CoreError::Io(error.to_string()))?;
        storage.bot_reports().insert_writing(&NewReport {
            id,
            conversation_id: &topic,
            job_id: None,
            trigger: seed.due.trigger.word(),
            trigger_ids: &trigger_ids,
            window_start_ms: seed.due.start_ms,
            window_end_ms: seed.due.end_ms,
            prompt_version: PROMPT_VERSION,
            now_ms,
        })
    })?;
    let rules = Rules {
        window: (seed.due.start_ms, seed.due.end_ms),
        zone,
        scope: &seed.scope,
        failure_first: seed.failure_first(),
        secrets,
    };
    let mut tries = 0_u32;
    let mut told: Option<String> = None;
    let mut last: Option<(Draft, Verdict)> = None;
    for _ in 0..2 {
        tries += 1;
        let draft = match drafter.draft(seed, told.as_deref()) {
            Drafted::Draft(draft) => draft,
            Drafted::Failed(code) => {
                return refuse(store, id, code, tries, &[], now_ms);
            }
        };
        let mut verdict = check::check(&draft.sentences, &rules);
        // §5.3: more than half dropped, by either check, posts nothing.
        let total = draft.sentences.len() + draft.unchecked;
        if (verdict.dropped.len() + draft.unchecked) * 2 > total {
            verdict.posted = false;
        }
        let posted = verdict.posted;
        told = Some(verdict.told());
        last = Some((draft, verdict));
        if posted {
            break;
        }
    }
    let dropped: Vec<&'static str> = last.as_ref().map_or_else(Vec::new, |(_, verdict)| {
        let mut codes: Vec<&'static str> =
            verdict.dropped.iter().map(|(_, why)| why.code()).collect();
        if verdict.kept.is_empty() && verdict.dropped.is_empty() {
            codes.push("no_sentence");
        }
        if verdict.emphasis_missed {
            codes.push("emphasis");
        }
        codes
    });
    let Some((draft, verdict)) = last.filter(|(_, verdict)| verdict.posted) else {
        return refuse(store, id, "check", tries, &dropped, now_ms);
    };
    let (sentences, cites) = kept(&verdict.kept, &seed.folders);
    let needs = seed.needs();
    let mut posted = false;
    store.with(&mut |storage| {
        if let Some(job) = &draft.job_id {
            storage.bot_reports().set_job(id, job)?;
        }
        posted = storage.bot_reports().post(
            id,
            &PostedReport {
                needs: &json(&needs),
                sentences: &json(&sentences),
                cites: &json(&cites),
                digest_subject: seed.digest_subject.as_deref(),
                records_checked: i64::from(draft.records_checked),
                engine: draft.model.as_deref(),
                prefs_rev: None,
                has_agent_words: draft.has_agent_words,
                now_ms,
            },
        )?;
        log(
            storage,
            "posted",
            serde_json::json!({
                "drafts": tries,
                "kept": verdict.kept.len(),
                "dropped": verdict.dropped.len(),
                "drop_codes": verdict.dropped.iter().map(|(_, why)| why.code()).collect::<Vec<_>>(),
            }),
            now_ms,
        );
        Ok(())
    })?;
    Ok(if posted {
        Written::Posted(id.to_owned())
    } else {
        Written::Refused(id.to_owned(), "interrupted")
    })
}

fn refuse(
    store: &dyn Store,
    id: &str,
    code: &'static str,
    tries: u32,
    dropped: &[&'static str],
    now_ms: i64,
) -> Result<Written, CoreError> {
    store.with(&mut |storage| {
        storage.bot_reports().refuse(id, code, now_ms)?;
        log(
            storage,
            "refused",
            serde_json::json!({ "code": code, "drafts": tries, "drop_codes": dropped }),
            now_ms,
        );
        Ok(())
    })?;
    Ok(Written::Refused(id.to_owned(), code))
}

/// `report.posted` or `report.refused` on the AI log, codes and counts
/// only (§5.3).
fn log(storage: &Storage, verb: &'static str, payload: serde_json::Value, now_ms: i64) {
    let mut event = NewEvent::new(now_ms, Stream::Digest, verb, Actor::App);
    event.subject = Some(("report", "bot_report".to_owned()));
    event.payload = payload;
    if let Err(error) = storage.ai_log().append(&event, None) {
        tracing::debug!(%error, "reports: the log event wasn't kept");
    }
}

/// A kept part as its JSON column.
fn json<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "[]".to_owned())
}

#[cfg(test)]
#[path = "writer_tests.rs"]
mod tests;

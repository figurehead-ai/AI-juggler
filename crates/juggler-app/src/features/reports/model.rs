//! A report's parts (ADR-0042 §1, §4): what it is written from (its
//! [`Seed`]: the window, its outcomes, the preferences code applies),
//! what a drafter gives back, and what is kept with a posted report (its
//! code-written lines, its checked sentences and their cites).

use jiff::tz::TimeZone;
use juggler_core::error::CoreError;
use juggler_core::storage::Storage;
use serde::Serialize;

use super::check::{Scope, Sentence};
use super::outcome::Outcome;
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
    /// The feed groups the user skips (an observed "dislikes", §7): code
    /// leaves their lines out (`usage`: the runway line).
    pub dislikes: Vec<String>,
    /// The openers of today's posted sentences: each new line starts with
    /// the one used least (filled by the writer from the store).
    pub openers: Vec<String>,
    /// The window's digest record (its evidence), by subject key.
    pub digest_subject: Option<String>,
    /// Each session's Account folder, for the cites (the App facet).
    pub folders: std::collections::HashMap<String, String>,
    /// What each record did in the window (§1, amended: outcomes, not
    /// states): the news the writer gets, the needs, the still working.
    pub outcomes: Vec<Outcome>,
    /// What the previous posted report cited, as `(record id, its state
    /// then)`: the delta is taken against it (§2.1, amended). Filled by the
    /// writer from the store.
    pub before: Vec<(String, String)>,
    /// Each project's measured progress (briefings §5), by project id: our
    /// tasks done of total, or its plan file's checklist. Read before the
    /// run; a project without one has none (never a guess).
    pub progress: std::collections::HashMap<String, super::groups::Progress>,
    /// The progress notes asked for this report (§6, D-196): each with its
    /// line under the report and the agent's answer, as data.
    pub notes: Vec<super::notes::Note>,
    /// AJ-E3878: the reader's language, read once for the report
    /// ([`super::reader`]): the model writes in it, the check reads it.
    pub reader: super::reader::Reader,
    /// AJ-E3878 (0.5.10): what each project's docs say it is for and plans
    /// (About and Plan digests, by project id), read before the run: the
    /// briefing's facts, and words a sentence may carry as a fact.
    pub docs: std::collections::HashMap<String, Vec<String>>,
    /// AJ-E3878 (0.5.10): sessions not asked for their note because they
    /// were working (the setting on): asked in the next report once idle,
    /// and said so beside the still-working line.
    pub notes_next: u32,
}

impl Seed {
    /// A test's seed: the window `due`, its `rows` and `outcomes`, the
    /// measured `progress`, and every preference at its default (three
    /// sentences, no scope, nothing stated or observed).
    #[cfg(test)]
    #[must_use]
    pub fn plain(
        due: Due,
        rows: Vec<Row>,
        outcomes: Vec<Outcome>,
        progress: std::collections::HashMap<String, super::groups::Progress>,
    ) -> Self {
        Self {
            due,
            rollup: DigestInfo::default(),
            rows,
            scope: Scope::default(),
            more_on_failures: false,
            sentences: 3,
            prefs_lines: Vec::new(),
            cared: Vec::new(),
            dislikes: Vec::new(),
            openers: Vec::new(),
            digest_subject: None,
            folders: std::collections::HashMap::new(),
            outcomes,
            before: Vec::new(),
            progress,
            notes: Vec::new(),
            reader: super::reader::Reader::default(),
            docs: std::collections::HashMap::new(),
            notes_next: 0,
        }
    }

    /// `id`'s agent answered this report's progress note.
    #[must_use]
    pub fn noted(&self, id: &str) -> bool {
        self.notes
            .iter()
            .any(|n| n.line.session_id == id && n.answer.as_deref().is_some_and(|a| !a.is_empty()))
    }

    /// This seed with each outcome whose agent answered its note marked
    /// (AJ-E3878: the note is evidence its briefing may cite).
    #[must_use]
    pub fn with_notes_marked(mut self) -> Self {
        let noted: Vec<bool> = self.outcomes.iter().map(|o| self.noted(&o.id)).collect();
        for (o, noted) in self.outcomes.iter_mut().zip(noted) {
            o.noted |= noted;
        }
        self
    }

    /// The window's records in scope, grouped one group a project (or App)
    /// and ranked (briefings §2), each with its measured progress.
    #[must_use]
    pub fn groups(&self) -> Vec<super::groups::Group> {
        // AJ-E3878: a session whose agent answered its note has moved.
        let marked: Vec<Outcome> = self
            .outcomes
            .iter()
            .map(|o| Outcome {
                noted: o.noted || self.noted(&o.id),
                ..o.clone()
            })
            .collect();
        let records: Vec<(&Outcome, Option<&Row>)> = marked
            .iter()
            .filter(|o| self.in_scope(&o.id))
            .map(|o| (o, self.rows.iter().find(|r| r.id == o.id)))
            .collect();
        let mut groups = super::groups::group(&records, &self.progress, &self.cared);
        // §6: each group lists the notes of its sessions.
        for group in &mut groups {
            group.notes = self
                .notes
                .iter()
                .filter(|n| group.records.contains(&n.line.session_id))
                .map(|n| n.line.clone())
                .collect();
        }
        groups
    }

    /// The agents' own notes for `group`'s sessions (data, never orders).
    #[must_use]
    pub fn notes_of(&self, group: &super::groups::Group) -> Vec<String> {
        self.notes
            .iter()
            .filter(|n| group.records.contains(&n.line.session_id))
            .filter_map(|n| n.answer.clone())
            .collect()
    }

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
    pub(super) fn failure_first(&self) -> bool {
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

    /// This seed taken against what the previous report told (`before`):
    /// a need it already led with isn't new.
    #[must_use]
    pub fn since(mut self, before: Vec<(String, String)>) -> Self {
        for o in &mut self.outcomes {
            if before
                .iter()
                .any(|(id, state)| *id == o.id && *state == o.state)
            {
                o.need_new = false;
            }
        }
        self.before = before;
        self
    }

    /// The window's news in the stated scope, as a delta: what the writer
    /// is given. A record that only went on working, whose need opened
    /// before, or that the previous report already cited in the same state
    /// with nothing new since (no task, failed tests, merge or restart in
    /// this window) never is. None: nothing new, no report.
    #[must_use]
    pub fn news(&self) -> Vec<&Outcome> {
        self.outcomes
            .iter()
            .filter(|o| o.is_news())
            .filter(|o| !self.told_before(o))
            .filter(|o| self.in_scope(&o.id))
            .collect()
    }

    /// The previous report cited `o` in this state, and nothing but its
    /// state is news now.
    fn told_before(&self, o: &Outcome) -> bool {
        let fresh = o.task.is_some() || o.failed.is_some() || o.merged || o.restarted;
        !fresh
            && self
                .before
                .iter()
                .any(|(id, state)| *id == o.id && *state == o.state)
    }

    /// The records in scope that only went on working: one rollup line.
    #[must_use]
    pub fn still_working(&self) -> u32 {
        let n = self
            .outcomes
            .iter()
            .filter(|o| {
                (o.still_working() || (o.is_news() && self.told_before(o))) && self.in_scope(&o.id)
            })
            .count();
        u32::try_from(n).unwrap_or(u32::MAX)
    }

    pub(super) fn in_scope(&self, id: &str) -> bool {
        self.rows
            .iter()
            .find(|row| row.id == id)
            .is_none_or(|row| self.scope.holds(row))
    }

    /// The code-written lines that lead a report: each need (§1, ADR-0036
    /// §1.5 rule 1: no model words), then "N sessions still working".
    #[must_use]
    pub fn lines(&self) -> Vec<NeedLine> {
        let mut lines = self.needs();
        let working = self.still_working();
        if working > 0 {
            lines.push(NeedLine {
                key: "working".to_owned(),
                count: Some(working),
                at_ms: self.due.end_ms,
                notes_next: (self.notes_next > 0).then_some(self.notes_next.min(working)),
                ..NeedLine::default()
            });
        }
        lines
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
                // An agent's own question, quoted as theirs (untrusted).
                why: (line.quote_kind.as_deref() == Some("asks"))
                    .then(|| line.quote.clone())
                    .flatten(),
                count: None,
                notes_next: None,
            })
            .collect()
    }
}

/// One code-written line: a need (its template key and record), or the
/// still-working rollup (`working`, with its count).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, serde::Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct NeedLine {
    /// The template: `asks`, `failed`, `limit`, `stuck`, or `working`.
    pub key: String,
    /// The session it is about (its link).
    pub session_id: String,
    /// Its name, as its row names it (agent-written: shown as a name).
    pub name: String,
    /// When.
    #[ts(type = "number")]
    pub at_ms: i64,
    /// Why it needs the user: the agent's own question (quoted, theirs).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub why: Option<String>,
    /// The still-working rollup's count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub count: Option<u32>,
    /// AJ-E3878 (0.5.10): of the still working, the sessions whose
    /// progress notes come in the next report (working now, never
    /// interrupted; asked once idle).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub notes_next: Option<u32>,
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
    /// Its state when cited (`finished`, `asks`, ...): the next report's
    /// delta is taken against it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub state: Option<String>,
    /// AJ-E3874: an Account's page key (its row's `account_key`); a cited
    /// Account without one opens nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub account_key: Option<String>,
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
    /// Each sentence's draft line, true of its records by construction
    /// (the single-shot route): a sentence of the model's that fails the
    /// check is replaced by its own, sentence by sentence (D-172). Empty on
    /// the agent loop's route.
    pub fallbacks: Vec<Sentence>,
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
    /// Nothing new in the window: no report, no gap line (§2.1, amended).
    Nothing,
}

pub(super) fn kind_word(kind: BotRowKind) -> &'static str {
    match kind {
        BotRowKind::Session => "session",
        BotRowKind::Task => "task",
        BotRowKind::Account => "account",
        BotRowKind::Pool => "pool",
        BotRowKind::Memory => "memory",
        BotRowKind::FeedItem => "feed_item",
        BotRowKind::App => "app",
        BotRowKind::Project => "project",
    }
}

/// The kept sentences and their cites, in first-cited order.
pub(super) fn kept(sentences: &[Sentence], seed: &Seed) -> (Vec<ReportSentence>, Vec<ReportCite>) {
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
                                folder: seed.folders.get(&row.id).cloned(),
                                state: seed
                                    .outcomes
                                    .iter()
                                    .find(|o| o.id == row.id)
                                    .map(|o| o.state.clone()),
                                account_key: row.account_key.clone(),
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

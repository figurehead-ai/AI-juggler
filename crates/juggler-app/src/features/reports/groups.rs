//! Briefings §2 and §7 (0.5.9): a report's records grouped one group a
//! project, or under their App when they have none ("Codex, no project").
//! Every session counts the same, whichever app it runs in and however it
//! was started.
//!
//! Code does the grouping, the ranking and the verdict; the model only
//! words a group from its facts (step 3), and the check holds its verdict
//! and figures to these.
//!
//! - **Rank:** needs-you first, then the projects the user cares about,
//!   then the most changed, then the window's order.
//! - **Written:** at most [`WRITTEN_MAX`] groups; the rest become one
//!   code-written line ("3 other projects were quiet").
//! - **Progress, measured only (§5):** done of total, with its source (our
//!   tasks, an agent's task list, or a plan file's checklist). A group
//!   without one is described in words, never numbered.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::outcome::Outcome;
use crate::features::ai::tools::Row;

/// The most groups the model writes.
pub const WRITTEN_MAX: usize = 6;

/// Code's verdict on a group, from its records' states.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(
    export,
    rename = "ReportVerdict",
    export_to = "../../../ui/src/types/generated/"
)]
pub enum Verdict {
    /// A session asks the user something.
    WaitingOnYou,
    /// A session stopped with an error, is stuck or reached its limit.
    Stuck,
    /// Something happened, or a session is still working.
    Moving,
    /// Every session finished and none works on.
    Done,
    /// Nothing happened in the window.
    Quiet,
}

impl Verdict {
    /// Its words, as a briefing says them.
    #[must_use]
    pub const fn words(self) -> &'static str {
        match self {
            Self::WaitingOnYou => "waiting on you",
            Self::Stuck => "stuck",
            Self::Moving => "moving",
            Self::Done => "done",
            Self::Quiet => "quiet",
        }
    }
}

/// A measured figure (§5): `done` of `total`, and where it was read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(
    export,
    rename = "ReportProgress",
    export_to = "../../../ui/src/types/generated/"
)]
pub struct Progress {
    /// Done.
    pub done: u32,
    /// Of.
    pub total: u32,
    /// `tasks` (ours), `agent-tasks` (an agent's own list) or
    /// `plan:<file>` (a plan file's checklist).
    pub source: String,
}

/// `done` of `total` as a whole percent, rounded half up (12 of 14: 86).
#[must_use]
pub fn percent_of((done, total): (u32, u32)) -> u32 {
    if total == 0 {
        return 0;
    }
    let (d, t) = (u64::from(done), u64::from(total));
    u32::try_from((d * 200 + t) / (t * 2)).unwrap_or(u32::MAX)
}

impl Progress {
    /// At least 80% done: what "almost complete" needs (§5).
    #[must_use]
    pub fn nearly_done(&self) -> bool {
        self.total > 0 && u64::from(self.done) * 5 >= u64::from(self.total) * 4
    }
}

impl Progress {
    /// From a project's tasks (ours, agent-written: D-62): done of every
    /// task but the dropped ones. None without tasks.
    #[must_use]
    pub fn of_tasks(
        statuses: impl IntoIterator<Item = juggler_core::tasks::TaskStatus>,
    ) -> Option<Self> {
        use juggler_core::tasks::TaskStatus;
        let (mut done, mut total) = (0_u32, 0_u32);
        for status in statuses {
            match status {
                TaskStatus::Cancelled => {}
                TaskStatus::Done => {
                    done += 1;
                    total += 1;
                }
                _ => total += 1,
            }
        }
        (total > 0).then(|| Self {
            done,
            total,
            source: "tasks".to_owned(),
        })
    }

    /// From a project's own docs: its plan files' checklist steps, named
    /// by the files they were read from. None without a checklist.
    #[must_use]
    pub fn of_plan(docs: &crate::features::projects::docs::ProjectDocs) -> Option<Self> {
        let (done, total) = docs.steps()?;
        let files: Vec<&str> = docs
            .docs
            .iter()
            .filter(|doc| doc.steps.is_some())
            .map(|doc| doc.file)
            .collect();
        (total > 0).then(|| Self {
            done,
            total,
            source: format!("plan:{}", files.join(",")),
        })
    }
}

/// What a group is of.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GroupKey {
    /// A project.
    Project {
        /// Its id, when the record knows it.
        id: Option<String>,
        /// Its name.
        name: String,
    },
    /// An App's sessions that have no project.
    App {
        /// The App's id, when the record knows it.
        id: Option<String>,
        /// Its name, as the user named it.
        name: String,
    },
    /// Sessions with neither (no row for them).
    Other,
}

impl GroupKey {
    /// Its heading: "shop-api", "Codex, no project", "Other sessions".
    #[must_use]
    pub fn label(&self) -> String {
        match self {
            Self::Project { name, .. } => name.clone(),
            Self::App { name, .. } => format!("{name}, no project"),
            Self::Other => "Other sessions".to_owned(),
        }
    }

    /// The project's id, for its measured progress.
    #[must_use]
    pub fn project_id(&self) -> Option<&str> {
        match self {
            Self::Project { id, .. } => id.as_deref(),
            _ => None,
        }
    }
}

/// One group of a report.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Group {
    /// What it is of.
    pub key: GroupKey,
    /// Its records' ids (sessions'), in the window's order: by id, so a
    /// Forget of one finds the group too.
    pub records: Vec<String>,
    /// Its sessions that need the user now.
    pub needs: u32,
    /// Its sessions with news in the window (needs aside).
    pub changed: u32,
    /// Code's verdict.
    pub verdict: Verdict,
    /// Its measured progress, when one exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress: Option<Progress>,
    /// The model writes it (one of the first [`WRITTEN_MAX`]); otherwise
    /// it is counted in the code-written closing line.
    pub written: bool,
    /// §6 (D-196): the progress notes asked of its sessions, and the
    /// skips the report says ("I can't ask the Codex app's agents yet").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<super::notes::NoteLine>,
}

/// The report's records grouped and ranked, with each project's measured
/// progress from `progress` (by project id). `cared`: the projects the
/// user cares about, by id (the seed's `cared`).
#[must_use]
pub fn group<S: std::hash::BuildHasher>(
    records: &[(&Outcome, Option<&Row>)],
    progress: &HashMap<String, Progress, S>,
    cared: &[String],
) -> Vec<Group> {
    let mut groups: Vec<(usize, Group)> = Vec::new();
    for (outcome, row) in records {
        let key = key_of(outcome, *row);
        let at = groups.iter().position(|(_, g)| g.key == key);
        let i = if let Some(i) = at {
            i
        } else {
            groups.push((
                groups.len(),
                Group {
                    key,
                    records: Vec::new(),
                    needs: 0,
                    changed: 0,
                    verdict: Verdict::Quiet,
                    progress: None,
                    written: false,
                    notes: Vec::new(),
                },
            ));
            groups.len() - 1
        };
        let group = &mut groups[i].1;
        group.records.push(outcome.id.clone());
        if outcome.is_need() {
            group.needs += 1;
        } else if outcome.is_news() {
            group.changed += 1;
        }
    }
    for (_, group) in &mut groups {
        let of: Vec<&Outcome> = records
            .iter()
            .map(|(o, _)| *o)
            .filter(|o| group.records.contains(&o.id))
            .collect();
        group.verdict = verdict(&of);
        group.progress = group
            .key
            .project_id()
            .and_then(|id| progress.get(id))
            .filter(|p| p.total > 0 && p.done <= p.total)
            .cloned();
    }
    let is_cared = |g: &Group| {
        g.key
            .project_id()
            .is_some_and(|id| cared.iter().any(|c| c == id))
    };
    groups.sort_by(|(i, a), (j, b)| {
        b.needs
            .cmp(&a.needs)
            .then_with(|| is_cared(b).cmp(&is_cared(a)))
            .then_with(|| b.changed.cmp(&a.changed))
            .then_with(|| quiet(a).cmp(&quiet(b)))
            .then_with(|| i.cmp(j))
    });
    groups
        .into_iter()
        .enumerate()
        .map(|(rank, (_, mut g))| {
            g.written = rank < WRITTEN_MAX;
            g
        })
        .collect()
}

/// A quiet group sorts after any other at the same counts.
fn quiet(g: &Group) -> bool {
    g.verdict == Verdict::Quiet
}

/// A record's group: its project, else its App, else Other.
fn key_of(outcome: &Outcome, row: Option<&Row>) -> GroupKey {
    let project = row.and_then(|r| r.project.clone());
    if let Some(name) = project.or_else(|| outcome.project.clone()) {
        return GroupKey::Project {
            id: row.and_then(|r| r.project_id.clone()),
            name,
        };
    }
    let app = row.and_then(|r| r.app_label.clone());
    match app.or_else(|| outcome.account.clone()) {
        Some(name) => GroupKey::App {
            id: row.and_then(|r| r.app_id.clone()),
            name,
        },
        None => GroupKey::Other,
    }
}

/// Code's verdict on a group's records.
fn verdict(of: &[&Outcome]) -> Verdict {
    if of.iter().any(|o| o.state == "asks") {
        return Verdict::WaitingOnYou;
    }
    if of.iter().any(|o| o.is_need()) {
        return Verdict::Stuck;
    }
    let working = of.iter().any(|o| o.state == "working");
    if !working && !of.is_empty() && of.iter().all(|o| o.state == "finished") {
        return Verdict::Done;
    }
    // AJ-E3878: turns ended in the window, or its agent's own progress
    // note, move a project as news does.
    if working || of.iter().any(|o| o.is_news() || o.moved()) {
        return Verdict::Moving;
    }
    Verdict::Quiet
}

/// The closing line for the groups the model doesn't write: "3 other
/// projects were quiet", "2 other projects moved too". None when every
/// group is written.
#[must_use]
pub fn rest_line(groups: &[Group]) -> Option<String> {
    let rest: Vec<&Group> = groups.iter().filter(|g| !g.written).collect();
    if rest.is_empty() {
        return None;
    }
    let n = rest.len();
    let noun = if n == 1 { "project" } else { "projects" };
    let all_quiet = rest.iter().all(|g| g.verdict == Verdict::Quiet);
    Some(if all_quiet {
        let verb = if n == 1 { "was" } else { "were" };
        format!("{n} other {noun} {verb} quiet.")
    } else {
        format!("{n} other {noun} moved too.")
    })
}

#[cfg(test)]
#[path = "groups_tests.rs"]
mod tests;

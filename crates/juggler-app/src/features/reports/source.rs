//! The feed's Bot report (ADR-0042 §10.1): one more [`FeedSource`], kind
//! `bot_report` under the feed's `reports` category. A posted report is
//! about every App and Account, so it shows under All and under Bot
//! reports, never under a filter by chip, project, pool or App; its gap
//! line ("No report for 1:00 PM · what happened is under All") shows only
//! under Bot reports.

use juggler_core::storage::Storage;
use juggler_core::storage::feed::FeedKey;
use juggler_core::storage::memory::reports::ReportRow;

use super::groups::{Group, GroupKey, Progress, Verdict};
use super::writer::{NeedLine, ReportCite, ReportSentence};
use crate::error::AppResult;
use crate::features::feed::dto::{FeedAuthorInfo, FeedFactsInfo, FeedItemInfo};
use crate::features::feed::page::{Ask, FeedSource, Read};
use crate::features::notifications::centre::NoticeTarget;

/// The feed's kind for a report and for its gap line.
pub const KIND: &str = "bot_report";

/// The feed's category the Bot reports filter reads.
pub const CATEGORY: &str = "reports";

/// A report as the feed shows it (J23's three rows: its words, one status
/// line that opens, an action line).
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct BotReportInfo {
    /// Its id (the chip `r:<id>`).
    pub id: String,
    /// `important`, `scheduled`, `progress` or `returned`.
    pub trigger: String,
    /// The window's start, epoch ms.
    #[ts(type = "number")]
    pub window_start_ms: i64,
    /// Its end.
    #[ts(type = "number")]
    pub window_end_ms: i64,
    /// `posted`, or `refused`: the gap line, code's words only.
    pub state: String,
    /// The code-written needs lines.
    pub needs: Vec<NeedLine>,
    /// Bot's checked sentences.
    pub sentences: Vec<ReportSentence>,
    /// The records they cite.
    pub cites: Vec<ReportCite>,
    /// "Checked against N records".
    pub records_checked: u32,
    /// The model that wrote it: shown inside the expansion as plain
    /// information (D-172: no "Written by AI" label).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub model: Option<String>,
    /// Kept on top, no expiry.
    pub pinned: bool,
    /// `useful` or `not_useful`.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub reaction: Option<String>,
    /// Briefings §2 (0.5.9): the groups the model wrote, one a project (or
    /// an App's sessions with no project), in code's rank. None for a
    /// report from before them, which shows as it always did.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub groups: Option<Vec<ReportGroupInfo>>,
    /// The code-written line for the groups past those ("3 other projects
    /// were quiet."). None when every group is written.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub rest: Option<String>,
}

/// One group of a briefing (§2): its heading, code's verdict, its checked
/// sentences, its needs lines with their links (code's, never the
/// model's) and its measured progress.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct ReportGroupInfo {
    /// `project`, `app` (an App's sessions with no project) or `other`.
    pub kind: String,
    /// What its heading opens: the project's id, or the App's. None: it
    /// opens nothing (the record didn't know it).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub id: Option<String>,
    /// Its heading: "shop-api", "Codex, no project".
    pub title: String,
    /// Code's verdict.
    pub verdict: Verdict,
    /// Its sentences, as indexes into the report's `sentences`.
    pub sentences: Vec<u32>,
    /// Its needs lines (the report's, for its sessions).
    pub needs: Vec<NeedLine>,
    /// Its measured progress (§5), when one exists; never a guess.
    #[serde(default)]
    #[ts(optional = nullable)]
    pub progress: Option<Progress>,
    /// §6 (D-196): the progress notes Bot asked of its sessions' agents
    /// ("Asked shop-api's agent at 7:58 PM"), and the skips worth saying.
    #[serde(default)]
    #[ts(as = "Option<Vec<super::notes::NoteLine>>", optional)]
    pub notes: Vec<super::notes::NoteLine>,
}

impl ReportGroupInfo {
    /// The written groups of a stored report, each with the sentences
    /// that cite its records and the needs of its sessions; the rest line
    /// for the others. `(None, None)` for a report kept without groups.
    #[must_use]
    pub fn of(
        groups: &[Group],
        sentences: &[ReportSentence],
        cites: &[ReportCite],
        needs: &[NeedLine],
    ) -> (Option<Vec<Self>>, Option<String>) {
        if groups.is_empty() {
            return (None, None);
        }
        let holds = |group: &Group, id: &str| group.records.iter().any(|r| r == id);
        // A sentence is its group's when its first cited record is (the
        // briefer cites only the group's own records in a group's lines).
        let group_of = |sentence: &ReportSentence| {
            let first = sentence
                .cites
                .first()
                .and_then(|at| cites.get(usize::try_from(*at).ok()?))?;
            groups.iter().position(|g| holds(g, &first.id))
        };
        let of_sentence: Vec<Option<usize>> = sentences.iter().map(group_of).collect();
        let written = groups
            .iter()
            .enumerate()
            .filter(|(_, g)| g.written)
            .map(|(at, group)| {
                let (kind, id) = match &group.key {
                    GroupKey::Project { id, .. } => ("project", id.clone()),
                    GroupKey::App { id, .. } => ("app", id.clone()),
                    GroupKey::Other => ("other", None),
                };
                Self {
                    kind: kind.to_owned(),
                    id,
                    title: group.key.label(),
                    verdict: group.verdict,
                    sentences: of_sentence
                        .iter()
                        .enumerate()
                        .filter(|(_, g)| **g == Some(at))
                        .filter_map(|(n, _)| u32::try_from(n).ok())
                        .collect(),
                    needs: needs
                        .iter()
                        .filter(|n| n.key != "working" && holds(group, &n.session_id))
                        .cloned()
                        .collect(),
                    progress: group.progress.clone(),
                    notes: group.notes.clone(),
                }
            })
            .collect();
        (Some(written), super::groups::rest_line(groups))
    }
}

impl BotReportInfo {
    /// The feed's view of a stored report.
    #[must_use]
    pub fn of(row: &ReportRow) -> Self {
        let needs: Vec<NeedLine> = serde_json::from_str(&row.needs).unwrap_or_default();
        let sentences: Vec<ReportSentence> =
            serde_json::from_str(&row.sentences).unwrap_or_default();
        let cites: Vec<ReportCite> = serde_json::from_str(&row.cites).unwrap_or_default();
        let stored: Vec<Group> = serde_json::from_str(&row.groups).unwrap_or_default();
        let (groups, rest) = ReportGroupInfo::of(&stored, &sentences, &cites, &needs);
        Self {
            id: row.id.clone(),
            trigger: row.trigger.clone(),
            window_start_ms: row.window_start_ms,
            window_end_ms: row.window_end_ms,
            state: row.state.clone(),
            needs,
            sentences,
            cites,
            records_checked: u32::try_from(row.records_checked).unwrap_or(0),
            // Stored by id, shown by name (0.5.7); a row from before
            // that holds the words shows them as they are.
            model: row.engine.as_deref().map(|engine| {
                crate::features::ai::models::name_of(engine).unwrap_or_else(|| engine.to_owned())
            }),
            pinned: row.pinned,
            reaction: row.reaction.clone(),
            groups,
            rest,
        }
    }
}

/// The reports, newest first.
pub struct Reports;

/// The source, for the feed's list.
pub const SOURCE: Reports = Reports;

impl FeedSource for Reports {
    fn read(
        &self,
        storage: &Storage,
        before: Option<FeedKey>,
        ask: &Ask,
        limit: usize,
    ) -> AppResult<Read> {
        let gaps = match ask.category.as_deref() {
            None => false,
            Some(CATEGORY) => true,
            Some(_) => return Ok(Read::default()),
        };
        if ask.state.is_some() {
            return Ok(Read::default());
        }
        let now = crate::commands::now_millis();
        let keys = storage.feed().reports(before, now, gaps, limit)?;
        let full = keys.len() >= limit;
        let repo = storage.bot_reports();
        // §10.2: under a project's or an App's facet, a report shows when
        // it cites that project or App (its gap line never does).
        let items = keys
            .into_iter()
            .filter_map(|(key, id)| Some((key, item(key, &repo.get(&id).ok()??))))
            .filter(|(_, item)| {
                !ask.scoped() || item.report.as_ref().is_some_and(|r| cites_scope(r, ask))
            })
            .collect();
        Ok(Read { items, full })
    }
}

/// A posted report cites the asked project, or a record in the asked
/// App's Account folders (a pool's facet shows none).
fn cites_scope(report: &BotReportInfo, ask: &Ask) -> bool {
    report.state == "posted"
        && report.cites.iter().any(|cite| {
            ask.scope
                .project
                .as_ref()
                .is_some_and(|p| cite.project.as_ref() == Some(p))
                || ask.scope.folders.as_ref().is_some_and(|folders| {
                    cite.folder.as_ref().is_some_and(|f| folders.contains(f))
                })
        })
}

fn item(key: FeedKey, row: &ReportRow) -> FeedItemInfo {
    FeedItemInfo {
        id: format!("r:{}", row.id),
        at_ms: key.at_ms,
        kind: KIND.to_owned(),
        category: CATEGORY.to_owned(),
        // A report is never a need (§1): it mentions them in normal ink.
        level: 1,
        mine: false,
        coalesce: None,
        rollup: None,
        rollup_window_ms: 0,
        scope: None,
        author: FeedAuthorInfo {
            kind: "bot".to_owned(),
            ..FeedAuthorInfo::default()
        },
        subject: String::new(),
        facts: FeedFactsInfo::default(),
        target: NoticeTarget::default(),
        digest: None,
        report: Some(BotReportInfo::of(row)),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::indexing_slicing, reason = "a test")]

    use juggler_core::storage::memory::reports::{NewReport, PostedReport};

    use super::*;
    use crate::features::feed::dto::FeedFiltersInfo;

    fn ask(category: Option<&str>) -> Ask {
        Ask::of(&FeedFiltersInfo {
            category: category.map(str::to_owned),
            ..FeedFiltersInfo::default()
        })
    }

    /// 0.5.7: the engine is stored by id and shown by its name; a row
    /// from before that holds the words shows them as they are.
    #[test]
    fn the_engine_is_kept_by_id_and_shown_by_name() {
        let row = |engine: &str| ReportRow {
            engine: Some(engine.to_owned()),
            sentences: "[]".to_owned(),
            needs: "[]".to_owned(),
            cites: "[]".to_owned(),
            ..ReportRow::default()
        };
        for engine in ["apple-on-device", "Apple's on-device model"] {
            assert_eq!(
                BotReportInfo::of(&row(engine)).model.as_deref(),
                Some("Apple's on-device model")
            );
        }
        assert_eq!(
            BotReportInfo::of(&row("a-model-gone-since"))
                .model
                .as_deref(),
            Some("a-model-gone-since")
        );
    }

    /// Briefings §2 and §10 step 4: a grouped report reaches the UI with
    /// its groups in code's rank, each with its heading and link target,
    /// code's verdict, the sentences that cite its records, its needs
    /// lines and its measured progress only when one exists; the groups
    /// past the six written are code's one rest line. A report kept
    /// without groups carries none, so it shows as it always did.
    #[test]
    fn a_grouped_report_carries_its_groups_to_the_ui() {
        use std::collections::HashMap;

        use crate::features::ai::tools::Row;
        use crate::features::bot::dto::{BotRowKind, BotState};
        use crate::features::bot::world::tests_support::row;
        use crate::features::reports::groups::{self, Progress};
        use crate::features::reports::outcome::Outcome;

        let record = |name: &str, state: &str, project: Option<&str>| {
            let mut r: Row = row(BotRowKind::Session, name, Some(BotState::Working));
            r.project = project.map(str::to_owned);
            r.project_id = project.map(|p| format!("proj-{p}"));
            r.app_label = Some("Codex".to_owned());
            r.app_id = Some("app-codex".to_owned());
            let outcome = Outcome {
                id: name.to_owned(),
                name: name.to_owned(),
                project: project.map(str::to_owned),
                state: state.to_owned(),
                need_new: state == "asks",
                ..Outcome::default()
            };
            (outcome, r)
        };
        let mut records = vec![
            record("Search page", "finished", Some("docs-site")),
            record("Drop the payments table", "asks", Some("shop-api")),
            record("Scratch", "finished", None),
        ];
        for quiet in ["a", "b", "c", "d", "e"] {
            records.push(record(quiet, "idle", Some(&format!("quiet-{quiet}"))));
        }
        let progress = HashMap::from([(
            "proj-docs-site".to_owned(),
            Progress {
                done: 12,
                total: 14,
                source: "tasks".to_owned(),
            },
        )]);
        let refs: Vec<(&Outcome, Option<&Row>)> =
            records.iter().map(|(o, r)| (o, Some(r))).collect();
        let grouped = groups::group(&refs, &progress, &[]);
        let needs = r#"[{"key":"asks","session_id":"Drop the payments table","name":"Drop the payments table","at_ms":1,"why":"Drop it?"},{"key":"working","session_id":"","name":"","at_ms":2,"count":1}]"#;
        let sentences = r#"[{"text":"shop-api waits on you.","cites":[0]},{"text":"docs-site finished the search page.","cites":[1]},{"text":"Codex finished Scratch.","cites":[2]}]"#;
        let cites = r#"[{"kind":"session","id":"Drop the payments table","name":"Drop the payments table"},{"kind":"session","id":"Search page","name":"Search page"},{"kind":"session","id":"Scratch","name":"Scratch"}]"#;
        let row = ReportRow {
            state: "posted".to_owned(),
            needs: needs.to_owned(),
            sentences: sentences.to_owned(),
            cites: cites.to_owned(),
            groups: serde_json::to_string(&grouped).unwrap(),
            ..ReportRow::default()
        };
        let info = BotReportInfo::of(&row);
        let shown = info.groups.clone().unwrap();
        assert_eq!(
            shown.iter().map(|g| g.title.as_str()).collect::<Vec<_>>(),
            [
                "shop-api",
                "docs-site",
                "Codex, no project",
                "quiet-a",
                "quiet-b",
                "quiet-c"
            ]
        );
        assert_eq!(
            (shown[0].kind.as_str(), shown[0].id.as_deref()),
            ("project", Some("proj-shop-api"))
        );
        assert_eq!(shown[0].verdict, Verdict::WaitingOnYou);
        assert_eq!(shown[0].sentences, [0]);
        assert_eq!(shown[0].needs.len(), 1);
        assert_eq!(shown[0].needs[0].why.as_deref(), Some("Drop it?"));
        assert_eq!(shown[0].progress, None);
        assert_eq!(shown[1].verdict, Verdict::Done);
        assert_eq!(shown[1].sentences, [1]);
        assert!(shown[1].needs.is_empty());
        assert_eq!(
            shown[1].progress.as_ref().map(|p| (p.done, p.total)),
            Some((12, 14))
        );
        assert_eq!(
            (shown[2].kind.as_str(), shown[2].id.as_deref()),
            ("app", Some("app-codex"))
        );
        assert_eq!(shown[2].sentences, [2]);
        assert_eq!(shown[3].verdict, Verdict::Quiet);
        assert!(shown[3].sentences.is_empty());
        assert_eq!(info.rest.as_deref(), Some("2 other projects were quiet."));
        // The flat fields stay whole for the readers that don't know groups.
        assert_eq!(info.sentences.len(), 3);
        assert_eq!(info.needs.len(), 2);
        // The UI gets the verdict in snake_case.
        let json = serde_json::to_value(&info).unwrap();
        assert_eq!(json["groups"][0]["verdict"], "waiting_on_you");
        // A report kept before groups: none, and no rest line.
        let old = BotReportInfo::of(&ReportRow {
            groups: "[]".to_owned(),
            ..row
        });
        assert_eq!((old.groups, old.rest), (None, None));
    }

    /// §10.1: a posted report shows under All and Bot reports; its gap
    /// line only under Bot reports; nothing under another filter.
    #[test]
    fn a_report_shows_under_all_and_bot_reports_and_its_gap_only_under_bot_reports() {
        let storage = Storage::open_in_memory().unwrap();
        let now = crate::commands::now_millis();
        let topic = storage.chat().reports_topic(now).unwrap();
        for (id, at) in [("a", now - 2_000), ("b", now - 1_000)] {
            storage
                .bot_reports()
                .insert_writing(&NewReport {
                    id,
                    conversation_id: &topic,
                    trigger: "scheduled",
                    trigger_ids: "[]",
                    window_start_ms: at - 3_600_000,
                    window_end_ms: at,
                    prompt_version: 1,
                    now_ms: at,
                    ..NewReport::default()
                })
                .unwrap();
        }
        storage
            .bot_reports()
            .post(
                "a",
                &PostedReport {
                    needs: "[]",
                    sentences: r#"[{"text":"api finished.","cites":[0]}]"#,
                    cites: r#"[{"kind":"session","id":"api","name":"api","project":"p-api"}]"#,
                    records_checked: 4,
                    now_ms: now - 2_000,
                    ..PostedReport::default()
                },
            )
            .unwrap();
        storage
            .bot_reports()
            .refuse("b", "check", now - 1_000)
            .unwrap();
        let ids = |category| {
            SOURCE
                .read(&storage, None, &ask(category), 10)
                .unwrap()
                .items
                .into_iter()
                .map(|(_, item)| item.id)
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(None), ["r:a"]);
        assert_eq!(ids(Some(CATEGORY)), ["r:b", "r:a"]);
        assert!(ids(Some("sessions")).is_empty());
        // §10.2: under a facet, a report shows when it cites it.
        let scoped = |project: &str| {
            let mut ask = ask(None);
            ask.scope.project = Some(project.to_owned());
            SOURCE.read(&storage, None, &ask, 10).unwrap().items.len()
        };
        assert_eq!(scoped("p-api"), 1);
        assert_eq!(scoped("p-docs"), 0);
        let read = SOURCE.read(&storage, None, &ask(None), 10).unwrap();
        let report = read.items[0].1.report.clone().unwrap();
        assert_eq!(report.sentences[0].text, "api finished.");
        assert_eq!(report.cites[0].id, "api");
        assert_eq!(report.records_checked, 4);
    }
}

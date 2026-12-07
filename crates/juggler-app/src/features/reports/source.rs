//! The feed's Bot report (ADR-0042 §10.1): one more [`FeedSource`], kind
//! `bot_report` under the feed's `reports` category. A posted report is
//! about every App and Account, so it shows under All and under Bot
//! reports, never under a filter by chip, project, pool or App; its gap
//! line ("No report for 1:00 PM · what happened is under All") shows only
//! under Bot reports.

use juggler_core::storage::Storage;
use juggler_core::storage::feed::FeedKey;
use juggler_core::storage::memory::reports::ReportRow;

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
}

impl BotReportInfo {
    /// The feed's view of a stored report.
    #[must_use]
    pub fn of(row: &ReportRow) -> Self {
        Self {
            id: row.id.clone(),
            trigger: row.trigger.clone(),
            window_start_ms: row.window_start_ms,
            window_end_ms: row.window_end_ms,
            state: row.state.clone(),
            needs: serde_json::from_str(&row.needs).unwrap_or_default(),
            sentences: serde_json::from_str(&row.sentences).unwrap_or_default(),
            cites: serde_json::from_str(&row.cites).unwrap_or_default(),
            records_checked: u32::try_from(row.records_checked).unwrap_or(0),
            // Stored by id, shown by name (0.5.7); a row from before
            // that holds the words shows them as they are.
            model: row.engine.as_deref().map(|engine| {
                crate::features::ai::models::name_of(engine).unwrap_or_else(|| engine.to_owned())
            }),
            pinned: row.pinned,
            reaction: row.reaction.clone(),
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

//! The rest of the seeding steps: pools and tasks, Bot reports, memory
//! (told and noticed), watches, reminders, pull requests, processes,
//! moves, notifications and an earlier month's usage.

use juggler_core::model::SessionId;
use juggler_core::tasks::TaskStatus;

use super::seed::Seeder;
use super::{DAY, MIN};

/// A task as the persona file lists it: title, state, its PR link.
pub(crate) type TaskSpec<'a> = (&'a str, TaskStatus, Option<&'a str>);

impl Seeder {
    /// Pool `name` the user made: these sessions (by name) in it, these
    /// tasks on its board.
    pub(crate) fn pool(&mut self, name: &str, members: &[&str], tasks: &[TaskSpec<'_>]) {
        use juggler_core::storage::MemberRef;
        use juggler_core::storage::{NewTask, PoolRole, TASK_USER};
        use juggler_core::tasks::{Priority, TaskKind};
        let storage = self.fx.state.storage.lock().unwrap();
        let pool = storage.pools().create(name, None).unwrap().id;
        for member in members {
            let id = self.fx.sessions.get(*member).cloned().unwrap();
            storage
                .pools()
                .join(
                    &pool,
                    &MemberRef::Session(SessionId::new(id.as_str())),
                    &[],
                    PoolRole::Member,
                    None,
                )
                .unwrap();
        }
        for (n, (title, status, url)) in tasks.iter().enumerate() {
            let id = format!("t-{}-{n}", name.replace(' ', "-").to_lowercase());
            std::thread::sleep(std::time::Duration::from_millis(2));
            storage
                .tasks()
                .create(&NewTask {
                    status: *status,
                    title,
                    id: &id,
                    pool_id: &pool,
                    external_url: *url,
                    kind: TaskKind::Task,
                    priority: Priority::Normal,
                    parent_id: None,
                    body: "",
                    acceptance: "",
                    assignee: None,
                    created_by: TASK_USER,
                    created_by_name: "You",
                    blocked_by: &[],
                    project: None,
                })
                .unwrap();
        }
        drop(storage);
        self.fx.pools.insert(name.to_owned(), pool);
    }

    /// A Bot report written at `at`: posted with these sentences, or
    /// (`sentences` empty) refused by its check, as the 1:00 PM one was.
    pub(crate) fn report(&mut self, at: i64, sentences: &[&str]) {
        use juggler_core::storage::memory::reports::{NewReport, PostedReport};
        let storage = self.fx.state.storage.lock().unwrap();
        let topic = storage.chat().reports_topic(at).unwrap();
        let id = format!("r-persona-{at}");
        let reports = storage.bot_reports();
        reports
            .insert_writing(&NewReport {
                trigger: "scheduled",
                id: &id,
                conversation_id: &topic,
                job_id: None,
                trigger_ids: "[]",
                window_start_ms: at - 4 * 60 * MIN,
                window_end_ms: at,
                prompt_version: 1,
                now_ms: at,
            })
            .unwrap();
        if sentences.is_empty() {
            reports.refuse(&id, "check", at).unwrap();
            return;
        }
        let said: Vec<serde_json::Value> = sentences
            .iter()
            .map(|text| serde_json::json!({ "text": text, "cites": [] }))
            .collect();
        let said = serde_json::Value::Array(said).to_string();
        reports
            .post(
                &id,
                &PostedReport {
                    sentences: &said,
                    needs: "[]",
                    cites: "[]",
                    records_checked: i64::try_from(sentences.len()).unwrap_or(0),
                    digest_subject: None,
                    engine: Some("apple"),
                    prefs_rev: None,
                    has_agent_words: false,
                    groups: "[]",
                    now_ms: at,
                },
            )
            .unwrap();
    }

    /// What the user told Bot ("Remember: …"), kept at `at` as Bot's
    /// remember tool keeps it (an alias, the focus or a note).
    pub(crate) fn told(&mut self, words: &str, at: i64) {
        let state = self.state();
        let mut world = crate::features::bot::world::gather(&state).unwrap();
        world.now_ms = at;
        match crate::features::bot::memory::remember(&state, &world, words, "persona-fixture") {
            Ok(Some(kept)) => self.note(format!(
                "told: \u{201c}{words}\u{201d} kept as {} \u{201c}{}\u{201d}",
                kept.slot, kept.text
            )),
            other => self.note(format!(
                "told: \u{201c}{words}\u{201d} NOT kept ({other:?})"
            )),
        }
    }

    /// What the user told Bot about a record, kept as the model's
    /// `remember` call keeps it: `kind` `alias` (`words` the name) or
    /// `focus`, about the record `name` names (0.5.11: no cue words read).
    pub(crate) fn told_about(&mut self, (kind, name, words): (&str, &str, &str), at: i64) {
        let state = self.state();
        let mut world = crate::features::bot::world::gather(&state).unwrap();
        world.now_ms = at;
        match crate::features::bot::memory::remember_about(
            &state,
            &world,
            (kind, name, words),
            "persona-fixture",
        ) {
            Ok(Some(kept)) => self.note(format!(
                "told: {kind} \u{201c}{words}\u{201d} about \u{201c}{name}\u{201d} kept as {} \u{201c}{}\u{201d}",
                kept.slot, kept.text
            )),
            other => self.note(format!(
                "told: {kind} \u{201c}{words}\u{201d} NOT kept ({other:?})"
            )),
        }
    }

    /// Acts the user did (`signal` on `surface`, about `kind`/`id`, feed
    /// group `grp`), `count` of them spread over `days` days ending now.
    pub(crate) fn acts(
        &mut self,
        (signal, surface): (&str, &str),
        (kind, id, grp): (&str, &str, Option<&str>),
        count: i64,
        days: i64,
    ) {
        let storage = self.fx.state.storage.lock().unwrap();
        // Over `days` days; 0: a minute apart, today.
        let span = if days == 0 { count * MIN } else { days * DAY };
        for n in 0..count {
            let at = self.fx.now - 10 * MIN - (n * span) / count.max(1);
            crate::features::learning::record_in(
                &storage,
                &crate::features::learning::Act {
                    signal,
                    surface,
                    subject_kind: kind,
                    subject_id: id,
                    grp,
                    report_id: None,
                },
                at,
            );
        }
    }

    /// The learning pass over the acts, as the app runs it while idle;
    /// notes what it wrote.
    pub(crate) fn learn(&mut self) {
        let passed = crate::features::learning::pass(&self.state());
        let storage = self.fx.state.storage.lock().unwrap();
        let noticed = storage
            .memory()
            .current_of_kind(juggler_core::storage::memory::Kind::Observed, None, 50)
            .unwrap_or_default();
        drop(storage);
        let words: Vec<String> = noticed
            .iter()
            .map(|r| {
                format!(
                    "\u{201c}{}\u{201d} ({})",
                    r.text,
                    r.payload
                        .get("band")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or("?")
                )
            })
            .collect();
        self.note(format!(
            "noticed: the learning pass wrote {} ({})",
            passed.written,
            words.join("; ")
        ));
    }

    /// A watch the user confirmed: `code` on `target`.
    pub(crate) fn watch(
        &mut self,
        target: crate::features::watches::model::WatchTarget,
        code: &str,
    ) {
        use crate::features::watches::model::{Condition, LifetimeChoice, Matching};
        let made = crate::features::watches::commands::watches_create_impl(
            &self.state(),
            &crate::features::watches::commands::WatchDraftInfo {
                targets: vec![target],
                matching: Matching::Each,
                conditions: vec![Condition {
                    code: code.to_owned(),
                    param: None,
                }],
                lifetime: LifetimeChoice::Once,
                even_in_quiet_hours: false,
                chat_turn: None,
            },
            crate::features::watches::words::Lang::En,
        );
        match made {
            Ok(watch) => self.note(format!(
                "watch: \u{201c}{}\u{201d} (made at the run's start: a watch can't be dated back)",
                watch.words
            )),
            Err(error) => self.note(format!("watch NOT made: {error}")),
        }
    }

    /// A reminder the user set for `at`.
    pub(crate) fn reminder(&mut self, at: i64, title: &str) {
        let made = crate::features::schedule::commands::schedule_remind_impl(
            &self.state(),
            &crate::features::schedule::commands::RemindRequest {
                at_ms: at,
                title: title.to_owned(),
                about: None,
                chat_turn: None,
            },
        );
        if let Err(error) = made {
            self.note(format!("reminder NOT set: {error}"));
        }
    }

    /// Pull requests an app's record of session `record` holds (the Claude
    /// app's path, `feed::shipped::records_seen`): each seen open, then in
    /// its state now.
    pub(crate) fn prs(
        &mut self,
        (tool, folder): (&str, &str),
        record: &str,
        prs: &[(&str, juggler_adapter::shipped::PrState)],
        at: i64,
    ) {
        use juggler_adapter::live::HostRecord;
        use juggler_adapter::shipped::{PrState, PullRequest, RecordPr};
        let seen = |states: &[(&str, PrState)]| HostRecord {
            prs: states
                .iter()
                .map(|(url, now)| RecordPr {
                    auto_fix: false,
                    state: *now,
                    pr: PullRequest::from_url(url).unwrap(),
                })
                .collect(),
            last_activity_ms: Some(at),
            archived: false,
            title: None,
            id: record.to_owned(),
        };
        let opened: Vec<(&str, PrState)> =
            prs.iter().map(|(url, _)| (*url, PrState::Open)).collect();
        let state = self.state();
        crate::features::feed::shipped::records_seen_at(
            &state,
            tool,
            Some(folder),
            &[seen(&opened)],
            at,
        );
        // The merge (or close) is seen at `at`, the fixture's own time for
        // it, never the run's clock.
        crate::features::feed::shipped::records_seen_at(
            &state,
            tool,
            Some(folder),
            &[seen(prs)],
            at,
        );
    }

    /// Usage on Account folder `account` from an earlier period (last
    /// month), priced at list prices: one call of `usd`, `ago` ms before
    /// the fixture's now, on its day. The usage pipeline's own row, as
    /// [`Seeder::account`] writes this month's.
    pub(crate) fn spent_before(&mut self, account: &str, ago: i64, usd: f64) {
        let at = self.when(ago);
        let storage = self.fx.state.storage.lock().unwrap();
        storage
            .usage()
            .insert_events(&[juggler_core::quota::UsageEvent {
                account: account.into(),
                session: None,
                ts: at,
                model: Some("fixture-model".into()),
                tokens: juggler_core::model::TokenCounts {
                    input: 2_000,
                    ..juggler_core::model::TokenCounts::default()
                },
                credits: None,
                usd_est: Some(usd),
                source: juggler_core::quota::UsageSource::Transcript,
                confidence: juggler_core::model::Confidence::Measured,
                detail: juggler_core::quota::UsageDetail::default(),
                msg_uuid: Some(format!("{account}-before-{ago}")),
            }])
            .unwrap();
    }

    /// A notification the centre holds: `kind`, `title`, at `at`.
    pub(crate) fn notice(&mut self, key: &str, (kind, title): (&str, &str), at: i64) {
        let storage = self.fx.state.storage.lock().unwrap();
        storage
            .notices()
            .record(
                &juggler_core::storage::NewNotice {
                    title: title.to_owned(),
                    kind: kind.to_owned(),
                    key: key.to_owned(),
                    origin: "app".to_owned(),
                    ..juggler_core::storage::NewNotice::default()
                },
                at,
            )
            .unwrap();
    }

    /// A move that finished at `at`: conversation `title` from folder
    /// `from` to folder `to` (the move's own record on disk, as the
    /// Moves list reads it).
    pub(crate) fn moved(&mut self, title: &str, (tool, from, to): (&str, &str, &str), at: i64) {
        use juggler_adapter::moving::{MovePlan, NotesChoice};
        use juggler_handover::moving::{FOLDER, FORMAT, Manifest, Phase, VERSION};
        let root = self.fx._dir.path().to_path_buf();
        let id = format!("move-persona-{at}");
        let conversation = format!("{}-conversation", title.replace(' ', "-"));
        let mut plan = serde_json::to_value(MovePlan::default()).unwrap();
        plan["conversation"] = conversation.clone().into();
        plan["members"] = serde_json::json!([{
            "record_id": null, "conversation": conversation, "parent": null,
            "title": title, "archived": false, "side": "source",
            "transcript": null, "transcript_to": null, "subagents": 0,
            "bytes": 4096, "folder_missing": false,
        }]);
        let side = |folder: &str| serde_json::json!({ "tool_dir": root.join(folder), "host_dir": null, "version": null });
        let manifest: Manifest = serde_json::from_value(serde_json::json!({
            "format": FORMAT, "version": VERSION, "id": id, "tool": tool, "created_ms": at,
            "request": { "conversation": conversation, "source": side(from), "target": side(to),
                         "notes": serde_json::to_value(NotesChoice::default()).unwrap() },
            "plan": plan, "phase": serde_json::to_value(Phase::Committed).unwrap(),
            "entries": [], "previous": null, "problem": null, "places": [], "accounts": [], "preserved": null,
        }))
        .unwrap();
        let dir = self.fx.state.data_dir.join(FOLDER).join(&id);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("manifest.json"),
            serde_json::to_vec_pretty(&manifest).unwrap(),
        )
        .unwrap();
    }
}

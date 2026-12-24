//! Observed memory (ADR-0042 §7, D-169): Bot learns from what the user
//! does, never from transcripts.
//!
//! - **Observations** ([`record`]): typed, text-free acts (ids, codes and
//!   numbers) recorded by code at the commands that already handle them,
//!   while Learn from what I do is on (on by default, [`ON_KEY`]).
//! - **Derivation** ([`mod@derive`], run by [`pass`] in the idle maintenance):
//!   code, not a model; each preference an `observed` memory record with
//!   its why, written by this module's own writer, authority app.
//! - **Tiers** (D-173): a preference is written short-tier and low
//!   confidence from a busy day, and again as long once it is seen on 3
//!   different days; dreaming lowers and archives one not reinforced.
//! - **Decay:** a written preference whose confidence falls below 0.45 is
//!   forgotten; a new version only when its stance flips, its band changes
//!   or it is promoted.
//! - **Forget** ([`forget_one`]: one item, never learned again for 90 days;
//!   [`forget_learned`]: everything, with `secure_delete`, the FTS index
//!   rebuilt and the WAL truncated).
//! - **On this Mac only** (§7.5): the observations never leave the live
//!   database (every backup scrub and the cloud copy empty them), and an
//!   observed record never travels as a setting.

pub mod behaviour;
pub mod commands;
pub mod derive;

use std::sync::Arc;

use juggler_core::storage::Storage;
use juggler_core::storage::memory::reports::Observation;
use juggler_core::storage::memory::{
    Actor, Authority, Kind, KindWriter, NewRecord, Priority, RecordText, Scope, SourceKind, Tier,
};

use crate::state::AppState;

/// The app setting that turns learning off (`false`); on otherwise
/// (D-169, the maintainer's "Yes to both", 2026-12-03).
pub const ON_KEY: &str = "learning.on";

/// The most observations one pass reads.
const READ_MAX: usize = 50_000;

/// How long a report may sit seen and unopened before it is `ignored`.
const IGNORED_AFTER_MS: i64 = 24 * 3_600_000;

/// Learning is on.
#[must_use]
pub fn enabled(storage: &Storage) -> bool {
    storage.app_settings().get(ON_KEY).ok().flatten().as_deref() != Some("false")
}

/// A feed kind's lean group (the window's `groupOf`, `prefs.rs`'s
/// `GROUPS`), with `report` in place of `digest` (§7.1).
#[must_use]
pub fn group_of(kind: &str) -> &'static str {
    match kind {
        "finished" | "ended" | "stopped" | "reviewed" | "archived" | "worked" => "finish",
        "failed" | "crashed" | "restarted" => "failure",
        "answered" | "asks" | "needs" => "need",
        "switch" | "switch_failed" => "switch",
        "quota" | "reset" | "renewal" | "credits" | "runway" => "usage",
        "message" => "pool",
        "agent_digest" | "bot_report" | "digest" => "report",
        "watch" => "watch",
        k if k.starts_with("task_") => "task",
        _ => "mac",
    }
}

/// An act about a post or a notice: on its project when it names one
/// (an entity, so "cares about" can be learned), else on its group.
pub fn record_about(
    storage: &Storage,
    signal: &str,
    surface: &str,
    kind: &str,
    project: Option<&str>,
    now_ms: i64,
) -> bool {
    let grp = group_of(kind);
    let (subject_kind, subject_id) = project
        .filter(|p| juggler_core::storage::memory::code_like(p, 128))
        .map_or(("group", grp), |p| ("project", p));
    record_in(
        storage,
        &Act {
            signal,
            surface,
            subject_kind,
            subject_id,
            grp: Some(grp),
            report_id: None,
        },
        now_ms,
    )
}

/// A Bot question ended (§7.1 `asked`): one observation per entity it
/// resolved to (its scope, the projects of the records it cited), ids
/// only, never the question's words.
pub fn asked(
    storage: &Storage,
    scope: Option<&crate::features::bot::dto::BotScope>,
    rows: &[crate::features::ai::tools::Row],
    now_ms: i64,
) -> usize {
    use crate::features::bot::dto::BotScopeKind;
    let mut about: Vec<(&str, &str)> = Vec::new();
    if let Some(scope) = scope {
        let kind = match scope.kind {
            BotScopeKind::Session => "session",
            BotScopeKind::App => "app",
            BotScopeKind::Project => "project",
            BotScopeKind::Pool => "pool",
            BotScopeKind::Account => "account",
        };
        about.push((kind, scope.id.as_str()));
    }
    for row in rows {
        if let Some(project) = row.project_id.as_deref()
            && !about.contains(&("project", project))
        {
            about.push(("project", project));
        }
    }
    about
        .into_iter()
        .filter(|(kind, id)| {
            record_in(
                storage,
                &Act {
                    signal: "asked",
                    surface: "bot",
                    subject_kind: kind,
                    subject_id: id,
                    grp: None,
                    report_id: None,
                },
                now_ms,
            )
        })
        .count()
}

/// 0.5.7: a session or a project opened from the rail (`rail`), or a
/// session gone to in its app (`goto`), or pinned to the rail or unpinned
/// (`signal`): one act about it, and one about its project, so what the
/// user works on is learned (§7.1). Ids only. How many were recorded.
pub fn record_entity(
    storage: &Storage,
    signal: &str,
    surface: &str,
    (kind, id): (&str, &str),
    project: Option<&str>,
    now_ms: i64,
) -> usize {
    let mut about = vec![(kind, id)];
    if let Some(project) = project.filter(|p| kind != "project" || *p != id) {
        about.push(("project", project));
    }
    about
        .into_iter()
        .filter(|(kind, id)| {
            !id.is_empty()
                && id.len() <= 128
                && record_in(
                    storage,
                    &Act {
                        signal,
                        surface,
                        subject_kind: kind,
                        subject_id: id,
                        grp: None,
                        report_id: None,
                    },
                    now_ms,
                )
        })
        .count()
}

/// One act, as code records it.
#[derive(Clone, Copy, Debug)]
pub struct Act<'a> {
    /// The signal (§7.1's closed set).
    pub signal: &'a str,
    /// Where it happened.
    pub surface: &'a str,
    /// What it is about: `session`, `project`, `group`…
    pub subject_kind: &'a str,
    /// Its id, or the group's code.
    pub subject_id: &'a str,
    /// The feed group.
    pub grp: Option<&'a str>,
    /// The report it was about.
    pub report_id: Option<&'a str>,
}

/// Records `act` while learning is on (a refusal or a storage failure is
/// logged and dropped: an act never fails for it). `true` when recorded.
pub fn record_in(storage: &Storage, act: &Act<'_>, now_ms: i64) -> bool {
    if !enabled(storage) {
        return false;
    }
    let observation = Observation {
        seq: 0,
        at_ms: now_ms,
        signal: act.signal.to_owned(),
        surface: act.surface.to_owned(),
        subject_kind: act.subject_kind.to_owned(),
        subject_id: act.subject_id.to_owned(),
        grp: act.grp.map(str::to_owned),
        report_id: act.report_id.map(str::to_owned),
    };
    storage
        .observations()
        .append(&observation)
        .inspect_err(|error| tracing::debug!(%error, "learning: an act wasn't recorded"))
        .is_ok()
}

/// [`record_in`] on the app's store.
pub fn record(state: &AppState, act: &Act<'_>) -> bool {
    let now = crate::commands::now_millis();
    state
        .storage
        .lock()
        .is_ok_and(|storage| record_in(&storage, act, now))
}

/// What a pass did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Passed {
    /// Reports marked ignored.
    pub ignored: usize,
    /// Preferences written (new or a new version).
    pub written: usize,
    /// Preferences forgotten by decay.
    pub decayed: usize,
}

/// Local time minus UTC now, ms.
fn offset_ms(now_ms: i64) -> i64 {
    jiff::Timestamp::from_millisecond(now_ms).map_or(0, |ts| {
        i64::from(
            crate::features::schedule::zone::local()
                .to_offset(ts)
                .seconds(),
        ) * 1_000
    })
}

/// The idle pass (§7.2): the reports seen and left become `ignored`, the
/// preferences are derived and written, and those that decayed are
/// forgotten. Nothing while learning is off.
///
/// # Errors
///
/// Storage.
pub fn pass_in(
    storage: &Storage,
    writer: &KindWriter,
    now_ms: i64,
    offset_ms: i64,
) -> Result<Passed, juggler_core::error::CoreError> {
    pass_keys(storage, writer, now_ms, offset_ms).map(|(passed, _)| passed)
}

/// [`pass_in`], and the subject keys it wrote (for the world model's
/// link, [`pass`]).
fn pass_keys(
    storage: &Storage,
    writer: &KindWriter,
    now_ms: i64,
    offset_ms: i64,
) -> Result<(Passed, Vec<String>), juggler_core::error::CoreError> {
    let mut out = Passed::default();
    let mut keys: Vec<String> = Vec::new();
    if !enabled(storage) {
        return Ok((out, keys));
    }
    for report in storage.bot_reports().ignored(now_ms - IGNORED_AFTER_MS)? {
        // Once each: the report counts as opened after it.
        storage.bot_reports().mark_opened(&report.id, now_ms)?;
        record_in(
            storage,
            &Act {
                signal: "ignored",
                surface: "report",
                subject_kind: "group",
                subject_id: "report",
                grp: Some("report"),
                report_id: Some(&report.id),
            },
            now_ms,
        );
        out.ignored += 1;
    }
    let observations = storage.observations().since(0, READ_MAX)?;
    let derived = derive::derive(&observations, now_ms, offset_ms);
    // 0.5.7 (class F, must 2 and 3: "You follow proj-7966…" was said to
    // the user): a followed project is said by its name, never its id.
    let names = crate::features::projects::names(storage);
    let memory = storage.memory();
    let io = |error: juggler_core::storage::memory::MemoryError| {
        juggler_core::error::CoreError::Io(error.to_string())
    };
    for one in &derived {
        // One the projects don't hold keeps its id (never a project the
        // user can open by name).
        let name = names
            .get(&one.subject_id)
            .map_or(one.subject_id.as_str(), String::as_str);
        let key = one.key();
        let current = memory.current(&key).map_err(io)?;
        let same = current.as_ref().is_some_and(|record| {
            // One written before its name was said (or since renamed) is
            // written again.
            record.text == derive::label(one, name)
                && record.payload.get("stance") == serde_json::to_value(one.stance).ok().as_ref()
                && record
                    .payload
                    .get("band")
                    .and_then(serde_json::Value::as_str)
                    == Some(one.band())
                && record.tier == tier_of(one)
        });
        if same {
            continue;
        }
        let record = record_of(one, name, now_ms);
        memory
            .remember(
                writer,
                &crate::features::ai::memory::RedactionSecrets,
                &record,
                now_ms,
            )
            .map_err(io)?;
        out.written += 1;
        keys.push(key);
    }
    // Decay: what no longer holds is forgotten (it was never the user's).
    let written = memory
        .current_of_kind(Kind::Observed, None, 500)
        .map_err(io)?;
    let mut decayed: Vec<&str> = Vec::new();
    for record in &written {
        let parts: Vec<&str> = record.subject_key.splitn(4, ':').collect();
        let [_, kind, id, grp] = parts.as_slice() else {
            continue;
        };
        let key = (
            (*kind).to_owned(),
            (*id).to_owned(),
            (*grp != "-").then(|| (*grp).to_owned()),
        );
        let still = derived.iter().any(|d| d.key() == record.subject_key)
            || derive::confidence_now(&observations, &key, now_ms, offset_ms)
                .is_some_and(|c| c >= derive::FORGET_BELOW);
        if !still {
            decayed.push(&record.subject_key);
        }
    }
    // AJ-E3819 R7 (N7): one transaction and one index rebuild for all.
    if !decayed.is_empty() {
        memory
            .forget_many(&decayed, &Actor::App, now_ms)
            .map_err(io)?;
        out.decayed += decayed.len();
    }
    Ok((out, keys))
}

/// The learning module's writer, taken from the app's writers once.
static WRITER: std::sync::OnceLock<Option<KindWriter>> = std::sync::OnceLock::new();

fn writer(state: &AppState) -> Option<&'static KindWriter> {
    WRITER
        .get_or_init(|| state.memory_writers.take_learning())
        .as_ref()
}

/// A derived preference's memory record (§7.2): kind `observed`, by the
/// app, its label and why code-written, ids, codes and numbers only; a
/// followed entity said by `name`.
#[must_use]
pub fn record_of(one: &derive::Derived, name: &str, now_ms: i64) -> NewRecord {
    let mut payload = serde_json::to_value(one).unwrap_or_default();
    if let Some(map) = payload.as_object_mut() {
        map.insert("band".into(), one.band().into());
        map.insert("why".into(), derive::why(one).into());
    }
    NewRecord {
        subject_key: one.key(),
        kind: Kind::Observed,
        scope: Scope::Global,
        tier: tier_of(one),
        priority: Priority::Normal,
        authority: Authority::App,
        source: SourceKind::Observation,
        source_id: None,
        engine: None,
        confidence: one.confidence,
        as_of_ms: now_ms,
        source_rev: None,
        text: RecordText::Trusted(derive::label(one, name)),
        payload,
        expires_ms: None,
        entities: Vec::new(),
    }
}

/// D-173: short until seen on enough days, then long.
fn tier_of(one: &derive::Derived) -> Tier {
    if one.long() { Tier::Long } else { Tier::Short }
}

/// [`pass_in`] on the app's store, with the learning writer.
pub fn pass(state: &Arc<AppState>) -> Passed {
    let Some(writer) = writer(state) else {
        return Passed::default();
    };
    let now = crate::commands::now_millis();
    state.storage.lock().map_or_else(
        |_| Passed::default(),
        |storage| {
            let (passed, keys) = pass_keys(&storage, writer, now, offset_ms(now))
                .inspect_err(|error| tracing::debug!(%error, "learning: the pass stopped"))
                .unwrap_or_default();
            link_written(state, &storage, &keys, now);
            // Bot memory v2 §10a: each act an Event, each thing acted on
            // a behaviour Pattern.
            let _ = behaviour::pass(state, &storage, now);
            passed
        },
    )
}

/// 0.5.6 (the coordinator's proof): each record the pass wrote, linked
/// into the world model by its writer as the one-time link does
/// (`ai::world::link`), so the Memory screen counts it as Noticed and the
/// walk reaches it. The pass wrote unlinked, and the one-time link of
/// older records had already run, so neither ever saw one.
///
/// 0.5.7 (ADR-0042 §7.2): its `memory` node is `about` its project, and
/// what it says becomes world nodes beside it
/// ([`crate::features::ai::world::link::observed_batch`]: the user's
/// behaviour, preference or rule), each `derived_from` it so its forget
/// takes them. A record written before 0.5.7 (no preference or rule node
/// yet) is linked again on the next pass.
fn link_written(state: &AppState, storage: &Storage, keys: &[String], now: i64) {
    use crate::features::ai::world::link;
    use juggler_core::storage::memory::world::observed_key;
    let (Some(graph), Some(writer)) = (state.world.graph(), state.world.writer(state)) else {
        return;
    };
    if !storage.world().installed() {
        return;
    }
    let snap = graph.snapshot().ok();
    let mut records: Vec<juggler_core::storage::memory::Record> = keys
        .iter()
        .filter_map(|key| storage.memory().current(key).ok().flatten())
        .collect();
    if let Some(snap) = snap.as_deref() {
        let unlinked = storage
            .memory()
            .current_of_kind(Kind::Observed, None, 500)
            .unwrap_or_default()
            .into_iter()
            .filter(|record| {
                !keys.contains(&record.subject_key)
                    && ["preference", "rule"].iter().all(|kind| {
                        snap.id_of(&observed_key(kind, &record.subject_id))
                            .is_none()
                    })
            });
        records.extend(unlinked);
    }
    let mut batch = gyrus::Batch::new();
    for record in &records {
        if let Some(part) = link::stored_batch(record, &link::observed_entities(record)) {
            batch.ops.extend(part.ops);
        }
        if let Some(part) = link::observed_batch(record) {
            batch.ops.extend(part.ops);
        }
    }
    if !batch.is_empty()
        && let Err(error) = storage.memory().write_world(
            writer,
            &crate::features::ai::memory::RedactionSecrets,
            graph,
            &batch,
            now,
        )
    {
        tracing::debug!(%error, "learning: the link stopped");
    }
}

/// One observed preference forgotten (§7.4): its record (every version),
/// the observations behind it, and an `unlearn` so the same subject and
/// group isn't learned again for 90 days.
///
/// # Errors
///
/// Storage.
pub fn forget_one(
    storage: &Storage,
    subject_key: &str,
    now_ms: i64,
) -> Result<bool, juggler_core::error::CoreError> {
    let parts: Vec<&str> = subject_key.splitn(4, ':').collect();
    let [_, kind, id, grp] = parts.as_slice() else {
        return Ok(false);
    };
    storage
        .memory()
        .forget(subject_key, &Actor::User, now_ms)
        .map_err(|error| juggler_core::error::CoreError::Io(error.to_string()))?;
    storage.observations().delete_subject(kind, id)?;
    // The unlearn is kept even with learning off: it is the user's word.
    storage.observations().append(&Observation {
        seq: 0,
        at_ms: now_ms,
        signal: "unlearn".to_owned(),
        surface: "memory".to_owned(),
        subject_kind: (*kind).to_owned(),
        subject_id: (*id).to_owned(),
        grp: (*grp != "-").then(|| (*grp).to_owned()),
        report_id: None,
    })?;
    Ok(true)
}

/// Forget what Bot learned (§7.5): every observation and every observed
/// record (all versions, its entities and index entries), and (Bot memory
/// v2, 0.5.10) every Event and Pattern learning recorded and every
/// reflection Bot wrote itself, with
/// `secure_delete` on, the index rebuilt and the WAL truncated by the
/// store's forget path. How many records.
///
/// # Errors
///
/// Storage.
pub fn forget_learned(
    storage: &Storage,
    now_ms: i64,
) -> Result<usize, juggler_core::error::CoreError> {
    let io = |error: juggler_core::storage::memory::MemoryError| {
        juggler_core::error::CoreError::Io(error.to_string())
    };
    let mut n = 0;
    loop {
        let page = storage
            .memory()
            .current_of_kind(Kind::Observed, None, 200)
            .map_err(io)?;
        if page.is_empty() {
            break;
        }
        // AJ-E3819 R7 (N7): a page at a time, one transaction and one
        // index rebuild each, never one per record.
        let keys: Vec<&str> = page.iter().map(|r| r.subject_key.as_str()).collect();
        storage
            .memory()
            .forget_many(&keys, &Actor::User, now_ms)
            .map_err(io)?;
        n += keys.len();
    }
    storage.observations().delete_all()?;
    // Bot memory v2 (§10a, 0.5.10): what Bot learned in the world model
    // too, in every sort: the Events and Patterns learning records, and
    // every reflection Bot wrote itself.
    let events = crate::features::ai::memory::events_from(MODULE);
    storage
        .memory()
        .forget_world(
            &juggler_core::storage::memory::WorldForget {
                model: true,
                events: &events,
                ..juggler_core::storage::memory::WorldForget::default()
            },
            &Actor::User,
            now_ms,
            None,
        )
        .map_err(io)?;
    Ok(n)
}

/// The module name learning's event kinds declare as their source.
pub const MODULE: &str = "learning";

/// Turns learning on or off; off with `forget` also forgets what Bot
/// learned (the sheet's box, ticked by default).
///
/// # Errors
///
/// Storage.
pub fn set_on(
    storage: &Storage,
    on: bool,
    forget: bool,
    now_ms: i64,
) -> Result<(), juggler_core::error::CoreError> {
    storage
        .app_settings()
        .set(ON_KEY, if on { "true" } else { "false" })?;
    if !on && forget {
        forget_learned(storage, now_ms)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "learning_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "resplit_large_tests.rs"]
mod resplit_large_tests;

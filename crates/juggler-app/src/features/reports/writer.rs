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

use super::check::{self, Rules, Verdict};
use super::model::kept;
pub use super::model::{
    Draft, Drafted, Drafter, NeedLine, PROMPT_VERSION, ReportCite, ReportSentence, Seed, Store,
    Written,
};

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
    // §2.1 (amended): the delta against the previous report; nothing new,
    // no report at all.
    // AJ-E3878: a session whose agent answered its note is evidence.
    let mut seed = seed
        .clone()
        .since(previous(store, now_ms)?)
        .with_notes_marked();
    seed.openers.extend(openers_today(store, now_ms, zone)?);
    let seed = &seed;
    // An agent's answered progress note is its own account of the window
    // (D-196): a report is written for it even when nothing else is news.
    let noted = seed
        .outcomes
        .iter()
        .any(|o| o.noted && seed.in_scope(&o.id));
    if !seed.outcomes.is_empty() && seed.news().is_empty() && !noted {
        return Ok(Written::Nothing);
    }
    begin(store, seed, id, now_ms)?;
    let measured: Vec<(u32, u32)> = seed
        .groups()
        .iter()
        .filter_map(|g| g.progress.as_ref().map(|p| (p.done, p.total)))
        .collect();
    let facts = super::facts::Facts::of_seed(seed);
    let rules = Rules {
        facts: Some(&facts),
        window: (seed.due.start_ms, seed.due.end_ms),
        zone,
        scope: &seed.scope,
        failure_first: seed.failure_first(),
        secrets,
        outcomes: &seed.outcomes,
        needs: seed.needs().len(),
        measured: &measured,
        lang: seed.reader.lang,
    };
    let (tries, last) = match drafted(drafter, seed, &rules) {
        Ok(tried) => tried,
        Err((code, failed_at)) => return refuse(store, id, code, failed_at, &[], now_ms),
    };
    let dropped = drop_codes(last.as_ref());
    let Some((draft, verdict)) = last.filter(|(_, verdict)| verdict.posted) else {
        // D-182 for reports: the model's two drafts didn't check out, so
        // code's own lines (true of their records by construction) are
        // posted, with no model named; a gap only when there's no news.
        if let Some((draft, verdict)) = code_lines(seed, zone, &rules) {
            return post(store, seed, id, &draft, &verdict, tries, now_ms);
        }
        return refuse(store, id, "check", tries, &dropped, now_ms);
    };
    post(store, seed, id, &draft, &verdict, tries, now_ms)
}

/// The report in code's words alone: one line a news record (the
/// single-call drafter's lines, D-172), checked like any draft; `None`
/// when there's no news or (never by construction) they don't pass.
fn code_lines(seed: &Seed, zone: &TimeZone, rules: &Rules<'_>) -> Option<(Draft, Verdict)> {
    let news = super::single::records(seed);
    if news.is_empty() {
        return None;
    }
    let sentences: Vec<check::Sentence> = super::single::lines(seed, &news, zone)
        .iter()
        .map(|line| check::Sentence {
            text: line.text.clone(),
            rows: super::single::rows_of(&line.cites, &news),
        })
        .collect();
    let mut verdict = check::check(&sentences, rules);
    if !verdict.posted || verdict.kept.is_empty() || !verdict.dropped.is_empty() {
        return None;
    }
    verdict.fell_back = sentences.len();
    let draft = Draft {
        records_checked: u32::try_from(news.len()).unwrap_or(u32::MAX),
        sentences,
        ..Draft::default()
    };
    Some((draft, verdict))
}

/// How far back a told item counts as told (0.5.7, found on Dev: "“Desktop
/// Jive GUI” looks stuck" was told at 7:35, then again at 7:50, as only
/// the newest report was read).
pub const TOLD_FOR_MS: i64 = 2 * 3_600_000;

/// What the reports posted in the last [`TOLD_FOR_MS`] told, as `(record
/// id, its state then)`: their needs lines and their cited records.
///
/// # Errors
///
/// Storage.
pub fn previous(store: &dyn Store, now_ms: i64) -> Result<Vec<(String, String)>, CoreError> {
    let mut out = Vec::new();
    store.with(&mut |storage| {
        let recent = storage
            .bot_reports()
            .page(None, now_ms, 20)?
            .into_iter()
            .filter(|row| row.state == "posted" && row.window_end_ms >= now_ms - TOLD_FOR_MS);
        for row in recent {
            let needs: Vec<NeedLine> = serde_json::from_str(&row.needs).unwrap_or_default();
            let cites: Vec<ReportCite> = serde_json::from_str(&row.cites).unwrap_or_default();
            out.extend(
                needs
                    .into_iter()
                    .filter(|n| n.key != "working")
                    .map(|n| (n.session_id, n.key))
                    .chain(cites.into_iter().filter_map(|c| Some((c.id, c.state?)))),
            );
        }
        Ok(())
    })?;
    out.sort();
    out.dedup();
    Ok(out)
}

/// The openers of the sentences posted today, before `now_ms`.
///
/// # Errors
///
/// Storage.
pub fn openers_today(
    store: &dyn Store,
    now_ms: i64,
    zone: &TimeZone,
) -> Result<Vec<String>, CoreError> {
    let day = crate::features::digest::clock::day_start(now_ms, zone);
    let mut out = Vec::new();
    store.with(&mut |storage| {
        for row in storage.bot_reports().page(None, now_ms, 50)? {
            if row.state != "posted" || row.window_end_ms < day {
                continue;
            }
            let said: Vec<ReportSentence> =
                serde_json::from_str(&row.sentences).unwrap_or_default();
            out.extend(said.iter().map(|s| super::outcome::opener(&s.text)));
        }
        Ok(())
    })?;
    Ok(out)
}

/// The report's row, `writing`, in the Reports topic.
fn begin(store: &dyn Store, seed: &Seed, id: &str, now_ms: i64) -> Result<(), CoreError> {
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
    })
}

/// The tries made and the last draft with its verdict.
type Tried = (u32, Option<(Draft, Verdict)>);

/// Drafts, checks, and drafts once more with the reasons when the first
/// doesn't pass (§5.3); the tries and the last draft with its verdict, or
/// the drafter's failure code.
fn drafted(
    drafter: &dyn Drafter,
    seed: &Seed,
    rules: &Rules<'_>,
) -> Result<Tried, (&'static str, u32)> {
    let mut tries = 0_u32;
    let mut told: Option<String> = None;
    let mut last: Option<(Draft, Verdict)> = None;
    for attempt in 0..2 {
        tries += 1;
        let draft = match drafter.draft(seed, told.as_deref()) {
            Drafted::Draft(draft) => draft,
            Drafted::Failed(code) => return Err((code, tries)),
        };
        let mut verdict = check::check(&draft.sentences, rules);
        // Code's lines are English: another reader gets them only on the
        // last try, the first drafted again with its reasons (0.5.9, the
        // report-day gate: Rosa's German report was posted in English).
        let last_try = attempt == 1;
        if !draft.fallbacks.is_empty()
            && (rules.lang == crate::features::bot::dto::BotLang::En || last_try)
        {
            verdict = fall_back(&draft, &verdict, rules);
        }
        // §5.3: more than half dropped, by either check, posts nothing
        // (an empty sentence, rule 11, is no fault of the facts).
        let total = draft.sentences.len() + draft.unchecked;
        let faults = verdict
            .dropped
            .iter()
            .filter(|(_, why)| *why != check::Dropped::Empty)
            .count();
        if (faults + draft.unchecked) * 2 > total {
            verdict.posted = false;
        }
        let posted = verdict.posted;
        // Another reader's dropped sentence is drafted again rather than
        // left out, or posted in code's English, on the first try.
        let redo = !last_try
            && rules.lang != crate::features::bot::dto::BotLang::En
            && !draft.fallbacks.is_empty()
            && !verdict.dropped.is_empty();
        told = Some(verdict.told());
        last = Some((draft, verdict));
        if posted && !redo {
            break;
        }
    }
    Ok((tries, last))
}

/// D-172: each sentence that failed the check replaced by its draft line
/// (true of its records by construction), then the whole checked again.
fn fall_back(draft: &Draft, verdict: &Verdict, rules: &Rules<'_>) -> Verdict {
    let failed = |at: usize| verdict.dropped.iter().any(|(d, _)| *d == at);
    // A fallback only adds a record no kept sentence already tells (the
    // report-day gate: code's line for "export-bookings" was posted twice,
    // once as a dropped sentence's fallback, once as the brief's repair).
    // A record is told when a kept sentence names it as written (one that
    // only cites it, "Its agent says …", tells its note, not its outcome).
    let mut kept: Vec<&str> = draft
        .sentences
        .iter()
        .enumerate()
        .filter(|(at, _)| !failed(*at))
        .map(|(_, s)| s.text.as_str())
        .collect();
    // A need is told once (NA1): a record that waits on the user, cited by
    // a kept sentence, is told; the check holds every sentence that cites
    // a need to say its state. By record id, never by words.
    let need = |id: &str| rules.outcomes.iter().any(|o| o.id == id && o.is_need());
    let mut needs_told: Vec<&str> = draft
        .sentences
        .iter()
        .enumerate()
        .filter(|(at, _)| !failed(*at))
        .flat_map(|(_, s)| s.rows.iter().map(|row| row.id.as_str()))
        .filter(|id| need(id))
        .collect();
    let mut merged: Vec<check::Sentence> = Vec::new();
    for (at, sentence) in draft.sentences.iter().enumerate() {
        match draft.fallbacks.get(at) {
            Some(line) if failed(at) => {
                // NA1: a session with no title of its own is named in the
                // sentences by its outcome's name ("shop · started 2:05
                // AM"), never its row's title: its fallback was posted
                // beside the sentence that already told it. An empty name
                // tells nothing.
                let told = |row: &crate::features::ai::tools::Row| {
                    if needs_told.contains(&row.id.as_str()) {
                        return true;
                    }
                    let outcome = rules.outcomes.iter().find(|o| o.id == row.id);
                    [Some(row.title.as_str()), outcome.map(|o| o.name.as_str())]
                        .into_iter()
                        .flatten()
                        .filter(|name| !name.trim().is_empty())
                        .any(|name| kept.iter().any(|k| k.contains(name)))
                };
                if line.rows.len() == 1 && line.rows.iter().all(told) {
                    continue;
                }
                kept.push(line.text.as_str());
                needs_told.extend(
                    line.rows
                        .iter()
                        .map(|row| row.id.as_str())
                        .filter(|id| need(id)),
                );
                merged.push(line.clone());
            }
            _ => merged.push(sentence.clone()),
        }
    }
    let mut again = check::check(&merged, rules);
    again.fell_back = verdict.dropped.len();
    again.fell_back_codes = verdict.dropped.iter().map(|(_, why)| why.code()).collect();
    again
}

/// Why the last draft didn't pass, as codes for the log.
fn drop_codes(last: Option<&(Draft, Verdict)>) -> Vec<&'static str> {
    last.map_or_else(Vec::new, |(_, verdict)| {
        let mut codes: Vec<&'static str> =
            verdict.dropped.iter().map(|(_, why)| why.code()).collect();
        if verdict.kept.is_empty() && verdict.dropped.is_empty() {
            codes.push("no_sentence");
        }
        if verdict.emphasis_missed {
            codes.push("emphasis");
        }
        codes
    })
}

/// Posts the checked report: its code-written lines, its sentences and
/// cites, logged with codes and counts.
fn post(
    store: &dyn Store,
    seed: &Seed,
    id: &str,
    draft: &Draft,
    verdict: &Verdict,
    tries: u32,
    now_ms: i64,
) -> Result<Written, CoreError> {
    let (sentences, cites) = kept(&verdict.kept, seed);
    let lines = seed.lines();
    // Briefings §7: the window's groups, stored beside the sentences (the
    // readers that don't know them yet keep working).
    let groups = seed.groups();
    let mut posted = false;
    store.with(&mut |storage| {
        if let Some(job) = &draft.job_id {
            storage.bot_reports().set_job(id, job)?;
        }
        posted = storage.bot_reports().post(
            id,
            &PostedReport {
                needs: &json(&lines),
                sentences: &json(&sentences),
                cites: &json(&cites),
                digest_subject: seed.digest_subject.as_deref(),
                // Never fewer than it cites: a report that cites anything
                // never says it checked 0 records (NA1, 12:11).
                records_checked: i64::from(draft.records_checked)
                    .max(i64::try_from(cites.len()).unwrap_or(i64::MAX)),
                engine: draft.model.as_deref(),
                prefs_rev: None,
                has_agent_words: draft.has_agent_words,
                groups: &json(&groups),
                now_ms,
            },
        )?;
        log(
            storage,
            "posted",
            serde_json::json!({
                // 0.5.7: which report, and whether the model wrote it or
                // code's lines stood in (D-182; `fell_back`: how many).
                "report": id,
                "by": if draft.model.is_some() { "model" } else { "code" },
                "drafts": tries,
                "kept": verdict.kept.len(),
                "dropped": verdict.dropped.len(),
                "drop_codes": verdict.dropped.iter().map(|(_, why)| why.code()).collect::<Vec<_>>(),
                "fell_back": verdict.fell_back,
                "fell_back_codes": verdict.fell_back_codes,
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
            serde_json::json!({ "report": id, "code": code, "drafts": tries, "drop_codes": dropped }),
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

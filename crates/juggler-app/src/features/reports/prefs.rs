//! Report preferences (ADR-0042 §6): `preference` records with the slot
//! `report` on the memory store, stated by the user (authority user,
//! confidence 1), supersede-only, forgettable, one current record per
//! slot and scope (`report:<slot>:<scope>`), their labels setting names so
//! they travel as settings in backups.
//!
//! | Slot | What code does with it |
//! |---|---|
//! | `scope_only` / `scope_skip` | filters the run's records; the check's scope rule |
//! | `active_hours` | the report's quiet window |
//! | `times` | the `Calendar` rows |
//! | `triggers` | the trigger state (each on or off; progress fewer or more) |
//! | `emphasis` | the writer's instructions; the check's emphasis rule |
//! | `length` | the summary's sentence cap (1, 3 or 5) |
//! | `daily_cap` | the trigger state's cap |
//!
//! **Code checks every field** ([`check()`]) before anything is kept or a
//! card is shown: the slot in the closed set, a subject an id (never
//! words), a time read by code, a value in the slot's range. **Only the
//! user's Save writes** (`report_prefs_save`); Bot never changes one.

use juggler_core::storage::Storage;
use juggler_core::storage::memory::{
    Authority, EntityKind, EntityRef, Kind, KindWriter, NewRecord, Priority, RecordText, Scope,
    SettingLabel, SourceKind, Tier,
};
use serde::{Deserialize, Serialize};

use super::check;
use crate::features::digest::scheduler::{DAILY_CAP, PROGRESS_POINTS, Prefs};
use crate::features::schedule::trigger::ClockTime;

/// The closed set of slots (§6.1).
pub const SLOTS: [&str; 8] = [
    "scope_only",
    "scope_skip",
    "active_hours",
    "times",
    "triggers",
    "emphasis",
    "length",
    "daily_cap",
];

/// The closed set of emphasis subjects (§6.1).
pub const EMPHASIS: [&str; 8] = [
    "needs", "failures", "finished", "tests", "changes", "tasks", "pools", "usage",
];

/// The most times of day.
pub const TIMES_MAX: usize = 6;

/// What a scope preference names: an id, never words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct ReportSubject {
    /// `project`, `app`, `account` or `pool`.
    pub kind: String,
    /// Its id.
    pub id: String,
    /// Its name as AI Juggler shows it (for the label).
    pub name: String,
}

/// One change, as a card or Settings asks it.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct ReportPrefChange {
    /// One of [`SLOTS`].
    pub slot: String,
    /// The record it is about (the scope slots).
    #[serde(default)]
    #[ts(optional = nullable)]
    pub subject: Option<ReportSubject>,
    /// The slot's value.
    #[ts(type = "unknown")]
    pub value: serde_json::Value,
}

/// A change that passed [`check()`]: its record's key, label and payload.
#[derive(Clone, Debug, PartialEq)]
pub struct Checked {
    /// `report:<slot>:<scope>`.
    pub key: String,
    /// The setting's name.
    pub label: SettingLabel,
    /// The slot.
    pub slot: &'static str,
    /// The checked value.
    pub value: serde_json::Value,
    /// Its subject.
    pub subject: Option<ReportSubject>,
}

/// Why a change was refused (a code; the card says it plainly).
pub type Refused = &'static str;

fn hhmm(value: &serde_json::Value) -> Option<ClockTime> {
    let (h, m) = value.as_str()?.split_once(':')?;
    let (h, m) = (h.parse::<u8>().ok()?, m.parse::<u8>().ok()?);
    (h < 24 && m < 60).then(|| ClockTime::new(h, m))
}

/// "9 AM", "5∶30 PM": a setting name holds no `:` (the ratio sign reads
/// the same).
fn said(at: ClockTime) -> String {
    let (h, suffix) = twelve_hour(at);
    if at.minute == 0 {
        format!("{h} {suffix}")
    } else {
        format!("{h}\u{2236}{:02} {suffix}", at.minute)
    }
}

fn short_name(name: &str) -> String {
    name.split_whitespace()
        .take(3)
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .filter(|c| !matches!(c, '.' | '!' | '?' | ';' | ':'))
        .take(40)
        .collect()
}

fn times_of(v: &serde_json::Value) -> Result<(serde_json::Value, String), Refused> {
    let times = v
        .get("at")
        .and_then(serde_json::Value::as_array)
        .ok_or("value")?;
    let parsed: Vec<ClockTime> = times.iter().filter_map(hhmm).collect();
    let weekdays = match v.get("days").and_then(serde_json::Value::as_str) {
        None | Some("daily") => false,
        Some("weekdays") => true,
        Some(_) => return Err("value"),
    };
    if parsed.is_empty() || parsed.len() != times.len() || parsed.len() > TIMES_MAX {
        return Err("value");
    }
    let days = if weekdays { " weekdays" } else { "" };
    let words = match parsed.as_slice() {
        [one] => format!("A report at {}{days}", said(*one)),
        [a, b] if !weekdays => format!("Reports at {}, {}", said(*a), said(*b)),
        more => format!("Reports at {} times{days}", more.len()),
    };
    Ok((v.clone(), words))
}

fn triggers_of(v: &serde_json::Value) -> Result<(serde_json::Value, String), Refused> {
    let flag = |name: &str| {
        v.get(name)
            .and_then(serde_json::Value::as_bool)
            .ok_or("value")
    };
    let (important, scheduled, progress) =
        (flag("important")?, flag("scheduled")?, flag("progress")?);
    let pace = v
        .get("pace")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("normal");
    if !matches!(pace, "fewer" | "normal" | "more") || !(important || scheduled || progress) {
        return Err("value");
    }
    let words = match (important, scheduled, progress) {
        (true, false, false) => "Reports only when something is important",
        (false, true, false) => "Reports only at their times",
        (false, false, true) => "Reports only when work adds up",
        _ => "Report triggers chosen",
    };
    Ok((v.clone(), words.to_owned()))
}

fn emphasis_of(v: &serde_json::Value) -> Result<(serde_json::Value, String), Refused> {
    let list = |name: &str| -> Result<Vec<String>, Refused> {
        v.get(name).map_or(Ok(Vec::new()), |items| {
            items
                .as_array()
                .ok_or("value")?
                .iter()
                .map(|item| {
                    item.as_str()
                        .filter(|s| EMPHASIS.contains(s))
                        .map(str::to_owned)
                        .ok_or("value")
                })
                .collect()
        })
    };
    let (more, less) = (list("more")?, list("less")?);
    if more.is_empty() && less.is_empty() {
        return Err("value");
    }
    let words = match (more.first(), less.first()) {
        (Some(m), _) => format!("Reports with more on {m}"),
        (None, Some(l)) => format!("Reports with less about {l}"),
        (None, None) => return Err("value"),
    };
    Ok((v.clone(), words))
}

/// Checks one change field by field (§6.2).
///
/// # Errors
///
/// The first field that doesn't fit: `slot`, `subject`, `value`, `label`.
pub fn check(change: &ReportPrefChange) -> Result<Checked, Refused> {
    let slot = SLOTS
        .iter()
        .find(|s| **s == change.slot)
        .copied()
        .ok_or("slot")?;
    let scoped = matches!(slot, "scope_only" | "scope_skip");
    let subject = match (&change.subject, scoped) {
        (Some(subject), true) => {
            let kinds = ["project", "app", "account", "pool"];
            if !kinds.contains(&subject.kind.as_str())
                || !juggler_core::storage::memory::code_like(&subject.id, 128)
                || subject.name.trim().is_empty()
            {
                return Err("subject");
            }
            Some(subject.clone())
        }
        (None, false) => None,
        _ => return Err("subject"),
    };
    let v = &change.value;
    let (value, label) = match slot {
        "scope_only" | "scope_skip" => {
            let name = short_name(&subject.as_ref().ok_or("subject")?.name);
            let words = if slot == "scope_only" {
                format!("Reports only about {name}")
            } else {
                format!("Reports leave out {name}")
            };
            (serde_json::Value::Null, words)
        }
        "active_hours" => {
            let from = hhmm(v.get("from").ok_or("value")?).ok_or("value")?;
            let until = hhmm(v.get("until").ok_or("value")?).ok_or("value")?;
            if from == until {
                return Err("value");
            }
            (
                v.clone(),
                format!("Reports {} to {}", said(from), said(until)),
            )
        }
        "times" => times_of(v)?,
        "triggers" => triggers_of(v)?,
        "emphasis" => emphasis_of(v)?,
        "length" => {
            let length = v
                .as_str()
                .filter(|l| matches!(*l, "short" | "normal" | "detailed"))
                .ok_or("value")?;
            let words = match length {
                "short" => "Short reports",
                "detailed" => "Detailed reports",
                _ => "Reports of normal length",
            };
            (v.clone(), words.to_owned())
        }
        _ => {
            let cap = v
                .as_u64()
                .filter(|n| (1..=u64::from(DAILY_CAP)).contains(n))
                .ok_or("value")?;
            (v.clone(), format!("At most {cap} reports a day"))
        }
    };
    let scope = subject.as_ref().map_or("all", |s| s.id.as_str());
    Ok(Checked {
        key: format!("report:{slot}:{scope}"),
        label: SettingLabel::new(&label).ok_or("label")?,
        slot,
        value,
        subject,
    })
}

/// The memory record for a checked change, from `source` (`bot_card`:
/// the card's Save; `settings`: Settings or What Bot remembers).
#[must_use]
pub fn record_of(checked: &Checked, source: SourceKind, now_ms: i64) -> NewRecord {
    let entity = checked.subject.as_ref().map_or(
        EntityRef {
            kind: EntityKind::App,
            id: crate::features::feed::commands::prefs::OWN_APP.to_owned(),
        },
        |subject| EntityRef {
            kind: EntityKind::parse(&subject.kind).unwrap_or(EntityKind::App),
            id: subject.id.clone(),
        },
    );
    NewRecord {
        subject_key: checked.key.clone(),
        kind: Kind::Preference,
        scope: Scope::Global,
        tier: Tier::Long,
        priority: Priority::Normal,
        authority: Authority::User,
        source,
        source_id: None,
        engine: None,
        confidence: 1.0,
        as_of_ms: now_ms,
        source_rev: None,
        text: RecordText::Setting(checked.label.clone()),
        payload: serde_json::json!({
            "slot": "report",
            "report_slot": checked.slot,
            "value": checked.value,
            "subject": checked.subject,
        }),
        expires_ms: None,
        entities: vec![entity],
    }
}

/// The stated preferences, as the trigger state, the writer and the check
/// read them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReportPrefs {
    /// The scope.
    pub scope: check::Scope,
    /// The times of day (none: the defaults).
    pub times: Vec<ClockTime>,
    /// Weekdays only.
    pub weekdays: bool,
    /// Active hours.
    pub active: Option<(ClockTime, ClockTime)>,
    /// The triggers and the cap.
    pub triggers: Prefs,
    /// More on these.
    pub more: Vec<String>,
    /// Less about these.
    pub less: Vec<String>,
    /// `short`, `normal`, `detailed`.
    pub length: String,
    /// Each stated record: its key and label.
    pub rows: Vec<(String, String)>,
}

impl ReportPrefs {
    /// The summary's sentence cap.
    #[must_use]
    pub fn sentences(&self) -> usize {
        match self.length.as_str() {
            "short" => 1,
            "detailed" => 5,
            _ => 3,
        }
    }
}

/// Reads the stated report preferences.
///
/// # Errors
///
/// Storage.
pub fn read(storage: &Storage) -> Result<ReportPrefs, juggler_core::storage::memory::MemoryError> {
    let mut out = ReportPrefs {
        length: "normal".to_owned(),
        ..ReportPrefs::default()
    };
    let records = storage
        .memory()
        .current_of_kind(Kind::Preference, None, 500)?;
    for record in records
        .iter()
        .filter(|r| r.payload.get("slot").and_then(serde_json::Value::as_str) == Some("report"))
    {
        let v = &record.payload["value"];
        let subject_id = record.payload["subject"]["id"].as_str().map(str::to_owned);
        match record.payload["report_slot"].as_str().unwrap_or_default() {
            "scope_only" => out.scope.only.extend(subject_id),
            "scope_skip" => out.scope.skip.extend(subject_id),
            "active_hours" => {
                out.active = hhmm(&v["from"]).zip(hhmm(&v["until"]));
            }
            "times" => {
                out.times = v["at"]
                    .as_array()
                    .map(|a| a.iter().filter_map(hhmm).collect())
                    .unwrap_or_default();
                out.weekdays = v["days"].as_str() == Some("weekdays");
            }
            "triggers" => {
                out.triggers.important = v["important"].as_bool().unwrap_or(true);
                out.triggers.scheduled = v["scheduled"].as_bool().unwrap_or(true);
                out.triggers.progress = v["progress"].as_bool().unwrap_or(true);
                out.triggers.progress_points = match v["pace"].as_str() {
                    Some("fewer") => PROGRESS_POINTS * 2,
                    Some("more") => PROGRESS_POINTS / 2,
                    _ => PROGRESS_POINTS,
                };
            }
            "emphasis" => {
                let list = |name: &str| -> Vec<String> {
                    v[name]
                        .as_array()
                        .map(|a| {
                            a.iter()
                                .filter_map(|s| s.as_str().map(str::to_owned))
                                .collect()
                        })
                        .unwrap_or_default()
                };
                out.more = list("more");
                out.less = list("less");
            }
            "length" => v.as_str().unwrap_or("normal").clone_into(&mut out.length),
            "daily_cap" => {
                out.triggers.daily_cap = v
                    .as_u64()
                    .and_then(|n| u32::try_from(n).ok())
                    .unwrap_or(DAILY_CAP);
            }
            _ => continue,
        }
        out.rows
            .push((record.subject_key.clone(), record.text.clone()));
    }
    Ok(out)
}

/// 0.5.11 (the control run on Bot's memory rows: "Reports at 3 times
/// weekdays" was all a request said of the times, while the three times
/// were set): what a report setting holds now, in words, read from the
/// stated preferences ([`read`]): every time a `times` choice sets and
/// its days, every topic of an `emphasis` one, the triggers that are on.
/// `None` for a slot whose own name already says its whole value (the
/// length, the active hours, the cap, a scope) or that isn't set.
#[must_use]
pub fn set_to(prefs: &ReportPrefs, slot: &str) -> Option<String> {
    let listed = |items: &[String], last: &str| match items {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., end] => format!("{} {last} {end}", rest.join(", ")),
    };
    match slot {
        "times" if !prefs.times.is_empty() => {
            let times: Vec<String> = prefs.times.iter().map(|t| clock(*t)).collect();
            let days = if prefs.weekdays {
                "on weekdays"
            } else {
                "every day"
            };
            Some(format!("{} {days}", listed(&times, "and")))
        }
        "emphasis" if !(prefs.more.is_empty() && prefs.less.is_empty()) => {
            let mut parts = Vec::new();
            if !prefs.more.is_empty() {
                parts.push(format!("more on {}", listed(&prefs.more, "and")));
            }
            if !prefs.less.is_empty() {
                parts.push(format!("less about {}", listed(&prefs.less, "and")));
            }
            Some(parts.join(" and "))
        }
        "triggers" => {
            let t = &prefs.triggers;
            let on: Vec<String> = [
                (t.important, "when something is important"),
                (t.scheduled, "at their times"),
                (t.progress, "when work adds up"),
            ]
            .into_iter()
            .filter(|(on, _)| *on)
            .map(|(_, words)| words.to_owned())
            .collect();
            (!on.is_empty()).then(|| format!("reports come {}", listed(&on, "or")))
        }
        _ => None,
    }
}

/// "8:30 AM", "12:00 PM": a time as the reports' schedule says it.
fn clock(at: ClockTime) -> String {
    let (h, half) = twelve_hour(at);
    format!("{h}:{:02} {half}", at.minute)
}

/// `at`'s hour on a 12-hour clock, and AM or PM.
const fn twelve_hour(at: ClockTime) -> (u8, &'static str) {
    match at.hour {
        0 => (12, "AM"),
        1..=11 => (at.hour, "AM"),
        12 => (12, "PM"),
        _ => (at.hour - 12, "PM"),
    }
}

/// Saves `changes` (each checked first, all or nothing) through the
/// memory writer. The keys written.
///
/// # Errors
///
/// A change that fails its check (nothing is written); the gate's
/// refusal; storage.
pub fn save(
    storage: &Storage,
    writer: &KindWriter,
    changes: &[ReportPrefChange],
    source: SourceKind,
    now_ms: i64,
) -> Result<Vec<String>, String> {
    let checked: Vec<Checked> = changes
        .iter()
        .map(check)
        .collect::<Result<_, _>>()
        .map_err(str::to_owned)?;
    let mut keys = Vec::new();
    for one in &checked {
        storage
            .memory()
            .remember(
                writer,
                &crate::features::ai::memory::RedactionSecrets,
                &record_of(one, source, now_ms),
                now_ms,
            )
            .map_err(|error| error.to_string())?;
        crate::features::learning::record_in(
            storage,
            &crate::features::learning::Act {
                signal: "pref_saved",
                surface: if source == SourceKind::Settings {
                    "settings"
                } else {
                    "bot"
                },
                subject_kind: one.subject.as_ref().map_or("group", |s| s.kind.as_str()),
                subject_id: one.subject.as_ref().map_or("report", |s| s.id.as_str()),
                grp: Some("report"),
                report_id: None,
            },
            now_ms,
        );
        keys.push(one.key.clone());
    }
    Ok(keys)
}

/// The module whose settings report preferences are (their memory's
/// evidence).
const MODULE: &str = "reports";
/// The registry's predicate a report preference is, about the user.
const REPORT_PREF: &str = "report_pref";

/// 0.5.10 (Bot memory v2 §10a): the report preference kept under `key`,
/// as Bot's memory: a `report_pref` State on the user's node in its
/// setting's words, said by the user's own setting; a new value closes
/// the one before.
pub fn memory_of(state: &std::sync::Arc<crate::state::AppState>, storage: &Storage, key: &str) {
    let Ok(Some(record)) = storage.memory().current(key) else {
        return;
    };
    let saved = crate::features::ai::world::stated::Saved {
        module: MODULE,
        record: key,
        version: record.as_of_ms,
        at_ms: record.as_of_ms,
    };
    crate::features::ai::world::stated::say(
        state,
        storage,
        &crate::features::ai::world::stated::state(REPORT_PREF, &record.text, &saved),
        &saved,
    );
}

/// The report preference under `key` was forgotten at `at_ms`: its memory
/// closes.
pub fn memory_forgot(
    state: &std::sync::Arc<crate::state::AppState>,
    storage: &Storage,
    key: &str,
    at_ms: i64,
) {
    let saved = crate::features::ai::world::stated::Saved {
        module: MODULE,
        record: key,
        version: at_ms,
        at_ms,
    };
    crate::features::ai::world::stated::unsay(
        state,
        storage,
        crate::features::ai::world::pack::Sort::State,
        &saved,
    );
}

/// Every report preference kept, as its memory (the one-time pass over
/// those kept before 0.5.10); how many.
pub fn memory_all(state: &std::sync::Arc<crate::state::AppState>, storage: &Storage) -> usize {
    let Ok(prefs) = read(storage) else {
        return 0;
    };
    for (key, _) in &prefs.rows {
        memory_of(state, storage, key);
    }
    prefs.rows.len()
}

#[cfg(test)]
#[path = "prefs_tests.rs"]
mod tests;

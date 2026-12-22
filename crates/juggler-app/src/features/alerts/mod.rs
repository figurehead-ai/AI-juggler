//! AJ-E611: the quota alerts: each account's five-hour and weekly alert
//! machines, stepped on every tick, and the digest and mutes they keep.

pub mod commands;
pub mod dto;
#[cfg(test)]
mod hold_tests;
pub mod runway;

use crate::features::alerts::dto::AlertEventInfo;
use crate::features::quota::alert_words::SteppedAlert;
use crate::features::quota::{QuotaInputs, alert_words, quota_display_from};

/// The per-(account, window) persisted FSM states (`alert_fsms` KV).
#[derive(Default, serde::Serialize, serde::Deserialize)]
struct AlertFsmState {
    #[serde(default)]
    five_hour: juggler_core::alerts::AlertFsm,
    #[serde(default)]
    weekly: juggler_core::alerts::AlertFsm,
}

const ALERT_FSMS_KEY: &str = "alert_fsms";

const ALERT_DIGEST_KEY: &str = "alert_digest";

pub(crate) const ALERT_MUTES_KEY: &str = "alert_mutes";

/// A window's reading's confidence, from its badge (no badge: no
/// percentage, so nothing measured).
pub(crate) fn badge_confidence(badge: Option<&str>) -> juggler_core::model::Confidence {
    match badge {
        Some("measured") => juggler_core::model::Confidence::Measured,
        Some("computed") => juggler_core::model::Confidence::Computed,
        _ => juggler_core::model::Confidence::Estimated,
    }
}

/// AJ-E611: one account's two window FSMs + its renewal-approaching
/// digest line (Req.5 — the subscription clock NEVER steps a window
/// machine). AJ-E827: pure, from what [`AlertReads`] read: it mutates only
/// the machine entry and the digest buffer, and holds no lock.
fn step_account_alerts(
    reads: &AlertReads,
    folder: &FolderReads,
    now: i64,
    entry: &mut AlertFsmState,
    digest: &mut juggler_core::alerts::Digest,
    readings: &mut Vec<runway::Reading>,
) -> Vec<SteppedAlert> {
    use juggler_core::alerts::{AlertEmission, WindowObservation};

    let mut out = Vec::new();
    let account = &folder.account;
    let id = account.id.as_str().to_owned();
    // D-62: one renewal line per Account, however many folders are on it.
    let mine = folder.inputs.signed_in_as().map(str::to_owned);
    let owner = |key: &str| reads.owners.get(key).cloned().flatten();
    let display = quota_display_from(&folder.inputs, account, now);
    // AJ-E3704 G3: its room, for the observation bus.
    if let Some((left, measured_at)) = runway::left_of(&display) {
        readings.push(runway::Reading {
            owner: mine.clone().unwrap_or_else(|| id.clone()),
            folder: id.clone(),
            left,
            measured_at,
        });
    }
    // One buffered line per distinct copy — the label changes as the
    // date nears, which is the natural dedupe key.
    if display.renewal.state == "approaching"
        && !digest.entries.iter().any(|line| {
            line.text == display.renewal.label
                && (line.key == id || (mine.is_some() && owner(&line.key) == mine))
        })
    {
        *digest = juggler_core::alerts::digest_add(digest, &id, &display.renewal.label);
        crate::usage_stats::count("renewal.warning_shown", &[]);
    }
    for (slot, window) in [
        ("five_hour", &display.five_hour),
        ("weekly", &display.weekly),
    ] {
        let Some(window) = window else { continue };
        // AJ-E2904: the window's own reading: the user's levels fire on a
        // measured or computed one, and an estimate's words say "about".
        let confidence = badge_confidence(window.badge.as_deref());
        let observation = WindowObservation {
            // AJ-E2904: the user's first and last warnings.
            levels: reads.levels,
            tte_min: display.forecast.tte_min,
            used_pct: window.percentage,
            confidence,
            resets_at_ms: window.resets_at_ms,
        };
        let machine = if slot == "five_hour" {
            &entry.five_hour
        } else {
            &entry.weekly
        };
        let (next, emission) = juggler_core::alerts::step(machine, observation, now);
        if slot == "five_hour" {
            entry.five_hour = next;
        } else {
            entry.weekly = next;
        }
        let kind = match emission {
            AlertEmission::TrayAmber { .. } => Some("tray-amber"),
            AlertEmission::Actionable { .. } => Some("actionable"),
            AlertEmission::ExhaustedNotification => Some("exhausted"),
            AlertEmission::None | AlertEmission::ResetReached => None,
        };
        if let Some(kind) = kind {
            crate::usage_stats::quota_alert(account.harness.as_str(), slot, kind);
            out.push(SteppedAlert::Quota {
                kind,
                folder: id.clone(),
                quota: alert_words::AlertQuotaInfo {
                    account_label: account.label.clone(),
                    window: slot.to_owned(),
                    left_pct: window.percentage.map(|used| (100.0 - used).max(0.0)),
                    estimate: window.percentage.is_some()
                        && confidence == juggler_core::model::Confidence::Estimated,
                    minutes_left: display.forecast.tte_min,
                    resets_at_ms: window.resets_at_ms,
                },
                credits: display.credits.clone(),
            });
        }
    }
    out
}

/// AJ-E611 Req.4: one alert evaluation pass — steps every account's
/// two window FSMs from the engine's current readings, emits AT MOST
/// the §Q5 notifications, and persists the machines. Non-actionable
/// crossings (Req.5: renewal `approaching`) batch into the hourly
/// digest; quiet hours defer without dropping. Passive by
/// construction: nothing here launches, signals, or writes any
/// Provider surface (the guardrail test pins it). `local_hour` comes
/// from the polling UI (the webview knows wall-clock local time; the
/// backend carries no tz database) — `None` defers the flush.
///
/// D-62: the machines step per folder, but the words name the folder's
/// Account (its folders share its limits); the Accounts are read only
/// when there is an alert to word.
#[must_use]
pub fn alerts_tick_inner(
    state: &std::sync::Arc<crate::state::AppState>,
    local_hour: Option<u32>,
) -> Vec<AlertEventInfo> {
    let now = juggler_core::model::Timestamp::now().millis();
    let mut readings = Vec::new();
    let stepped = step_alerts(state, now, local_hour, &mut readings, &mut Vec::new());
    publish_room(state, &readings, now);
    alert_words::word_all(state, stepped, now)
}

/// AJ-E3704 G3: each Account whose whole percent left changed since its
/// last publish, on the observation bus (the watches' "runs below", the
/// digest's room left), after the storage lock is let go.
fn publish_room(
    state: &std::sync::Arc<crate::state::AppState>,
    readings: &[runway::Reading],
    now: i64,
) {
    use crate::features::observe::{self, Observed};
    for (folder, percent) in state.runway_left.changes(readings) {
        observe::publish_for_account(state, &folder, Observed::RunwayLeft { percent }, now);
    }
}

/// One folder as the tick read it.
struct FolderReads {
    account: juggler_core::model::Account,
    inputs: QuotaInputs,
}

/// AJ-E827: everything a tick steps from, read under the storage lock in
/// short holds (one for the machines, the digest and the Accounts, then
/// one per Account for its readings); the stepping and the quota displays
/// are worked out with the lock let go.
struct AlertReads {
    folders: Vec<FolderReads>,
    /// The stored machines and digest, as read (`None`: none yet): what
    /// the write-back compares with, so a newer write is never replaced.
    machines_blob: Option<String>,
    digest_blob: Option<String>,
    /// The user's first and last warning levels (AJ-E2904).
    levels: juggler_core::alerts::Levels,
    /// The Account each folder (and each digest line's key) is signed in
    /// to, for D-62's one renewal line per Account.
    owners: std::collections::BTreeMap<String, Option<String>>,
}

fn parsed<T: serde::de::DeserializeOwned + Default>(blob: Option<&String>) -> T {
    blob.and_then(|blob| serde_json::from_str(blob).ok())
        .unwrap_or_default()
}

/// `read` under the storage lock, what its hold did added to `holds`
/// (`None`: the lock is poisoned).
fn held<T>(
    state: &crate::state::AppState,
    holds: &mut Vec<Hold>,
    read: impl FnOnce(&juggler_core::storage::Storage) -> T,
) -> Option<T> {
    let storage = state.storage.lock().ok()?;
    let since = Hold::now();
    let out = read(&storage);
    holds.push(Hold::now().since(since));
    Some(out)
}

/// One hold of the storage lock as a test measures it, 0.5.11: the work
/// done under it in this thread's CPU time (a wall clock also counted the
/// time a loaded CI runner gave other work, and failed a steady tick at
/// 60 ms whose holds were the same 15 reads), and what SQLite read under
/// it, counted with no clock (its statements, rows and engine steps: the
/// part of a hold spent waiting on the disk grows with them, and CPU time
/// leaves that wait out). The app keeps no holds (its tick passes a list
/// it drops), so it reads neither.
#[cfg(test)]
#[derive(Clone, Copy, Debug, Default)]
struct Hold {
    cpu: std::time::Duration,
    reads: juggler_core::storage::read_counts::Reads,
}

#[cfg(test)]
impl Hold {
    fn now() -> Self {
        Self {
            cpu: cpu_time::ThreadTime::now().as_duration(),
            reads: juggler_core::storage::read_counts::reads_here(),
        }
    }

    fn since(self, before: Self) -> Self {
        Self {
            cpu: self.cpu.saturating_sub(before.cpu),
            reads: self.reads.since(before.reads),
        }
    }
}

#[cfg(not(test))]
#[derive(Clone, Copy)]
struct Hold;

#[cfg(not(test))]
impl Hold {
    const fn now() -> Self {
        Self
    }

    const fn since(self, _before: Self) -> Self {
        self
    }
}

impl AlertReads {
    /// The reads, each Account's in a hold of its own: one Account's
    /// readings and week of usage is a few milliseconds; all of them at
    /// once held every other reader for a second or two (0.5.8, 0.5.10).
    fn read(state: &crate::state::AppState, now: i64, holds: &mut Vec<Hold>) -> Option<Self> {
        let (accounts, mut reads) = held(state, holds, |storage| {
            let setting = |key| storage.app_settings().get(key).ok().flatten();
            let digest_blob = setting(ALERT_DIGEST_KEY);
            let digest: juggler_core::alerts::Digest = parsed(digest_blob.as_ref());
            let owners = digest
                .entries
                .iter()
                .map(|line| {
                    let owner = storage.terms().owner(&line.key).ok().flatten();
                    (line.key.clone(), owner)
                })
                .collect();
            let reads = Self {
                folders: Vec::new(),
                machines_blob: setting(ALERT_FSMS_KEY),
                digest_blob,
                levels: crate::settings_policy::quota_levels(storage),
                owners,
            };
            (storage.accounts().list().unwrap_or_default(), reads)
        })?;
        for account in accounts {
            let inputs = held(state, holds, |storage| {
                QuotaInputs::read_own(storage, &account, now)
            })?;
            reads.owners.insert(
                account.id.as_str().to_owned(),
                inputs.signed_in_as().map(str::to_owned),
            );
            reads.folders.push(FolderReads { account, inputs });
        }
        Some(reads)
    }
}

/// [`alerts_tick_inner`]'s steps. AJ-E827: the storage lock is held only
/// briefly: to read ([`AlertReads`]), then once to write the machines and
/// the digest back (with the reset queue and the digest's flush, which
/// read and write in that one hold). Every quota display is worked out
/// and every machine stepped in between, with the lock let go. How long
/// each hold took goes to `holds`.
fn step_alerts(
    state: &std::sync::Arc<crate::state::AppState>,
    now: i64,
    local_hour: Option<u32>,
    readings: &mut Vec<runway::Reading>,
    holds: &mut Vec<Hold>,
) -> Vec<SteppedAlert> {
    let Some(reads) = AlertReads::read(state, now, holds) else {
        return Vec::new();
    };
    let stepped = step_all(&reads, now, readings);
    write_back(state, &reads, stepped, now, local_hour, holds)
}

/// What a tick stepped, to write back.
struct Stepped {
    machines: std::collections::BTreeMap<String, AlertFsmState>,
    digest: juggler_core::alerts::Digest,
    alerts: Vec<SteppedAlert>,
}

/// Every Account's machines stepped from `reads`, with no lock held.
fn step_all(reads: &AlertReads, now: i64, readings: &mut Vec<runway::Reading>) -> Stepped {
    let mut machines: std::collections::BTreeMap<String, AlertFsmState> =
        parsed(reads.machines_blob.as_ref());
    let mut digest: juggler_core::alerts::Digest = parsed(reads.digest_blob.as_ref());
    let mut alerts = Vec::new();
    for folder in &reads.folders {
        let entry = machines
            .entry(folder.account.id.as_str().to_owned())
            .or_default();
        alerts.extend(step_account_alerts(
            reads,
            folder,
            now,
            entry,
            &mut digest,
            readings,
        ));
    }
    Stepped {
        machines,
        digest,
        alerts,
    }
}

/// The stepped machines and digest written back in one hold, with the
/// reset queue and the digest's flush. R2: when another tick wrote in
/// between, its machines and digest are newer and stay, and what this
/// tick stepped from the older ones is dropped (that tick stepped and told
/// the same); the queue and the flush then run on the newer digest.
fn write_back(
    state: &crate::state::AppState,
    reads: &AlertReads,
    stepped: Stepped,
    now: i64,
    local_hour: Option<u32>,
    holds: &mut Vec<Hold>,
) -> Vec<SteppedAlert> {
    held(state, holds, |storage| {
        let setting = |key| storage.app_settings().get(key).ok().flatten();
        let stored_digest = setting(ALERT_DIGEST_KEY);
        let unchanged =
            setting(ALERT_FSMS_KEY) == reads.machines_blob && stored_digest == reads.digest_blob;
        let (mut out, digest) = if unchanged {
            if let Ok(blob) = serde_json::to_string(&stepped.machines) {
                let _ = storage.app_settings().set(ALERT_FSMS_KEY, &blob);
            }
            (stepped.alerts, stepped.digest)
        } else {
            (Vec::new(), parsed(stored_digest.as_ref()))
        };
        out.extend(queue_and_digest_events(storage, now, local_hour, digest));
        out
    })
    .unwrap_or_default()
}

/// AJ-E611 Req.4/6 tail of the alert pass: reset-queue notifications
/// (due items notify ONCE — `notified`; broken lineage goes `stale`,
/// explained) plus the hourly digest flush (muted keys drop; quiet
/// hours — a missing local hour counts as quiet — defer without
/// dropping). The next digest state is persisted here; the caller
/// receives only the events.
#[allow(
    clippy::needless_pass_by_value,
    reason = "its signature as it was in commands.rs; AJ-E2017 moved it unchanged"
)]
fn queue_and_digest_events(
    storage: &juggler_core::storage::Storage,
    now: i64,
    local_hour: Option<u32>,
    digest: juggler_core::alerts::Digest,
) -> Vec<SteppedAlert> {
    let mut out = Vec::new();
    let usage = storage.usage();
    let due = usage.pending_resumes(now).unwrap_or_default();
    // AJ-E827: the sessions are listed only when a resume is due.
    let session_ids: Vec<String> = if due.is_empty() {
        Vec::new()
    } else {
        storage
            .sessions()
            .list(None)
            .unwrap_or_default()
            .iter()
            .map(|record| record.id.as_str().to_owned())
            .collect()
    };
    for (id, session, account, _resume_at) in due {
        // 0.3.2: another app's session (`conv:…`) has no lineage here.
        if !session.starts_with("conv:") && !session_ids.contains(&session) {
            let _ = usage.set_reset_state(&id, "stale");
            continue;
        }
        out.push(SteppedAlert::ResetReached {
            own: alert_words::folder_label(storage, &account),
            place: alert_words::session_place(storage, &session),
            folder: account,
        });
        let _ = usage.set_reset_state(&id, "notified");
    }

    let muted: Vec<String> = storage
        .app_settings()
        .get(ALERT_MUTES_KEY)
        .ok()
        .flatten()
        .and_then(|blob| serde_json::from_str(&blob).ok())
        .unwrap_or_default();
    let quiet_hours = crate::settings_policy::quiet_hours(storage);
    let quiet_hour = local_hour.is_none_or(|hour| quiet_hours.contains(hour));
    let (next_digest, flushed) = if quiet_hour {
        (digest.clone(), Vec::new())
    } else {
        juggler_core::alerts::digest_flush_with(
            &digest,
            now,
            &muted,
            local_hour.unwrap_or(12),
            quiet_hours,
        )
    };
    for entry in flushed {
        out.push(SteppedAlert::Worded(AlertEventInfo {
            kind: "digest".to_owned(),
            account: entry.key.clone(),
            text: entry.text,
            at_ms: now,
            quota: None,
        }));
    }
    if let Ok(blob) = serde_json::to_string(&next_digest) {
        let _ = storage.app_settings().set(ALERT_DIGEST_KEY, &blob);
    }
    out
}

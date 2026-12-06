//! AJ-E1407: "Can this Mac take another session?", per launch setting,
//! from this Mac's health now and the setting's measured footprints.

#[allow(
    clippy::wildcard_imports,
    reason = "the machine health module's own types and helpers"
)]
use super::*;

/// Before 3 footprints exist, a launch is assumed to take this much.
pub(crate) const UNMEASURED_PROJECTION: u64 = 1_000_000_000;
/// Projections need this many footprints of the launch setting.
pub(crate) const MIN_FOOTPRINTS: u32 = 3;

/// "Can this Mac take another session?" for one launch setting (AJ-E1407).
#[derive(Clone, PartialEq, Debug, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct MachineAdviceInfo {
    /// The launch setting.
    pub recipe_id: String,
    /// `ok` | `tight` | `no`.
    pub verdict: String,
    /// The verdict in words ("This Mac can take another session").
    pub words: String,
    /// Why, in words; empty for a plain OK.
    pub reasons: Vec<String>,
    /// What a session of this setting is expected to take, bytes.
    #[ts(type = "number")]
    pub projected_bytes: u64,
    /// How many of this setting's sessions the projection learned from;
    /// 0 = not measured yet (the default is used).
    pub based_on: u32,
    /// The heaviest running session, when closing it would help.
    pub relief_session_id: Option<String>,
    /// Memory that closing it would free, bytes.
    #[ts(type = "number | null")]
    pub relief_bytes: Option<u64>,
}

/// Pure (AJ-E1407 Req.1–2): the verdict for one setting on this Mac.
#[must_use]
#[allow(clippy::cast_precision_loss, reason = "shares for display")]
pub fn advise(
    machine: &MachineHealthInfo,
    recipe_id: &str,
    footprint: Option<&juggler_core::storage::FootprintStats>,
    heaviest: Option<(&str, u64)>,
) -> MachineAdviceInfo {
    let measured = footprint.filter(|stats| stats.count >= MIN_FOOTPRINTS);
    let projected = measured.map_or(UNMEASURED_PROJECTION, |stats| stats.median_peak_rss);
    let based_on = measured.map_or(0, |stats| stats.count);
    let total = machine.memory_total.max(1) as f64;
    let after = machine.memory_available.saturating_sub(projected);
    let after_share = after as f64 / total;
    let mut no = Vec::new();
    let mut tight = Vec::new();
    match machine.pressure.as_deref() {
        Some("critical") => no.push("macOS reports critical memory pressure".to_string()),
        Some("warning") => tight.push("macOS reports memory pressure".to_string()),
        _ => {}
    }
    if machine.sampled && machine.memory_total > 0 {
        let left = format!(
            "it would leave about {} of memory free",
            memory_words(after)
        );
        if after_share < 0.05 {
            no.push(left);
        } else if after_share < 0.15 {
            tight.push(left);
        }
    }
    for reason in &machine.summary.reasons {
        if matches!(reason.kind.as_str(), "cpu" | "thermal" | "swap") {
            if reason.level == "pressure" {
                no.push(reason.words.clone());
            } else {
                tight.push(reason.words.clone());
            }
        }
    }
    let (verdict, words, reasons) = if !no.is_empty() {
        ("no", "Not now — this Mac is short of room", no)
    } else if !tight.is_empty() {
        ("tight", "Tight — this Mac can just take it", tight)
    } else {
        ("ok", "This Mac can take another session", Vec::new())
    };
    let relief = (verdict != "ok")
        .then_some(heaviest)
        .flatten()
        .filter(|(_, bytes)| *bytes >= 500_000_000);
    MachineAdviceInfo {
        recipe_id: recipe_id.to_string(),
        verdict: verdict.to_string(),
        words: words.to_string(),
        reasons,
        projected_bytes: projected,
        based_on,
        relief_session_id: relief.map(|(id, _)| id.to_string()),
        relief_bytes: relief.map(|(_, bytes)| bytes),
    }
}

/// The advice for every launch setting (AJ-E1407).
///
/// # Errors
///
/// [`AppError::StatePoisoned`] when a lock is poisoned; storage errors.
pub fn machine_advice_impl(state: &Arc<AppState>) -> AppResult<Vec<MachineAdviceInfo>> {
    let mac = this_mac_impl(state, crate::commands::now_millis())?;
    let (recipes, footprints) = {
        let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
        let mut recipes = Vec::new();
        for account in storage.accounts().list()? {
            recipes.extend(storage.profiles().list_by_account(&account.id)?);
        }
        (recipes, storage.footprints().stats()?)
    };
    let heaviest = mac
        .top
        .iter()
        .find_map(|tree| tree.session_id.as_deref().map(|id| (id, tree.rss_bytes)));
    Ok(recipes
        .iter()
        .map(|recipe| {
            let key = format!("recipe:{}", recipe.id);
            advise(
                &mac.machine,
                recipe.id.as_str(),
                footprints.iter().find(|stats| stats.key == key),
                heaviest,
            )
        })
        .collect())
}

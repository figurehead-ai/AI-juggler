//! The quota display (AJ-E610, AJ-E611, #120's usage honesty): each
//! account's window clocks, renewal, forecast and credits as every quota
//! surface reads them, and what each tool reports about its limits. A
//! feature module (ADR-0019 §3), moved from `commands.rs` (the size
//! budget: it only shrinks).

#![allow(clippy::wildcard_imports)]

pub mod alert_words;
pub mod app_launch;
pub mod capture;
pub mod commands;
pub mod copied_hits;
pub mod driven;
#[cfg(test)]
mod headline_tests;
pub mod inputs;
pub mod past_hits;
pub mod probe;
pub mod probe_guard;
mod probe_note;
pub(crate) mod records;
pub mod sources;
pub mod unlinked;

/// A window used up (no whole percent left): the core's one rule.
pub use juggler_core::quota::used_up;

pub use self::inputs::QuotaInputs;
use crate::features::launch::epoch_today;
use crate::features::sessions::read_model::confidence_name;

/// AJ-E610: one window clock's rendered state — the typed shape every
/// quota surface reads (rail chips, Inspector `Usage` tab, `NewSession`
/// rows). `percentage: None` in Unknown/Learning — a missing number is
/// the honest state, never 0%.
#[derive(Clone, PartialEq, Debug, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct WindowDisplay {
    /// The §Q8 machine state (`unknown|learning|tracking|stale|exhausted`),
    /// or `unmeasured`: use was seen but there is no percentage (no
    /// Measured sample, no confirmed cap), or `reset`: the window the
    /// vendor's last reading described has reset since (nothing is known
    /// about the new one). A state that reads as known always carries its
    /// percentage (the 0.0.12 report).
    #[ts(
        type = "\"unknown\" | \"learning\" | \"unmeasured\" | \"tracking\" | \"stale\" | \"exhausted\" | \"reset\""
    )]
    pub state: String,
    /// Percent used, ONLY when the state carries one: the vendor's own
    /// reading as of `measured_at_ms` when the badge is Measured.
    pub percentage: Option<f64>,
    /// An estimate of the percent used now, from the calls made since the
    /// reading (0.3.7): shown apart, labelled estimate; absent when it
    /// would read the same as the reading.
    pub projected_pct: Option<f64>,
    /// The badge (`Measured|Computed|Estimate`), adjacent on screen.
    pub badge: Option<String>,
    /// Staleness note ("last measured Nh ago") when Measured went quiet.
    #[ts(type = "number | null")]
    pub stale_note_ms: Option<i64>,
    /// The reset instant, epoch ms, when there is one.
    #[ts(type = "number | null")]
    pub resets_at_ms: Option<i64>,
    /// Where `resets_at_ms` came from: `measured` (the vendor's) or
    /// `calendar` (an anchored weekly phase).
    #[ts(type = "\"measured\" | \"calendar\" | null")]
    pub reset_basis: Option<String>,
    /// When the vendor's reading behind this window was taken, epoch ms:
    /// the "as of" every surface shows beside a measured percentage.
    #[ts(type = "number | null")]
    pub measured_at_ms: Option<i64>,
    /// Absolute burn inside the window (the honest floor), every kind
    /// counted (cache reads and writes too): what headroom is figured on.
    #[ts(type = "number")]
    pub burned_tokens: u64,
    /// The window's new tokens, counted as Usage counts them
    /// (`usage_history::fold::io`: input, cache writes, output and
    /// reasoning): what every screen calls "tokens" (the 0.2 walk, F15:
    /// 7.7B here against 4.4M on Usage).
    #[ts(type = "number")]
    pub burned_io_tokens: u64,
    /// Burn in vendor credits, when the provider bills credits.
    pub burned_credits: Option<f64>,
    /// Headroom in tokens (cap − burned), ONLY when the cap is
    /// known — the admission verdict's input (AJ-E306); unknown
    /// stays None, never a fabricated number.
    pub headroom_tokens: Option<f64>,
    /// AJ-E1512: sessions left and the burn-down, from the vendor's own
    /// readings of this window and the account's typical session. Absent
    /// without a Measured reading of a window that hasn't reset.
    pub runway: Option<RunwayDisplay>,
    /// Where the reading behind this window came from (`statusline`,
    /// `rollout`, `desktop_app`, `usage_cache`, `api_retry`, `driven`),
    /// when known.
    pub source: Option<String>,
    /// That source in words, from the tool's spec ("the Claude app").
    pub source_words: Option<String>,
    /// In `reset` only: what the last reading said, as history ("40%
    /// used, 13 h ago; that window has reset since"), never as now.
    pub last_used_pct: Option<f64>,
}

impl WindowDisplay {
    /// The best figure for "used now", for decisions (ranking, the launch
    /// gate): the estimate since the vendor's reading when there is one,
    /// else the reading. Never shown as the vendor's number.
    #[must_use]
    pub fn best_estimate(&self) -> Option<f64> {
        self.projected_pct.or(self.percentage)
    }

    /// D-181: the figure the window leads with at `now_ms`, wherever it is
    /// said (the UI's `headline`, Bot's Account rows). A reading younger
    /// than [`READING_OLD_MS`] leads as it is. An old one never reads as
    /// current: an estimate of the calls since that's worse leads, the
    /// reading as history beside it (the maintainer's report on 0.5.6: a
    /// day-old "29% left" while the week was nearly used up). `None`
    /// without a percentage.
    #[must_use]
    pub fn headline(&self, now_ms: i64) -> Option<Headline> {
        let read = self.percentage.filter(|p| p.is_finite())?;
        let old_at_ms = self
            .measured_at_ms
            .filter(|at| now_ms.saturating_sub(*at) >= READING_OLD_MS);
        let worse = self
            .projected_pct
            .filter(|p| old_at_ms.is_some() && p.is_finite() && *p > read);
        Some(Headline {
            used: worse.unwrap_or(read).clamp(0.0, 100.0),
            estimated: worse.is_some(),
            read,
            old_at_ms,
        })
    }
}

/// D-181: a reading at least this old never reads as current (the UI's
/// `READING_OLD_MS`): the Claude app writes its meter only after its own
/// usage check, which it pauses unless its menu-bar icon was opened in the
/// last day, so a reading can be a day old while the account is busy.
/// 0.5.9 (D-197): fifteen minutes (it was an hour): every Account's
/// reading is kept younger than that ([`probe::EVERY_MS`]), so one older
/// missed its refresh and says its age wherever it shows, Bot included.
pub const READING_OLD_MS: i64 = probe::EVERY_MS;

/// D-181: what a window's figure leads with ([`WindowDisplay::headline`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Headline {
    /// Percent used to say and decide by: the estimate when it leads.
    pub used: f64,
    /// `used` is the estimate since an old reading, worse than it.
    pub estimated: bool,
    /// The reading's own percent used.
    pub read: f64,
    /// When the reading was taken, when it is old.
    pub old_at_ms: Option<i64>,
}

/// AJ-E1512: a window's runway on the wire (`juggler_core::quota_runway`).
#[derive(Clone, PartialEq, Debug, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct RunwayDisplay {
    /// The window's readings so far, oldest first: `[epoch ms, percent used]`.
    #[ts(type = "Array<[number, number]>")]
    pub series: Vec<(i64, f64)>,
    /// When the window began.
    #[ts(type = "number")]
    pub starts_ms: i64,
    /// When it resets.
    #[ts(type = "number")]
    pub resets_at_ms: i64,
    /// Percent used now.
    pub used_pct: f64,
    /// The recent pace, percent of the window per hour.
    pub pct_per_hour: Option<f64>,
    /// When it runs out at that pace, only when before the reset.
    #[ts(type = "number | null")]
    pub exhausts_at_ms: Option<i64>,
    /// A typical session's cost, percent of the window.
    pub session_pct: Option<f64>,
    /// Typical sessions left in the window.
    pub sessions_left: Option<u32>,
    /// The past sessions the typical one is the median of.
    pub sessions_counted: usize,
    /// `measured|computed|estimated`, the lowest of what went in.
    pub badge: String,
}

fn runway_display(
    samples: &[juggler_core::quota::QuotaSample],
    events: &[juggler_core::quota::UsageEvent],
    kind: juggler_core::quota::WindowKind,
    now_ms: i64,
) -> Option<RunwayDisplay> {
    juggler_core::quota_runway::runway(samples, events, kind.width_ms(), now_ms).map(|runway| {
        RunwayDisplay {
            series: runway
                .series
                .iter()
                .map(|point| (point.at_ms, point.used_pct))
                .collect(),
            starts_ms: runway.starts_ms,
            resets_at_ms: runway.resets_at_ms,
            used_pct: runway.used_pct,
            pct_per_hour: runway.pct_per_hour,
            exhausts_at_ms: runway.exhausts_at_ms,
            session_pct: runway.session_pct,
            sessions_left: runway.sessions_left,
            sessions_counted: runway.sessions_counted,
            badge: confidence_name(runway.confidence).to_owned(),
        }
    })
}

/// A window's state on the wire. Tracking or stale with no percentage
/// (activity, but no Measured sample and no confirmed cap) is
/// `unmeasured`: it never reads as a known state (the 0.0.12 report,
/// where every such window showed "100% left").
#[must_use]
pub fn window_state_name(
    state: juggler_core::quota::QuotaState,
    percentage: Option<f64>,
) -> &'static str {
    use juggler_core::quota::QuotaState;
    match (state, percentage) {
        (QuotaState::Unknown, _) => "unknown",
        (QuotaState::Learning, _) => "learning",
        (QuotaState::Tracking | QuotaState::Stale, None) => "unmeasured",
        (QuotaState::Tracking, Some(_)) => "tracking",
        (QuotaState::Stale, Some(_)) => "stale",
        (QuotaState::Exhausted, _) => "exhausted",
        (QuotaState::ResetSinceReading, _) => "reset",
    }
}

/// A Provider's name in words ("Claude Code", "Codex"), from its
/// adapter's `ToolSpec` (ADR-0019; the registered adapters, read once).
pub(crate) fn provider_name(provider: &str) -> String {
    static REGISTRY: std::sync::OnceLock<juggler_adapter::AdapterRegistry> =
        std::sync::OnceLock::new();
    crate::features::tools::display_name(
        REGISTRY.get_or_init(crate::state::default_registry),
        provider,
    )
}

/// AJ-E610: the subscription clock's rendered state — a calendar-style
/// date line, never merged with the window clock.
#[derive(Clone, PartialEq, Debug, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct RenewalDisplay {
    /// `none|set|approaching|overdue`.
    #[ts(type = "\"none\" | \"set\" | \"approaching\" | \"overdue\"")]
    pub state: String,
    /// The exact copy (`Renews 3 Oct` / `Renewal: unknown — add date`).
    pub label: String,
    /// Entered by the user (D-12 provenance).
    pub entered_by_user: bool,
}

/// AJ-E610: the forecast pill (deep/10 §1 states; data only — the
/// pill component renders them).
#[derive(Clone, PartialEq, Debug, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct ForecastDisplay {
    /// `learning|wont-exhaust|exhausts|no-headroom`.
    #[ts(type = "\"learning\" | \"wont-exhaust\" | \"exhausts\" | \"no-headroom\"")]
    pub state: String,
    /// Point TTE minutes (Measured renders the point).
    pub tte_min: Option<f64>,
    /// Cone lower bound (Estimated renders the range).
    pub range_min: Option<f64>,
    /// Cone upper bound.
    pub range_max: Option<f64>,
    /// Inherited confidence badge.
    pub badge: String,
}

/// AJ-E610: the two-clock display for one account — both windows (a
/// provider/plan may omit one, with reason), the separate subscription
/// clock, the forecast, and any provider-level unavailability.
#[derive(Clone, PartialEq, Debug, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct QuotaDisplayInfo {
    /// Account id.
    pub account: String,
    /// AJ-E3210 (D-135): the Account these readings were read under: the
    /// folder's own (its CLI's sign-in), or, for a second display of the
    /// same folder, another Account an App on it is signed in to (a Claude
    /// app profile on its own sign-in). `None`: the folder isn't signed in.
    #[ts(optional = nullable)]
    pub signed_in_as: Option<String>,
    /// The 5 h window, when the plan has one.
    pub five_hour: Option<WindowDisplay>,
    /// Why the 5 h ring is omitted (e.g. Codex Pro has none).
    pub five_hour_omitted_reason: Option<String>,
    /// The weekly window, when the plan has one.
    pub weekly: Option<WindowDisplay>,
    /// Why the weekly ring is omitted.
    pub weekly_omitted_reason: Option<String>,
    /// The subscription clock (D-12).
    pub renewal: RenewalDisplay,
    /// The burn forecast.
    pub forecast: ForecastDisplay,
    /// Provider-level unavailability (e.g. Gemini pre-verification).
    pub unavailable_reason: Option<String>,
    /// Codex's credits, from its own rollouts (the 0.0.12 report).
    pub credits: Option<CreditsDisplay>,
    /// Weekly limits on one model only, by model (Claude's "Fable only"):
    /// each a real limit, shown beside the all-models windows (the
    /// maintainer's report, 0.1.6: a team seat's only week read as "no
    /// weekly limit"). Empty when the tool reports none.
    pub model_weeks: Vec<ModelWeekDisplay>,
    /// AJ-E1603 R3: the month, for a tool whose service reports one (Kimi
    /// Code's `kimi web`), as every window is shown (its percent, reset,
    /// source and age). Shown only; like a model's own week it doesn't
    /// rank the account or alert on it yet. `None` when none is read.
    #[ts(optional = nullable)]
    pub monthly: Option<WindowDisplay>,
    /// The first read of the tools' history is still running, so what
    /// isn't measured may only not be read yet (the 0.2 walk, F6). Set
    /// by the commands that show it.
    pub history_reading: bool,
    /// F-rc3c-1 (the 0.4.6 rc3c walk): this start's first read of the
    /// tools' files hasn't finished, so a reading kept from an earlier
    /// run may be about to be replaced: an old one says so ("as of 2
    /// days ago, refreshing…"). Set by the commands that show it.
    pub refreshing: bool,
    /// 0.4.4: out of room, when it has room again: the latest reset among
    /// its used-up windows ([`juggler_core::quota::room_back`]), the one
    /// time every surface gives. `None` when no window is used up.
    pub room_back: Option<RoomBackDisplay>,
}

/// When an account out of room has room again, and the window that keeps
/// it out longest.
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct RoomBackDisplay {
    /// The window that keeps it out longest.
    pub window: RoomWindow,
    /// When, epoch ms; `None` only when a used-up window's reset truly
    /// isn't known (it may come after every known one).
    #[ts(type = "number | null")]
    pub at_ms: Option<i64>,
}

/// One of an account's two windows, as [`RoomBackDisplay`] names it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub enum RoomWindow {
    /// The five-hour window.
    FiveHour,
    /// The week.
    Weekly,
}

/// A weekly limit on one model only ("This week · Fable only"). It limits
/// that model alone, so it never ranks the account or alerts on it: a
/// session on another model doesn't touch it, and which model new work
/// will use isn't known. Every surface that shows the windows shows it.
#[derive(Clone, PartialEq, Debug, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct ModelWeekDisplay {
    /// The model, as the tool names it ("Fable").
    pub model: String,
    /// Its window, as every window is shown (the vendor's percent and
    /// reset, its source and age; reset since when it has).
    pub window: WindowDisplay,
}

/// An account's credits, as its tool reports them.
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct CreditsDisplay {
    /// The plan has credits at all.
    pub has_credits: bool,
    /// Credits are unlimited.
    pub unlimited: bool,
    /// The balance as the tool wrote it.
    pub balance: Option<String>,
    /// When the tool reported it, epoch ms.
    #[ts(type = "number")]
    pub as_of_ms: i64,
    /// Who reported it: the tool's name ("Codex").
    pub source: String,
    /// 0.3.2: read longer ago than [`CREDITS_STALE_MS`]: its balance is
    /// no longer trusted (it may have run out since), so it covers only
    /// "probably".
    pub stale: bool,
}

/// A credits reading older than this (6 h) no longer vouches for its
/// balance (0.3.2). The UI keeps the same (`lib/credits`).
pub const CREDITS_STALE_MS: i64 = 6 * 3_600_000;

/// Whether an account's credits carry its work on once a window is used
/// up (the maintainer's report, 0.3.2: Codex kept working on pre-bought
/// credits while AI Juggler said it had run out of room). The one rule,
/// [`CreditsDisplay::cover`]; the UI keeps the same one (`lib/credits`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CreditsCover {
    /// Unlimited credits.
    Unlimited,
    /// A balance above zero, as the tool reported it.
    Balance(f64),
    /// The tool says the plan has credits but not how many: they
    /// probably carry it on (D-36's word for an inferred state).
    Probably,
}

impl CreditsCover {
    /// What's left, as people read it: "14,150 credits left",
    /// "unlimited credits"; `None` when the tool didn't say.
    #[must_use]
    pub fn left_words(self) -> Option<String> {
        match self {
            Self::Unlimited => Some("unlimited credits".to_owned()),
            Self::Balance(balance) => Some(format!("{} credits left", whole_number(balance))),
            Self::Probably => None,
        }
    }
}

/// A balance rounded to a whole number, with thousands separators
/// ("14,150").
#[must_use]
pub fn whole_number(value: f64) -> String {
    // Rounded and clamped first: the cast can't truncate or wrap.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let whole = value.round().clamp(0.0, 1e15) as u64;
    juggler_handover::pipeline::thousands(whole)
}

impl CreditsDisplay {
    /// Whether the credits carry the account's work on: unlimited, or a
    /// balance above zero; credits with no balance reported, or a balance
    /// read too long ago, probably. A balance of zero, or no credits, don't.
    #[must_use]
    pub fn cover(&self) -> Option<CreditsCover> {
        if self.unlimited {
            return Some(CreditsCover::Unlimited);
        }
        if !self.has_credits {
            return None;
        }
        match self.balance.as_deref().map(str::trim) {
            None | Some("") => Some(CreditsCover::Probably),
            Some(raw) => raw
                .parse::<f64>()
                .ok()
                .filter(|balance| balance.is_finite() && *balance > 0.0)
                .map(|balance| {
                    if self.stale {
                        CreditsCover::Probably
                    } else {
                        CreditsCover::Balance(balance)
                    }
                }),
        }
    }
}

impl QuotaDisplayInfo {
    /// A window spent with no reset known: the ranking's hard filter
    /// (unless credits carry it on, [`Self::using_credits`]).
    #[must_use]
    pub fn exhausted_no_reset(&self) -> bool {
        [self.five_hour.as_ref(), self.weekly.as_ref()]
            .into_iter()
            .flatten()
            .any(|window| window.state == "exhausted" && window.resets_at_ms.is_none())
    }

    /// A window used up (its last reading at 100%, or spent until its
    /// reset) while the account's credits carry its work on: the cover,
    /// else `None` (no window used up, or no credits that cover).
    #[must_use]
    pub fn using_credits(&self) -> Option<CreditsCover> {
        let used_up = [self.five_hour.as_ref(), self.weekly.as_ref()]
            .into_iter()
            .flatten()
            .any(|window| {
                window.state == "exhausted"
                    || (window.state != "reset" && window.percentage.is_some_and(used_up))
            });
        if !used_up {
            return None;
        }
        self.credits.as_ref().and_then(CreditsDisplay::cover)
    }
}

/// The account's newest credits snapshot, when its tool reported one.
fn credits_of(
    storage: &juggler_core::storage::Storage,
    account: &juggler_core::model::Account,
    now: i64,
) -> Option<CreditsDisplay> {
    let id = account.id.as_str();
    let raw = storage
        .app_settings()
        .get(&format!(
            "{}{id}",
            crate::usage_pipeline::CREDITS_KEY_PREFIX
        ))
        .ok()
        .flatten()?;
    let snapshot: juggler_adapters::CreditsSnapshot = serde_json::from_str(&raw).ok()?;
    Some(CreditsDisplay {
        has_credits: snapshot.has_credits,
        unlimited: snapshot.unlimited,
        balance: snapshot.balance,
        as_of_ms: snapshot.ts,
        source: provider_name(account.harness.as_str()),
        stale: now.saturating_sub(snapshot.ts) > CREDITS_STALE_MS,
    })
}

/// One account's display as a screen shows it: with whether the first read
/// of the history still runs, so "not measured" can say "not read yet"
/// (the 0.2 walk, F6).
#[must_use]
pub fn shown(
    state: &crate::state::AppState,
    storage: &juggler_core::storage::Storage,
    account: &juggler_core::model::Account,
    now_ms: i64,
) -> QuotaDisplayInfo {
    let mut display = quota_display_inner(storage, account, now_ms);
    display.history_reading = state.usage_reading.so_far().is_some();
    display.refreshing = state.usage_reading.refreshing();
    display
}

/// AJ-E3210 (D-135): [`shown`] for a folder, and after it a display for
/// each other Account readings were read under on it (the last two
/// weeks): a Claude app profile on its own sign-in reads its room there.
/// The folder's own comes first (a reader by folder takes it).
#[must_use]
pub fn shown_all(
    state: &crate::state::AppState,
    storage: &juggler_core::storage::Storage,
    account: &juggler_core::model::Account,
    now_ms: i64,
) -> Vec<QuotaDisplayInfo> {
    let mut out = vec![shown(state, storage, account, now_ms)];
    let own = out[0].signed_in_as.clone();
    let since = now_ms - 2 * juggler_core::quota::WEEK_MS;
    for other in storage
        .usage()
        .other_sign_ins(account.id.as_str(), own.as_deref(), since)
        .unwrap_or_default()
    {
        let mut display = quota_display_as(
            storage,
            account,
            now_ms,
            juggler_core::storage::SignedInAs::Only(&other),
        );
        display.signed_in_as = Some(other.clone());
        display.history_reading = out[0].history_reading;
        out.push(display);
    }
    out
}

/// Evaluates one account's two-clock display from the engine (E606
/// evaluate + E608 forecast + E411 renewal + E607 staleness).
#[must_use]
pub fn quota_display_inner(
    storage: &juggler_core::storage::Storage,
    account: &juggler_core::model::Account,
    now_ms: i64,
) -> QuotaDisplayInfo {
    // AJ-E3210 (D-135): a folder's display is its own Account's (its CLI
    // sign-in's): another Account's readings taken on it (a Claude app
    // profile's own) never count here.
    quota_display_from(
        &QuotaInputs::read_own(storage, account, now_ms),
        account,
        now_ms,
    )
}

/// [`quota_display_inner`] from the readings `who` takes: the folder's own,
/// or only another Account's (then without the folder's sessions' burn,
/// which is its own Account's).
#[must_use]
pub fn quota_display_as(
    storage: &juggler_core::storage::Storage,
    account: &juggler_core::model::Account,
    now_ms: i64,
    who: juggler_core::storage::SignedInAs<'_>,
) -> QuotaDisplayInfo {
    quota_display_from(
        &QuotaInputs::read(storage, account, now_ms, who),
        account,
        now_ms,
    )
}

/// AJ-E827: the display worked out from what was read
/// ([`QuotaInputs`]), with no storage: a caller may read under the
/// storage lock and work this out after letting it go.
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn quota_display_from(
    inputs: &QuotaInputs,
    account: &juggler_core::model::Account,
    now_ms: i64,
) -> QuotaDisplayInfo {
    use juggler_core::quota::{self, AccountEvaluation, QuotaCap, SubscriptionClock, WindowKind};
    use juggler_core::quota_forecast::{self, ForecastState, RateUnits};

    let account_id = account.id.as_str();
    let events = &inputs.events;
    let anchor = inputs.anchor;
    let sourced_five_hour = &inputs.sourced_five_hour;
    let sourced_weekly = &inputs.sourced_weekly;
    let samples_five_hour: Vec<_> = sourced_five_hour
        .iter()
        .map(|(sample, _)| *sample)
        .collect();
    let samples_weekly: Vec<_> = sourced_weekly.iter().map(|(sample, _)| *sample).collect();
    // The weeks on one model only that are current (read in the last week,
    // and still in the newest reading of their source).
    let model_week_rows: Vec<&(String, inputs::SourcedSamples)> = inputs
        .model_week_rows
        .iter()
        .filter(|(_, rows)| {
            sources::model_week_current(rows, &[sourced_five_hour, sourced_weekly], now_ms)
        })
        .collect();
    let spec = adapter_spec(account.harness.as_str());
    let cap = |kind: WindowKind| -> QuotaCap { inputs.cap(kind) };
    let renewal_date = inputs.renewal_date.clone();
    let clock = SubscriptionClock {
        entered_by_user: renewal_date.is_some(),
        renewal_date: renewal_date.clone(),
        from_vendor_feed: false,
    };
    let today = epoch_today(now_ms);
    let evaluation = quota::evaluate_account(AccountEvaluation {
        events,
        samples_five_hour: &samples_five_hour,
        samples_weekly: &samples_weekly,
        account: account_id,
        cap_five_hour: cap(WindowKind::FiveHour),
        cap_weekly: cap(WindowKind::Weekly { anchor_ms: anchor }),
        weekly_anchor_ms: anchor,
        subscription: &clock,
        now_ms,
        today,
    });

    // Staleness (Q-1): the freshest Measured sample's age.
    let last_measured = samples_five_hour
        .iter()
        .chain(samples_weekly.iter())
        .filter(|sample| sample.confidence == juggler_core::model::Confidence::Measured)
        .map(|sample| sample.ts)
        .max();
    let stale_note_ms =
        last_measured.filter(|ts| now_ms.saturating_sub(*ts) > quota::STALE_AFTER_MS);

    let runway_five_hour = runway_display(&samples_five_hour, events, WindowKind::FiveHour, now_ms);
    let runway_weekly = runway_display(
        &samples_weekly,
        events,
        WindowKind::Weekly { anchor_ms: anchor },
        now_ms,
    );
    let window_display = |reading: &quota::WindowReading,
                          cap: QuotaCap,
                          runway: &Option<RunwayDisplay>| WindowDisplay {
        runway: runway.clone(),
        source: None,
        source_words: None,
        last_used_pct: reading.last_used_pct,
        state: window_state_name(reading.state, reading.percentage).to_owned(),
        percentage: reading.percentage,
        projected_pct: reading.projected,
        badge: reading
            .percentage
            .map(|_| confidence_name(reading.confidence).to_owned()),
        stale_note_ms,
        resets_at_ms: reading.resets_at,
        measured_at_ms: reading.measured_at,
        reset_basis: reading.reset_basis.map(|basis| {
            match basis {
                quota::ResetBasis::Measured => "measured",
                quota::ResetBasis::Calendar => "calendar",
            }
            .to_owned()
        }),
        burned_tokens: reading
            .burn
            .tokens
            .input
            .saturating_add(reading.burn.tokens.output)
            .saturating_add(reading.burn.tokens.cache_read)
            .saturating_add(reading.burn.tokens.cache_write)
            .saturating_add(reading.burn.tokens.reasoning),
        burned_io_tokens: crate::features::usage_history::fold::io(&reading.burn.tokens),
        burned_credits: (reading.burn.credits > 0.0).then_some(reading.burn.credits),
        headroom_tokens: cap.tokens.map(|tokens| {
            #[allow(clippy::cast_precision_loss)]
            let room = tokens as f64;
            #[allow(clippy::cast_precision_loss)]
            let burned = reading.burn.tokens.input as f64
                + reading.burn.tokens.output as f64
                + reading.burn.tokens.cache_read as f64
                + reading.burn.tokens.cache_write as f64
                + reading.burn.tokens.reasoning as f64;
            (room - burned).max(0.0)
        }),
    };

    // The forecast runs on the unit the provider bills (ZCode credits).
    let units = if account.harness.as_str() == "zcode" {
        RateUnits::Credits
    } else {
        RateUnits::Tokens
    };
    let forecast_cap = cap(WindowKind::FiveHour);
    let resets_at = evaluation.five_hour.resets_at;
    let fc = quota_forecast::forecast(
        events,
        account_id,
        WindowKind::FiveHour,
        forecast_cap,
        units,
        resets_at,
        now_ms,
    );
    let forecast = ForecastDisplay {
        state: match fc.state {
            ForecastState::Learning => "learning".to_owned(),
            ForecastState::WontExhaust => "wont-exhaust".to_owned(),
            ForecastState::Exhausts { .. } => "exhausts".to_owned(),
            ForecastState::NoHeadroom => "no-headroom".to_owned(),
        },
        tte_min: match fc.state {
            ForecastState::Exhausts { tte_min, .. } => Some(tte_min),
            _ => None,
        },
        range_min: match fc.state {
            ForecastState::Exhausts { range_low_min, .. } => Some(range_low_min),
            _ => None,
        },
        range_max: match fc.state {
            ForecastState::Exhausts { range_high_min, .. } => Some(range_high_min),
            _ => None,
        },
        badge: confidence_name(fc.confidence).to_owned(),
    };

    // Renewal (D-12 via E411's label machine; approaching threshold
    // user-tunable 1–30 days, default 7).
    let warn_days = inputs.warn_days;
    let renewal = match clock.evaluate(today) {
        juggler_core::quota::RenewalState::Unknown => RenewalDisplay {
            state: "none".to_owned(),
            label: "Renewal: unknown — add date".to_owned(),
            entered_by_user: false,
        },
        juggler_core::quota::RenewalState::RenewIn { days, .. } => {
            let (state, label) = if days < 0 {
                ("overdue", "Renewal date passed".to_owned())
            } else if days <= warn_days {
                (
                    "approaching",
                    format!("Renews in {days} days — check your plan"),
                )
            } else {
                (
                    "set",
                    format!("Renews {}", renewal_date.clone().unwrap_or_default()),
                )
            };
            RenewalDisplay {
                state: state.to_owned(),
                label,
                entered_by_user: true,
            }
        }
    };

    // Window shapes (Req.5): a window that isn't there is omitted WITH
    // its reason, never an empty ring.
    let provider = account.harness.as_str();
    let mut unavailable_reason = None;
    // 0.5.11: what is known of each window: a stored reading of it, or a
    // limit the user set on it.
    let set = |cap: QuotaCap| cap.tokens.is_some() || cap.credits.is_some();
    let five_known = !samples_five_hour.is_empty() || set(cap(WindowKind::FiveHour));
    let weekly_known =
        !samples_weekly.is_empty() || set(cap(WindowKind::Weekly { anchor_ms: anchor }));
    let known = five_known
        || weekly_known
        || !model_week_rows.is_empty()
        || !inputs.sourced_monthly.is_empty();
    let no_adapter = adapter_capabilities(provider).is_none();
    let no_source = || "No verified quota source for this tool yet".to_owned();
    let (five_hour, five_hour_reason, weekly, weekly_reason) = match provider {
        // 0.5.11 (the gate's key reader on longrun's Cursor): a tool with no
        // adapter here (Gemini, Antigravity, Cursor) and nothing known of
        // its limits has nothing that reads them, so its windows are never
        // "not measured yet", as if a reading were coming: the reason says
        // there is no source.
        _ if no_adapter && !known => {
            unavailable_reason = Some(no_source());
            (None, None, None, None)
        }
        // What is known of one (a reading stored, a limit the user set)
        // shows as before; a window with nothing known gives that reason.
        _ if no_adapter => (
            five_known.then(|| {
                window_display(
                    &evaluation.five_hour,
                    cap(WindowKind::FiveHour),
                    &runway_five_hour,
                )
            }),
            (!five_known).then(no_source),
            weekly_known.then(|| {
                window_display(
                    &evaluation.weekly,
                    cap(WindowKind::Weekly { anchor_ms: anchor }),
                    &runway_weekly,
                )
            }),
            (!weekly_known).then(no_source),
        ),
        // A registered tool whose adapter declares no limits feed: the same
        // capability Home and the provider list read, so every surface
        // says the same thing (QA: Usage said "100% left" for a tool Home
        // said doesn't report).
        _ if !reports_limits(provider) => {
            unavailable_reason = Some(format!(
                "{} doesn't report its limits to AI Juggler yet",
                provider_name(provider)
            ));
            (None, None, None, None)
        }
        // P13: a tool whose feed names its own windows shows the ones it
        // reports, never ones assumed from the tool or plan.
        _ if adapter_has(
            provider,
            juggler_adapter::Capabilities::LIMIT_WINDOWS_REPORTED,
        ) =>
        {
            let (five_reported, weekly_reported) =
                reported_windows(&samples_five_hour, &samples_weekly, now_ms);
            let tool = provider_name(provider);
            let reason = |kind: &str| {
                if five_reported || weekly_reported {
                    format!("{tool} reports no {kind} limit for this account")
                } else {
                    format!(
                        "{tool} hasn't reported its limits yet — they show after you use {tool}"
                    )
                }
            };
            (
                five_reported.then(|| {
                    window_display(
                        &evaluation.five_hour,
                        cap(WindowKind::FiveHour),
                        &runway_five_hour,
                    )
                }),
                (!five_reported).then(|| reason("five-hour")),
                weekly_reported.then(|| {
                    window_display(
                        &evaluation.weekly,
                        cap(WindowKind::Weekly { anchor_ms: anchor }),
                        &runway_weekly,
                    )
                }),
                (!weekly_reported).then(|| reason("weekly")),
            )
        }
        // A plan whose own records leave the all-models week out (a team
        // seat) has none: said, never shown as "not measured", and never
        // as "no weekly limit" while a model's own week is there.
        _ if sources::week_not_reported(sourced_five_hour, sourced_weekly, now_ms) => (
            Some(window_display(
                &evaluation.five_hour,
                cap(WindowKind::FiveHour),
                &runway_five_hour,
            )),
            None,
            None,
            Some(sources::week_omitted_words(
                &spec
                    .clone()
                    .unwrap_or_else(|| juggler_adapter::ToolSpec::generic(provider)),
                &model_week_rows
                    .iter()
                    .map(|(model, _)| model.as_str())
                    .collect::<Vec<_>>(),
                sourced_five_hour,
                now_ms,
            )),
        ),
        _ => (
            Some(window_display(
                &evaluation.five_hour,
                cap(WindowKind::FiveHour),
                &runway_five_hour,
            )),
            None,
            Some(window_display(
                &evaluation.weekly,
                cap(WindowKind::Weekly { anchor_ms: anchor }),
                &runway_weekly,
            )),
            None,
        ),
    };
    // The reading behind each window, named with its source.
    let named = |window: Option<WindowDisplay>,
                 sourced: &[(
        juggler_core::quota::QuotaSample,
        Option<juggler_core::quota::UsageSource>,
    )]| {
        window.map(|mut window| {
            let source = sources::reading_source(sourced, window.measured_at_ms);
            window.source = source.map(|source| source.as_str().to_owned());
            window.source_words = source
                .zip(spec.as_ref())
                .and_then(|(source, spec)| sources::source_words(spec, source));
            window
        })
    };
    let five_hour = named(five_hour, sourced_five_hour);
    let weekly = named(weekly, sourced_weekly);
    // A window read from its own readings alone (a model's week, the
    // month), with its own stale note.
    let own_window = |samples: &[quota::QuotaSample], kind: WindowKind| {
        let reading =
            quota::evaluate_window(&[], samples, account_id, kind, QuotaCap::default(), now_ms);
        let runway = runway_display(samples, &[], kind, now_ms);
        let mut window = window_display(&reading, QuotaCap::default(), &runway);
        window.stale_note_ms = reading
            .measured_at
            .filter(|ts| now_ms.saturating_sub(*ts) > quota::STALE_AFTER_MS);
        window
    };
    // Each model's own week, evaluated on its own readings alone: the
    // account's use of every model says nothing about one model's share.
    let model_weeks = if unavailable_reason.is_some() {
        Vec::new()
    } else {
        model_week_rows
            .iter()
            .filter_map(|(model, rows)| {
                let samples: Vec<_> = rows.iter().map(|(sample, _)| *sample).collect();
                let window = own_window(&samples, WindowKind::Weekly { anchor_ms: None });
                Some(ModelWeekDisplay {
                    model: model.clone(),
                    window: named(Some(window), rows)?,
                })
            })
            .collect()
    };
    // AJ-E1603 R3: the month a tool's service reports, from its own
    // readings alone (the last month's, the newest first).
    let monthly = if unavailable_reason.is_some() {
        None
    } else {
        let sourced = &inputs.sourced_monthly;
        let samples: Vec<_> = sourced.iter().map(|(sample, _)| *sample).collect();
        (!samples.is_empty())
            .then(|| named(Some(own_window(&samples, WindowKind::Monthly)), sourced))
            .flatten()
    };
    // Each window shown, as the one rule reads it (a window the plan
    // doesn't report never keeps it out).
    let rooms: Vec<(RoomWindow, quota::WindowRoom)> = [
        five_hour.as_ref().map(|_| {
            (
                RoomWindow::FiveHour,
                evaluation.five_hour.room(WindowKind::FiveHour),
            )
        }),
        weekly.as_ref().map(|_| {
            (
                RoomWindow::Weekly,
                evaluation
                    .weekly
                    .room(WindowKind::Weekly { anchor_ms: anchor }),
            )
        }),
    ]
    .into_iter()
    .flatten()
    .collect();
    let room_back = quota::room_back(&rooms.iter().map(|(_, room)| *room).collect::<Vec<_>>())
        .and_then(|back| {
            Some(RoomBackDisplay {
                window: rooms.get(back.window)?.0,
                at_ms: back.at,
            })
        });
    QuotaDisplayInfo {
        account: account_id.to_owned(),
        signed_in_as: inputs.signed_in_as.clone(),
        room_back,
        five_hour,
        five_hour_omitted_reason: five_hour_reason,
        weekly,
        weekly_omitted_reason: weekly_reason,
        renewal,
        forecast,
        unavailable_reason,
        credits: inputs.credits.clone(),
        model_weeks,
        monthly,
        history_reading: false,
        refreshing: false,
    }
}

/// A built-in adapter's capabilities, by tool id (`None` for a tool with
/// no adapter here), read once from the built-in registry: the quota
/// display asks the adapters, never branches on a tool's id.
fn adapter_capabilities(harness: &str) -> Option<juggler_adapter::Capabilities> {
    static CAPS: std::sync::OnceLock<
        std::collections::BTreeMap<String, juggler_adapter::Capabilities>,
    > = std::sync::OnceLock::new();
    per_adapter(&CAPS, |adapter| adapter.capabilities())
        .get(harness)
        .copied()
}

/// What every built-in adapter answers to `answer`, by tool id, read once
/// from the built-in registry into `cell`.
fn per_adapter<T>(
    cell: &'static std::sync::OnceLock<std::collections::BTreeMap<String, T>>,
    answer: impl Fn(&dyn juggler_adapter::HarnessAdapter) -> T,
) -> &'static std::collections::BTreeMap<String, T> {
    cell.get_or_init(|| {
        let registry = crate::state::default_registry();
        registry
            .ids()
            .into_iter()
            .filter_map(|id| Some((id.to_string(), answer(registry.get(&id)?.as_ref()))))
            .collect()
    })
}

/// A built-in adapter's spec, by tool id (`None` for a tool with no
/// adapter here): the words a reading's source is named with.
fn adapter_spec(harness: &str) -> Option<juggler_adapter::ToolSpec> {
    static SPECS: std::sync::OnceLock<
        std::collections::BTreeMap<String, juggler_adapter::ToolSpec>,
    > = std::sync::OnceLock::new();
    per_adapter(&SPECS, |adapter| adapter.spec())
        .get(harness)
        .cloned()
}

/// True when `harness`'s adapter declares `capability`.
pub(crate) fn adapter_has(harness: &str, capability: juggler_adapter::Capabilities) -> bool {
    adapter_capabilities(harness).is_some_and(|caps| caps.contains(capability))
}

/// True unless `harness` is a registered tool whose adapter declares
/// neither a limits feed (`USAGE_QUOTA_FEED`) nor limits from its plan's
/// caps (`LIMITS_FROM_PLAN_CAPS`: `ZCode`'s credits, computed against the
/// caps the user enters) — what `providers_capabilities` reports as
/// `reports_limits`. A tool with no adapter here keeps its own rules.
#[must_use]
pub fn reports_limits(harness: &str) -> bool {
    adapter_capabilities(harness).is_none_or(shows_limits)
}

/// Whether a tool with these capabilities has limit windows to show: it
/// reports them, or its plan's caps (entered by the user) stand for them.
#[must_use]
pub fn shows_limits(caps: juggler_adapter::Capabilities) -> bool {
    caps.intersects(
        juggler_adapter::Capabilities::USAGE_QUOTA_FEED
            | juggler_adapter::Capabilities::LIMITS_FROM_PLAN_CAPS,
    )
}

/// Which windows the tool reported in the last week (a Measured sample
/// whose feed named the window, e.g. Codex's `window_minutes`). A window
/// it never reports (`secondary: null`) is not there; one from a plan it
/// left reads as stale until it ages out.
fn reported_windows(
    five_hour: &[juggler_core::quota::QuotaSample],
    weekly: &[juggler_core::quota::QuotaSample],
    now_ms: i64,
) -> (bool, bool) {
    let reported = |samples: &[juggler_core::quota::QuotaSample]| {
        samples.iter().any(|sample| {
            sample.confidence == juggler_core::model::Confidence::Measured
                && now_ms.saturating_sub(sample.ts) <= juggler_core::quota::WEEK_MS
        })
    };
    (reported(five_hour), reported(weekly))
}

#[cfg(test)]
mod no_adapter_tests {
    /// 0.5.11: an Account on a tool with no adapter here (Cursor, Gemini)
    /// shows no window waiting for a reading ("Limits not measured yet"),
    /// only the reason it has none; a registered tool's Account still
    /// shows its windows.
    #[test]
    fn a_tool_with_no_adapter_shows_no_window_and_says_why() {
        let storage = juggler_core::storage::Storage::open_in_memory().unwrap();
        let dir = std::env::temp_dir();
        for (tool, windows) in [("cursor", false), ("gemini", false), ("claude-code", true)] {
            let account =
                crate::test_support::account(&format!("a-{tool}"), tool, tool, dir.join(tool));
            storage.accounts().insert(&account).unwrap();
            let shown = super::quota_display_inner(&storage, &account, 1_800_000_000_000);
            assert_eq!(shown.five_hour.is_some(), windows, "{tool}");
            assert_eq!(shown.weekly.is_some(), windows, "{tool}");
            assert_eq!(
                shown.unavailable_reason.as_deref(),
                (!windows).then_some("No verified quota source for this tool yet"),
                "{tool}"
            );
        }
    }

    const NOW: i64 = 1_800_000_000_000;
    const NO_SOURCE: &str = "No verified quota source for this tool yet";

    /// An Account on `tool` (no adapter here) in a fresh store.
    fn on(tool: &str) -> (juggler_core::storage::Storage, juggler_core::model::Account) {
        let storage = juggler_core::storage::Storage::open_in_memory().unwrap();
        let account = crate::test_support::account(
            &format!("a-{tool}"),
            tool,
            tool,
            std::env::temp_dir().join(tool),
        );
        storage.accounts().insert(&account).unwrap();
        (storage, account)
    }

    fn sample(storage: &juggler_core::storage::Storage, kind: juggler_core::quota::WindowKind) {
        storage
            .usage()
            .insert_samples(&[(
                "a-cursor".to_owned(),
                kind,
                juggler_core::quota::QuotaSample {
                    ts: NOW - 2_000,
                    used_pct: 30.0,
                    resets_at: Some(NOW + 3_600_000),
                    confidence: juggler_core::model::Confidence::Measured,
                    held_until: None,
                },
            )])
            .unwrap();
    }

    /// 0.5.11: a tool with no adapter whose window has a stored reading
    /// shows it, and its other window, with nothing known, gives the
    /// reason there is no source, never "not measured yet".
    #[test]
    fn a_tool_with_no_adapter_shows_a_stored_reading_and_says_why_of_the_other_window() {
        let (storage, account) = on("cursor");
        sample(&storage, juggler_core::quota::WindowKind::FiveHour);
        let shown = super::quota_display_inner(&storage, &account, NOW);
        assert_eq!(shown.unavailable_reason, None);
        let five = shown.five_hour.expect("the stored reading");
        assert_eq!(five.percentage, Some(30.0));
        assert_eq!(shown.five_hour_omitted_reason, None);
        assert!(shown.weekly.is_none());
        assert_eq!(shown.weekly_omitted_reason.as_deref(), Some(NO_SOURCE));
    }

    /// 0.5.11: a limit the user set on a tool with no adapter, with use
    /// against it and no reading, keeps its window and its headroom.
    #[test]
    fn a_tool_with_no_adapter_keeps_a_limit_the_user_set() {
        let (storage, account) = on("cursor");
        storage
            .app_settings()
            .set(
                &juggler_core::storage::cap_settings_key(
                    "a-cursor",
                    juggler_core::quota::WindowKind::FiveHour,
                ),
                "tokens=10000",
            )
            .unwrap();
        storage
            .usage()
            .insert_events(&[juggler_core::quota::UsageEvent {
                account: "a-cursor".into(),
                session: None,
                ts: NOW - 1_000,
                model: None,
                tokens: juggler_core::model::TokenCounts {
                    output: 2_000,
                    ..Default::default()
                },
                credits: None,
                usd_est: None,
                confidence: juggler_core::model::Confidence::Measured,
                detail: juggler_core::quota::UsageDetail::default(),
                msg_uuid: None,
                source: juggler_core::quota::UsageSource::Transcript,
            }])
            .unwrap();
        let shown = super::quota_display_inner(&storage, &account, NOW);
        assert_eq!(shown.unavailable_reason, None);
        let five = shown.five_hour.expect("the limit the user set");
        assert_eq!(five.headroom_tokens, Some(8_000.0));
        assert_eq!(shown.weekly_omitted_reason.as_deref(), Some(NO_SOURCE));
    }

    /// 0.5.11: with both windows read, a tool with no adapter shows both.
    #[test]
    fn a_tool_with_no_adapter_shows_both_windows_read() {
        let (storage, account) = on("cursor");
        sample(&storage, juggler_core::quota::WindowKind::FiveHour);
        sample(
            &storage,
            juggler_core::quota::WindowKind::Weekly { anchor_ms: None },
        );
        let shown = super::quota_display_inner(&storage, &account, NOW);
        assert_eq!(shown.unavailable_reason, None);
        assert!(shown.five_hour.is_some());
        assert!(shown.weekly.is_some());
        assert_eq!(shown.five_hour_omitted_reason, None);
        assert_eq!(shown.weekly_omitted_reason, None);
    }
}

#[cfg(test)]
mod credits_tests {
    use super::*;

    fn credits(has_credits: bool, unlimited: bool, balance: Option<&str>) -> CreditsDisplay {
        CreditsDisplay {
            has_credits,
            unlimited,
            balance: balance.map(str::to_owned),
            as_of_ms: 0,
            stale: false,
            source: "A tool".to_owned(),
        }
    }

    /// The one rule: unlimited, or a balance above zero; credits with no
    /// balance probably; zero or none never.
    #[test]
    fn credits_cover_by_one_rule() {
        // The maintainer's real stored value.
        assert_eq!(
            credits(true, false, Some("14150.1635025000")).cover(),
            Some(CreditsCover::Balance(14_150.163_502_5))
        );
        assert_eq!(
            credits(false, true, None).cover(),
            Some(CreditsCover::Unlimited)
        );
        assert_eq!(
            credits(true, false, None).cover(),
            Some(CreditsCover::Probably)
        );
        assert_eq!(credits(true, false, Some("0")).cover(), None);
        assert_eq!(credits(true, false, Some("0.0000")).cover(), None);
        assert_eq!(credits(true, false, Some("-3")).cover(), None);
        assert_eq!(credits(true, false, Some("not a number")).cover(), None);
        assert_eq!(credits(false, false, Some("50")).cover(), None);
    }

    #[test]
    fn what_is_left_is_a_whole_number_with_separators() {
        assert_eq!(
            CreditsCover::Balance(14_150.163_502_5)
                .left_words()
                .as_deref(),
            Some("14,150 credits left")
        );
        assert_eq!(
            CreditsCover::Unlimited.left_words().as_deref(),
            Some("unlimited credits")
        );
        assert_eq!(CreditsCover::Probably.left_words(), None);
        assert_eq!(whole_number(0.4), "0");
        assert_eq!(whole_number(999.5), "1,000");
        assert_eq!(whole_number(1_234_567.0), "1,234,567");
    }
}

//! Two-clock quota domain core (AJ-E606, deep/09 §Q3 + §Q8): the
//! WINDOW clock (rolling 5 h / weekly pools over an append-only event
//! store) and the SUBSCRIPTION clock (renewal/expiry per D-12) live in
//! deliberately separate types — no window computation reads or writes
//! subscription state, and nothing ever infers a renewal date from
//! window resets, first-seen dates, or plan tier.
//!
//! All maths here is PURE over `usage_events` slices with an injected
//! `now_ms` (deep/09 line 517-518): property tests need no harness,
//! DB, or wall time. Windows are EVENT SETS `(t−W, t]`, never buckets
//! — bucketing breaks rolling windows at boundaries. `Forecast` lives
//! in AJ-E608, ingest in AJ-E607; this module has neither.

use crate::model::{Confidence, TokenCounts};

/// Five-hour window length, milliseconds.
pub const FIVE_HOURS_MS: i64 = 5 * 60 * 60 * 1000;
/// Weekly window length, milliseconds.
pub const WEEK_MS: i64 = 7 * 24 * 60 * 60 * 1000;
/// Monthly window length, milliseconds: 30 days, the span a month's
/// readings are summed over when the vendor gives no reset of its own.
pub const MONTH_MS: i64 = 30 * 24 * 60 * 60 * 1000;
/// A Measured reading older than this demotes `Tracking` to `Stale`
/// (§Q8: Stale applies to Measured freshness only — Computed/Estimated
/// burn never claims freshness in the first place).
pub const STALE_AFTER_MS: i64 = 10 * 60 * 1000;

/// Where a usage event came from (§Q8 `source` vocabulary).
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum UsageSource {
    /// A vendor statusline feed sample.
    Statusline,
    /// A harness transcript's usage block.
    Transcript,
    /// A Codex-style rollout record.
    Rollout,
    /// A vendor SQLite store (`ZCode` `model_usage`).
    Sqlite,
    /// A retry-after signal observed on an API error (429 class): the
    /// tool's own record that a limit was hit, with the vendor's reset.
    ApiRetry,
    /// The tool's desktop app's own record of the account's limits (the
    /// readings behind its usage meter). Percent used, no reset time.
    DesktopApp,
    /// The tool's own last reading of the account's limits, kept in its
    /// state file (what its usage command showed last).
    UsageCache,
    /// D-106: the tool's own local server, asked for the account's limits
    /// (Kimi Code's `kimi web`, which asks the vendor's account service).
    /// Labelled experimental where it is shown.
    LocalServer,
    /// The tool's own report of its account's limits to a session AI
    /// Juggler runs (a driven session's limits update, as it works):
    /// percent used, with the reset when the tool gives one. An update may
    /// name only the window it is about.
    Driven,
}

impl UsageSource {
    /// Stable storage name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            UsageSource::Statusline => "statusline",
            UsageSource::Transcript => "transcript",
            UsageSource::Rollout => "rollout",
            UsageSource::Sqlite => "sqlite",
            UsageSource::ApiRetry => "api_retry",
            UsageSource::DesktopApp => "desktop_app",
            UsageSource::UsageCache => "usage_cache",
            UsageSource::LocalServer => "local_server",
            UsageSource::Driven => "driven",
        }
    }

    /// Parses a stored source name; unknown values degrade to `None`.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "statusline" => Some(UsageSource::Statusline),
            "transcript" => Some(UsageSource::Transcript),
            "rollout" => Some(UsageSource::Rollout),
            "sqlite" => Some(UsageSource::Sqlite),
            "api_retry" => Some(UsageSource::ApiRetry),
            "desktop_app" => Some(UsageSource::DesktopApp),
            "usage_cache" => Some(UsageSource::UsageCache),
            "local_server" => Some(UsageSource::LocalServer),
            "driven" => Some(UsageSource::Driven),
            _ => None,
        }
    }

    /// True when a reading from this source names every window the plan
    /// has, so a window it leaves out isn't there (a limit hit names only
    /// the window it hit; so may a driven session's limits update).
    #[must_use]
    pub const fn names_its_windows(self) -> bool {
        matches!(
            self,
            UsageSource::Statusline
                | UsageSource::Rollout
                | UsageSource::DesktopApp
                | UsageSource::UsageCache
                | UsageSource::LocalServer
        )
    }

    /// True when a reading from this source names the weeks on one model
    /// only too (the tool's own usage check does; a desktop app's meter
    /// and a status line show only the all-models windows), so a model's
    /// week it leaves out isn't there.
    #[must_use]
    pub const fn names_model_weeks(self) -> bool {
        matches!(self, UsageSource::UsageCache)
    }
}

/// One usage fact, append-only once stored (§Q3 event shape). Token
/// fields mirror [`TokenCounts`]; `credits` carries vendor credit
/// burns (`ZCode`), `usd_est` a local USD estimate (AJ-E609 owns real
/// pricing — here it is pass-through only).
#[derive(Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub struct UsageEvent {
    /// Owning account id (storage string form).
    pub account: String,
    /// Session the event is attributed to, when known.
    pub session: Option<String>,
    /// Event time, UTC epoch milliseconds.
    pub ts: i64,
    /// Model name, when the source names one.
    pub model: Option<String>,
    /// Token counters for the event.
    pub tokens: TokenCounts,
    /// Vendor credits burned, when the source reports them.
    pub credits: Option<f64>,
    /// Local USD estimate (pass-through; AJ-E609 computes real ones).
    pub usd_est: Option<f64>,
    /// Where the event came from.
    pub source: UsageSource,
    /// Trust level of the event's numbers.
    pub confidence: Confidence,
    /// Dedupe key (the vendor message uuid). Events without a uuid
    /// never dedupe — `UNIQUE(account, msg_uuid)` treats NULLs as
    /// distinct, which is the honest behaviour for resumed files.
    pub msg_uuid: Option<String>,
    /// What one API call says beyond its token classes: what its price
    /// depends on, and which conversation it belongs to (0.3.7).
    #[serde(default)]
    pub detail: UsageDetail,
}

/// One API call's facts beyond its token classes (0.3.7, the usage audit):
/// what its list price depends on (the prompt's size, the 1-hour cache
/// writes, fast mode, US-only inference) and which conversation it belongs
/// to. Stored beside the call (`usage_detail`), keyed like it.
#[derive(Clone, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct UsageDetail {
    /// The part of `tokens.cache_write` written to the 1-hour cache (the
    /// rest went to the 5-minute one), priced at its own rate.
    #[serde(default)]
    pub cache_write_1h: u64,
    /// The call's whole prompt: input, cache reads and cache writes
    /// together (what a vendor's long-context tier is decided on). `0`
    /// when the source didn't say: the classes' sum is used then.
    #[serde(default)]
    pub prompt_tokens: u64,
    /// The vendor's speed for the call (`fast`), when it says.
    #[serde(default)]
    pub speed: Option<String>,
    /// Where the vendor ran the call (`us` for US-only inference), when
    /// it says.
    #[serde(default)]
    pub geo: Option<String>,
    /// What kind of call it is in its conversation.
    #[serde(default)]
    pub kind: CallKind,
    /// The conversation the call belongs to: a subagent's or an automatic
    /// review's calls count under the conversation that started them.
    /// `None`: the event's own session.
    #[serde(default)]
    pub root_session: Option<String>,
}

impl UsageDetail {
    /// The prompt size the call's price tier is decided on: the vendor's
    /// figure, else its classes' sum.
    #[must_use]
    pub fn prompt_of(&self, tokens: &TokenCounts) -> u64 {
        if self.prompt_tokens > 0 {
            return self.prompt_tokens;
        }
        tokens
            .input
            .saturating_add(tokens.cache_read)
            .saturating_add(tokens.cache_write)
    }
}

/// What kind of call one usage event is, in its conversation.
#[derive(
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Debug,
    Default,
    serde::Serialize,
    serde::Deserialize,
)]
pub enum CallKind {
    /// The conversation's own thread.
    #[default]
    Main,
    /// A subagent the conversation started (Claude's Task agents, Codex's
    /// spawned threads).
    Subagent,
    /// An automatic code review the tool ran for the conversation (Codex's
    /// reviewer threads).
    Review,
    /// A context compaction's own call.
    Compaction,
}

impl CallKind {
    /// Stable storage name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            CallKind::Main => "main",
            CallKind::Subagent => "subagent",
            CallKind::Review => "review",
            CallKind::Compaction => "compaction",
        }
    }

    /// Parses a storage name; anything else is the conversation's own.
    #[must_use]
    pub fn parse(value: &str) -> CallKind {
        match value {
            "subagent" => CallKind::Subagent,
            "review" => CallKind::Review,
            "compaction" => CallKind::Compaction,
            _ => CallKind::Main,
        }
    }
}

/// A vendor-observed quota sample for one window (§Q8 `quota_samples`).
#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub struct QuotaSample {
    /// Sample time, UTC epoch milliseconds.
    pub ts: i64,
    /// Vendor-reported percent used, 0–100 (trusted verbatim when
    /// `confidence == Measured`).
    pub used_pct: f64,
    /// When the vendor says the window resets.
    pub resets_at: Option<i64>,
    /// Trust level of the sample.
    pub confidence: Confidence,
    /// V50: this reading was read again and again, at most
    /// [`HELD_GAP_MS`] apart, until then (epoch ms): it held from `ts` to
    /// here. `None` for a reading seen once.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held_until: Option<i64>,
}

/// How far apart two readings of the same value may be and still be one
/// held reading (V50): Codex reads on every turn (about every 12 s); a
/// longer gap is an idle spell, and the reading after it starts afresh.
pub const HELD_GAP_MS: i64 = 120_000;

impl QuotaSample {
    /// The last time this reading was read: `held_until`, else `ts`.
    #[must_use]
    pub fn last_ms(&self) -> i64 {
        self.held_until.map_or(self.ts, |until| until.max(self.ts))
    }

    /// The same reading (value, reset and trust), whenever read.
    #[must_use]
    pub fn same_reading(&self, other: &QuotaSample) -> bool {
        self.used_pct.to_bits() == other.used_pct.to_bits()
            && self.resets_at == other.resets_at
            && self.confidence == other.confidence
    }
}

/// Which pool a reading belongs to.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum WindowKind {
    /// The rolling five-hour pool.
    FiveHour,
    /// The weekly pool. `anchor_ms` is the vendor purchase/period
    /// anchor when the vendor runs anchored phases (`ZCode` 7 d from
    /// purchase); `None` is a plain rolling 7 d window.
    Weekly {
        /// Phase anchor, UTC epoch milliseconds, if anchored.
        anchor_ms: Option<i64>,
    },
    /// The monthly pool (Kimi Code's monthly limit), reset when the vendor
    /// says; 30 days when it doesn't.
    Monthly,
}

impl WindowKind {
    /// Stable storage name (`five_hour` | `weekly` | `monthly`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            WindowKind::FiveHour => "five_hour",
            WindowKind::Weekly { .. } => "weekly",
            WindowKind::Monthly => "monthly",
        }
    }

    /// Window length, milliseconds.
    #[must_use]
    pub const fn width_ms(self) -> i64 {
        match self {
            WindowKind::FiveHour => FIVE_HOURS_MS,
            WindowKind::Weekly { .. } => WEEK_MS,
            WindowKind::Monthly => MONTH_MS,
        }
    }
}

/// The stored window name of a weekly limit on one model only (Claude's
/// per-model week: "Fable only"), before the model's name. It is a limit
/// of its own: kept under its own name beside the all-models windows, so
/// its readings never mix with theirs, and it counts only for that model.
pub const MODEL_WEEK_PREFIX: &str = "weekly:model:";

/// The stored window name of `model`'s own weekly limit.
#[must_use]
pub fn model_week_window(model: &str) -> String {
    format!("{MODEL_WEEK_PREFIX}{model}")
}

/// The half-open-left, closed-right event interval `(t−W, t]` for a
/// rolling window (§Q3: the boundary rule both windows follow
/// identically). An event exactly at `t−W` is OUT; at `t` it is IN.
#[must_use]
pub fn window_bounds(kind: WindowKind, now_ms: i64) -> (i64, i64) {
    (now_ms.saturating_sub(kind.width_ms()), now_ms)
}

/// True when `ts` falls inside the window interval `(lo, hi]`.
#[must_use]
pub fn in_window(ts: i64, (lo, hi): (i64, i64)) -> bool {
    ts > lo && ts <= hi
}

/// An anchored weekly phase: the interval `(a+k·W, a+(k+1)·W]`
/// containing `now`, when an anchor exists (`ZCode` shape). Unanchored
/// windows roll — same as [`window_bounds`].
#[must_use]
pub fn weekly_phase_bounds(anchor_ms: Option<i64>, now_ms: i64) -> (i64, i64) {
    let kind = WindowKind::Weekly { anchor_ms };
    match anchor_ms {
        None => window_bounds(kind, now_ms),
        Some(anchor) => {
            let width = WEEK_MS;
            // Phase index of `now`, floored; anchors before the epoch
            // saturate to phase 0.
            let phase = now_ms
                .saturating_sub(anchor)
                .max(0)
                .checked_div(width)
                .unwrap_or(0);
            let start = anchor.saturating_add(phase.saturating_mul(width));
            (start, start.saturating_add(width))
        }
    }
}

/// Aggregated burn inside a window (the Computed/Estimated basis).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct WindowBurn {
    /// Token counters summed over in-window events.
    pub tokens: TokenCounts,
    /// Credits summed over in-window events (0 when no source reports
    /// credits).
    pub credits: f64,
    /// Event count (a request-granularity proxy).
    pub requests: u64,
}

/// A user-confirmed plan cap (§Q3: "user-confirmed plan cap"; with no
/// cap the engine exposes absolute burn and NO percentage — a
/// denominator is never invented).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct QuotaCap {
    /// Cap in tokens for the window, if confirmed.
    pub tokens: Option<u64>,
    /// Cap in vendor credits for the window, if confirmed.
    pub credits: Option<f64>,
}

impl QuotaCap {
    /// Settings-store encoding: `tokens=<n>` or `credits=<x>` (one
    /// unit per window; the user confirms what their plan bills).
    #[must_use]
    pub fn encode(self) -> Option<String> {
        match (self.tokens, self.credits) {
            (Some(tokens), _) => Some(format!("tokens={tokens}")),
            (None, Some(credits)) => Some(format!("credits={credits}")),
            (None, None) => None,
        }
    }

    /// Parses the settings-store encoding; malformed values return an
    /// empty cap (honest absence, never a guessed denominator).
    #[must_use]
    pub fn decode(value: &str) -> Self {
        if let Some(rest) = value.strip_prefix("tokens=") {
            return QuotaCap {
                tokens: rest.trim().parse::<u64>().ok(),
                credits: None,
            };
        }
        if let Some(rest) = value.strip_prefix("credits=") {
            return QuotaCap {
                tokens: None,
                credits: rest.trim().parse::<f64>().ok(),
            };
        }
        QuotaCap::default()
    }
}

/// The account's quota state in the §Q8 machine. `Unknown`/`Learning`
/// carry NO numeric percentage (never 0% — deep/09 line 516-517,
/// prior F2.4): the type enforces it, [`WindowReading`] holds the
/// `Option`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum QuotaState {
    /// No events, no samples: nothing is known.
    Unknown,
    /// First data arrived; not enough to trust a trend yet.
    Learning,
    /// A live basis exists (a Measured sample, or events to fold).
    Tracking,
    /// The Measured basis went quiet for >[`STALE_AFTER_MS`] — shown,
    /// not trusted as fresh.
    Stale,
    /// The vendor (or a Measured 100%) says the pool is spent.
    Exhausted,
    /// The window the vendor's last reading described has reset since,
    /// and no reading of the new one exists: nothing is known about it
    /// (D-06) — never 0%, never the old percentage.
    ResetSinceReading,
}

/// What basis a percentage came from (decides the Measured vs
/// Computed/Estimated path, §Q3).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PercentageBasis {
    /// Vendor `used_pct`, interpolated between samples with locally
    /// observed deltas (slope clamped, result clamped to `[0,100]`).
    Measured,
    /// `100 × burn / user-confirmed cap`.
    Computed,
}

/// One window's evaluated reading — the engine's output shape for a
/// single pool at a single instant.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct WindowReading {
    /// Machine state.
    pub state: QuotaState,
    /// Percent used, ONLY in `Tracking`/`Stale`/`Exhausted` — `None`
    /// in `Unknown`/`Learning` (never 0%). On a Measured basis it is the
    /// vendor's own reading as of [`Self::measured_at`], verbatim (0.3.7,
    /// the usage audit: it used to add a local projection and still say
    /// Measured); the projection is [`Self::projected`].
    pub percentage: Option<f64>,
    /// An estimate of the percent used now: the vendor's reading plus the
    /// calls made since it, at the last observed %-per-call slope (§Q3
    /// interpolation). Only on a Measured basis, and only when it differs
    /// from the reading; always an estimate, never the vendor's number.
    pub projected: Option<f64>,
    /// What the percentage is based on, when present.
    pub basis: Option<PercentageBasis>,
    /// Trust level of the reading as a whole.
    pub confidence: Confidence,
    /// Absolute burn inside the window (always present — the honest
    /// floor when no percentage exists).
    pub burn: WindowBurn,
    /// When the window resets, only when known (D-06): the vendor's
    /// `resets_at` from a Measured sample, or an anchored phase end.
    /// Never guessed from local use — a rolling window's earliest use
    /// + W reads "now" under steady use (the 0.0.12 QA walk, P12).
    pub resets_at: Option<i64>,
    /// Where [`Self::resets_at`] came from, whenever it is set.
    pub reset_basis: Option<ResetBasis>,
    /// When the vendor reading behind this window was taken (its "as
    /// of"), when one is.
    pub measured_at: Option<i64>,
    /// In `ResetSinceReading` only: what that last reading said, as
    /// history ("40% used, 13 h ago; that window has reset since"), never
    /// as the window's state now.
    pub last_used_pct: Option<f64>,
}

impl WindowReading {
    /// The best figure for "used now", for decisions (ranking, admission):
    /// the projection when there is one, else the reading. Never shown as
    /// the vendor's number.
    #[must_use]
    pub fn best_estimate(&self) -> Option<f64> {
        self.projected.or(self.percentage)
    }
}

/// Readings of one window whose `resets_at` differ by less than this are
/// the same window: a vendor's reset time jitters between readings (QA,
/// 2026-10-21: Codex's moved by up to 75 s, 2,474 times, against 27 real
/// rollovers).
pub const SAME_WINDOW_MS: i64 = 3_600_000;

/// 0.4.3: a newer reading this many points below its window's highest
/// isn't a source lagging (a point or two, [`current_reading`]): the
/// window's use was taken back before its known reset. On the
/// maintainer's Mac, 2026-11-12, an Account read 100% weekly to a 3 PM
/// reset, then its own meter read 25% at 6 AM while its sessions ran:
/// kept at 100%, it was marked out for nine hours with room. 0.5.5 J24:
/// the same holds for a reading that carries the reset (Claude Code's
/// last `/usage`), not only for the app's meter.
pub const EARLY_RESET_DROP: f64 = 10.0;

/// 0.5.5 J24: whether `newer`, read after `held` in the same window, says
/// the window's use was taken back rather than a source lagging: any
/// reading with room after a used-up one (a limit hit, or 100%, is
/// cleared by the next reading that isn't used up), or one
/// [`EARLY_RESET_DROP`] or more below. On the maintainer's 0.5.4 Nightly,
/// an Account hit its weekly limit (Saturday, 7:41 PM, resetting Friday
/// 7 AM), the vendor gave its week back (its meter read 0% the next
/// morning, the reset unchanged), and Claude Code's `/usage` read 15%
/// to 30% the following days with the same reset: the hit, the highest
/// reading of that window, stood as "Hit its limit at 7:41 PM" for five
/// days while the Claude app said 30% used.
#[must_use]
pub fn use_taken_back(held: f64, newer: f64) -> bool {
    (used_up(held) && !used_up(newer)) || held - newer >= EARLY_RESET_DROP
}

/// The reading that describes a window now, from all of its Measured
/// readings — not simply the newest line (QA, 2026-10-21, on 30 days of
/// Codex readings):
/// - the window is the one with the latest `resets_at` (within
///   [`SAME_WINDOW_MS`]): a session resumed days later reports its OLD
///   window, so the newest line can describe a window already gone;
/// - inside it, read oldest first, the highest `used_pct` so far: use
///   only rises within a window, and a concurrent session's reading can
///   lag by a point; but a newer reading that says the use was taken back
///   ([`use_taken_back`]: room after a used-up reading, or a drop of
///   [`EARLY_RESET_DROP`] or more) stands from then on (0.5.5 J24);
/// - a reading with no `resets_at` (a desktop app's meter) is newer news
///   when it was taken after every reading of that window: taken before
///   the window's reset, it is the same window and stands as the app read
///   it, with the known reset (the Claude app's own meter is preferred
///   over a lagging reading of Claude Code's, J24), unless the use was
///   taken back, when it stands on its own with no reset; taken after the
///   reset, it describes a newer window on its own. The newest source
///   wins, never an older one, and the reading returned is one a source
///   read (its time names its source).
#[must_use]
pub fn current_reading(samples: &[QuotaSample]) -> Option<QuotaSample> {
    let measured = || {
        samples
            .iter()
            .filter(|sample| sample.confidence == Confidence::Measured)
    };
    let newest_unreset = measured()
        .filter(|sample| sample.resets_at.is_none())
        .max_by_key(|sample| sample.ts)
        .copied();
    let Some(latest_reset) = measured().filter_map(|sample| sample.resets_at).max() else {
        return newest_unreset;
    };
    let mut in_window: Vec<QuotaSample> = measured()
        .filter(|sample| {
            sample
                .resets_at
                .is_some_and(|at| latest_reset - at < SAME_WINDOW_MS)
        })
        .copied()
        .collect();
    // Oldest first; at one instant, the higher last (it stands).
    in_window.sort_by(|a, b| a.ts.cmp(&b.ts).then(a.used_pct.total_cmp(&b.used_pct)));
    let newest_in_window = in_window.last().map(|sample| sample.ts)?;
    let current = in_window.into_iter().reduce(|held, next| {
        if next.used_pct >= held.used_pct || use_taken_back(held.used_pct, next.used_pct) {
            next
        } else {
            held
        }
    })?;
    let Some(unreset) = newest_unreset else {
        return Some(current);
    };
    if unreset.ts <= newest_in_window {
        return Some(current);
    }
    match current.resets_at {
        // Read inside the window the reset closes: the same window, as the
        // app read it, unless its use was taken back (0.4.3: ended early).
        Some(reset)
            if unreset.ts < reset && !use_taken_back(current.used_pct, unreset.used_pct) =>
        {
            Some(QuotaSample {
                resets_at: Some(reset),
                ..unreset
            })
        }
        _ => Some(unreset),
    }
}

/// True when the window `sample` described has certainly ended by
/// `now_ms`: its reset has passed, or, with no reset known, a whole window
/// length has gone by since it was read (a 5-hour reading 6 hours old says
/// nothing about now).
#[must_use]
pub fn reading_window_ended(sample: &QuotaSample, kind: WindowKind, now_ms: i64) -> bool {
    match sample.resets_at {
        Some(reset) => reset <= now_ms,
        None => now_ms.saturating_sub(sample.ts) >= kind.width_ms(),
    }
}

/// 0.4.9 (AJ-E2312 1): when a limit reached at `since_ms` reset, by its
/// Account's readings `windows` (each window's kind and its samples), or
/// `None` while it may still hold. It reset when a Measured reading found
/// a window used up, in a window still running at `since_ms`, and that
/// window has ended ([`reading_window_ended`]), with no window used up now
/// (out on both, both must reset): the latest such window's end. A limit
/// no reading saw used up never reads as reset (D-06: nothing is known of
/// it), however long ago it was reached. 0.5.5 J24: a window whose use was
/// taken back before its reset (a newer reading of it with room,
/// [`taken_back_at`]) ended then.
#[must_use]
pub fn limit_reset_at(
    windows: &[(WindowKind, &[QuotaSample])],
    since_ms: i64,
    now_ms: i64,
) -> Option<i64> {
    let ended_at = |sample: &QuotaSample, kind: WindowKind, samples: &[QuotaSample]| {
        taken_back_at(samples, sample, kind).unwrap_or_else(|| {
            sample
                .resets_at
                .unwrap_or_else(|| sample.ts.saturating_add(kind.width_ms()))
        })
    };
    let out_now = windows.iter().any(|(kind, samples)| {
        current_reading(samples).is_some_and(|sample| {
            used_up(sample.used_pct) && !reading_window_ended(&sample, *kind, now_ms)
        })
    });
    if out_now {
        return None;
    }
    windows
        .iter()
        .flat_map(|(kind, samples)| {
            samples
                .iter()
                .map(move |sample| (*kind, sample, ended_at(sample, *kind, samples)))
        })
        .filter(|(kind, sample, ended)| {
            sample.confidence == Confidence::Measured
                && used_up(sample.used_pct)
                && *ended > since_ms
                && (*ended <= now_ms || reading_window_ended(sample, *kind, now_ms))
        })
        .map(|(_, _, ended)| ended.min(now_ms))
        .max()
}

/// 0.5.5 J24: when the use of the window a used-up reading `hit` found was
/// taken back before that window ended: the first newer Measured reading
/// of the same window (its reset within [`SAME_WINDOW_MS`]; one with no
/// reset, the app's meter, read before the window could end) that isn't
/// used up. `None` while every newer reading of it is used up.
#[must_use]
pub fn taken_back_at(samples: &[QuotaSample], hit: &QuotaSample, kind: WindowKind) -> Option<i64> {
    let ends = hit
        .resets_at
        .unwrap_or_else(|| hit.ts.saturating_add(kind.width_ms()));
    samples
        .iter()
        .filter(|later| {
            later.confidence == Confidence::Measured
                && later.ts > hit.ts
                && later.ts < ends
                && !used_up(later.used_pct)
                && match (later.resets_at, hit.resets_at) {
                    (Some(at), Some(reset)) => (at - reset).abs() < SAME_WINDOW_MS,
                    _ => true,
                }
        })
        .map(|later| later.ts)
        .min()
}

/// A window used up: no whole percent left (what every screen rounds to
/// "0% left").
#[must_use]
pub fn used_up(used_pct: f64) -> bool {
    (100.0 - used_pct).round() <= 0.0
}

/// One window's part in when an Account out of room has room again
/// ([`room_back`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WindowRoom {
    /// Used up now.
    pub used_up: bool,
    /// Its reset, when known.
    pub resets_at: Option<i64>,
    /// The latest it can reset: its reading's time plus the window's
    /// length (a five-hour window read at 2 PM has reset by 7 PM), when
    /// read.
    pub ends_by: Option<i64>,
}

/// When an Account out of room has room again.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RoomBack {
    /// The window that keeps it out longest (its index among those given).
    pub window: usize,
    /// When it has room again; `None` when a used-up window's reset isn't
    /// known and may come after every known one.
    pub at: Option<i64>,
}

/// 0.4.4: when an Account out of room has room again, the one answer
/// every surface gives (a persona lab's Account, out on both windows, read
/// "resets 7:06 PM" on its tiles, "resets Sun 5:06 PM" in Needs you): the
/// latest reset among its used-up windows, since it can't work until the
/// last of them resets. "Not known" only when a used-up window's reset
/// isn't known and that window may end after the latest known one. `None`
/// when no window is used up.
#[must_use]
pub fn room_back(windows: &[WindowRoom]) -> Option<RoomBack> {
    let out = || windows.iter().enumerate().filter(|(_, w)| w.used_up);
    let latest = out()
        .filter_map(|(at, w)| w.resets_at.map(|reset| (at, reset)))
        .max_by_key(|(_, reset)| *reset);
    let unknown = out().find(|(_, w)| {
        w.resets_at.is_none()
            && !matches!((w.ends_by, latest), (Some(end), Some((_, reset))) if end <= reset)
    });
    match (unknown, latest) {
        (Some((window, _)), _) => Some(RoomBack { window, at: None }),
        (None, Some((window, reset))) => Some(RoomBack {
            window,
            at: Some(reset),
        }),
        (None, None) => None,
    }
}

impl WindowReading {
    /// This reading's part in [`room_back`], as window `kind`: used up when
    /// the vendor says it's spent, or a reading of it rounds to 0% left.
    #[must_use]
    pub fn room(&self, kind: WindowKind) -> WindowRoom {
        let used = match self.state {
            QuotaState::Exhausted => true,
            QuotaState::Tracking | QuotaState::Stale => self.percentage.is_some_and(used_up),
            _ => false,
        };
        WindowRoom {
            used_up: used,
            resets_at: self.resets_at,
            ends_by: self
                .measured_at
                .map(|at| at.saturating_add(kind.width_ms())),
        }
    }
}

/// Where a window's reset time came from. There is no "estimated":
/// a reset time is known or absent (D-06).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ResetBasis {
    /// The vendor's own `resets_at`, from a Measured sample.
    Measured,
    /// The end of an anchored weekly phase: a known schedule.
    Calendar,
}

/// The subscription clock (D-12, composing AJ-E411's calendar core):
/// the account's renewal DATE with provenance and nothing else.
/// Deliberately boring — a date + who said so. No window computation
/// reads or writes it; no code path infers it. Dates are the
/// `YYYY-MM-DD` local-calendar form [`crate::renewal`] defines; the
/// account row's `renewal_date` column is the single storage source.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct SubscriptionClock {
    /// The renewal date, `YYYY-MM-DD`, when one exists (AJ-E411:
    /// user-entered only — every provider's renewal search is
    /// negative as of 2026-10).
    pub renewal_date: Option<String>,
    /// True when the user typed the date (the D-12 sanctioned source).
    pub entered_by_user: bool,
    /// Whether a VERIFIED vendor feed supplied the date (none exists
    /// today; a future feed must be graded per AJ-E601 §6 before it
    /// may set this — the field exists so provenance is explicit).
    pub from_vendor_feed: bool,
}

/// The evaluated subscription state — `Unknown` unless a date exists
/// (D-12); a known date yields whole days until renewal.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RenewalState {
    /// No sanctioned source: no date on the account.
    Unknown,
    /// Days until the recorded renewal date (negative = overdue).
    RenewIn {
        /// Whole days from `today` to the renewal date.
        days: i64,
        /// Whether the user entered the date.
        entered_by_user: bool,
    },
}

impl SubscriptionClock {
    /// Evaluates the clock against an injected `today` (pure; reads
    /// nothing else — isolation is structural: no window function
    /// takes a clock, no clock function takes events). Malformed
    /// stored dates degrade to `Unknown`, never a guess.
    #[must_use]
    pub fn evaluate(&self, today: crate::renewal::CalendarDate) -> RenewalState {
        match self
            .renewal_date
            .as_deref()
            .and_then(crate::renewal::CalendarDate::parse)
        {
            None => RenewalState::Unknown,
            Some(date) => RenewalState::RenewIn {
                days: date.days_until(today),
                entered_by_user: self.entered_by_user,
            },
        }
    }
}

/// Sums the events inside one window for one account (§Q3: the fold).
/// Clock-skew tolerance: an event a few minutes "in the future"
/// simply lands inside `(t−W, t]` and sums — saturating arithmetic and
/// the ``[0,100]`` clamp downstream guarantee no negative headroom.
#[must_use]
pub fn window_burn<'a>(
    events: impl IntoIterator<Item = &'a UsageEvent>,
    account: &str,
    kind: WindowKind,
    now_ms: i64,
) -> WindowBurn {
    let (lo, hi) = match kind {
        WindowKind::FiveHour | WindowKind::Monthly => window_bounds(kind, now_ms),
        WindowKind::Weekly { anchor_ms } => weekly_phase_bounds(anchor_ms, now_ms),
    };
    let mut burn = WindowBurn::default();
    for event in events {
        if event.account == account && in_window(event.ts, (lo, hi)) {
            let tokens = event.tokens;
            burn.tokens.input = burn.tokens.input.saturating_add(tokens.input);
            burn.tokens.output = burn.tokens.output.saturating_add(tokens.output);
            burn.tokens.cache_read = burn.tokens.cache_read.saturating_add(tokens.cache_read);
            burn.tokens.cache_write = burn.tokens.cache_write.saturating_add(tokens.cache_write);
            burn.tokens.reasoning = burn.tokens.reasoning.saturating_add(tokens.reasoning);
            burn.credits += event.credits.unwrap_or(0.0);
            burn.requests = burn.requests.saturating_add(1);
        }
    }
    burn
}

/// Requests an account logged in the half-open interval
/// `(from_ts, to_ts]` — the deltas the Measured interpolation scales.
#[must_use]
fn count_requests_between<'a>(
    events: impl IntoIterator<Item = &'a UsageEvent> + Clone,
    from_ts: i64,
    to_ts: i64,
) -> u64 {
    events
        .into_iter()
        .filter(|event| in_window(event.ts, (from_ts, to_ts)))
        .count() as u64
}

/// Computed percentage `100 × used / cap`, ONLY when a user-confirmed
/// cap exists in the burn's unit (§Q3); `None` otherwise. Clamped to
/// `[0, 100]`.
#[allow(clippy::cast_precision_loss)] // token counts exceed 2^52 never in practice
#[must_use]
pub fn computed_percentage(burn: &WindowBurn, cap: QuotaCap) -> Option<f64> {
    let (used, consumed) = if let Some(tokens) = cap.tokens {
        let total = burn.tokens.input
            + burn.tokens.output
            + burn.tokens.cache_read
            + burn.tokens.cache_write
            + burn.tokens.reasoning;
        (tokens as f64, total as f64)
    } else {
        cap.credits.map(|credit_cap| (credit_cap, burn.credits))?
    };
    if used <= 0.0 {
        return None;
    }
    Some((100.0 * consumed / used).clamp(0.0, 100.0))
}

/// The last observed %-per-request slope between two samples (§Q3
/// interpolation input): `(pct2 − pct1) / requests between their
/// timestamps`. `None` when no requests landed between the samples —
/// the vendor number then stands unchanged.
#[allow(clippy::cast_precision_loss)]
#[must_use]
pub fn slope_pct_per_request(
    first: &QuotaSample,
    second: &QuotaSample,
    requests_between: u64,
) -> Option<f64> {
    if requests_between == 0 {
        return None;
    }
    Some((second.used_pct - first.used_pct) / (requests_between as f64))
}

/// Measured interpolation (§Q3 verbatim): trust the vendor's last
/// `used_pct`; add locally observed request deltas scaled by the last
/// slope; clamp to `[0, 100]`. With no slope the vendor number stands.
#[allow(clippy::cast_precision_loss)]
#[must_use]
pub fn interpolate_percentage(
    last_sample: &QuotaSample,
    slope_per_request: Option<f64>,
    requests_since_sample: u64,
) -> f64 {
    let base = last_sample.used_pct;
    let delta = slope_per_request.map_or(0.0, |slope| slope * (requests_since_sample as f64));
    (base + delta).clamp(0.0, 100.0)
}

/// A window's reset time, only when known (D-06): the vendor's
/// `resets_at` from a Measured sample, else an anchored weekly phase's
/// end. Nothing else — a rolling window's reset is not guessed from
/// local use (P12: earliest in-window use + W is "now" under steady use).
#[must_use]
pub fn known_reset(
    kind: WindowKind,
    now_ms: i64,
    measured_resets_at: Option<i64>,
) -> Option<(i64, ResetBasis)> {
    if let Some(at) = measured_resets_at {
        return Some((at, ResetBasis::Measured));
    }
    match kind {
        WindowKind::Weekly {
            anchor_ms: Some(anchor),
        } => Some((
            weekly_phase_bounds(Some(anchor), now_ms).1,
            ResetBasis::Calendar,
        )),
        _ => None,
    }
}

/// The per-account, per-window evaluation (§Q8 machine + §Q3 maths),
/// pure over the fetched event/sample tails with an injected clock.
///
/// State machine: `Unknown` (no data) → `Learning` (first data) →
/// `Tracking` (a Measured sample OR ≥2 events to fold) ⇄ `Stale`
/// (Measured basis quiet >[`STALE_AFTER_MS`]) → `Exhausted` (Measured
/// ≥100) → after the vendor reset passes with newer data → `Tracking`.
/// `Unknown`/`Learning` never carry a percentage.
#[must_use]
#[allow(clippy::too_many_lines)] // one window, one state machine, its states in order
pub fn evaluate_window(
    events: &[UsageEvent],
    samples: &[QuotaSample],
    account: &str,
    kind: WindowKind,
    cap: QuotaCap,
    now_ms: i64,
) -> WindowReading {
    let account_events: Vec<&UsageEvent> = events
        .iter()
        .filter(|event| event.account == account)
        .collect();
    let burn = window_burn(account_events.iter().copied(), account, kind, now_ms);
    let latest_sample = current_reading(samples);
    let last_activity = account_events
        .iter()
        .map(|event| event.ts)
        .chain(latest_sample.map(|sample| sample.ts))
        .max();

    // The reading's window has ended and nothing newer describes the new
    // one: no percentage and no reset time (D-06). What it said stays as
    // history only.
    if let Some(sample) = latest_sample
        && reading_window_ended(&sample, kind, now_ms)
    {
        return WindowReading {
            state: QuotaState::ResetSinceReading,
            percentage: None,
            basis: None,
            confidence: Confidence::default(),
            burn,
            resets_at: None,
            reset_basis: None,
            measured_at: Some(sample.ts),
            last_used_pct: Some(sample.used_pct.clamp(0.0, 100.0)),
            projected: None,
        };
    }

    // Exhausted: a Measured sample says the pool is spent and its window
    // hasn't ended yet.
    if let Some(sample) = latest_sample
        && sample.used_pct >= 100.0
    {
        return WindowReading {
            state: QuotaState::Exhausted,
            percentage: Some(100.0),
            basis: Some(PercentageBasis::Measured),
            confidence: Confidence::Measured,
            burn,
            resets_at: sample.resets_at,
            reset_basis: sample.resets_at.map(|_| ResetBasis::Measured),
            measured_at: Some(sample.ts),
            last_used_pct: None,
            projected: None,
        };
    }

    let has_measured = latest_sample.is_some();
    let tracking = has_measured || account_events.len() >= 2;
    let state = if !has_measured && account_events.is_empty() {
        QuotaState::Unknown
    } else if !tracking {
        QuotaState::Learning
    } else if has_measured
        && let Some(last) = last_activity
        && now_ms.saturating_sub(last) > STALE_AFTER_MS
    {
        QuotaState::Stale
    } else {
        QuotaState::Tracking
    };

    let mut projected = None;
    let (percentage, basis, confidence, measured_resets_at) =
        if state == QuotaState::Unknown || state == QuotaState::Learning {
            (None, None, Confidence::default(), None)
        } else if let Some(sample) = latest_sample {
            let reading = sample.used_pct.clamp(0.0, 100.0);
            let estimate = measured_percentage(samples, &sample, kind, &account_events);
            projected = ((estimate - reading).abs() >= PROJECTION_SHOWN_PCT).then_some(estimate);
            (
                Some(reading),
                Some(PercentageBasis::Measured),
                Confidence::Measured,
                sample.resets_at,
            )
        } else {
            // Computed path: fold + user-confirmed cap; no cap ⇒ absolute
            // burn only (percentage None — D-06 honest field).
            (
                computed_percentage(&burn, cap),
                Some(PercentageBasis::Computed),
                Confidence::Computed,
                None,
            )
        };
    // Also in Learning: an anchored phase end is a calendar fact.
    // Unknown stays reset-less (nothing is known at all, D-06).
    let reset = if state == QuotaState::Tracking
        || state == QuotaState::Stale
        || state == QuotaState::Learning
    {
        known_reset(kind, now_ms, measured_resets_at)
    } else {
        measured_resets_at.map(|at| (at, ResetBasis::Measured))
    };
    WindowReading {
        state,
        percentage,
        basis,
        confidence,
        burn,
        resets_at: reset.map(|(at, _)| at),
        reset_basis: reset.map(|(_, basis)| basis),
        measured_at: (basis == Some(PercentageBasis::Measured))
            .then(|| latest_sample.map(|sample| sample.ts))
            .flatten(),
        last_used_pct: None,
        projected,
    }
}

/// A projection closer than this to the vendor's reading isn't shown (it
/// would read the same, rounded).
pub const PROJECTION_SHOWN_PCT: f64 = 0.5;

/// True when `prev` (read before `sample`) can be the same window as far
/// as is known: both resets agree, or `prev`'s window was still open when
/// `sample` was read, or, with no reset on `prev`, it was read less than a
/// window's length before.
fn same_window_as_known(prev: &QuotaSample, sample: &QuotaSample, kind: WindowKind) -> bool {
    match (prev.resets_at, sample.resets_at) {
        (Some(a), Some(b)) => (a - b).abs() < SAME_WINDOW_MS,
        (Some(a), None) => a > sample.ts,
        (None, _) => sample.ts.saturating_sub(prev.ts) < kind.width_ms(),
    }
}

/// The Measured path's projection: the vendor's %, interpolated toward
/// now with locally observed request deltas scaled by the slope from the
/// previous reading of the same window. Use only rises inside a window,
/// so a falling pair (a reset between them) gives no slope.
fn measured_percentage(
    samples: &[QuotaSample],
    sample: &QuotaSample,
    kind: WindowKind,
    events: &[&UsageEvent],
) -> f64 {
    let previous = samples
        .iter()
        .filter(|s| {
            s.confidence == Confidence::Measured
                && s.ts < sample.ts
                && same_window_as_known(s, sample, kind)
        })
        .max_by_key(|s| s.ts);
    let slope = previous.and_then(|prev| {
        let between = count_requests_between(events.iter().copied(), prev.ts, sample.ts);
        slope_pct_per_request(prev, sample, between).filter(|slope| *slope >= 0.0)
    });
    let requests_since = count_requests_between(events.iter().copied(), sample.ts, i64::MAX);
    interpolate_percentage(sample, slope, requests_since)
}

/// The whole account reading: both pools plus the separate
/// subscription clock (D-12) — the two clocks are SIBLINGS here,
/// never merged; AJ-E610 renders them with distinct treatments.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct AccountQuota {
    /// The 5 h pool reading.
    pub five_hour: WindowReading,
    /// The weekly pool reading.
    pub weekly: WindowReading,
    /// The subscription clock evaluation (pure date arithmetic).
    pub renewal: RenewalState,
}

/// Everything [`evaluate_account`] needs, bundled (the two clocks'
/// inputs stay siblings here — never merged into one number).
#[derive(Clone, Copy)]
pub struct AccountEvaluation<'a> {
    /// The account's event tail (a 7 d fetch serves both pools).
    pub events: &'a [UsageEvent],
    /// The 5 h window's vendor samples (window-filtered at the store).
    pub samples_five_hour: &'a [QuotaSample],
    /// The weekly window's vendor samples.
    pub samples_weekly: &'a [QuotaSample],
    /// Account id (storage string form).
    pub account: &'a str,
    /// User-confirmed 5 h cap (a percentage exists only when this does).
    pub cap_five_hour: QuotaCap,
    /// User-confirmed weekly cap.
    pub cap_weekly: QuotaCap,
    /// Vendor weekly phase anchor when anchored (`ZCode`), else rolling.
    pub weekly_anchor_ms: Option<i64>,
    /// The separate subscription clock (D-12) — evaluated, never
    /// influenced by the windows.
    pub subscription: &'a SubscriptionClock,
    /// Injected wall clock, epoch milliseconds.
    pub now_ms: i64,
    /// Injected calendar day for the subscription clock.
    pub today: crate::renewal::CalendarDate,
}

/// Evaluates both windows and the subscription clock for one account.
#[must_use]
pub fn evaluate_account(input: AccountEvaluation<'_>) -> AccountQuota {
    AccountQuota {
        five_hour: evaluate_window(
            input.events,
            input.samples_five_hour,
            input.account,
            WindowKind::FiveHour,
            input.cap_five_hour,
            input.now_ms,
        ),
        weekly: evaluate_window(
            input.events,
            input.samples_weekly,
            input.account,
            WindowKind::Weekly {
                anchor_ms: input.weekly_anchor_ms,
            },
            input.cap_weekly,
            input.now_ms,
        ),
        renewal: input.subscription.evaluate(input.today),
    }
}

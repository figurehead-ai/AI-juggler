//! AJ-E827: what one folder's quota display reads from storage, apart from
//! the working out. [`QuotaInputs::read`] is every read
//! [`super::quota_display_as`] makes; [`super::quota_display_from`] works
//! the display out of them with no storage at all. So a caller that holds
//! the storage lock (the alerts tick, for 13 Accounts at a time) reads
//! under it and lets it go before the readings are evaluated.

use juggler_core::quota::{self, QuotaCap, QuotaSample, UsageEvent, UsageSource, WindowKind};
use juggler_core::storage::{SignedInAs, Storage};

/// Readings, each with where it came from (`None`: stored before sources
/// were kept), oldest first.
pub type SourcedSamples = Vec<(QuotaSample, Option<UsageSource>)>;

/// One folder's readings, usage, caps and terms, as storage held them.
#[derive(Clone, Debug)]
pub struct QuotaInputs {
    /// The last week's usage (none when only another Account's readings
    /// are read: the folder's sessions' burn is its own Account's).
    pub(super) events: Vec<UsageEvent>,
    /// The weekly window's phase anchor, if set.
    pub(super) anchor: Option<i64>,
    /// The five-hour readings of the last two weeks, with the newest before.
    pub(super) sourced_five_hour: SourcedSamples,
    /// The weekly readings, likewise.
    pub(super) sourced_weekly: SourcedSamples,
    /// Each model's own week: its last two weeks' readings and the newest
    /// before (filtered to the current ones when worked out).
    pub(super) model_week_rows: Vec<(String, SourcedSamples)>,
    /// The month's readings (a tool whose service reports a month).
    pub(super) sourced_monthly: SourcedSamples,
    /// The caps set for the five-hour and weekly windows.
    pub(super) cap_five_hour: QuotaCap,
    pub(super) cap_weekly: QuotaCap,
    /// The renewal date its Account is set with (its own until moved).
    pub(super) renewal_date: Option<String>,
    /// How many days ahead a renewal is "approaching" (1–30, default 7).
    pub(super) warn_days: i64,
    /// Its credits, as its tool last reported them.
    pub(super) credits: Option<super::CreditsDisplay>,
    /// The Account the folder is signed in to (its own display only).
    pub(super) signed_in_as: Option<String>,
}

impl QuotaInputs {
    /// A folder's own display's reads: its own Account's readings
    /// (AJ-E3210, D-135), and which Account that is.
    #[must_use]
    pub fn read_own(
        storage: &Storage,
        account: &juggler_core::model::Account,
        now_ms: i64,
    ) -> Self {
        let own = storage
            .subscriptions()
            .of_folder(account.id.as_str())
            .unwrap_or_default();
        let mut inputs = Self::read(storage, account, now_ms, SignedInAs::Own(own.as_deref()));
        inputs.signed_in_as = own;
        inputs
    }

    /// The reads for the readings `who` takes: the folder's own, or only
    /// another Account's.
    #[must_use]
    pub fn read(
        storage: &Storage,
        account: &juggler_core::model::Account,
        now_ms: i64,
        who: SignedInAs<'_>,
    ) -> Self {
        let account_id = account.id.as_str();
        let settings = storage.app_settings();
        let usage = storage.usage();
        let events = if matches!(who, SignedInAs::Only(_)) {
            Vec::new()
        } else {
            usage
                .events_for_account(account_id, now_ms - quota::WEEK_MS)
                .unwrap_or_default()
        };
        let anchor = settings
            .get(&juggler_core::storage::anchor_settings_key(account_id))
            .ok()
            .flatten()
            .and_then(|raw| raw.parse::<i64>().ok());
        // Each sample with where it came from (the reading's source in
        // words): the last two weeks and the newest before (every use reads
        // the current window or the newest reading), never the whole
        // history.
        let since = now_ms - 2 * quota::WEEK_MS;
        let sourced = |kind: WindowKind, since: i64| {
            usage
                .sourced_samples_since_as(account_id, kind, since, who)
                .unwrap_or_default()
        };
        let cap = |kind: WindowKind| -> QuotaCap {
            settings
                .get(&juggler_core::storage::cap_settings_key(account_id, kind))
                .ok()
                .flatten()
                .map(|raw| QuotaCap::decode(&raw))
                .unwrap_or_default()
        };
        Self {
            sourced_five_hour: sourced(WindowKind::FiveHour, since),
            sourced_weekly: sourced(WindowKind::Weekly { anchor_ms: anchor }, since),
            sourced_monthly: sourced(WindowKind::Monthly, now_ms - quota::MONTH_MS),
            model_week_rows: usage
                .model_week_samples_since_as(account_id, since, who)
                .unwrap_or_default(),
            cap_five_hour: cap(WindowKind::FiveHour),
            cap_weekly: cap(WindowKind::Weekly { anchor_ms: anchor }),
            // D-62: the renewal its Account is set with (its own until moved).
            renewal_date: storage
                .terms()
                .applying(account)
                .map_or_else(|_| account.renewal_date.clone(), |terms| terms.renewal_date),
            // D-12 via E411's label machine: the approaching threshold is
            // user-tunable 1–30 days, default 7.
            warn_days: settings
                .get("renewal_warn_days")
                .ok()
                .flatten()
                .and_then(|raw| raw.parse::<i64>().ok())
                .unwrap_or(7)
                .clamp(1, 30),
            credits: super::credits_of(storage, account, now_ms),
            events,
            anchor,
            signed_in_as: None,
        }
    }

    /// The cap set for `kind` (the five-hour, else the weekly one).
    pub(super) fn cap(&self, kind: WindowKind) -> QuotaCap {
        if kind == WindowKind::FiveHour {
            self.cap_five_hour
        } else {
            self.cap_weekly
        }
    }

    /// The Account the folder is signed in to, as read.
    #[must_use]
    pub fn signed_in_as(&self) -> Option<&str> {
        self.signed_in_as.as_deref()
    }
}

//! AJ-E3704 G3 (`docs/design/feed-journal-gaps.md`): an Account's runway
//! crossings kept as the feed's history. The quota pass
//! (`sources::quota_pass_at`) writes one for each alert phase it hears:
//! an Earlier notice of kind `runway`, one per Account (D-62), window,
//! reset and phase. It is never a need and never notifies (the alert
//! machine already told the phase), and the bell leaves it out
//! (`centre::HISTORY_KINDS`).

use juggler_core::storage::{NewNotice, Storage};

use super::centre::{self, NoticeFacts, NoticeTarget};
use super::sources::{QuotaSubject, SwitchBack, account_window_data, account_window_facts};

/// AJ-E3704 G3: a quota alert's phase, as a runway crossing names it:
/// the first warning, the last, out of room.
#[must_use]
pub fn runway_phase(alert_kind: &str) -> Option<&'static str> {
    match alert_kind {
        "tray-amber" => Some("low"),
        "actionable" => Some("lower"),
        "exhausted" => Some("out"),
        _ => None,
    }
}

/// A runway crossing as it happened.
#[derive(Clone, Debug, PartialEq)]
pub struct Crossing<'a> {
    /// `low` | `lower` | `out` ([`runway_phase`]).
    pub phase: &'a str,
    /// `5-hour` | `weekly`.
    pub window: &'a str,
    /// Percent left, when read.
    pub left: Option<f64>,
    /// That reading is an estimate.
    pub estimate: bool,
    /// When the window resets, epoch ms.
    pub resets_at_ms: Option<i64>,
    /// Live sessions on the Account.
    pub sessions: u32,
}

/// AJ-E3704 G3: a runway crossing kept as the feed's history: an Earlier
/// notice of kind `runway`, one per Account, window, reset and phase (its
/// key; `centre::record` writes a key once while it is kept). It is never a
/// need and never notifies: the alert machine already told the phase.
#[must_use]
pub fn runway_notice(subject: &QuotaSubject, crossing: &Crossing<'_>) -> NewNotice {
    let Crossing {
        phase,
        window,
        left,
        estimate,
        resets_at_ms,
        sessions,
    } = *crossing;
    // Clamped to 0–100 first: the cast can't truncate.
    #[allow(clippy::cast_possible_truncation, reason = "clamped to 0–100 first")]
    let left = left.map(|left| left.clamp(0.0, 100.0).round() as i64);
    let label = &subject.name;
    let about = if estimate { "about " } else { "" };
    let title = match (phase, left) {
        ("out", _) | (_, Some(0)) => format!("{label} ran out of its {window} window"),
        (_, Some(left)) => format!("{label} dropped to {about}{left}% of its {window} window"),
        (_, None) => format!("{label} is running low on its {window} window"),
    };
    NewNotice {
        key: format!(
            "runway:{}:{window}:{}:{phase}",
            subject.id,
            resets_at_ms.map_or_else(|| "none".to_owned(), |at| (at / 60_000).to_string())
        ),
        kind: "runway".to_owned(),
        title,
        detail: String::new(),
        data: account_window_data(
            subject,
            &NoticeFacts {
                phase: Some(phase.to_owned()),
                estimate: estimate.then_some(true),
                ..account_window_facts(subject, window, resets_at_ms, sessions)
            },
        ),
        action: Some("open".to_owned()),
        meter: left,
        ..NewNotice::default()
    }
}

/// When the window an open room need (under one of `keys`) is about was
/// due to reset, as the need kept it.
pub(super) fn was_due(storage: &Storage, keys: &[String]) -> Option<i64> {
    keys.iter().find_map(|key| {
        let open = storage.notices().open_by_key(key).ok().flatten()?;
        serde_json::from_str::<serde_json::Value>(&open.data)
            .ok()?
            .pointer("/facts/resets_at_ms")?
            .as_i64()
    })
}

/// A reset notice's data: the Account, the window, the work that can
/// switch back and (AJ-E3704 G3) when that window was due to reset, so the
/// feed tells it on the card of that window's crossings.
pub(super) fn reset_data(
    subject: &QuotaSubject,
    window: &str,
    back: Option<&SwitchBack>,
    was_due: Option<i64>,
) -> String {
    centre::data_of(
        &NoticeTarget {
            account_id: Some(subject.folder.clone()),
            session_id: back.map(|back| back.session_id.clone()),
            ..NoticeTarget::default()
        },
        &NoticeFacts {
            window: Some(window.to_owned()),
            account: Some(subject.name.clone()),
            sessions: back.map(|back| back.count),
            resets_at_ms: was_due,
            ..NoticeFacts::default()
        },
    )
}

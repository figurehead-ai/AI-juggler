//! AJ-E3704 G3: an Account's room on the observation bus. Each alert pass
//! publishes `Observed::RunwayLeft` for an Account whose whole percent
//! left changed since its last publish (held here, in memory, never
//! stored): publishing only at the alert's three phases would starve a
//! watch set at 50 %.
//!
//! - **Per Account (D-62).** The folders signed in to one Account share
//!   its room: its newest real reading is its room, and the observation
//!   goes to each of its folders (a watch names a folder; a watch on any
//!   Account hears the same percent twice, which its rule ignores).
//! - **The tightest window.** One share per Account, the window with the
//!   least left: a watch never hears the 5-hour and the weekly windows
//!   interleaved.
//! - **Measured only.** A computed or measured reading counts; an
//!   estimate doesn't (a watch's "runs below" claims a measured fact).

use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;

use crate::features::quota::{QuotaDisplayInfo, WindowDisplay};

/// The share each Account was last published at, by Account (its
/// subscription's id, or a lone folder's).
#[derive(Debug, Default)]
pub struct Published(Mutex<HashMap<String, u8>>);

/// One folder's reading this pass.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    /// The Account it belongs to (its subscription, else the folder).
    pub owner: String,
    /// The folder.
    pub folder: String,
    /// Whole percent left in its tightest window.
    pub left: u8,
    /// When that reading was taken, epoch ms.
    pub measured_at: i64,
}

fn measured(window: &WindowDisplay) -> bool {
    matches!(window.badge.as_deref(), Some("measured" | "computed"))
        && window.percentage.is_some_and(f64::is_finite)
        && !matches!(
            window.state.as_str(),
            "unknown" | "learning" | "unmeasured" | "reset"
        )
}

/// A folder's room now: whole percent left in its tightest measured
/// window, and when it was read; `None` with no measured reading.
#[must_use]
pub fn left_of(display: &QuotaDisplayInfo) -> Option<(u8, i64)> {
    if display.unavailable_reason.is_some() {
        return None;
    }
    [&display.five_hour, &display.weekly]
        .into_iter()
        .flatten()
        .filter(|window| measured(window))
        .filter_map(|window| {
            let used = window.percentage?;
            // Clamped to 0–100 first: the cast can't truncate.
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "clamped to 0–100 first"
            )]
            let left = (100.0 - used).clamp(0.0, 100.0).round() as u8;
            Some((left, window.measured_at_ms.unwrap_or(0)))
        })
        .min_by_key(|(left, _)| *left)
}

impl Published {
    /// What to publish: for each Account whose share left differs from
    /// its last publish, its folders and the share now.
    pub fn changes(&self, readings: &[Reading]) -> Vec<(String, u8)> {
        let mut by_owner: BTreeMap<&str, Vec<&Reading>> = BTreeMap::new();
        for reading in readings {
            by_owner.entry(&reading.owner).or_default().push(reading);
        }
        let Ok(mut last) = self.0.lock() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (owner, folders) in by_owner {
            let Some(newest) = folders.iter().max_by_key(|reading| reading.measured_at) else {
                continue;
            };
            if last.get(owner) == Some(&newest.left) {
                continue;
            }
            last.insert(owner.to_owned(), newest.left);
            out.extend(
                folders
                    .iter()
                    .map(|reading| (reading.folder.clone(), newest.left)),
            );
        }
        out
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]
mod tests {
    use super::{Published, Reading};

    fn reading(owner: &str, folder: &str, left: u8, at: i64) -> Reading {
        Reading {
            owner: owner.into(),
            folder: folder.into(),
            left,
            measured_at: at,
        }
    }

    #[test]
    fn it_publishes_only_when_the_whole_percent_changes() {
        let published = Published::default();
        assert_eq!(
            published.changes(&[reading("acct", "work", 62, 1)]),
            vec![("work".to_owned(), 62)]
        );
        assert!(
            published
                .changes(&[reading("acct", "work", 62, 2)])
                .is_empty(),
            "the same share: nothing"
        );
        assert_eq!(
            published.changes(&[reading("acct", "work", 61, 3)]),
            vec![("work".to_owned(), 61)]
        );
    }

    /// The proposal's own case: a watch set at 50 % hears every whole
    /// percent, so it fires on 49 though no alert phase is near.
    #[test]
    fn a_watch_set_at_half_hears_its_crossing() {
        use crate::features::observe::{Observation, Observed, Subject};
        use crate::features::watches::conditions::{Memo, Registry, Verdict};
        use crate::features::watches::model::Param;
        let rule = Registry::shipped().get("runway_below").unwrap();
        let published = Published::default();
        let mut memo = Memo::default();
        let mut met = Vec::new();
        for (at, left) in [(1, 62_u8), (2, 62), (3, 55), (4, 50), (5, 49), (6, 48)] {
            for (folder, percent) in published.changes(&[reading("acct", "work", left, at)]) {
                let obs = Observation {
                    at_ms: at,
                    subject: Subject {
                        account: Some(folder),
                        ..Subject::default()
                    },
                    event: Observed::RunwayLeft { percent },
                    replayed: false,
                };
                if matches!(
                    rule.on(Some(&Param::Percent(50)), &mut memo, &obs),
                    Verdict::Met
                ) {
                    met.push(percent);
                }
            }
        }
        assert_eq!(met, vec![49], "once, as it crossed");
    }

    #[test]
    fn an_accounts_folders_share_its_newest_reading() {
        let published = Published::default();
        let mut out = published.changes(&[
            reading("acct", "work", 40, 10),
            reading("acct", "work-2", 38, 20),
            reading("solo", "solo", 90, 5),
        ]);
        out.sort();
        assert_eq!(
            out,
            vec![
                ("solo".to_owned(), 90),
                ("work".to_owned(), 38),
                ("work-2".to_owned(), 38)
            ]
        );
    }
}

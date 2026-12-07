//! D-181: an old limit reading never reads as current. The figure a window
//! leads with ([`WindowDisplay::headline`]) and Bot's words for it.

use super::{READING_OLD_MS, WindowDisplay};

const NOW: i64 = 1_800_000_000_000;
const DAY: i64 = 86_400_000;

fn window(percentage: f64, projected: Option<f64>, measured_at_ms: i64) -> WindowDisplay {
    WindowDisplay {
        state: "tracking".to_owned(),
        percentage: Some(percentage),
        projected_pct: projected,
        badge: Some("measured".to_owned()),
        stale_note_ms: None,
        resets_at_ms: None,
        reset_basis: None,
        measured_at_ms: Some(measured_at_ms),
        burned_tokens: 0,
        burned_io_tokens: 0,
        burned_credits: None,
        headroom_tokens: None,
        runway: None,
        source: Some("desktop_app".to_owned()),
        source_words: Some("the Claude app".to_owned()),
        last_used_pct: None,
    }
}

/// The maintainer's report on 0.5.6: a day-old "29% left" (71% used) while
/// the calls since had used the week up. The estimate leads.
#[test]
fn an_old_reading_with_a_worse_estimate_leads_with_the_estimate() {
    let head = window(71.0, Some(100.0), NOW - DAY).headline(NOW).unwrap();
    assert!(head.estimated);
    assert!((head.used - 100.0).abs() < f64::EPSILON);
    assert!((head.read - 71.0).abs() < f64::EPSILON);
    assert_eq!(head.old_at_ms, Some(NOW - DAY));
    // Never past 100.
    let over = window(71.0, Some(130.0), NOW - DAY).headline(NOW).unwrap();
    assert!((over.used - 100.0).abs() < f64::EPSILON);
}

/// Without an estimate, or with a kinder one, an old reading leads as
/// itself, and says it's old.
#[test]
fn an_old_reading_without_a_worse_estimate_leads_as_itself_and_is_old() {
    for projected in [None, Some(50.0), Some(71.0), Some(f64::NAN)] {
        let head = window(71.0, projected, NOW - DAY).headline(NOW).unwrap();
        assert!(!head.estimated, "{projected:?}");
        assert!((head.used - 71.0).abs() < f64::EPSILON);
        assert_eq!(head.old_at_ms, Some(NOW - DAY));
    }
}

/// A fresh reading leads as it is: the estimate never overrides it.
#[test]
fn a_fresh_reading_leads_as_it_is() {
    let head = window(71.0, Some(100.0), NOW - READING_OLD_MS + 1)
        .headline(NOW)
        .unwrap();
    assert!(!head.estimated);
    assert!((head.used - 71.0).abs() < f64::EPSILON);
    assert_eq!(head.old_at_ms, None);
    // At the hour it's old.
    let old = window(71.0, Some(100.0), NOW - READING_OLD_MS)
        .headline(NOW)
        .unwrap();
    assert!(old.estimated);
}

/// No percentage, no headline: a missing number is never 0%.
#[test]
fn no_reading_no_headline() {
    let mut none = window(0.0, Some(100.0), NOW - DAY);
    none.percentage = None;
    assert_eq!(none.headline(NOW), None);
    none.percentage = Some(f64::NAN);
    assert_eq!(none.headline(NOW), None);
}

/// Bot's Account rows say the same: the estimate says so and names the
/// reading; an old reading says how old; a fresh one says nothing more.
#[test]
fn bots_words_for_an_old_reading() {
    use crate::features::bot::world::used_note;
    let estimated = window(71.0, Some(100.0), NOW - DAY).headline(NOW).unwrap();
    assert_eq!(
        used_note(&estimated, NOW).as_deref(),
        Some("estimated; last reading 71% used, yesterday")
    );
    let old = window(71.0, None, NOW - DAY).headline(NOW).unwrap();
    assert_eq!(used_note(&old, NOW).as_deref(), Some("as of yesterday"));
    let fresh = window(71.0, Some(100.0), NOW - 60_000)
        .headline(NOW)
        .unwrap();
    assert_eq!(used_note(&fresh, NOW), None);
}

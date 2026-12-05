#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use super::*;

const HOUR: i64 = 3_600_000;
const DAY: i64 = 24 * HOUR;
const NOW: i64 = 200 * DAY;

fn obs(signal: &str, kind: &str, id: &str, grp: Option<&str>, at: i64) -> Observation {
    Observation {
        seq: 0,
        at_ms: at,
        signal: signal.to_owned(),
        surface: "feed".to_owned(),
        subject_kind: kind.to_owned(),
        subject_id: id.to_owned(),
        grp: grp.map(str::to_owned),
        report_id: None,
    }
}

/// `n` signals, one a day from `days_ago` on.
fn daily(
    signal: &str,
    kind: &str,
    id: &str,
    grp: Option<&str>,
    n: i64,
    days_ago: i64,
) -> Vec<Observation> {
    (0..n)
        .map(|i| obs(signal, kind, id, grp, NOW - (days_ago - i) * DAY))
        .collect()
}

#[test]
fn a_clear_pattern_on_a_group_is_a_like_and_a_negative_one_a_dislike() {
    let mut log = daily("pinned", "group", "failure", Some("failure"), 4, 10);
    log.extend(daily("opened", "group", "failure", Some("failure"), 6, 9));
    log.extend(daily("less_like", "group", "usage", Some("usage"), 5, 8));
    let derived = derive(&log, NOW, 0);
    let like = derived.iter().find(|d| d.subject_id == "failure").unwrap();
    assert_eq!(like.stance, Stance::Likes);
    assert!(like.confidence >= CLEAR, "{like:?}");
    assert_eq!(label(like, "failure"), "You read failure posts closely");
    assert_eq!(why(like), "You pinned 4 and opened 6 in the last 1 week");
    let dislike = derived.iter().find(|d| d.subject_id == "usage").unwrap();
    assert_eq!(dislike.stance, Stance::Dislikes);
    assert_eq!(label(dislike, "usage"), "You skip usage posts");
}

#[test]
fn too_little_evidence_writes_nothing() {
    // A burst in one session: many signals, one day.
    let burst: Vec<Observation> = (0..12)
        .map(|i| obs("pinned", "group", "task", Some("task"), NOW - HOUR + i))
        .collect();
    assert!(derive(&burst, NOW, 0).is_empty(), "fewer than 3 days");
    // Four signals on four days.
    assert!(
        derive(
            &daily("pinned", "group", "task", Some("task"), 4, 6),
            NOW,
            0
        )
        .is_empty()
    );
    // Mixed signs: not a pattern.
    let mut mixed = daily("pinned", "group", "pool", Some("pool"), 4, 10);
    mixed.extend(daily("less_like", "group", "pool", Some("pool"), 4, 9));
    assert!(derive(&mixed, NOW, 0).is_empty());
}

#[test]
fn caring_about_an_entity_needs_its_questions() {
    let mut log = daily("opened", "project", "web-app", Some("finish"), 8, 12);
    assert!(derive(&log, NOW, 0).is_empty(), "opens alone aren't caring");
    log.extend(daily("asked", "project", "web-app", Some("finish"), 3, 5));
    let cares = derive(&log, NOW, 0);
    assert_eq!(cares.len(), 1);
    assert_eq!(cares[0].stance, Stance::CaresAbout);
    assert_eq!(label(&cares[0], "web-app"), "You follow web-app");
}

#[test]
fn old_signals_decay_with_a_21_day_half_life() {
    let fresh = daily("pinned", "group", "failure", Some("failure"), 5, 6);
    let stale = daily("pinned", "group", "failure", Some("failure"), 5, 120);
    assert!(!derive(&fresh, NOW, 0).is_empty());
    assert!(derive(&stale, NOW, 0).is_empty(), "|score| fell under 6");
    assert!((weight("ignored") + 0.5).abs() < f64::EPSILON);
    assert!(weight("unlearn").abs() < f64::EPSILON);
}

#[test]
fn a_forgotten_preference_isnt_learned_again_for_90_days() {
    let mut log = daily("pinned", "group", "failure", Some("failure"), 6, 10);
    log.push(obs(
        "unlearn",
        "group",
        "failure",
        Some("failure"),
        NOW - DAY,
    ));
    assert!(derive(&log, NOW, 0).is_empty());
    let later: Vec<Observation> = log
        .iter()
        .cloned()
        .map(|mut o| {
            if o.signal != "unlearn" {
                o.at_ms += 92 * DAY;
            }
            o
        })
        .collect();
    assert!(
        !derive(&later, NOW + 92 * DAY, 0).is_empty(),
        "after 90 days it may be learned"
    );
}

#[test]
fn reading_reports_in_one_part_of_the_day_is_a_timing_rule() {
    let opens: Vec<Observation> = (0..12)
        .map(|day| Observation {
            surface: "report".to_owned(),
            ..obs(
                "opened",
                "report",
                &format!("r{day}"),
                Some("report"),
                NOW - (20 - day) * DAY + 9 * HOUR,
            )
        })
        .collect();
    let derived = derive(&opens, NOW, 0);
    let rule = derived.iter().find(|d| d.stance == Stance::Rule).unwrap();
    assert_eq!(rule.part.as_deref(), Some("morning"));
    assert_eq!(label(rule, ""), "You read reports in the morning");
    assert!(
        derive(&opens[..8], NOW, 0)
            .iter()
            .all(|d| d.stance != Stance::Rule),
        "fewer than 10 days"
    );
}

//! Bot memory v2's dreaming (0.5.10, §8) on a real store: old events
//! rolled up into their pattern with its dates, the shape stored, and
//! the model's reflections promoted, contradicted or retired by what the
//! patterns they cite do next.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "a test: a failed step fails the test"
)]

use std::sync::Arc;

use gyrus::Batch;
use jiff::tz::TimeZone;
use juggler_core::storage::NewNotice;

use super::gate::{Candidate, Live, Named, Provenance, What, Words, Writer, Written};
use super::tests::state;
use super::{dreaming, outcomes, pack};
use crate::state::AppState;

const DAY: i64 = 86_400_000;
const HOUR: i64 = 3_600_000;
/// Monday 30 Nov 2026, 00:00 UTC.
const MON: i64 = 1_795_996_800_000;

/// The session `s-web`, as an entities pass writes it.
fn session(state: &Arc<AppState>) {
    let storage = state.storage.lock().unwrap();
    let mut b = Batch::new();
    b.node(gyrus::NewNode {
        authority: gyrus::Authority::App,
        ..gyrus::NewNode::new("session", "session:s-web", gyrus::Label::none(), MON - DAY)
    });
    state.world.write(state, &storage, &b, MON).unwrap();
}

/// `s-web` stopped with an error at each of `times`, written through the
/// write path.
fn failures(state: &Arc<AppState>, first: usize, times: &[i64]) {
    let storage = state.storage.lock().unwrap();
    let mut notices = Vec::new();
    for (n, at) in times.iter().enumerate() {
        let new = NewNotice {
            key: format!("failed:s-web:{}", first + n),
            kind: "failed".to_owned(),
            origin: "app".to_owned(),
            title: "A session stopped with an error".to_owned(),
            data: r#"{"target": {"session_id": "s-web"}}"#.to_owned(),
            ..NewNotice::default()
        };
        let id = storage.notices().record(&new, *at).unwrap().unwrap();
        notices.push(storage.notices().get(id).unwrap().unwrap());
    }
    let snap = state.world.ready(state, &storage).unwrap();
    let live = Live {
        snap: &snap,
        reader: storage.world(),
    };
    let (written, _) = outcomes::batch(&notices, &live, &pack::NoAliases, &TimeZone::UTC);
    drop(snap);
    let at = times.iter().copied().max().unwrap_or(MON);
    state.world.write(state, &storage, &written, at).unwrap();
}

fn pattern_key() -> String {
    pack::pattern_key("session_failed", "session:s-web").unwrap()
}

/// Runs one consolidation at `now` and writes it.
fn dream(state: &Arc<AppState>, now: i64) -> dreaming::Consolidated {
    let storage = state.storage.lock().unwrap();
    let (batch, done) = dreaming::plan(&storage.world(), now, &TimeZone::UTC, 10_000);
    state.world.write(state, &storage, &batch, now).unwrap();
    done
}

/// Failures on Thursday afternoons for four weeks: once their events are
/// past the kind's retention they are rolled up into the one pattern,
/// which keeps every count and day and gains its shape; nothing is lost.
#[test]
fn old_events_roll_up_into_their_pattern_with_its_dates_and_shape() {
    let (_dir, state) = state();
    session(&state);
    let thu = MON + 3 * DAY;
    let times = [
        thu + 14 * HOUR,
        thu + 7 * DAY + 15 * HOUR,
        thu + 14 * DAY + 13 * HOUR,
        thu + 21 * DAY + 14 * HOUR,
        thu + 21 * DAY + 16 * HOUR,
    ];
    failures(&state, 0, &times);
    let retention = pack::event("session_failed").unwrap().retention;
    #[expect(clippy::cast_possible_truncation, reason = "a few days, in ms")]
    let later = thu + 21 * DAY + (retention * 86_400_000.0) as i64 + DAY;
    let done = dream(&state, later);
    assert_eq!(done.rolled_up, 4, "{done:?}");
    assert!(done.moved.iter().all(|(_, verb)| *verb == "rolled_up"));
    let storage = state.storage.lock().unwrap();
    let reader = storage.world();
    assert!(reader.of_kind("event", 0, 10).unwrap().is_empty());
    let row = reader.node(&pattern_key()).unwrap().unwrap();
    assert_eq!(row.props["count"], 5);
    assert_eq!(row.props["distinct_days"], 4);
    assert_eq!(row.props["rolled_up"], 4);
    assert_eq!(row.props["first_seen"], times[0]);
    assert_eq!(row.props["shape"]["weekday"], "Thursday");
    assert_eq!(row.props["shape"]["part"], "afternoon");
    assert_eq!(done.shaped, 1);
}

/// A reflection the model wrote enters on probation; it is promoted once
/// the pattern it cites happens again, and retired once that pattern is
/// gone.
#[test]
fn a_reflection_is_promoted_when_its_pattern_agrees_and_retired_when_it_is_gone() {
    let (_dir, state) = state();
    session(&state);
    failures(&state, 0, &[MON + 10 * HOUR, MON + DAY + 10 * HOUR]);
    let reflect = |words: &str| {
        let storage = state.storage.lock().unwrap();
        let snap = state.world.ready(&state, &storage).unwrap();
        let live = Live {
            snap: &snap,
            reader: storage.world(),
        };
        let utc = TimeZone::UTC;
        let mut writer = Writer::new(&live, &pack::NoAliases, &utc);
        let written = writer.write(&Candidate {
            what: What::State {
                predicate: "insight".to_owned(),
                subject: Named::key("session:s-web"),
                object: None,
                value: Some(Words::trusted(words)),
            },
            at_ms: MON + 2 * DAY,
            provenance: Provenance::Model {
                cites: vec![pattern_key()],
            },
        });
        let batch = writer.finish();
        drop(snap);
        state
            .world
            .write(&state, &storage, &batch, MON + 2 * DAY)
            .unwrap();
        match written {
            Written::Added(key) => key,
            other => panic!("{other:?}"),
        }
    };
    let key = reflect("web fails in the morning");
    {
        let storage = state.storage.lock().unwrap();
        let row = storage.world().node(&key).unwrap().unwrap();
        assert_eq!(row.authority, gyrus::Authority::Model);
        assert_eq!(row.props["probation"], true);
        assert_eq!(row.props["cite_counts"][pattern_key()], 2);
        let derived = storage
            .world()
            .linked_to(&pattern_key(), "derived_from", "state", 10)
            .unwrap();
        assert_eq!(derived.len(), 1, "linked to what it rests on");
    }
    // Nothing new: it waits.
    let done = dream(&state, MON + 3 * DAY);
    assert_eq!((done.promoted, done.retired), (0, 0), "{done:?}");
    // It happens again: promoted.
    failures(&state, 2, &[MON + 3 * DAY + 10 * HOUR]);
    let done = dream(&state, MON + 4 * DAY);
    assert_eq!(done.promoted, 1, "{done:?}");
    {
        let storage = state.storage.lock().unwrap();
        let row = storage.world().node(&key).unwrap().unwrap();
        assert_eq!(row.props["probation"], false);
        assert!(row.tier >= gyrus::Tier::Mid);
        assert!((row.confidence - dreaming::PROMOTED_CONFIDENCE).abs() < 1e-6);
    }
    // A second reflection, then the pattern goes: retired.
    let second = reflect("web fails on Tuesdays");
    {
        let storage = state.storage.lock().unwrap();
        let mut gone = Batch::new();
        gone.op(gyrus::Op::Remove { key: pattern_key() });
        state
            .world
            .write(&state, &storage, &gone, MON + 5 * DAY)
            .unwrap();
    }
    let done = dream(&state, MON + 6 * DAY);
    assert_eq!(done.retired, 1, "{done:?}");
    assert!(done.moved.contains(&(second.clone(), "retired")));
    let storage = state.storage.lock().unwrap();
    let row = storage.world().node(&second).unwrap().unwrap();
    assert!(row.archived && row.valid_to.is_some());
}

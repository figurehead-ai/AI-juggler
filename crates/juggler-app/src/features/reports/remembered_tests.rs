#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

//! Bot memory v2 §10a (0.5.10, AJ-E3885): a briefing's "what changed"
//! reads its window's Events and "is this new?" their Patterns, as named
//! facts with their counts and dates, on the record they are about, and
//! the report's check lets a sentence say those numbers. Judged by the
//! facts (names, counts, dates), never by exact words.

use std::sync::Arc;

use gyrus::Batch;
use jiff::tz::TimeZone;

use super::*;
use crate::features::ai::world::gate::{Candidate, Live, Provenance, What, Writer, Written};
use crate::features::bot::dto::{BotRowKind, BotState};
use crate::features::bot::world::tests_support::row;

const HOUR: i64 = 3_600_000;
const DAY: i64 = 24 * HOUR;
/// Monday 30 Nov 2026, 00:00 UTC.
const MON: i64 = 1_795_996_800_000;

fn state() -> (tempfile::TempDir, Arc<AppState>) {
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::bare_state(dir.path().to_path_buf());
    (dir, state)
}

/// The persona bank's maintainer-shaped sessions: `s-web` (project
/// `shop-web`) and `s-api` (project `shop-api`), as an entities pass
/// writes them.
fn sessions(state: &Arc<AppState>) {
    let storage = state.storage.lock().unwrap();
    let mut b = Batch::new();
    for key in ["session:s-web", "session:s-api"] {
        b.node(gyrus::NewNode {
            authority: gyrus::Authority::App,
            ..gyrus::NewNode::new("session", key, gyrus::Label::none(), MON - DAY)
        });
    }
    state.world.write(state, &storage, &b, MON).unwrap();
}

/// `session` stopped with an error at each of `times`, through the write
/// path.
fn failed(state: &Arc<AppState>, session: &str, first: i64, times: &[i64]) {
    let storage = state.storage.lock().unwrap();
    let snap = state.world.ready(state, &storage).unwrap();
    let live = Live {
        snap: &snap,
        reader: storage.world(),
    };
    let utc = TimeZone::UTC;
    let mut writer = Writer::new(&live, &crate::features::ai::world::pack::NoAliases, &utc);
    for (n, at) in times.iter().enumerate() {
        let id = first + i64::try_from(n).unwrap();
        let written = writer.write(&Candidate {
            what: What::Event {
                kind: "session_failed".to_owned(),
                roles: vec![("session".to_owned(), session.to_owned())],
                qualities: Vec::new(),
                fields: Vec::new(),
            },
            at_ms: *at,
            provenance: Provenance::Notice {
                kind: "failed".to_owned(),
                key: format!("failed:{session}:{id}"),
                id,
            },
        });
        assert!(
            matches!(written, Written::Added(_) | Written::Counted(_)),
            "{written:?}"
        );
    }
    let batch = writer.finish();
    drop(snap);
    state.world.write(state, &storage, &batch, MON).unwrap();
}

fn session_row(id: &str, project: &str) -> Row {
    let mut r = row(BotRowKind::Session, id, Some(BotState::Failed));
    r.id = id.to_owned();
    r.project_id = Some(project.to_owned());
    r
}

/// A briefing of Thursday afternoon: `s-web` failed twice in it, and had
/// failed on Monday and Tuesday before (a repeat: 4 times on 3 days since
/// 30 Nov); `s-api` failed once, its first time. Each fact goes on its
/// own session's outcome, says its name, count and day, and the report's
/// check accepts its numbers.
#[test]
fn a_briefing_names_the_windows_events_new_or_repeated() {
    let (_dir, state) = state();
    sessions(&state);
    let thu = MON + 3 * DAY;
    failed(&state, "s-web", 0, &[MON + 14 * HOUR, MON + DAY + 9 * HOUR]);
    failed(&state, "s-web", 2, &[thu + 13 * HOUR, thu + 15 * HOUR]);
    failed(&state, "s-api", 10, &[thu + 14 * HOUR]);
    let window = (thu + 12 * HOUR, thu + 17 * HOUR);
    let storage = state.storage.lock().unwrap();
    let reader = storage.world();
    let events = crate::features::ai::world::memories::happened(&reader, window, 50);
    assert_eq!(events.len(), 2, "one event a session in the window");
    let names = |key: &str| match key {
        "session:s-web" => Some("Fix checkout".to_owned()),
        "session:s-api" => Some("Rate limits".to_owned()),
        _ => None,
    };
    let pattern_of = |key: &str| reader.node(key).ok().flatten().map(|row| row.props);
    let recalled = recall(&events, &pattern_of, &names, window, &TimeZone::UTC);
    assert_eq!(recalled.len(), 2, "{recalled:?}");
    let web = recalled
        .iter()
        .find(|r| r.remembered.line.contains("Fix checkout"))
        .unwrap();
    let api = recalled
        .iter()
        .find(|r| r.remembered.line.contains("Rate limits"))
        .unwrap();
    // The repeat: twice in the window, 4 times on 3 days since 30 Nov.
    assert!(web.remembered.line.contains("30 Nov"), "{web:?}");
    for n in [2, 4, 3] {
        assert!(web.remembered.numbers.contains(&n), "{n} in {web:?}");
    }
    assert!(!web.remembered.line.contains("first time"), "{web:?}");
    // The first time.
    assert!(api.remembered.line.contains("first time"), "{api:?}");
    assert_eq!(api.remembered.numbers, vec![1]);
    // On the records they are about.
    let rows = [
        session_row("s-web", "shop-web"),
        session_row("s-api", "shop-api"),
    ];
    let mut outcomes = vec![
        Outcome {
            id: "s-web".into(),
            name: "Fix checkout".into(),
            ..Outcome::default()
        },
        Outcome {
            id: "s-api".into(),
            name: "Rate limits".into(),
            ..Outcome::default()
        },
    ];
    attach(&mut outcomes, &rows, &recalled, &|kind, id| {
        crate::features::ai::world::pack::entity_key(kind, id)
    });
    assert_eq!(outcomes[0].remembered, vec![web.remembered.clone()]);
    assert_eq!(outcomes[1].remembered, vec![api.remembered.clone()]);
    assert!(
        outcomes[0]
            .facts()
            .iter()
            .any(|(_, v)| v.to_string().contains("30 Nov")),
        "a fact the briefer reads"
    );
    for n in [2, 4, 3] {
        assert!(
            outcomes[0].numbers().contains(&n),
            "the check lets {n} be said"
        );
    }
}

/// An agent's own progress note is the reports module's event: the
/// briefing quotes the note, never retells it as a remembered fact.
#[test]
fn a_progress_note_is_not_told_twice() {
    let (_dir, state) = state();
    sessions(&state);
    let mut turn = super::super::note_turns::tests::note("n1", "s-web", MON + HOUR);
    turn.answer = Some("Done: retries.".to_owned());
    turn.project = None;
    let candidate = super::super::notes::event_of(&turn).unwrap();
    {
        let storage = state.storage.lock().unwrap();
        let written = crate::features::ai::world::memories::write(
            &state,
            &storage,
            std::slice::from_ref(&candidate),
            MON + HOUR,
        );
        assert!(matches!(written[0], Written::Added(_)), "{written:?}");
    }
    let storage = state.storage.lock().unwrap();
    let reader = storage.world();
    let events = crate::features::ai::world::memories::happened(&reader, (MON, MON + DAY), 50);
    assert_eq!(events.len(), 1, "the note is a counted event");
    assert_eq!(events[0].props["count"], 1);
    let recalled = recall(
        &events,
        &|_| None,
        &|_| Some("Fix checkout".to_owned()),
        (MON, MON + DAY),
        &TimeZone::UTC,
    );
    assert!(recalled.is_empty(), "{recalled:?}");
}

//! 0.5.11: the move to one Pattern per act ([`behaviour::SPLIT`]) on a
//! large store made by an earlier release's code (`AIJ_LARGE_STORE`:
//! hundreds of Patterns and thousands of acts, some Patterns forgotten,
//! some learned records forgotten, some corrections). A copy is opened,
//! never the folder itself. `AIJ_LARGE_OUT`: where its figures go (JSON).

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::print_stdout,
    reason = "a test: a failed step fails the test"
)]

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use juggler_core::storage::memory::reports::Observation;
use serde_json::{Value, json};

use super::behaviour;
use crate::features::ai::world::pack;
use crate::state::AppState;

/// The action Patterns and events, each with its `about` and `act`.
fn action_nodes(
    state: &Arc<AppState>,
    sort: pack::Sort,
) -> Vec<(String, String, Option<String>, i64)> {
    let storage = state.storage.lock().unwrap();
    let kind = sort.node_kind().unwrap();
    let mut out = Vec::new();
    let mut after = 0;
    loop {
        let page = storage.world().of_kind(kind, after, 500).unwrap();
        let Some(last) = page.last().map(|r| r.id) else {
            break;
        };
        after = last;
        for row in page {
            if row.props.get("event").and_then(Value::as_str) != Some(behaviour::ACTION) {
                continue;
            }
            let at = |field: &str| {
                ["same", "fields"]
                    .iter()
                    .find_map(|part| row.props.pointer(&format!("/{part}/{field}")))
                    .and_then(Value::as_str)
                    .map(str::to_owned)
            };
            let count = row.props.get("count").and_then(Value::as_i64).unwrap_or(0);
            out.push((row.key, at("about").unwrap_or_default(), at("act"), count));
        }
    }
    out
}

/// The large store moves once, off the window's thread, in one write:
/// what the user forgot stays forgotten, their corrections stay, the
/// marker is set only once stored, and each act counts on its own.
#[test]
#[ignore = "needs AIJ_LARGE_STORE: a large store made by an earlier release's code"]
fn a_large_store_made_before_the_split_by_act_moves_onto_it_once() {
    let old = std::path::PathBuf::from(std::env::var("AIJ_LARGE_STORE").unwrap());
    let made: Value =
        serde_json::from_str(&std::fs::read_to_string(old.join("fixture.json")).unwrap()).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let status = std::process::Command::new("cp")
        .arg("-R")
        .arg(format!("{}/.", old.display()))
        .arg(dir.path())
        .status()
        .unwrap();
    assert!(status.success());
    let state = crate::test_support::bare_state(dir.path().to_path_buf());
    {
        let storage = state.storage.lock().unwrap();
        state.world.ready(&state, &storage).unwrap();
    }
    let split = || {
        let storage = state.storage.lock().unwrap();
        storage.app_settings().get(behaviour::SPLIT).unwrap()
    };
    let notes = || {
        let storage = state.storage.lock().unwrap();
        crate::features::bot::user_card::told_records(&storage, 200)
            .iter()
            .map(|r| r.text.clone())
            .collect::<Vec<_>>()
    };
    let observations = || {
        let storage = state.storage.lock().unwrap();
        storage.observations().since(0, 100_000).unwrap()
    };
    let corrections: Vec<String> = made["corrections"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_owned())
        .collect();
    let forgotten: Vec<String> = made["forgotten_patterns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_owned())
        .collect();
    let unlearned: Vec<String> = made["forgotten_learned"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_owned())
        .collect();
    assert!(!forgotten.is_empty() && !unlearned.is_empty() && !corrections.is_empty());
    // The store as it was made.
    assert_eq!(split(), None);
    let patterns_before = action_nodes(&state, pack::Sort::Pattern);
    let events_before = action_nodes(&state, pack::Sort::Event);
    assert!(
        patterns_before.iter().all(|(_, _, act, _)| act.is_none()),
        "the old split"
    );
    let forgotten_abouts: HashSet<String> = forgotten
        .iter()
        .filter_map(|key| {
            let about = key
                .split_once(":observed:")
                .map(|(_, rest)| format!("observed:{rest}"))?;
            Some(about)
        })
        .collect();
    assert_eq!(forgotten_abouts.len(), forgotten.len());
    for about in &forgotten_abouts {
        assert!(
            !patterns_before.iter().any(|(_, a, _, _)| a == about),
            "{about}: forgotten in the store as made"
        );
    }
    let kept_notes = notes();
    for words in &corrections {
        assert!(
            kept_notes.iter().any(|t| t.contains(words.as_str())),
            "{words}"
        );
    }
    let obs_before = observations();
    // A failed write: nothing moves and nothing is marked.
    let now = crate::commands::now_millis();
    let failed = {
        let storage = state.storage.lock().unwrap();
        let started = Instant::now();
        let _ = behaviour::pass_failing(&state, &storage, now);
        started.elapsed()
    };
    assert_eq!(split(), None, "never marked before it is stored");
    // Only the purge every pass runs first went through: the Patterns and
    // events of things whose learned record the user forgot (0.5.10's
    // forget, its events left to the next pass).
    let unlearned_set: HashSet<&str> = unlearned.iter().map(String::as_str).collect();
    let without = |nodes: &[(String, String, Option<String>, i64)]| {
        nodes
            .iter()
            .filter(|(_, about, _, _)| !unlearned_set.contains(about.as_str()))
            .cloned()
            .collect::<Vec<_>>()
    };
    let purged = patterns_before.len() - without(&patterns_before).len();
    assert_eq!(
        action_nodes(&state, pack::Sort::Pattern),
        without(&patterns_before)
    );
    assert_eq!(
        action_nodes(&state, pack::Sort::Event),
        without(&events_before),
        "no event moved"
    );
    // The move, as the upkeep runs it (`learning::pass`, which holds the
    // store's lock throughout), while another thread asks for the store
    // every 5 ms as a window's command would.
    let stop = Arc::new(AtomicBool::new(false));
    let waiter = {
        let state = Arc::clone(&state);
        let stop = Arc::clone(&stop);
        std::thread::spawn(move || {
            let mut waits = Vec::new();
            while !stop.load(Ordering::Relaxed) {
                let asked = Instant::now();
                drop(state.storage.lock().unwrap());
                waits.push(asked.elapsed());
                std::thread::sleep(Duration::from_millis(5));
            }
            waits
        })
    };
    std::thread::sleep(Duration::from_millis(20));
    let started = Instant::now();
    let passed = super::pass(&state);
    let took = started.elapsed();
    std::thread::sleep(Duration::from_millis(20));
    stop.store(true, Ordering::Relaxed);
    let waits = waiter.join().unwrap();
    let longest_wait = waits.iter().max().copied().unwrap_or_default();
    assert_eq!(split().as_deref(), Some("about,act"), "marked once stored");
    let patterns_after = action_nodes(&state, pack::Sort::Pattern);
    let events_after = action_nodes(&state, pack::Sort::Event);
    // What the user forgot stays forgotten; their corrections stay theirs.
    for about in &forgotten_abouts {
        assert!(
            !patterns_after.iter().any(|(_, a, _, _)| a == about),
            "{about}: stays forgotten"
        );
    }
    for subject in &unlearned {
        assert!(
            !patterns_after.iter().any(|(_, a, _, _)| a == subject),
            "{subject}: its learned record was forgotten"
        );
    }
    let kept_notes = notes();
    for words in &corrections {
        assert!(
            kept_notes.iter().any(|t| t.contains(words.as_str())),
            "{words}: stays"
        );
    }
    // Each act on its own: a feed group's Pattern per act counts that
    // act's kept observations (feed groups are always sayable).
    let obs_after = observations();
    assert_eq!(obs_after.len(), obs_before.len(), "no observation touched");
    let mut acts: BTreeMap<(String, String), i64> = BTreeMap::new();
    for obs in &obs_after {
        if obs.subject_kind == "group" && super::derive::weight(&obs.signal) != 0.0 {
            *acts
                .entry((behaviour::about_of(obs), obs.signal.clone()))
                .or_default() += 1;
        }
    }
    let mut group_patterns = 0;
    let mut mismatched = Vec::new();
    for (_, about, act, count) in &patterns_after {
        let Some(act) = act else { continue };
        if !about.starts_with("observed:group:") {
            continue;
        }
        group_patterns += 1;
        let want = acts
            .get(&(about.clone(), act.clone()))
            .copied()
            .unwrap_or(0);
        if *count != want {
            mismatched.push(json!({"about": about, "act": act, "count": count, "acts": want}));
        }
    }
    let left_old = patterns_after
        .iter()
        .filter(|(_, _, act, _)| act.is_none())
        .count();
    // Once: a pass after it counts nothing again.
    let again = {
        let started = Instant::now();
        super::pass(&state);
        started.elapsed()
    };
    let patterns_again = action_nodes(&state, pack::Sort::Pattern);
    assert_eq!(patterns_again, patterns_after, "moved once");
    // 0.5.11: the strongest Patterns over all of them, as the card and
    // the memory lines read them every turn, timed here (the best of 5).
    let (strongest_ms, strongest_rows, card_ms) = {
        let storage = state.storage.lock().unwrap();
        let now = crate::commands::now_millis();
        let mut best = Duration::MAX;
        let mut rows = 0;
        for _ in 0..5 {
            let started = Instant::now();
            rows = crate::features::ai::world::memories::strongest_patterns(
                &storage.world(),
                now,
                crate::features::ai::world::memories::Which::default(),
                30,
            )
            .len();
            best = best.min(started.elapsed());
        }
        let world = crate::features::bot::world::World {
            now_ms: now,
            ..crate::features::bot::world::World::default()
        };
        let mut card = Duration::MAX;
        for _ in 0..5 {
            let started = Instant::now();
            let _ = crate::features::bot::user_card::noticed(&storage, &world, true);
            card = card.min(started.elapsed());
        }
        (best.as_micros(), rows, card.as_micros())
    };
    // 0.5.11 (the reviewer): a whole turn's smart context on this store,
    // and the per-record Pattern read before (the latest N linked) and
    // after (ranked over every one), for every record with Patterns.
    let (turn_us, old_read_us, new_read_us, records_read) = {
        use crate::features::ai::world::{assemble, memories};
        let now = crate::commands::now_millis();
        let world = crate::features::bot::world::World {
            now_ms: now,
            ..crate::features::bot::world::World::default()
        };
        let mut turn = BTreeMap::new();
        for (question, about_user) in [
            ("What have you figured out about me so far?", true),
            ("what's going on with my projects?", false),
            ("how many accounts do I have?", false),
        ] {
            let ask = assemble::Ask {
                question,
                world: &world,
                rows: &[],
                screen: None,
                vector: None,
                topic: None,
                recent: &[],
                observed: true,
                facets: &[],
                about_user,
                room: 0,
                skip: &[],
            };
            let mut best = Duration::MAX;
            for _ in 0..3 {
                let started = Instant::now();
                let _ = assemble::assemble(&state, &ask);
                best = best.min(started.elapsed());
            }
            turn.insert(question.to_owned(), best.as_micros());
        }
        let storage = state.storage.lock().unwrap();
        let reader = storage.world();
        let pattern = pack::Sort::Pattern.node_kind().unwrap();
        let mut records: Vec<String> = vec![crate::features::ai::world::link::USER_KEY.to_owned()];
        let mut after = 0;
        loop {
            let page = reader.of_kind("project", after, 500).unwrap_or_default();
            let Some(last) = page.last().map(|r| r.id) else {
                break;
            };
            after = last;
            records.extend(page.into_iter().map(|r| r.key));
        }
        let (mut old_read, mut new_read) = (Duration::MAX, Duration::MAX);
        for _ in 0..3 {
            let started = Instant::now();
            for key in &records {
                let _ = reader.linked_to(key, "involves", pattern, 20);
            }
            old_read = old_read.min(started.elapsed());
            let started = Instant::now();
            for key in &records {
                let which = memories::Which {
                    involves: Some(key),
                    ..memories::Which::default()
                };
                let _ = memories::strongest_patterns(&reader, now, which, 20);
            }
            new_read = new_read.min(started.elapsed());
        }
        (
            turn,
            old_read.as_micros(),
            new_read.as_micros(),
            records.len(),
        )
    };
    let figures = json!({
        "turn_context_us": turn_us,
        "records_read": records_read,
        "per_record_pattern_reads_old_us": old_read_us,
        "per_record_pattern_reads_new_us": new_read_us,
        "strongest_patterns_30_us": strongest_ms,
        "strongest_patterns_rows": strongest_rows,
        "card_noticed_us": card_ms,
        "observations": obs_after.len(),
        "patterns_before": patterns_before.len(),
        "patterns_purged_by_the_failed_pass_forgotten_learned": purged,
        "events_before": events_before.len(),
        "patterns_after": patterns_after.len(),
        "patterns_after_old_split_left": left_old,
        "events_after": events_after.len(),
        "group_patterns_checked": group_patterns,
        "group_count_mismatches": mismatched,
        "failed_write_pass_ms": failed.as_millis(),
        "move_pass_ms": took.as_millis(),
        "next_pass_ms": again.as_millis(),
        "store_asks_during_move": waits.len(),
        "longest_store_wait_ms": longest_wait.as_millis(),
        "learning_passed": format!("{passed:?}"),
        "forgotten_patterns": forgotten.len(),
        "forgotten_learned": unlearned.len(),
        "corrections": corrections.len(),
        "observation_example": format!("{:?}", obs_after.first().map(|o: &Observation| (&o.signal, &o.subject_kind))),
    });
    println!("{figures}");
    if let Ok(out) = std::env::var("AIJ_LARGE_OUT") {
        std::fs::write(out, serde_json::to_string_pretty(&figures).unwrap()).unwrap();
    }
    assert!(mismatched.is_empty(), "{mismatched:?}");
}

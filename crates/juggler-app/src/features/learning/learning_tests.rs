#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use juggler_core::storage::Storage;
use juggler_core::storage::memory::Writers;

use super::*;

const HOUR: i64 = 3_600_000;
const DAY: i64 = 24 * HOUR;
const NOW: i64 = 300 * DAY;

/// A canary project: its id is the bytes that must leave no trace.
const CANARY: &str = "canary-proj-7f3a9c";

fn act<'a>(signal: &'a str, kind: &'a str, id: &'a str, grp: Option<&'a str>) -> Act<'a> {
    Act {
        signal,
        surface: "feed",
        subject_kind: kind,
        subject_id: id,
        grp,
        report_id: None,
    }
}

/// Three weeks of the user opening, pinning and asking about the canary
/// project, and skipping usage posts.
fn three_weeks(storage: &Storage) {
    for day in 0..15 {
        let at = NOW - (20 - day) * DAY;
        record_in(
            storage,
            &act("opened", "project", CANARY, Some("failure")),
            at,
        );
        if day % 3 == 0 {
            record_in(
                storage,
                &act("pinned", "project", CANARY, Some("failure")),
                at + HOUR,
            );
            record_in(
                storage,
                &act("asked", "project", CANARY, Some("failure")),
                at + 2 * HOUR,
            );
        }
        if day % 2 == 0 {
            record_in(
                storage,
                &act("less_like", "group", "usage", Some("usage")),
                at,
            );
        }
    }
}

/// [`three_weeks`], then a pass: the writers it wrote with.
fn learned(storage: &Storage) -> Writers {
    let writers = Writers::for_tests();
    three_weeks(storage);
    pass_in(storage, &writers.learning, NOW, 0).unwrap();
    writers
}

#[test]
fn learning_records_only_while_it_is_on_and_holds_no_words() {
    let storage = Storage::open_in_memory().unwrap();
    assert!(enabled(&storage), "on by default (D-169)");
    assert!(record_in(
        &storage,
        &act("pinned", "project", "web-app", Some("failure")),
        NOW
    ));
    assert!(
        !record_in(
            &storage,
            &act("pinned", "project", "why did web-app stop", None),
            NOW
        ),
        "words are refused"
    );
    set_on(&storage, false, false, NOW).unwrap();
    assert!(
        !record_in(&storage, &act("opened", "project", "web-app", None), NOW),
        "off: nothing recorded"
    );
    assert_eq!(
        storage.observations().count().unwrap(),
        1,
        "off without the box: kept"
    );
}

/// §7.2: the pass writes code-derived preferences with their why, as
/// `observed` records by the app, and nothing reads as the user's words.
#[test]
fn a_pass_writes_the_derived_preferences_with_their_why() {
    let storage = Storage::open_in_memory().unwrap();
    let writers = Writers::for_tests();
    three_weeks(&storage);
    let passed = pass_in(&storage, &writers.learning, NOW, 0).unwrap();
    assert_eq!(passed.written, 2, "{passed:?}");
    let again = pass_in(&storage, &writers.learning, NOW + HOUR, 0).unwrap();
    assert_eq!(again.written, 0, "no churn while the stance and band hold");
    let records = storage
        .memory()
        .current_of_kind(Kind::Observed, None, 10)
        .unwrap();
    let cares = records
        .iter()
        .find(|r| r.subject_key == format!("observed:project:{CANARY}:-"))
        .unwrap();
    assert_eq!(cares.text, format!("You follow {CANARY}"));
    assert_eq!(cares.authority, Authority::App);
    assert!(cares.confidence <= derive::CONFIDENCE_MAX);
    assert!(
        cares.payload["why"]
            .as_str()
            .unwrap()
            .starts_with("You pinned 5 and opened 15")
    );
    assert!(records.iter().any(|r| r.text == "You skip usage posts"));
    // A writer that isn't the learning module's can't write one, nor one
    // surer than 0.9 or by another authority.
    let derived = derive::derive(&storage.observations().since(0, 1_000).unwrap(), NOW, 0);
    let mut record_of_another = record_of(&derived[0], NOW);
    assert!(
        storage
            .memory()
            .remember(
                &writers.digest,
                &crate::features::ai::memory::RedactionSecrets,
                &record_of_another,
                NOW
            )
            .is_err()
    );
    record_of_another.authority = Authority::Model;
    assert!(
        storage
            .memory()
            .remember(
                &writers.learning,
                &crate::features::ai::memory::RedactionSecrets,
                &record_of_another,
                NOW
            )
            .is_err(),
        "the app's authority only"
    );
}

/// §7.2: a preference whose evidence decays is forgotten by the pass.
#[test]
fn a_decayed_preference_is_forgotten() {
    let storage = Storage::open_in_memory().unwrap();
    let writers = learned(&storage);
    // Months later the old signals fall out of the kept window.
    let later = NOW + 100 * DAY;
    storage.observations().prune(later).unwrap();
    let passed = pass_in(&storage, &writers.learning, later, 0).unwrap();
    assert_eq!(passed.decayed, 2);
    assert!(
        storage
            .memory()
            .current_of_kind(Kind::Observed, None, 10)
            .unwrap()
            .is_empty()
    );
}

/// §7.4: one item's Forget removes it and the observations behind it, and
/// it isn't learned again for 90 days.
#[test]
fn one_items_forget_holds_for_90_days() {
    let storage = Storage::open_in_memory().unwrap();
    let writers = learned(&storage);
    let key = format!("observed:project:{CANARY}:-");
    assert!(forget_one(&storage, &key, NOW).unwrap());
    assert!(storage.memory().current(&key).unwrap().is_none());
    three_weeks(&storage);
    pass_in(&storage, &writers.learning, NOW + DAY, 0).unwrap();
    assert!(
        storage.memory().current(&key).unwrap().is_none(),
        "not learned again"
    );
}

/// §7.5, `learning_forget_really_deletes`: after Forget what Bot learned,
/// the canary's bytes are gone from the database file and its WAL, the
/// index holds none of it, and nothing recalls it.
#[test]
fn learning_forget_really_deletes() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("juggler.sqlite");
    let storage = Storage::open(&db).unwrap();
    let writers = learned(&storage);
    let bytes = |path: &std::path::Path| std::fs::read(path).unwrap_or_default();
    let holds = |data: &[u8]| data.windows(CANARY.len()).any(|w| w == CANARY.as_bytes());
    let wal = dir.path().join("juggler.sqlite-wal");
    assert!(
        holds(&bytes(&db)) || holds(&bytes(&wal)),
        "the canary was written"
    );
    let forgotten = forget_learned(&storage, NOW).unwrap();
    assert_eq!(forgotten, 2);
    assert_eq!(storage.observations().count().unwrap(), 0);
    assert!(
        storage
            .memory()
            .current_of_kind(Kind::Observed, None, 10)
            .unwrap()
            .is_empty()
    );
    let in_index: i64 = storage
        .raw_conn()
        .query_row(
            "SELECT count(*) FROM memory_fts WHERE memory_fts MATCH ?1",
            [format!("\"{CANARY}\"")],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(in_index, 0);
    drop(storage);
    assert!(
        !holds(&bytes(&db)),
        "the database file holds no canary byte"
    );
    assert!(!holds(&bytes(&wal)), "the WAL holds no canary byte");
    // Turning learning off with the box ticked does the same.
    let storage = Storage::open(&db).unwrap();
    three_weeks(&storage);
    pass_in(&storage, &writers.learning, NOW, 0).unwrap();
    set_on(&storage, false, true, NOW).unwrap();
    assert_eq!(storage.observations().count().unwrap(), 0);
    drop(storage);
    assert!(!holds(&bytes(&db)) && !holds(&bytes(&wal)));
}

/// §7.1: a Bot question is observed by the entities it resolved to; a
/// notice or post by its project, else its group; ids only.
#[test]
fn questions_posts_and_notices_are_observed_by_their_entities() {
    use crate::features::bot::dto::{BotRowKind, BotScope, BotScopeKind};
    let storage = Storage::open_in_memory().unwrap();
    let scope = BotScope {
        kind: BotScopeKind::Project,
        id: "p-web".into(),
        name: "web-app".into(),
        sessions: Vec::new(),
    };
    let mut cited =
        crate::features::bot::world::tests_support::row(BotRowKind::Session, "api", None);
    cited.project_id = Some("p-api".into());
    assert_eq!(
        asked(&storage, Some(&scope), &[cited.clone(), cited], NOW),
        2
    );
    assert!(record_about(
        &storage,
        "dismissed",
        "notification",
        "quota",
        None,
        NOW
    ));
    assert!(record_about(
        &storage,
        "opened",
        "feed",
        "failed",
        Some("p-web"),
        NOW
    ));
    let kept = storage.observations().since(0, 10).unwrap();
    let said: Vec<(String, String, String)> = kept
        .iter()
        .map(|o| {
            (
                o.signal.clone(),
                o.subject_kind.clone(),
                o.subject_id.clone(),
            )
        })
        .collect();
    assert_eq!(
        said,
        [
            ("asked".into(), "project".into(), "p-web".into()),
            ("asked".into(), "project".into(), "p-api".into()),
            ("dismissed".into(), "group".into(), "usage".into()),
            ("opened".into(), "project".into(), "p-web".into()),
        ]
    );
    assert_eq!(kept[3].grp.as_deref(), Some("failure"));
}

/// The coordinator's proof on the dev build (the maintainer's complaint:
/// "bot is supposed to be collecting memory and behaviours about user"):
/// a pin, an open, a dismissal and a question each write an observation
/// through the path the app takes; over three days the pass turns them
/// into an Observed item; the Memory screen's Noticed count moves from 0
/// to 1 once it is linked; and the next answer's smart context carries it
/// (on-device, §7.5).
#[test]
fn acts_become_an_observed_item_on_the_memory_screen_and_in_the_next_answer() {
    use crate::features::ai::tools::reads::Reads;
    use crate::features::bot::dto::BotRowKind;
    let (_dir, state) = crate::test_support::temp_state();
    let now = crate::commands::now_millis();
    let project = "p-canary-web";
    let mut cited =
        crate::features::bot::world::tests_support::row(BotRowKind::Session, "web", None);
    cited.project_id = Some(project.into());
    let noticed = |state: &std::sync::Arc<crate::state::AppState>| {
        let storage = state.storage.lock().unwrap();
        storage.memory_screen().counts().unwrap().noticed
    };
    assert_eq!(noticed(&state), 0);
    {
        let storage = state.storage.lock().unwrap();
        // Each act as its app path records it (`reports::commands`'s pin
        // and cite open, the notice centre's dismissal, a Bot turn's
        // `asked`), on three days.
        for day in 0..3 {
            let at = now - (2 - day) * DAY - HOUR;
            let pinned = Act {
                signal: "pinned",
                surface: "report",
                subject_kind: "group",
                subject_id: "report",
                grp: Some("report"),
                report_id: Some("r-1"),
            };
            assert!(record_in(&storage, &pinned, at));
            for open in 0..2 {
                let opened = Act {
                    signal: "opened",
                    surface: "report",
                    subject_kind: "project",
                    subject_id: project,
                    grp: Some("report"),
                    report_id: Some("r-1"),
                };
                assert!(record_in(&storage, &opened, at + 1 + open));
            }
            assert!(record_about(
                &storage,
                "dismissed",
                "notification",
                "quota",
                None,
                at + 3
            ));
            assert_eq!(
                asked(&storage, None, std::slice::from_ref(&cited), at + 4),
                1
            );
        }
        let kept = storage.observations().since(0, 100).unwrap();
        let by_signal = |signal: &str| kept.iter().filter(|o| o.signal == signal).count();
        assert_eq!(
            ["pinned", "opened", "dismissed", "asked"].map(by_signal),
            [3, 6, 3, 3]
        );
    }
    // D-173: three acts on three days each make one: the project followed,
    // report posts read closely, and quota notices skipped.
    let passed = pass(&state);
    assert_eq!(passed.written, 3, "{passed:?}");
    let text = {
        let storage = state.storage.lock().unwrap();
        let observed = storage
            .memory()
            .current_of_kind(Kind::Observed, None, 10)
            .unwrap();
        assert_eq!(observed.len(), 3);
        assert!(
            observed.iter().all(|r| r.tier == Tier::Long),
            "seen on 3 days"
        );
        observed
            .iter()
            .map(|r| r.text.clone())
            .find(|t| t.contains(project))
            .unwrap()
    };
    assert_eq!(text, format!("You follow {project}"));
    assert_eq!(
        noticed(&state),
        3,
        "the Memory screen's Noticed count moved"
    );
    let reads = crate::features::bot::tools::app_reads::AppReads::new(&state, now);
    let context = reads
        .smart_context(&format!("anything new on {project}?"), true)
        .unwrap();
    assert!(
        context.iter().any(|line| line.contains(&text)),
        "{context:#?}"
    );
    // A cloud engine is never given it (§7.5).
    let context = reads
        .smart_context(&format!("anything new on {project}?"), false)
        .unwrap();
    assert!(
        !context.iter().any(|line| line.contains(&text)),
        "{context:#?}"
    );
}

/// D-173 (the maintainer's "sooner, then firm up", 2026-12-06): three
/// questions about a project on one day are noticed at once, short tier
/// and an Early sign. Not reinforced, dreaming lowers it after 30 idle
/// days and archives it after 60 (the `memory` node kind's own rules).
/// Seen on two more days, it is promoted to long and comes back.
#[test]
fn a_busy_day_is_noticed_at_once_then_firmed_up_or_let_go() {
    use crate::features::bot::dto::BotRowKind;
    use gyrus::dream::DreamOpts;
    use juggler_core::storage::memory::world::memory_key;
    // The world model's graph, as the app runs it (`temp_state` has none).
    let dir = tempfile::tempdir().unwrap();
    let state = crate::test_support::bare_state(dir.path().to_path_buf());
    let now = crate::commands::now_millis();
    let project = "p-canary-api";
    let mut cited =
        crate::features::bot::world::tests_support::row(BotRowKind::Session, "api", None);
    cited.project_id = Some(project.into());
    let ask = |at: i64| {
        let storage = state.storage.lock().unwrap();
        assert_eq!(asked(&storage, None, std::slice::from_ref(&cited), at), 1);
    };
    for n in 0..3 {
        ask(now - HOUR + n);
    }
    assert_eq!(pass(&state).written, 1);
    let record = {
        let storage = state.storage.lock().unwrap();
        assert_eq!(storage.memory_screen().counts().unwrap().noticed, 1);
        storage
            .memory()
            .current_of_kind(Kind::Observed, None, 10)
            .unwrap()
            .remove(0)
    };
    assert_eq!(record.text, format!("You follow {project}"));
    assert_eq!(record.tier, Tier::Short, "recent");
    assert!(record.confidence <= derive::RECENT_CONFIDENCE_MAX);
    assert_eq!(record.payload["band"], "early");

    let graph = state.world.graph().unwrap();
    let key = memory_key(&record.subject_id);
    let node = || {
        let storage = state.storage.lock().unwrap();
        let snap = state.world.ready(&state, &storage).unwrap();
        snap.id_of(&key)
            .and_then(|id| snap.node(id))
            .cloned()
            .unwrap()
    };
    let dream = |at: i64| {
        let storage = state.storage.lock().unwrap();
        let snap = state.world.ready(&state, &storage).unwrap();
        let planned = storage
            .world()
            .dream(&snap, graph.pack(), &DreamOpts::new(at, 500))
            .unwrap();
        drop(snap);
        state
            .world
            .write(&state, &storage, &planned.batch, at)
            .unwrap();
        planned
    };
    assert_eq!((node().tier, node().priority), (gyrus::Tier::Short, 1));
    // Not reinforced: lowered after 30 idle days, archived after 60.
    dream(now + 31 * DAY);
    assert_eq!(node().priority, 0, "lowered");
    let archived = dream(now + 61 * DAY);
    assert!(
        archived
            .batch
            .ops
            .iter()
            .any(|op| matches!(op, gyrus::Op::Archive { key: k } if *k == key)),
        "archived"
    );
    assert!(node().archived);
    // Seen again on two more days: promoted to long, and back.
    ask(now - 2 * DAY);
    ask(now - DAY);
    assert_eq!(pass(&state).written, 1, "promoted");
    let promoted = {
        let storage = state.storage.lock().unwrap();
        storage
            .memory()
            .current(&record.subject_key)
            .unwrap()
            .unwrap()
    };
    assert_eq!(promoted.tier, Tier::Long);
    assert_eq!((node().tier, node().archived), (gyrus::Tier::Long, false));
}

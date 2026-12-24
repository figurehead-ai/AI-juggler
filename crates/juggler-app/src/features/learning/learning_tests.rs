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
    let mut record_of_another = record_of(&derived[0], "", NOW);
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
        crate::features::bot::memory_screen::summary(&storage)
            .unwrap()
            .noticed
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
        .smart_context(&crate::features::ai::tools::reads::SmartAsk::of(
            &format!("anything new on {project}?"),
            true,
            None,
        ))
        .unwrap();
    assert!(
        context.iter().any(|line| line.contains(&text)),
        "{context:#?}"
    );
    // A cloud engine is never given it (§7.5).
    let context = reads
        .smart_context(&crate::features::ai::tools::reads::SmartAsk::of(
            &format!("anything new on {project}?"),
            false,
            None,
        ))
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
    // The day's three asks reach back an hour: in the first hours after
    // local midnight they fell on the day before (0.5.7, a run at 00:10).
    let now = crate::commands::now_millis();
    let of_day = (now + offset_ms(now)).rem_euclid(DAY);
    let now = if of_day < 2 * HOUR {
        now - of_day - 10 * HOUR
    } else {
        now
    };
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
        assert_eq!(
            crate::features::bot::memory_screen::summary(&storage)
                .unwrap()
                .noticed,
            1
        );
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

/// How many stored nodes have `key`.
fn node_count(state: &std::sync::Arc<crate::state::AppState>, key: &str) -> i64 {
    let storage = state.storage.lock().unwrap();
    storage
        .raw_conn()
        .query_row(
            "SELECT COUNT(*) FROM gyrus_nodes WHERE key = ?1",
            [key],
            |r| r.get(0),
        )
        .unwrap()
}

/// A `kind` link runs from `src` to `dst` in the stored graph.
fn linked(
    state: &std::sync::Arc<crate::state::AppState>,
    src: &str,
    kind: &str,
    dst: &str,
) -> bool {
    let storage = state.storage.lock().unwrap();
    let n: i64 = storage
        .raw_conn()
        .query_row(
            "SELECT COUNT(*) FROM gyrus_links l
             JOIN gyrus_nodes s ON s.id = l.src JOIN gyrus_nodes d ON d.id = l.dst
             WHERE s.key = ?1 AND l.kind = ?2 AND d.key = ?3",
            [src, kind, dst],
            |r| r.get(0),
        )
        .unwrap();
    n > 0
}

/// Three days of a session of `project` opened from the rail, each
/// recorded for it and its project.
fn rail_opens(state: &std::sync::Arc<crate::state::AppState>, project: &str, now: i64) {
    let storage = state.storage.lock().unwrap();
    for day in 0..3 {
        let at = now - (2 - day) * DAY - HOUR;
        assert_eq!(
            record_entity(
                &storage,
                "opened",
                "rail",
                ("session", "s-web-1"),
                Some(project),
                at
            ),
            2
        );
    }
}

/// A state on the data folder `dir`, with the world model's graph and its
/// tables installed.
fn ready_state(dir: &std::path::Path) -> std::sync::Arc<crate::state::AppState> {
    let state = crate::test_support::bare_state(dir.to_path_buf());
    {
        let storage = state.storage.lock().unwrap();
        state.world.ready(&state, &storage).unwrap();
    }
    state
}

/// A state with the world model's graph, its tables installed.
fn world_state() -> (tempfile::TempDir, std::sync::Arc<crate::state::AppState>) {
    let dir = tempfile::tempdir().unwrap();
    let state = ready_state(dir.path());
    (dir, state)
}

/// A state on a copy of the data folder `old` (a store made by an earlier
/// release's code), never the folder itself.
pub(super) fn opened_copy(
    old: &std::path::Path,
) -> (tempfile::TempDir, std::sync::Arc<crate::state::AppState>) {
    let dir = tempfile::tempdir().unwrap();
    let status = std::process::Command::new("/bin/cp")
        .arg("-R")
        .arg(format!("{}/.", old.display()))
        .arg(dir.path())
        .status()
        .unwrap();
    assert!(status.success());
    let state = ready_state(dir.path());
    (dir, state)
}

/// 0.5.7 (ADR-0042 §7.2, item 1c part 5): what Bot notices becomes world
/// nodes: the user's behaviour and preference, each `derived_from` the
/// observed record's `memory` node and `about` its project; the Memory
/// screen still counts it once; the behaviour reads as what the user does;
/// forgetting the item takes them all out of the world model.
#[test]
fn what_bot_notices_becomes_world_nodes_and_its_forget_takes_them() {
    use crate::features::ai::world::link::USER_KEY;
    use crate::features::ai::world::resolve::resolve;
    use juggler_core::storage::memory::world::{entity_key, memory_key, observed_key};
    let (_dir, state) = world_state();
    let now = crate::commands::now_millis();
    let project = "p-canary-web";
    rail_opens(&state, project, now);
    let passed = pass(&state);
    assert_eq!(
        passed.written, 1,
        "the project, not the session: {passed:?}"
    );
    let record = {
        let storage = state.storage.lock().unwrap();
        assert_eq!(
            crate::features::bot::memory_screen::summary(&storage)
                .unwrap()
                .noticed,
            1,
            "once"
        );
        storage
            .memory()
            .current_of_kind(Kind::Observed, None, 10)
            .unwrap()
            .remove(0)
    };
    assert_eq!(record.text, format!("You follow {project}"));
    let id = &record.subject_id;
    let memory = memory_key(id);
    let preference = observed_key("preference", id);
    let behaviour = observed_key("behaviour", id);
    let about = entity_key("project", project);
    for key in [USER_KEY, &memory, &preference, &behaviour, &about] {
        assert_eq!(node_count(&state, key), 1, "{key}");
    }
    assert!(linked(&state, USER_KEY, "prefers", &preference));
    assert!(linked(&state, USER_KEY, "behaves", &behaviour));
    assert!(linked(&state, &preference, "derived_from", &memory));
    assert!(linked(&state, &behaviour, "derived_from", &memory));
    assert!(linked(&state, &preference, "about", &about));
    assert!(linked(&state, &behaviour, "about", &about));
    assert!(linked(&state, &memory, "about", &about));
    // Read now, the behaviour says what the user did, in code's words.
    {
        let storage = state.storage.lock().unwrap();
        let world = crate::features::bot::world::World {
            now_ms: now,
            ..Default::default()
        };
        let line = resolve(&storage, &world, &behaviour, None).unwrap().line;
        eprintln!("behaviour line: {line}");
        // The project's own three opens (its session's count for it).
        assert!(line.starts_with("what you do: You opened 3"), "{line}");
        let line = resolve(&storage, &world, &preference, None).unwrap().line;
        eprintln!("preference line: {line}");
        assert!(line.contains(&record.text), "{line}");
    }
    // A second pass writes nothing and links nothing twice.
    assert_eq!(pass(&state).written, 0);
    assert_eq!(node_count(&state, &preference), 1);
    // Forget takes the record and what was learned with it.
    {
        let storage = state.storage.lock().unwrap();
        assert!(forget_one(&storage, &record.subject_key, now).unwrap());
    }
    for key in [&memory, &preference, &behaviour] {
        assert_eq!(node_count(&state, key), 0, "{key} left the world model");
    }
    assert_eq!(node_count(&state, &about), 1, "the project stays");
}

/// 0.5.7: an observed record written before 0.5.7 (no preference node) is
/// linked on the next pass, and Forget what Bot learned takes every node
/// learned with them.
#[test]
fn an_older_observed_record_is_linked_and_forget_learned_clears_the_nodes() {
    use juggler_core::storage::memory::world::observed_key;
    let (_dir, state) = world_state();
    let now = crate::commands::now_millis();
    {
        // Written by the pass without the link (as 0.5.6 left them).
        let storage = state.storage.lock().unwrap();
        let writers = Writers::for_tests();
        three_weeks(&storage);
        pass_in(&storage, &writers.learning, NOW, 0).unwrap();
    }
    let records = {
        let storage = state.storage.lock().unwrap();
        storage
            .memory()
            .current_of_kind(Kind::Observed, None, 10)
            .unwrap()
    };
    assert_eq!(records.len(), 2);
    let preference = |r: &juggler_core::storage::memory::Record| {
        node_count(&state, &observed_key("preference", &r.subject_id))
    };
    assert!(records.iter().all(|r| preference(r) == 0));
    pass(&state);
    assert!(
        records.iter().all(|r| preference(r) == 1),
        "linked on the next pass"
    );
    {
        let storage = state.storage.lock().unwrap();
        assert_eq!(
            crate::features::bot::memory_screen::summary(&storage)
                .unwrap()
                .noticed,
            2
        );
        forget_learned(&storage, now).unwrap();
    }
    let storage = state.storage.lock().unwrap();
    let left: i64 = storage
        .raw_conn()
        .query_row(
            "SELECT COUNT(*) FROM gyrus_nodes
             WHERE kind IN ('preference', 'behaviour', 'rule', 'memory')",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(left, 0);
}

/// ADR-0042 §7.5 (0.5.7): with Learn from what I do off, the walk leaves
/// what Bot noticed out of the next answer, even on the Mac.
#[test]
fn learning_off_keeps_what_was_noticed_out_of_the_answer() {
    use crate::features::ai::tools::reads::Reads;
    let (_dir, state) = world_state();
    let now = crate::commands::now_millis();
    let project = "p-canary-api";
    rail_opens(&state, project, now);
    assert_eq!(pass(&state).written, 1);
    let text = format!("You follow {project}");
    let reads = crate::features::bot::tools::app_reads::AppReads::new(&state, now);
    let question = format!("anything new on {project}?");
    let context = reads
        .smart_context(&crate::features::ai::tools::reads::SmartAsk::of(
            &question, true, None,
        ))
        .unwrap();
    assert!(context.iter().any(|l| l.contains(&text)), "{context:#?}");
    {
        let storage = state.storage.lock().unwrap();
        set_on(&storage, false, false, now).unwrap();
    }
    let context = reads
        .smart_context(&crate::features::ai::tools::reads::SmartAsk::of(
            &question, true, None,
        ))
        .unwrap();
    assert!(!context.iter().any(|l| l.contains(&text)), "{context:#?}");
}

/// 0.5.7 (§7.1): a pin or an unpin on the rail, and a session opened from
/// the rail or gone to in its app, are recorded (ids only, with the
/// session's project); nothing while learning is off.
#[test]
fn rail_pins_and_opens_are_observed() {
    let (_dir, state) = crate::test_support::temp_state();
    let id = {
        let storage = state.storage.lock().unwrap();
        storage
            .projects()
            .ensure(std::path::Path::new("/lab/web"))
            .unwrap()
            .id
            .to_string()
    };
    crate::manage::project_set_pinned_impl(&state, &id, true).unwrap();
    crate::manage::project_set_pinned_impl(&state, &id, false).unwrap();
    let opened = |kind: &str, id: &str, project: Option<&str>, surface: &str| {
        commands::opened_record(&state, kind, id, project, surface)
    };
    assert_eq!(opened("session", "s-1", Some(&id), "goto").unwrap(), 2);
    assert_eq!(opened("project", &id, None, "rail").unwrap(), 1);
    assert!(opened("app", "x", None, "rail").is_err());
    assert!(opened("session", "s-1", None, "feed").is_err());
    let said: Vec<[String; 4]> = {
        let storage = state.storage.lock().unwrap();
        storage
            .observations()
            .since(0, 20)
            .unwrap()
            .into_iter()
            .map(|o| [o.signal, o.surface, o.subject_kind, o.subject_id])
            .collect()
    };
    let o = |s: &str, f: &str, k: &str, i: &str| [s, f, k, i].map(str::to_owned);
    assert_eq!(
        said,
        [
            o("pinned", "rail", "project", &id),
            o("unpinned", "rail", "project", &id),
            o("opened", "goto", "session", "s-1"),
            o("opened", "goto", "project", &id),
            o("opened", "rail", "project", &id),
        ]
    );
    {
        let storage = state.storage.lock().unwrap();
        set_on(&storage, false, false, NOW).unwrap();
    }
    crate::manage::project_set_pinned_impl(&state, &id, true).unwrap();
    assert_eq!(opened("project", &id, None, "rail").unwrap(), 0);
    let storage = state.storage.lock().unwrap();
    assert_eq!(
        storage.observations().count().unwrap(),
        5,
        "off: nothing more"
    );
}

/// Bot memory v2 §10a (0.5.10, AJ-E3885): each act the user did is an
/// Event, and each thing they act on is its own behaviour Pattern (the
/// registry's `split_by`), with the acts' own count, distinct days and
/// dates: three opens of release posts on three days count 3 on 3 days,
/// and a fourth group's acts never fold into it. A pass reads only new
/// acts (the count never doubles). The Pattern is derived from its
/// observed record, so the item's Forget takes it, and the next pass
/// takes its events.
#[test]
fn what_the_user_does_becomes_a_behaviour_pattern_with_its_counts() {
    use crate::features::ai::world::link::USER_KEY;
    use juggler_core::storage::memory::world::memory_key;
    let (_dir, state) = world_state();
    let now = crate::commands::now_millis();
    {
        let storage = state.storage.lock().unwrap();
        for day in 0..3 {
            let at = now - (2 - day) * DAY - HOUR;
            assert!(record_in(
                &storage,
                &act("opened", "group", "release", Some("release")),
                at
            ));
        }
        assert!(record_in(
            &storage,
            &act("dismissed", "group", "chat", Some("chat")),
            now - HOUR
        ));
    }
    pass(&state);
    let release = Observation {
        signal: "opened".to_owned(),
        subject_kind: "group".to_owned(),
        subject_id: "release".to_owned(),
        grp: Some("release".to_owned()),
        ..Observation::default()
    };
    let chat = Observation {
        signal: "dismissed".to_owned(),
        subject_id: "chat".to_owned(),
        grp: Some("chat".to_owned()),
        ..release.clone()
    };
    let (key, other) = (
        behaviour::pattern_of(&release).unwrap(),
        behaviour::pattern_of(&chat).unwrap(),
    );
    assert_ne!(key, other, "two things acted on, two patterns");
    let props = |key: &str| {
        let storage = state.storage.lock().unwrap();
        storage.world().node(key).unwrap().map(|row| row.props)
    };
    let p = props(&key).expect("the release posts' pattern");
    assert_eq!(p["count"], 3, "{p}");
    assert_eq!(p["distinct_days"], 3, "{p}");
    assert_eq!(p["subject"], USER_KEY, "the user is its bearer");
    assert!(
        p["same"]["what"]
            .as_str()
            .unwrap()
            .contains("\u{201c}release\u{201d} posts"),
        "{p}"
    );
    assert_eq!(props(&other).unwrap()["count"], 1);
    let events = {
        let storage = state.storage.lock().unwrap();
        storage
            .world()
            .linked_to(&key, "instance_of", "event", 10)
            .unwrap()
    };
    assert_eq!(
        events.len(),
        3,
        "one event a day, each linked to its pattern"
    );
    // Read again: no new act, no new count.
    pass(&state);
    assert_eq!(
        props(&key).unwrap()["count"],
        3,
        "a pass reads only new acts"
    );
    // The pattern rests on the observed record; its Forget takes both.
    let record = {
        let storage = state.storage.lock().unwrap();
        storage
            .memory()
            .current(&behaviour::about_of(&release))
            .unwrap()
    };
    if let Some(record) = record {
        assert!(linked(
            &state,
            &key,
            "derived_from",
            &memory_key(&record.subject_id)
        ));
        {
            let storage = state.storage.lock().unwrap();
            assert!(forget_one(&storage, &record.subject_key, now).unwrap());
        }
        assert!(props(&key).is_none(), "the item's forget takes its pattern");
        pass(&state);
        assert_eq!(
            node_count(&state, &events[0].key),
            0,
            "the next pass takes its events"
        );
    }
}

/// 0.5.11 (the reviewer on the split by act): a store made by an earlier
/// release's code moves onto the split by thing and act. A failed write
/// changes nothing and leaves the move to the next pass; then the pass
/// moves it: what the user forgot stays forgotten, what they corrected
/// stays theirs, and each act counts on its own Pattern, in its own
/// words. `AIJ_OLD_STORE`: a data folder made by 0.5.13's code
/// (`release` opened 3 times and dismissed twice, `chat` dismissed 3
/// times and its Pattern forgotten, `docs` opened 3 times and corrected
/// by a note); a copy of it is opened, never the folder itself.
#[test]
#[ignore = "needs AIJ_OLD_STORE: a store made by an earlier release's code"]
fn a_store_made_before_the_split_by_act_moves_onto_it() {
    use crate::features::ai::world::link::USER_KEY;
    let old = std::path::PathBuf::from(std::env::var("AIJ_OLD_STORE").unwrap());
    let (_dir, state) = opened_copy(&old);
    let about = |grp: &str| format!("observed:group:{grp}:{grp}");
    let before = |grp: &str| format!("pattern:action_observed:{USER_KEY}:{}", about(grp));
    let after = |grp: &str, signal: &str| {
        behaviour::pattern_of(&Observation {
            signal: signal.to_owned(),
            subject_kind: "group".to_owned(),
            subject_id: grp.to_owned(),
            grp: Some(grp.to_owned()),
            ..Observation::default()
        })
        .unwrap()
    };
    let props = |k: &str| {
        let storage = state.storage.lock().unwrap();
        storage.world().node(k).unwrap().map(|row| row.props)
    };
    let split = || {
        let storage = state.storage.lock().unwrap();
        storage.app_settings().get(behaviour::SPLIT).unwrap()
    };
    assert_eq!(
        props(&before("release")).unwrap()["count"],
        5,
        "the old store"
    );
    assert!(props(&before("chat")).is_none(), "chat's was forgotten");
    let notes = || {
        let storage = state.storage.lock().unwrap();
        crate::features::bot::user_card::told_records(&storage, 50)
            .iter()
            .any(|r| r.text.contains("docs posts on Mondays"))
    };
    assert!(notes(), "the correction is there");
    // A failed write: nothing moves, and the move waits for the next pass.
    let now = crate::commands::now_millis();
    {
        let storage = state.storage.lock().unwrap();
        let _ = behaviour::pass_failing(&state, &storage, now);
    }
    assert_eq!(split(), None);
    assert_eq!(props(&before("release")).unwrap()["count"], 5);
    assert!(props(&after("release", "opened")).is_none());
    // The pass moves it, once.
    pass(&state);
    assert_eq!(split().as_deref(), Some("about,act"));
    assert!(props(&before("release")).is_none(), "the old pattern went");
    let opened = props(&after("release", "opened")).unwrap();
    let dismissed = props(&after("release", "dismissed")).unwrap();
    assert_eq!(opened["count"], 3, "{opened}");
    assert_eq!(dismissed["count"], 2, "{dismissed}");
    assert!(
        opened["same"]["what"]
            .as_str()
            .unwrap()
            .starts_with("opened "),
        "{opened}"
    );
    assert!(
        dismissed["same"]["what"]
            .as_str()
            .unwrap()
            .starts_with("dismissed "),
        "{dismissed}"
    );
    assert_eq!(props(&after("docs", "opened")).unwrap()["count"], 3);
    // Forgotten stays forgotten; corrected stays the user's.
    assert!(
        props(&after("chat", "dismissed")).is_none(),
        "chat stays forgotten"
    );
    assert!(props(&before("chat")).is_none());
    assert!(notes(), "the correction stays");
    // Once: a pass after it counts nothing again.
    pass(&state);
    assert_eq!(props(&after("release", "opened")).unwrap()["count"], 3);
}

/// 0.5.11 (Bot v3 §3.6, item 7): the `<user>` block's habit lines carry
/// their nodes from where they are made, and each node's linked row
/// opens on What Bot remembers (its link's key is the list's own item,
/// where it is corrected or forgotten): what Bot's last resort links of
/// the user, never a name matched back to a record.
#[test]
fn the_cards_habits_carry_their_nodes_and_each_opens_on_bots_memory() {
    use crate::features::ai::tools::reads::Reads;
    use crate::features::bot::dto::BotRowKind;
    let (_dir, state) = world_state();
    let now = crate::commands::now_millis();
    rail_opens(&state, "p-canary-web", now);
    pass(&state);
    let reads = crate::features::bot::tools::app_reads::AppReads::new(&state, now);
    let card = reads.user_card(true);
    let nodes: Vec<String> = card.iter().flat_map(|l| l.nodes.clone()).collect();
    assert!(!nodes.is_empty(), "{card:?}");
    let rows = reads.node_rows(&nodes);
    let habits: Vec<_> = rows
        .iter()
        .filter(|r| r.kind == BotRowKind::Memory)
        .collect();
    assert_eq!(habits.len(), nodes.len(), "{rows:?}");
    let storage = state.storage.lock().unwrap();
    for row in habits {
        let key = row.memory_key.as_deref().unwrap();
        assert!(row.noticed, "{row:?}");
        assert!(row.title.contains('3'), "its count: {}", row.title);
        assert_eq!(
            crate::features::bot::memory_screen::node_key(&storage, key),
            key
        );
        assert!(
            crate::features::bot::memory_screen::item(&storage, key, now)
                .unwrap()
                .is_some(),
            "{key} opens on What Bot remembers"
        );
    }
}

/// The project `/lab/web` opened once a day for 16 days from `first`.
fn web_opened_16_times(storage: &juggler_core::storage::Storage, first: i64) {
    let web = storage
        .projects()
        .ensure(std::path::Path::new("/lab/web"))
        .unwrap()
        .id
        .to_string();
    for day in 0..16 {
        assert!(record_in(
            storage,
            &act("opened", "project", &web, None),
            first + day * DAY
        ));
    }
}

/// The user card's noticed part at `now`, learning on.
fn card_at(
    storage: &juggler_core::storage::Storage,
    now: i64,
) -> crate::features::bot::user_card::Noticed {
    let world = crate::features::bot::world::World {
        now_ms: now,
        ..crate::features::bot::world::World::default()
    };
    crate::features::bot::user_card::noticed(storage, &world, true)
}

/// 0.5.11 (the reviewer: the card read the 30 latest Patterns and sorted
/// those, so a busy day of one-off acts hid the habit seen 16 times): a
/// Pattern counted 16 times, last 10 days ago, leads 40 newer ones
/// counted once, on the user's card and in Bot's memory lines, both read
/// through `memories::strongest_patterns`.
#[test]
fn the_most_counted_habit_leads_the_card_and_the_memory_lines_over_newer_one_offs() {
    use crate::features::ai::world::memories;
    let (_dir, state) = world_state();
    let now = crate::commands::now_millis();
    {
        let storage = state.storage.lock().unwrap();
        web_opened_16_times(&storage, now - 25 * DAY);
        for n in 0..40 {
            let id = storage
                .projects()
                .ensure(std::path::Path::new(&format!("/lab/one-off-{n:02}")))
                .unwrap()
                .id
                .to_string();
            assert!(record_in(
                &storage,
                &act("opened", "project", &id, None),
                now - HOUR - n * 60_000
            ));
        }
    }
    pass(&state);
    let storage = state.storage.lock().unwrap();
    let first = memories::strongest_patterns(&storage.world(), now, memories::Which::default(), 1);
    assert_eq!(first.len(), 1);
    assert_eq!(first[0].props["count"], 16, "{:?}", first[0].props);
    let card = card_at(&storage, now);
    assert!(
        card.items
            .first()
            .is_some_and(|l| l.text.contains("\u{201c}web\u{201d}") && l.text.contains("16 times")),
        "{:?}",
        card.items
    );
    assert_eq!(card.items[0].nodes, vec![first[0].key.clone()]);
    drop(storage);
    let lines = crate::features::bot::about::lines(&state, "memory", true, now, &[]);
    let web = lines
        .iter()
        .position(|l| l.contains("\u{201c}web\u{201d}") && l.contains("16 times"))
        .expect("the 16-times habit is in the memory lines");
    let one_off = lines.iter().position(|l| l.contains("one-off-"));
    assert!(one_off.is_none_or(|o| web < o), "{lines:#?}");
    assert!(lines[web].contains("16 times"), "{lines:#?}");
}

/// 0.5.11 (the reviewer: a first 30 shared by the user's own habits and
/// the feed's lets 30 stronger feed Patterns empty the card's own list):
/// one own habit counted 16 times behind 40 feed groups counted 20 times
/// each is still on the card and named in Bot's memory lines.
#[test]
fn the_users_own_habit_is_never_crowded_out_by_stronger_feed_patterns() {
    let (_dir, state) = world_state();
    let now = crate::commands::now_millis();
    {
        let storage = state.storage.lock().unwrap();
        web_opened_16_times(&storage, now - 20 * DAY);
        for n in 0..40 {
            let grp = format!("grp-{n:02}");
            for day in 0..20 {
                let at = now - (21 - day) * DAY + n * 60_000;
                assert!(record_in(
                    &storage,
                    &act("dismissed", "group", &grp, Some(&grp)),
                    at
                ));
            }
        }
    }
    pass(&state);
    let storage = state.storage.lock().unwrap();
    let card = card_at(&storage, now);
    assert!(
        card.items
            .iter()
            .any(|l| l.text.contains("\u{201c}web\u{201d}") && l.text.contains("16 times")),
        "{:?}",
        card.items
    );
    assert_eq!(card.feed.len(), crate::features::bot::user_card::FEED_MAX);
    drop(storage);
    let lines = crate::features::bot::about::lines(&state, "memory", true, now, &[]);
    assert!(
        lines
            .iter()
            .any(|l| l.contains("\u{201c}web\u{201d}") && l.contains("16 times")),
        "{lines:#?}"
    );
}

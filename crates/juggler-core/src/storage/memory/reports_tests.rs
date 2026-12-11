#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use rusqlite::Connection;

use super::{MIGRATION, NewReport, Observation, PostedReport, REPORT_KEEP_MS, forget_in};
use crate::storage::Storage;
use crate::storage::memory::NewTurn;
use crate::storage::memory::chat::REPORTS_TOPIC;

const DAY: i64 = 24 * 3_600_000;

fn writing<'a>(id: &'a str, topic: &'a str, end: i64) -> NewReport<'a> {
    NewReport {
        id,
        conversation_id: topic,
        job_id: None,
        trigger: "scheduled",
        trigger_ids: "[]",
        window_start_ms: end - 3_600_000,
        window_end_ms: end,
        prompt_version: 1,
        now_ms: end,
    }
}

fn posted(now: i64) -> PostedReport<'static> {
    PostedReport {
        needs: r#"[{"key":"asks","ids":["s:web"]}]"#,
        sentences: r#"[{"text":"api finished its fixes.","refs":["s:api"]}]"#,
        cites: r#"[{"kind":"session","id":"s:api"}]"#,
        digest_subject: None,
        records_checked: 3,
        engine: Some("apple-on-device"),
        prefs_rev: None,
        has_agent_words: false,
        groups: r#"[{"key":{"kind":"project","id":"p:api","name":"api"},"records":["s:api"]}]"#,
        now_ms: now,
    }
}

fn obs(signal: &str, subject: &str, at: i64) -> Observation {
    Observation {
        at_ms: at,
        signal: signal.to_owned(),
        surface: "feed".to_owned(),
        subject_kind: "project".to_owned(),
        subject_id: subject.to_owned(),
        grp: Some("failure".to_owned()),
        ..Observation::default()
    }
}

/// ADR-0042 §8 (H51): V60 is create-only and safe to run again: run over
/// itself with rows in both tables, nothing changes and nothing fails.
#[test]
fn v60_is_safe_to_run_again() {
    let storage = Storage::open_in_memory().unwrap();
    let topic = storage.chat().reports_topic(1_000).unwrap();
    storage
        .bot_reports()
        .insert_writing(&writing("r1", &topic, 5_000))
        .unwrap();
    storage
        .observations()
        .append(&obs("opened", "web-app", 1_000))
        .unwrap();
    let conn = storage.raw_conn();
    let before = dump(conn, &[]);
    conn.execute_batch(MIGRATION).unwrap();
    conn.execute_batch(MIGRATION).unwrap();
    assert_eq!(dump(conn, &[]), before);
}

/// §8's forward-only test: a V59 database migrates to V60 with the two
/// tables empty and every other table byte-identical.
#[test]
fn v60_migrates_a_v59_database_forward_only() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("juggler.sqlite");
    {
        let storage = Storage::open(&db).unwrap();
        storage
            .chat()
            .append(&NewTurn {
                at_ms: 1_000,
                question: "What finished today?",
                outcome: "answered",
                shown: Some("api finished."),
                cites: "[]",
                entities: "{}",
                has_agent_words: false,
            })
            .unwrap();
    }
    {
        let conn = crate::storage::open_hardened(&db).unwrap();
        conn.execute_batch("DROP TABLE bot_reports; DROP TABLE world_observations;")
            .unwrap();
        conn.pragma_update(None, "user_version", 59).unwrap();
    }
    const V60: [&str; 2] = ["bot_reports", "world_observations"];
    let before = dump(&crate::storage::open_hardened(&db).unwrap(), &V60);
    let storage = Storage::open(&db).unwrap();
    assert_eq!(storage.user_version().unwrap(), Storage::schema_version());
    assert_empty(storage.raw_conn(), &V60);
    assert_eq!(dump(storage.raw_conn(), &V60), before);
}

/// §5.3 and §5.4: a report is written, then posted with its checked
/// words or refused with none; reactions, pins and the feed's page.
#[test]
fn a_report_is_posted_or_refused_and_a_refusal_keeps_no_words() {
    let storage = Storage::open_in_memory().unwrap();
    let topic = storage.chat().reports_topic(0).unwrap();
    let repo = storage.bot_reports();
    assert!(
        repo.insert_writing(&NewReport {
            trigger: "whenever",
            ..writing("bad", &topic, 1)
        })
        .is_err(),
        "a trigger outside the closed set"
    );
    repo.insert_writing(&writing("r1", &topic, 10 * DAY))
        .unwrap();
    repo.insert_writing(&writing("r2", &topic, 11 * DAY))
        .unwrap();
    assert_eq!(repo.writing().unwrap().len(), 2);
    assert!(
        repo.page(None, 11 * DAY, 10).unwrap().is_empty(),
        "nothing while writing"
    );
    assert!(repo.post("r1", &posted(10 * DAY)).unwrap());
    assert!(!repo.post("r1", &posted(10 * DAY)).unwrap(), "posted once");
    assert!(repo.refuse("r2", "check", 11 * DAY).unwrap());
    assert!(repo.refuse("r2", "check", 11 * DAY).is_ok_and(|done| !done));
    assert!(repo.refuse("r1", "made-up", 11 * DAY).is_err());
    let r2 = repo.get("r2").unwrap().unwrap();
    assert_eq!(r2.state, "refused");
    assert_eq!(
        (r2.sentences.as_str(), r2.needs.as_str(), r2.cites.as_str()),
        ("[]", "[]", "[]")
    );
    assert_eq!(r2.groups, "[]", "a refusal keeps no groups");
    assert!(
        repo.get("r1")
            .unwrap()
            .unwrap()
            .groups
            .contains(r#""id":"p:api""#),
        "a posted report keeps its groups (V66)"
    );
    let page = repo.page(None, 11 * DAY, 10).unwrap();
    assert_eq!(
        page.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
        ["r2", "r1"],
        "the gap line and the report, newest first"
    );
    let next = repo
        .page(Some((page[0].posted_ms.unwrap(), "r2")), 11 * DAY, 10)
        .unwrap();
    assert_eq!(next.len(), 1);
    assert_eq!(
        repo.shown_until().unwrap(),
        Some(10 * DAY),
        "the refused report's window was never shown"
    );
    assert_eq!(repo.posted_since(10 * DAY).unwrap(), 1);

    assert!(repo.react("r1", Some("bravo"), 0).is_err());
    assert!(repo.react("r1", Some("useful"), 10 * DAY + 5).unwrap());
    assert!(
        repo.react("r2", Some("useful"), 0).is_ok_and(|done| !done),
        "a gap line takes none"
    );
    let r1 = repo.get("r1").unwrap().unwrap();
    assert_eq!(r1.reaction.as_deref(), Some("useful"));
    assert_eq!(r1.opened_ms, Some(10 * DAY + 5));

    assert!(repo.set_pinned("r1", true, 10 * DAY).unwrap());
    assert_eq!(repo.get("r1").unwrap().unwrap().expires_ms, None);
    assert_eq!(
        repo.prune(100 * DAY).unwrap(),
        1,
        "only the unpinned gap line expires"
    );
    assert!(repo.set_pinned("r1", false, 10 * DAY).unwrap());
    assert_eq!(
        repo.get("r1").unwrap().unwrap().expires_ms,
        Some(10 * DAY + REPORT_KEEP_MS)
    );
}

/// §7.1: a report seen and never opened or reacted to is ignored.
#[test]
fn a_report_seen_and_left_is_ignored() {
    let storage = Storage::open_in_memory().unwrap();
    let topic = storage.chat().reports_topic(0).unwrap();
    let repo = storage.bot_reports();
    for id in ["a", "b"] {
        repo.insert_writing(&writing(id, &topic, DAY)).unwrap();
        repo.post(id, &posted(DAY)).unwrap();
        assert!(repo.mark_seen(id, DAY + 1).unwrap());
        assert!(!repo.mark_seen(id, DAY + 2).unwrap(), "the first time only");
    }
    repo.mark_opened("b", DAY + 3).unwrap();
    let ignored = repo.ignored(2 * DAY).unwrap();
    assert_eq!(ignored.len(), 1);
    assert_eq!(ignored[0].id, "a");
}

/// A store with report `r1` posted on day one; its Reports topic.
fn with_r1(storage: &Storage) -> String {
    let topic = storage.chat().reports_topic(0).unwrap();
    let repo = storage.bot_reports();
    repo.insert_writing(&writing("r1", &topic, DAY)).unwrap();
    repo.post("r1", &posted(DAY)).unwrap();
    topic
}

/// §8: a Forget empties every report naming the subject and hides it;
/// Last messages off deletes the reports that read agents' words; Clear
/// chat history takes the Reports topic and its reports.
#[test]
fn clearing_and_forgetting_reach_the_reports() {
    let storage = Storage::open_in_memory().unwrap();
    let topic = with_r1(&storage);
    let repo = storage.bot_reports();
    repo.insert_writing(&writing("r2", &topic, 2 * DAY))
        .unwrap();
    repo.post(
        "r2",
        &PostedReport {
            has_agent_words: true,
            cites: r#"[{"kind":"session","id":"s:docs"}]"#,
            sentences: r#"[{"text":"docs stopped.","refs":["s:docs"]}]"#,
            groups: "",
            ..posted(2 * DAY)
        },
    )
    .unwrap();
    assert_eq!(repo.forget(&["s:api"]).unwrap(), 1);
    let r1 = repo.get("r1").unwrap().unwrap();
    assert_eq!(r1.state, "forgotten");
    assert!(!r1.sentences.contains("api") && !r1.cites.contains("api"));
    assert_eq!(r1.groups, "[]", "its groups go with its words");
    assert_eq!(
        repo.get("r2").unwrap().unwrap().groups,
        "[]",
        "posted without groups: an empty list"
    );
    assert_eq!(
        repo.page(None, 2 * DAY, 10).unwrap().len(),
        1,
        "a forgotten one is hidden"
    );
    assert_eq!(repo.delete_with_agent_words().unwrap(), 1);
    assert!(repo.get("r2").unwrap().is_none());
    storage.chat().clear().unwrap();
    assert!(
        repo.get("r1").unwrap().is_none(),
        "the topic took its reports"
    );
}

/// §4.1: the Reports topic is never Bot's current topic, so a question
/// asked after the first report opens a topic of its own.
#[test]
fn the_reports_topic_is_never_the_current_one() {
    let storage = Storage::open_in_memory().unwrap();
    assert_eq!(storage.chat().reports_topic(5_000).unwrap(), REPORTS_TOPIC);
    assert_eq!(
        storage.chat().reports_topic(6_000).unwrap(),
        REPORTS_TOPIC,
        "made once"
    );
    let kept = storage
        .chat()
        .append(&NewTurn {
            at_ms: 7_000,
            question: "What finished?",
            outcome: "answered",
            shown: Some("api."),
            cites: "[]",
            entities: "{}",
            has_agent_words: false,
        })
        .unwrap();
    assert_ne!(kept.topic, REPORTS_TOPIC);
    let page = storage.chat().page(None, 10).unwrap();
    assert!(page.topics.iter().all(|t| t.id != REPORTS_TOPIC));
    assert!(
        page.topics.iter().any(|t| t.first),
        "Bot's own first topic stays first"
    );
}

/// §7.1: an observation holds ids and codes only: a signal, surface or
/// subject kind outside its set, or words in an id, is refused.
#[test]
fn an_observation_holds_no_words() {
    let storage = Storage::open_in_memory().unwrap();
    let repo = storage.observations();
    repo.append(&obs("pinned", "web-app", 1)).unwrap();
    for bad in [
        Observation {
            signal: "liked".to_owned(),
            ..obs("pinned", "web-app", 1)
        },
        Observation {
            surface: "email".to_owned(),
            ..obs("pinned", "web-app", 1)
        },
        Observation {
            subject_kind: "person".to_owned(),
            ..obs("pinned", "web-app", 1)
        },
        obs("asked", "why did web-app stop", 1),
        Observation {
            grp: Some("the failures".to_owned()),
            ..obs("pinned", "web-app", 1)
        },
        obs("opened", &"x".repeat(129), 1),
    ] {
        assert!(repo.append(&bad).is_err(), "{bad:?}");
    }
    assert_eq!(repo.count().unwrap(), 1);
}

/// §7.1: kept 90 days and at most 50,000; one subject's and all of them
/// can be deleted (an `unlearn` stays with a subject's forget).
#[test]
fn observations_are_pruned_and_deleted() {
    let storage = Storage::open_in_memory().unwrap();
    let repo = storage.observations();
    repo.append(&obs("opened", "old", 0)).unwrap();
    repo.append(&obs("opened", "web-app", 100 * DAY)).unwrap();
    repo.append(&obs("unlearn", "web-app", 100 * DAY)).unwrap();
    repo.append(&obs("pinned", "api", 100 * DAY)).unwrap();
    assert_eq!(repo.prune(100 * DAY).unwrap(), 1);
    assert_eq!(repo.since(0, 10).unwrap().len(), 3);
    assert_eq!(repo.delete_subject("project", "web-app").unwrap(), 1);
    assert_eq!(
        repo.since(0, 10)
            .unwrap()
            .iter()
            .map(|o| o.signal.as_str())
            .collect::<Vec<_>>(),
        ["unlearn", "pinned"]
    );
    assert_eq!(repo.delete_all().unwrap().0, 2);
    assert_eq!(repo.count().unwrap(), 0);
}

/// A backup scrub of AI Juggler's own copy keeps no report and no
/// observation (§7.5, §8).
#[test]
fn a_backup_copy_keeps_neither() {
    let storage = Storage::open_in_memory().unwrap();
    let topic = storage.chat().reports_topic(0).unwrap();
    storage
        .bot_reports()
        .insert_writing(&writing("r1", &topic, DAY))
        .unwrap();
    storage
        .observations()
        .append(&obs("opened", "web-app", 1))
        .unwrap();
    super::empty_in(storage.raw_conn()).unwrap();
    assert!(storage.bot_reports().get("r1").unwrap().is_none());
    assert_eq!(storage.observations().count().unwrap(), 0);
}

/// Every table's schema and rows, but those whose names start with one
/// of `skip` (a migration's own tables): what must stay byte-identical.
pub(crate) fn dump(conn: &Connection, skip: &[&str]) -> Vec<String> {
    let names: Vec<(String, Option<String>)> = conn
        .prepare(
            "SELECT name, sql FROM sqlite_master WHERE type IN ('table', 'index', 'trigger')
             AND name NOT LIKE 'sqlite_%' ORDER BY name",
        )
        .unwrap()
        .query_map([], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?))
        })
        .unwrap()
        .map(Result::unwrap)
        .filter(|(name, _)| !skip.iter().any(|prefix| name.starts_with(prefix)))
        .collect();
    let mut out = Vec::new();
    for (name, sql) in names {
        out.push(format!("{name}: {}", sql.unwrap_or_default()));
        let Ok(mut select) = conn.prepare(&format!("SELECT * FROM \"{name}\"")) else {
            continue;
        };
        let width = select.column_count();
        let rows = select
            .query_map([], |row| {
                (0..width)
                    .map(|i| row.get_ref(i).map(|v| format!("{v:?}")))
                    .collect::<rusqlite::Result<Vec<_>>>()
            })
            .unwrap();
        out.extend(rows.map(|row| row.unwrap().join("|")));
    }
    out
}

/// Each of `tables` holds no row.
pub(crate) fn assert_empty(conn: &Connection, tables: &[&str]) {
    for table in tables {
        let n: i64 = conn
            .query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 0, "{table}");
    }
}

/// 0.5.7 (found on Dev): after a restart the next window starts where the
/// user last saw a report. A refused report shows a gap line, never its
/// words, so its window still waits: with none posted, the window starts
/// at the oldest refused one's start; once one is posted, at its end.
#[test]
fn the_next_window_starts_where_the_last_shown_report_ended() {
    let storage = Storage::open_in_memory().unwrap();
    let topic = storage.chat().reports_topic(0).unwrap();
    let repo = storage.bot_reports();
    assert_eq!(repo.shown_until().unwrap(), None, "nothing written yet");
    repo.insert_writing(&writing("evening", &topic, DAY))
        .unwrap();
    assert!(repo.refuse("evening", "check", DAY).unwrap());
    assert_eq!(
        repo.shown_until().unwrap(),
        Some(DAY - 3_600_000),
        "refused before the absence: its window is told next"
    );
    repo.insert_writing(&writing("late", &topic, DAY + 7_200_000))
        .unwrap();
    assert!(repo.refuse("late", "check", DAY + 7_200_000).unwrap());
    assert_eq!(repo.shown_until().unwrap(), Some(DAY - 3_600_000));
    repo.insert_writing(&writing("morning", &topic, 2 * DAY))
        .unwrap();
    assert_eq!(
        repo.shown_until().unwrap(),
        Some(DAY - 3_600_000),
        "a report still writing was never shown"
    );
    assert!(repo.post("morning", &posted(2 * DAY)).unwrap());
    assert_eq!(repo.shown_until().unwrap(), Some(2 * DAY));
}

/// V66: a Forget finds a report whose only mention of the subject is in
/// its groups (a project's id), and a copy made before V66 (no groups
/// column) is still forgotten.
#[test]
fn a_forget_reaches_the_groups_and_older_copies() {
    let storage = Storage::open_in_memory().unwrap();
    with_r1(&storage);
    let repo = storage.bot_reports();
    assert_eq!(repo.forget(&["p:api"]).unwrap(), 1);
    assert_eq!(repo.get("r1").unwrap().unwrap().groups, "[]");

    let old = Connection::open_in_memory().unwrap();
    old.execute_batch(
        "CREATE TABLE chat_conversations (id TEXT PRIMARY KEY);
         CREATE TABLE bot_jobs (id TEXT PRIMARY KEY);",
    )
    .unwrap();
    old.execute_batch(MIGRATION).unwrap();
    old.execute_batch(
        "INSERT INTO chat_conversations VALUES ('t');
         INSERT INTO bot_reports (id, conversation_id, trigger, window_start_ms, window_end_ms,
             state, sentences, cites, prompt_version, created_ms)
         VALUES ('r', 't', 'scheduled', 0, 1, 'posted', '[\"s:api\"]', '[]', 1, 0);",
    )
    .unwrap();
    assert_eq!(forget_in(&old, &["s:api"]).unwrap(), 1);
}

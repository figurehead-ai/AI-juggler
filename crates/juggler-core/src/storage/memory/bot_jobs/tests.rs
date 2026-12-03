#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use rusqlite::Connection;

use super::{BACKGROUND_KEPT, BotJobProgress, BotStepRow, NewBotJob, STEPS_MAX};
use crate::storage::Storage;
use crate::storage::memory::NewTurn;

fn turn(storage: &Storage, at: i64) -> (String, String) {
    let kept = storage
        .chat()
        .append(&NewTurn {
            at_ms: at,
            question: "What time is it now?",
            outcome: "answered",
            shown: Some("It is noon."),
            cites: "[]",
            entities: "{}",
            has_agent_words: false,
        })
        .unwrap();
    (kept.topic, kept.id)
}

fn job<'a>(
    id: &'a str,
    kind: &'a str,
    conversation: &'a str,
    turn: Option<&'a str>,
) -> NewBotJob<'a> {
    NewBotJob {
        id,
        kind,
        parent_id: None,
        conversation_id: conversation,
        turn_id: turn,
        state: "running",
        goal: "What time is it now?",
        refs: "[]",
        model: Some("apple-on-device"),
        budget: "{}",
        now_ms: 1_000,
    }
}

fn step(job: &str, seq: i64, summary: Option<&str>) -> BotStepRow {
    BotStepRow {
        job_id: job.to_owned(),
        seq,
        kind: "tool".to_owned(),
        at_ms: 1_000 + seq,
        tool: Some("clock_env".to_owned()),
        args: Some("{}".to_owned()),
        outcome: "ok".to_owned(),
        refs: "[\"r1\"]".to_owned(),
        summary: summary.map(str::to_owned),
        ..BotStepRow::default()
    }
}

/// ADR-0040 §6.1: a run and its steps are kept; a step is appended and
/// never rewritten, only its text emptied; ending a run empties what only
/// a resume needs.
#[test]
fn a_run_keeps_its_steps_and_ending_empties_the_resume_text() {
    let storage = Storage::open_in_memory().unwrap();
    let (conversation, turn_id) = turn(&storage, 1_000);
    let repo = storage.bot_jobs();
    repo.insert(&job("j1", "turn", &conversation, Some(&turn_id)))
        .unwrap();
    repo.append_step(&step("j1", 1, Some("clock_env \u{2192} Now: noon")))
        .unwrap();
    repo.append_step(&step("j1", 2, None)).unwrap();
    assert!(
        repo.append_step(&step("j1", 2, None)).is_err(),
        "a place is taken once"
    );
    assert!(
        repo.append_step(&step("j1", i64::from(STEPS_MAX) + 1, None))
            .is_err()
    );
    assert!(
        repo.progress(
            "j1",
            &BotJobProgress {
                state: "running",
                issued: "[{\"kind\":\"session\",\"id\":\"s-web\"}]",
                scratchpad: "[{\"text\":\"plan\"}]",
                used_steps: 2,
                records_checked: 1,
                now_ms: 1_100,
                ..BotJobProgress::default()
            }
        )
        .unwrap()
    );
    // The frozen trigger: a step's outcome can't be rewritten.
    let conn = storage.raw_conn();
    assert!(
        conn.execute(
            "UPDATE bot_job_steps SET outcome = 'answer' WHERE job_id = 'j1'",
            []
        )
        .is_err()
    );
    assert!(
        conn.execute(
            "UPDATE bot_job_steps SET summary = 'other' WHERE job_id = 'j1' AND seq = 1",
            []
        )
        .is_err()
    );
    repo.end("j1", "done", "answered", Some("{\"parts\":[]}"), 1_200)
        .unwrap();
    let ended = repo.get("j1").unwrap().unwrap();
    assert_eq!(ended.state, "done");
    assert_eq!(ended.scratchpad, "[]");
    assert_eq!(ended.ended_ms, Some(1_200));
    let steps = repo.steps("j1", 0, 10).unwrap();
    assert_eq!(steps.len(), 2);
    assert!(steps.iter().all(|s| s.summary.is_none()));
    assert_eq!(steps[0].tool.as_deref(), Some("clock_env"));
    assert_eq!(repo.of_turn(&turn_id).unwrap().len(), 1);
    // A scratchpad over 8 KB is refused.
    repo.insert(&job("j2", "turn", &conversation, None))
        .unwrap();
    let big = "x".repeat(9_000);
    assert!(
        repo.progress(
            "j2",
            &BotJobProgress {
                state: "running",
                issued: "[]",
                scratchpad: &big,
                ..BotJobProgress::default()
            }
        )
        .is_err()
    );
}

/// §6.2: at start, a turn's or sub-agent's run still live is marked
/// interrupted; a background job stays live to resume.
#[test]
fn at_start_foreground_runs_are_interrupted_and_background_jobs_stay() {
    let storage = Storage::open_in_memory().unwrap();
    let (conversation, _) = turn(&storage, 1_000);
    let repo = storage.bot_jobs();
    repo.insert(&job("t", "turn", &conversation, None)).unwrap();
    repo.insert(&NewBotJob {
        parent_id: Some("t"),
        ..job("s", "sub", &conversation, None)
    })
    .unwrap();
    repo.insert(&job("b", "background", &conversation, None))
        .unwrap();
    repo.append_step(&step("t", 1, Some("summary"))).unwrap();
    assert_eq!(repo.interrupt_foreground(2_000).unwrap(), 2);
    let t = repo.get("t").unwrap().unwrap();
    assert_eq!(t.state, "interrupted");
    assert_eq!(t.outcome.as_deref(), Some("interrupted:app_closed"));
    assert!(repo.steps("t", 0, 10).unwrap()[0].summary.is_none());
    assert_eq!(repo.live("background").unwrap().len(), 1);
    assert!(repo.live("turn").unwrap().is_empty());
}

/// §6.1: clearing the conversation takes its runs; Last messages off
/// deletes the runs that read agents' words; a Forget empties the text of
/// every run naming the subject; the upkeep keeps the newest ended
/// background jobs.
#[test]
fn clearing_forgetting_and_the_upkeep_reach_the_runs() {
    let storage = Storage::open_in_memory().unwrap();
    let (conversation, turn_id) = turn(&storage, 1_000);
    let repo = storage.bot_jobs();
    repo.insert(&job("named", "turn", &conversation, Some(&turn_id)))
        .unwrap();
    repo.progress(
        "named",
        &BotJobProgress {
            state: "running",
            issued: "[{\"kind\":\"memory\",\"id\":\"mem-7\"}]",
            scratchpad: "[{\"text\":\"about mem-7\"}]",
            has_agent_words: true,
            ..BotJobProgress::default()
        },
    )
    .unwrap();
    repo.append_step(&step("named", 1, Some("mem-7's words")))
        .unwrap();
    assert_eq!(repo.forget(&["mem-7"]).unwrap(), 1);
    let named = repo.get("named").unwrap().unwrap();
    assert_eq!(named.scratchpad, "[]");
    let kept = &repo.steps("named", 0, 10).unwrap()[0];
    assert!(kept.args.is_none() && kept.summary.is_none());
    assert_eq!(
        kept.tool.as_deref(),
        Some("clock_env"),
        "names and outcomes stay"
    );
    assert_eq!(repo.delete_with_agent_words().unwrap(), 1);
    for i in 0..(BACKGROUND_KEPT + 3) {
        let id = format!("bg{i}");
        repo.insert(&job(&id, "background", &conversation, None))
            .unwrap();
        repo.end(
            &id,
            "done",
            "answered",
            None,
            2_000 + i64::try_from(i).unwrap(),
        )
        .unwrap();
    }
    assert_eq!(repo.prune_background(BACKGROUND_KEPT).unwrap(), 3);
    assert!(repo.get("bg0").unwrap().is_none());
    assert!(repo.get("bg52").unwrap().is_some());
    repo.insert(&job("t", "turn", &conversation, Some(&turn_id)))
        .unwrap();
    storage
        .raw_conn()
        .execute("DELETE FROM chat_conversations", [])
        .unwrap();
    assert!(
        repo.get("t").unwrap().is_none(),
        "a cleared conversation takes its runs"
    );
}

/// The dump of every table but Bot's runs: its schema and its rows.
fn dump(conn: &Connection) -> Vec<String> {
    let mut out = Vec::new();
    let mut tables = conn
        .prepare("SELECT name, sql FROM sqlite_master WHERE type IN ('table', 'index', 'trigger') AND name NOT LIKE 'bot_job%' AND name NOT LIKE 'bot_reports%' AND name NOT LIKE 'world_observations%' AND name NOT LIKE 'sqlite_%' ORDER BY name")
        .unwrap();
    let rows: Vec<(String, Option<String>)> = tables
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    for (name, sql) in rows {
        out.push(format!("{name}: {}", sql.unwrap_or_default()));
        if let Ok(mut select) = conn.prepare(&format!("SELECT * FROM \"{name}\""))
            && let Ok(mut rows) = select.query([])
        {
            while let Ok(Some(row)) = rows.next() {
                let n = row.as_ref().column_count();
                let values: Vec<String> = (0..n)
                    .map(|i| format!("{:?}", row.get_ref(i).unwrap()))
                    .collect();
                out.push(values.join("|"));
            }
        }
    }
    out
}

/// §6.1's forward-only test: a V58 database migrates to V59 with the two
/// tables empty and every other table byte-identical.
#[test]
fn v59_migrates_a_v58_database_forward_only() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("juggler.sqlite");
    {
        let storage = Storage::open(&db).unwrap();
        turn(&storage, 1_000);
    }
    {
        let conn = crate::storage::open_hardened(&db).unwrap();
        // A V58 database has neither V59's tables nor V60's after them.
        conn.execute_batch(
            "DROP TABLE bot_reports; DROP TABLE world_observations;
             DROP TABLE bot_job_steps; DROP TABLE bot_jobs;",
        )
        .unwrap();
        conn.pragma_update(None, "user_version", 58).unwrap();
    }
    let before = dump(&crate::storage::open_hardened(&db).unwrap());
    let storage = Storage::open(&db).unwrap();
    assert_eq!(storage.user_version().unwrap(), Storage::schema_version());
    let conn = storage.raw_conn();
    for table in ["bot_jobs", "bot_job_steps"] {
        let n: i64 = conn
            .query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 0, "{table}");
    }
    assert_eq!(dump(conn), before);
}

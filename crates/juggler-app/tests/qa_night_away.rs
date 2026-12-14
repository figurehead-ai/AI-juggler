//! AJ-E3870 (NA1): the night-away lab's night, replayed through the app's
//! own report runner. `scripts/qa/lab_scenario.sh setup NA1` runs this
//! right after `qa_scenario_seed` (same `AIJ_QA_SEED` and `AIJ_QA_DATA`);
//! it does nothing without a scenario that has a `[night_away]` table.
//!
//! Nothing is written into a table by hand. The last look is kept through
//! Home's own path (`overnight_summary_seen_at`), set 10 hours or more
//! back; the report times through the report settings' Save
//! (`reports_prefs_save_impl`); quiet hours through Settings ›
//! Notifications' own setter. Then the night is replayed minute by minute
//! on its own clock: each event is heard as the bus fans it out
//! (`digest::runtime::heard`), each set time fires the slot, and every
//! minute asks the scheduler what is due (`slot_on` / `due_now_on`), so
//! the scheduler, the rollup, the briefings, the checks and the writer
//! post each report at its own time, exactly as the app does.
//!
//! Two things differ from a night with an engine, by design (the walk
//! checks Home, not a model): each project is briefed by a lab model that
//! writes from the facts its call gives, as a model does, and what it
//! writes goes through the real checks; one report (`fallback_report`,
//! the third) is drafted by a model that gives nothing, so code's own
//! lines are walked too. And the one agent asked for a progress note
//! answers at once, through the note store's own path (`received_at`).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::print_stdout,
    clippy::panic,
    reason = "a lab seeder: a failed step fails the setup, and it reports what it did"
)]
// The lab is this Mac's (scripts/qa/lab_scenario.sh), and the night's
// stand-in tools are `/bin/sh` scripts made executable: Unix only, as the
// other tests that run stand-in tools (build-windows checked it first).
#![cfg(unix)]

use std::sync::Arc;
use std::time::Duration;

use juggler_app::features::ai::engine::{Draft, Finish, Request, Stop, Usage};
use juggler_app::features::ai::run::{AiEngineStatusInfo, AiFailure, Generated};
use juggler_app::features::ai::tools::Row;
use juggler_app::features::bot::model::BotModel;
use juggler_app::features::conversations::procs::{Proc, Table};
use juggler_app::features::conversations::scan::Os;
use juggler_app::features::feed::commands::feed_page_impl;
use juggler_app::features::feed::dto::FeedFiltersInfo;
use juggler_app::features::notifications::sources;
use juggler_app::features::observe::{
    EndKind, Observation, Observed, SessionState, Subject, TurnOutcome,
};
use juggler_app::features::reports::note_turns::NoteTurn;
use juggler_app::features::reports::notes::{Asker, Route, Skip};
use juggler_app::features::reports::runtime::Runner;
use juggler_app::machine_alerts::{EndedAlert, OverloadAlertInfo};
use juggler_app::paging::PageRequest;
use juggler_app::state::{AppState, default_registry};
use serde_json::Value;

const MIN: i64 = 60_000;
const HOUR: i64 = 60 * MIN;

/// A model that drafts nothing: every project's briefing falls to code's
/// own lines, the same every run.
struct DraftsNothing;

impl BotModel for DraftsNothing {
    fn status(&self) -> AiEngineStatusInfo {
        AiEngineStatusInfo::default()
    }

    fn generate(&self, _request: &Request, _stop: &Stop) -> Result<Generated, AiFailure> {
        Ok(generated(String::new()))
    }

    fn runs_steps(&self) -> bool {
        true
    }
}

/// A generation of `text`, finished.
fn generated(text: String) -> Generated {
    Generated {
        draft: Draft {
            text,
            finish: Finish::Stop,
            usage: Usage::default(),
            calls: Vec::new(),
        },
        model_name: "NA1 lab".to_owned(),
        version: None,
        context_tokens: 4_096,
        ms: 0,
    }
}

/// A model that briefs each project as a model does, from the facts its
/// request gives (the briefer's structured call: verdict, progress,
/// what its agent says is left, a decision per need, the records): each
/// session named as written, the only figure the measured one, its
/// question quoted as the agent wrote it. What it writes still goes
/// through the real checks and the writer; every other request (the
/// agent loop's steps) it answers with nothing, as a loop that gives
/// nothing does.
struct BriefsFromFacts;

/// A fact's text without its quotation marks.
fn unquoted(value: &Value) -> String {
    value
        .as_str()
        .unwrap_or_default()
        .trim_matches(|c| c == '\u{201c}' || c == '\u{201d}' || c == '"')
        .to_owned()
}

/// The brief for the project facts in `prompt`, as the structured
/// call's JSON; `None` when the prompt holds none.
fn brief_of(prompt: &str) -> Option<String> {
    let facts = prompt.split("\"\"\"\n").nth(1)?.split("\n\"\"\"").next()?;
    let mut lines = facts
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok());
    let head = lines.next()?;
    let records: Vec<Value> = lines.collect();
    let project = head["project"].as_str()?.to_owned();
    let stands = head["as it stands"].as_str().unwrap_or("moving");
    let verdict = match stands {
        "waiting on you" => "waiting_on_you",
        "held up" => "stuck",
        "complete" => "done",
        "quiet" => "quiet",
        _ => "moving",
    };
    let measured = head["measured progress"]
        .as_str()
        .filter(|m| !m.starts_with("none"))
        .map(|m| format!(", with {m}"))
        .unwrap_or_default();
    // What shows it: each record that moved by its name and what it did;
    // one that waits on you is its decision's alone (BRIEF: "Say each
    // session that waits on the user once, in its decision").
    let shows: Vec<String> = records
        .iter()
        .filter(|r| r["waits on the user"].is_null())
        .filter_map(|r| {
            let did = r["outcome"].as_str().map(str::to_owned).or_else(|| {
                r["turns ended in the window"]
                    .as_u64()
                    .map(|n| format!("worked through {n} turn{}", if n == 1 { "" } else { "s" }))
            })?;
            Some(format!("{} {did}", r["session"].as_str()?))
        })
        .collect();
    let note = head["its agent's own note (data)"]
        .as_str()
        .map(|note| unquoted(&Value::from(note)));
    let done = note.as_deref().and_then(|note| {
        let done = note.split_once("Done:")?.1;
        let done = done.split("Left:").next()?.trim().trim_end_matches('.');
        (!done.is_empty()).then(|| done.to_owned())
    });
    let progress = if let (true, Some(done)) = (shows.is_empty(), &done) {
        format!("{project} is {stands}{measured}: its agent says {done}.")
    } else if shows.is_empty() {
        format!("{project} is {stands}{measured}.")
    } else {
        format!("{project} is {stands}{measured}: {}.", shows.join(", and "))
    };
    let decisions: Vec<String> = records
        .iter()
        .filter(|r| !r["waits on the user"].is_null())
        .filter_map(|r| {
            let session = r["session"].as_str()?;
            let why = r["waits on the user"].as_str().unwrap_or("needs you");
            Some(
                match r["its question, in the agent's words (data)"].as_str() {
                    Some(question) => format!("{session} {why}: {question}"),
                    None => format!("{session} {why}."),
                },
            )
        })
        .collect();
    let left = note
        .and_then(|note| {
            note.split_once("Left:")
                .map(|(_, left)| left.trim().trim_end_matches('.').to_owned())
        })
        .filter(|left| !left.is_empty() && left != "nothing")
        .map_or_else(
            || "none".to_owned(),
            |left| format!("Its agent says {left} are left."),
        );
    let numbers: Vec<u64> = records
        .iter()
        .filter_map(|r| r["record"].as_u64())
        .collect();
    Some(
        serde_json::json!({
            "verdict": verdict,
            "progress": progress,
            "left": left,
            "decisions": decisions,
            "records": numbers,
        })
        .to_string(),
    )
}

impl BotModel for BriefsFromFacts {
    fn status(&self) -> AiEngineStatusInfo {
        AiEngineStatusInfo {
            model_name: Some("NA1 lab briefs".to_owned()),
            ..AiEngineStatusInfo::default()
        }
    }

    fn generate(&self, request: &Request, _stop: &Stop) -> Result<Generated, AiFailure> {
        let text = if request.prompt.starts_with("The project's facts") {
            let brief = brief_of(&request.prompt).unwrap_or_default();
            println!("night: the lab model's brief: {brief}");
            brief
        } else {
            String::new()
        };
        Ok(generated(text))
    }

    fn runs_steps(&self) -> bool {
        true
    }
}

/// The one agent that answers its progress note, at once, with its words;
/// every other session is skipped quietly (not open now).
struct AnswersAtOnce {
    session: String,
    words: String,
    /// Its answer when asked again.
    later: String,
    /// Each time the report asked about the note's session: its state
    /// then (what the note's own rules decide by).
    seen: std::sync::Mutex<Vec<String>>,
    /// Each note asked.
    asked: std::sync::Mutex<Vec<i64>>,
}

impl Asker for AnswersAtOnce {
    fn route(&self, _state: &Arc<AppState>, row: &Row) -> Result<Route, Skip> {
        if row.id == self.session {
            self.seen.lock().unwrap().push(format!("{:?}", row.state));
            Ok(Route::Connector)
        } else {
            Err(Skip::NotOpen)
        }
    }

    fn typed_since(&self, _state: &Arc<AppState>, _row: &Row, _since_ms: i64) -> bool {
        false
    }

    fn ask(
        &self,
        state: &Arc<AppState>,
        turn: &NoteTurn,
        _route: Route,
        _since: &str,
    ) -> Result<(), String> {
        // Its first answer as the scenario words it, a later one moved
        // on: what was left is done (an agent's note says where it is now).
        let words = {
            let mut asked = self.asked.lock().unwrap();
            asked.push(turn.asked_ms);
            if asked.len() == 1 {
                self.words.clone()
            } else {
                self.later.clone()
            }
        };
        if juggler_app::features::reports::notes::received_at(
            state,
            &turn.session,
            &words,
            turn.asked_ms + MIN,
        ) {
            Ok(())
        } else {
            Err("the answer wasn't kept".to_owned())
        }
    }
}

/// The seeder's ids for a session the lab wrote in an App's own folder
/// (`qa_scenario_seed::lab_uuid`, the same hash).
fn lab_uuid(id: &str) -> String {
    let mut hash: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
    for byte in id.bytes() {
        hash ^= u128::from(byte);
        hash = hash.wrapping_mul(0x0000_0000_0100_0000_0000_0000_0000_013b);
    }
    let hex = format!("{hash:032x}");
    format!(
        "{}-{}-4{}-8{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[13..16],
        &hex[17..20],
        &hex[20..32]
    )
}

/// The key the bus hears `named` by: a session of the scenario's own
/// (`session = "<id>"`) as it is, one the lab wrote in an App's folder
/// (`conversation = "<app>-night-<n>"`) by its conversation's key.
fn key_of(state: &Arc<AppState>, event: &Value, now: i64) -> Option<String> {
    if let Some(id) = event["session"].as_str() {
        return Some(id.to_owned());
    }
    let uuid = lab_uuid(event["conversation"].as_str()?);
    juggler_app::features::sessions::seen::outside(state, now)
        .into_iter()
        .find(|row| row.id == uuid)
        .map(|row| juggler_app::features::sessions::seen::key_of(&row))
}

/// The process table the night's one open conversation is in: the
/// Claude app's profile and its `claude` on it (the end-to-end tests'
/// way, `open_in_app_after_a_terminal_run`). High pids, never one a real
/// process holds; nothing is started.
struct InItsApp(Table);

impl Os for InItsApp {
    fn table(&self) -> Table {
        self.0.clone()
    }
    fn some(&self, pids: &[u32]) -> Table {
        pids.iter()
            .filter_map(|pid| self.0.get(pid).map(|p| (*pid, p.clone())))
            .collect()
    }
    fn open_files(&self, _pid: u32) -> Option<Vec<std::path::PathBuf>> {
        None
    }
}

/// The note's conversation open, idle, in its Claude app profile, as the
/// maintainer's are while the app runs: its `claude` writes its pid file
/// (Claude Code's own record) and the app's live look, over a scripted
/// process table, finds it open. Without it the lab's conversation is
/// closed (no process runs it) and no note is ever asked of it.
fn open_in_its_app(state: &Arc<AppState>, home: &std::path::Path, seed: &Value, now: i64) {
    const APP: u32 = 990_210;
    const HELPER: u32 = 990_211;
    const CODE: u32 = 990_212;
    let Some(named) = seed["night_away"]["note"]["conversation"].as_str() else {
        return;
    };
    let app = named.split("-night-").next().unwrap();
    let profile = seed["apps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["id"] == app)
        .and_then(|a| a["profile"].as_str())
        .unwrap_or_else(|| panic!("NA1: the note's app {app} has no profile"));
    let support = home.join("Library/Application Support");
    let instance = support.join("ClaudeProfiles").join(profile);
    let folder = support.join("ClaudeCodeProfiles").join(profile);
    let uuid = lab_uuid(named);
    let cwd = juggler_app::features::sessions::seen::outside(state, now)
        .into_iter()
        .find(|row| row.id == uuid)
        .and_then(|row| row.cwd)
        .unwrap_or_else(|| panic!("NA1: the note's conversation {named} is not indexed"));
    // `Sat Oct 24 08:12:34 2026` UTC, its `claude`'s start.
    let started: i64 = 1_792_829_554;
    std::fs::create_dir_all(folder.join("sessions")).unwrap();
    std::fs::write(
        folder.join(format!("sessions/{CODE}.json")),
        serde_json::json!({
            "pid": CODE, "sessionId": uuid, "cwd": cwd, "status": "idle",
            "procStart": "Sat Oct 24 08:12:34 2026", "startedAt": started * 1000,
            "entrypoint": "claude-desktop", "kind": "interactive", "version": "2.1.325",
        })
        .to_string(),
    )
    .unwrap();
    let put = |table: &mut Table, pid: u32, ppid: u32, exe: &str, args: &[&str]| {
        table.insert(
            pid,
            Proc {
                pid,
                ppid: Some(ppid),
                exe: Some(std::path::PathBuf::from(exe)),
                args: args.iter().map(|a| (*a).to_owned()).collect(),
                start: Some(started),
            },
        );
    };
    let claude_app = "/Applications/Claude.app/Contents/MacOS/Claude";
    let flag = format!("--user-data-dir={}", instance.display());
    let exe = format!(
        "{}/claude-code/2.1.325/x/claude.app/Contents/MacOS/claude",
        instance.display()
    );
    let resume = format!("--resume={uuid}");
    let code = [exe.as_str(), "--input-format", "stream-json", &resume];
    let disclaimer = "/Applications/Claude.app/Contents/Helpers/disclaimer";
    let wrapper: Vec<&str> = [disclaimer, "--pgroup", "--"]
        .into_iter()
        .chain(code)
        .collect();
    let mut table = Table::new();
    put(&mut table, 1, 0, "/sbin/launchd", &[]);
    put(&mut table, APP, 1, claude_app, &[claude_app, &flag]);
    put(&mut table, HELPER, APP, disclaimer, &wrapper);
    put(&mut table, CODE, HELPER, &exe, &code);
    juggler_app::features::conversations::tick(state).unwrap();
    juggler_app::features::conversations::live_tick_on(state, &InItsApp(table), home).unwrap();
    let open = juggler_app::features::sessions::seen::outside(state, now)
        .into_iter()
        .any(|row| row.id == uuid && juggler_app::features::sessions::seen::open(&row));
    println!("night: the note's conversation is open in its app: {open}");
    assert!(
        open,
        "NA1: the note's conversation must be open in its app to be asked"
    );
}

/// The app's adapters, with Claude Code's and Codex's tools stood in for
/// by a script that does nothing (the switch tests' way, `codex_switch`):
/// the night's one switch runs the real switch (its freeze, handover and
/// launch) and starts nothing real.
fn standing_in(home: &std::path::Path) -> juggler_adapter::registry::AdapterRegistry {
    use std::os::unix::fs::PermissionsExt;
    let dir = home.join("night-stand-ins");
    std::fs::create_dir_all(&dir).unwrap();
    let stand_in = |name: &str| {
        let at = dir.join(name);
        std::fs::write(&at, "#!/bin/sh\nexit 0\n").unwrap();
        std::fs::set_permissions(&at, std::fs::Permissions::from_mode(0o755)).unwrap();
        at
    };
    let mut registry = default_registry();
    let claude = Arc::new(juggler_adapters::ClaudeCodeAdapter::with_bin(stand_in(
        "claude",
    )));
    let codex = Arc::new(juggler_adapters::CodexAdapter::with_bin(stand_in("codex")));
    registry.register(claude.clone());
    registry.register_handover(claude);
    registry.register(codex.clone());
    registry.register_handover(codex);
    registry
}

/// The night's one switch, after its last event (`[setup.night_away.switch]`:
/// a session of the scenario's own, continued on another Account's App),
/// through the switch's own path; its record is stamped now, as a switch
/// made just before you came back.
fn switch(state: &Arc<AppState>, night: &Value) {
    let Some(session) = night["switch"]["session"].as_str() else {
        return;
    };
    let to = night["switch"]["to_account"].as_str().unwrap();
    let storage = state.storage.lock().unwrap();
    let account = storage
        .accounts()
        .list()
        .unwrap()
        .into_iter()
        // The seeder labels an App's Account "<account> · <profile>".
        .find(|account| account.label == to || account.label.starts_with(&format!("{to} \u{b7} ")))
        .unwrap_or_else(|| panic!("NA1: no Account {to:?} to switch to"));
    let profile = storage
        .profiles()
        .list_by_account(&account.id)
        .unwrap()
        .remove(0)
        .id
        .to_string();
    drop(storage);
    match juggler_app::features::switch::execute::switch_execute_impl(
        state,
        session,
        &profile,
        "stop-now",
        // A replay to another Provider asks how secrets go; the lab
        // strips them, the choice the switch offers first.
        Some("strip"),
        &[],
    ) {
        // The log names no record by its id (CodeQL, PR 293): the
        // Account by its shown label, the session by what happened to it.
        Ok(done) => println!(
            "night: the night's session switched to {to} ({})",
            if done.session_id == session {
                "the same session"
            } else {
                "a new session"
            }
        ),
        Err(error) => panic!("NA1: the switch failed: {:?}", error.wire()),
    }
}

/// What an event's word is to the bus.
fn observed(word: &str) -> Vec<Observed> {
    match word {
        "turn" => vec![Observed::TurnEnded {
            outcome: TurnOutcome::Completed,
        }],
        "ended" => vec![Observed::Ended {
            how: EndKind::Clean,
        }],
        "error" => vec![Observed::Ended {
            how: EndKind::Error,
        }],
        "asks" => vec![
            Observed::StateEntered {
                state: SessionState::AsksYou,
            },
            Observed::AskOpened,
        ],
        "limit" => vec![Observed::StateEntered {
            state: SessionState::LimitHit,
        }],
        other => panic!("NA1: unknown event {other:?}"),
    }
}

/// A clock time `at_ms` as the report settings take it, "HH:MM", local.
fn hhmm(at_ms: i64) -> String {
    let zone = juggler_app::features::schedule::zone::local();
    let at = jiff::Timestamp::from_millisecond(at_ms)
        .unwrap()
        .to_zoned(zone);
    format!("{:02}:{:02}", at.hour(), at.minute())
}

/// The night's settings through their own setters: no quiet hours, the
/// report times, the last look. The report times, as set.
fn settle(state: &Arc<AppState>, night: &Value, look: i64, now: i64) -> Vec<i64> {
    // No quiet hours: Settings › Notifications' own setter (the
    // maintainer's night had reports in it).
    let mut prefs = juggler_app::settings_policy::notification_prefs_get_impl(state).unwrap();
    prefs.quiet_start = 0;
    prefs.quiet_end = 0;
    juggler_app::settings_policy::notification_prefs_set_impl(state, &prefs).unwrap();

    // The report times: every `every_hours` from the last look, as Bot's
    // report card saves them ("Reports at 5 times").
    let every = night["every_hours"].as_i64().unwrap_or(2) * HOUR;
    let times: Vec<i64> = (1..)
        .map(|n| look + n * every)
        .take_while(|at| *at < now)
        .take(juggler_app::features::reports::prefs::TIMES_MAX)
        .collect();
    let change: juggler_app::features::reports::prefs::ReportPrefChange =
        serde_json::from_value(serde_json::json!({
            "slot": "times",
            "value": {"at": times.iter().map(|at| hhmm(*at)).collect::<Vec<_>>(), "days": "daily"},
        }))
        .unwrap();
    juggler_app::features::reports::commands::reports_prefs_save_impl(state, &[change]).unwrap();

    // The last look, through Home's own path.
    juggler_app::overnight::overnight_summary_seen_at(state, look).unwrap();
    println!(
        "night: last look {} ({} h ago); report times {}",
        hhmm(look),
        (now - look) / HOUR,
        times
            .iter()
            .map(|at| hhmm(*at))
            .collect::<Vec<_>>()
            .join(", ")
    );
    times
}

/// The night's events, as the bus would hear them, in order.
fn events_of(state: &Arc<AppState>, night: &Value, now: i64) -> Vec<(i64, String, Vec<Observed>)> {
    let mut events: Vec<(i64, String, Vec<Observed>)> = night["events"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .filter_map(|event| {
            let at = (now - event["minutes_ago"].as_i64().unwrap() * MIN) / MIN * MIN;
            let Some(key) = key_of(state, event, now) else {
                println!(
                    "night: no session for a \"{}\" event {} min ago; left out",
                    event["event"].as_str().unwrap_or_default(),
                    event["minutes_ago"].as_i64().unwrap_or_default()
                );
                return None;
            };
            Some((at, key, observed(event["event"].as_str().unwrap())))
        })
        .collect();
    events.sort_by_key(|(at, ..)| *at);
    events
}

/// The agent that answers its progress note.
fn asker_of(state: &Arc<AppState>, night: &Value, now: i64) -> AnswersAtOnce {
    let asker = AnswersAtOnce {
        session: night["note"]
            .as_object()
            .and_then(|note| key_of(state, &Value::Object(note.clone()), now))
            .unwrap_or_default(),
        words: night["note"]["words"]
            .as_str()
            .unwrap_or_default()
            .to_owned(),
        later: night["note"]["later"]
            .as_str()
            .unwrap_or_default()
            .to_owned(),
        seen: std::sync::Mutex::default(),
        asked: std::sync::Mutex::default(),
    };
    println!(
        "night: the note's session {}",
        if asker.session.is_empty() {
            "isn't in the lab"
        } else {
            "is found"
        }
    );
    asker
}

/// What the night posted, printed for the lab's log, and the gate: none
/// refused, both kinds walked, five or more since the last look.
fn check_night(state: &Arc<AppState>, night: &Value, look: i64, now: i64, asker: &AnswersAtOnce) {
    let posted: Vec<_> = state
        .storage
        .lock()
        .unwrap()
        .bot_reports()
        .page(None, now, 50)
        .unwrap()
        .into_iter()
        .filter(|row| row.posted_ms.is_some_and(|at| at >= look))
        .collect();
    for (n, row) in posted.iter().rev().enumerate() {
        println!(
            "night: report {} at {}: {}, {} ({} sentences)",
            n + 1,
            hhmm(row.posted_ms.unwrap_or_default()),
            row.state,
            row.engine
                .as_deref()
                .map_or("code's own lines".to_owned(), |e| format!("briefed by {e}")),
            serde_json::from_str::<Vec<Value>>(&row.sentences).map_or(0, |s| s.len()),
        );
    }
    // One lock each: two guards of one mutex in one statement deadlock
    // (the lab's first replay with this line hung after the night).
    let seen = asker.seen.lock().unwrap().clone();
    let asked_at: Vec<String> = asker
        .asked
        .lock()
        .unwrap()
        .iter()
        .map(|at| hhmm(*at))
        .collect();
    println!(
        "night: the note's session came up {} times (its states: {}); asked at {}",
        seen.len(),
        seen.join(", "),
        asked_at.join(", "),
    );
    told_once(&posted);
    note_walked(asker, &posted);
    let refused: Vec<_> = posted.iter().filter(|row| row.state != "posted").collect();
    assert!(
        refused.is_empty(),
        "NA1: reports refused overnight: {:?}",
        refused
            .iter()
            .map(|r| (hhmm(r.created_ms), &r.refusal))
            .collect::<Vec<_>>()
    );
    assert!(
        posted.iter().any(|row| row.engine.is_some())
            && posted.iter().any(|row| row.engine.is_none()),
        "NA1 walks both kinds: reports briefed by the model and one in code's own lines"
    );
    let reports = state
        .storage
        .lock()
        .unwrap()
        .bot_reports()
        .posted_since(look)
        .unwrap();
    println!("night: {reports} Bot reports posted since the last look");
    assert!(
        reports
            >= night["reports_at_least"]
                .as_u64()
                .map_or(5, |n| u32::try_from(n).unwrap()),
        "NA1 needs five or more reports posted since the last look; {reports} were"
    );
}

/// No report tells one need twice (NA1, 05:06: "“shop” is held up: “…”
/// stopped with an error." beside "“…” in “shop” stopped with an
/// error."): a record that waits on the user is cited by one sentence. By
/// record and state, never by words.
fn told_once(posted: &[juggler_core::storage::memory::reports::ReportRow]) {
    const NEEDS: [&str; 4] = ["asks", "failed", "limit", "stuck"];
    for row in posted {
        let cites: Vec<Value> = serde_json::from_str(&row.cites).unwrap_or_default();
        let said: Vec<Value> = serde_json::from_str(&row.sentences).unwrap_or_default();
        for (at, cite) in cites.iter().enumerate() {
            if !NEEDS.contains(&cite["state"].as_str().unwrap_or_default()) {
                continue;
            }
            let by: Vec<&str> = said
                .iter()
                .filter(|s| {
                    s["cites"]
                        .as_array()
                        .is_some_and(|c| c.iter().any(|n| n.as_u64() == Some(at as u64)))
                })
                .filter_map(|s| s["text"].as_str())
                .collect();
            assert!(
                by.len() <= 1,
                "NA1: the report at {} tells {} ({}) twice: {by:?}",
                hhmm(row.posted_ms.unwrap_or_default()),
                cite["name"],
                cite["state"]
            );
        }
    }
    println!("night: no report tells a need twice");
    told_once_on_screen(posted);
}

/// The same, as Home's card draws each report (NA1, 10:51: "“invoice-cli
/// · started 1:11 AM” is waiting on your answer." then "invoice-cli ·
/// started 1:11 AM asks you"): read as the card gets it
/// (`BotReportInfo::of`) and counted as `HomeFeedReport.tsx` draws it.
/// A need line under a group whose sentences cite its session is that
/// session's link (its state isn't drawn); every other need line draws its
/// state. Each waiting session is told at most once on screen. By the
/// cite's kind and id, never by words.
fn told_once_on_screen(posted: &[juggler_core::storage::memory::reports::ReportRow]) {
    use juggler_app::features::reports::source::BotReportInfo;
    for row in posted {
        let report = BotReportInfo::of(row);
        let cited_by = |sentences: &[u32]| -> Vec<String> {
            sentences
                .iter()
                .filter_map(|n| report.sentences.get(*n as usize))
                .flat_map(|sentence| sentence.cites.iter())
                .filter_map(|at| report.cites.get(*at as usize))
                .filter(|cite| cite.kind == "session")
                .map(|cite| cite.id.clone())
                .collect()
        };
        let every: Vec<u32> = (0..u32::try_from(report.sentences.len()).unwrap()).collect();
        // Each sentence that cites a session tells it once.
        let mut tellings: Vec<String> = cited_by(&every);
        let groups = report.groups.clone().unwrap_or_default();
        let grouped: Vec<(&str, &str)> = groups
            .iter()
            .flat_map(|g| {
                g.needs
                    .iter()
                    .map(|n| (n.key.as_str(), n.session_id.as_str()))
            })
            .collect();
        // Needs no group holds are drawn on top, with their state.
        tellings.extend(
            report
                .needs
                .iter()
                .filter(|n| n.key != "working")
                .filter(|n| !grouped.contains(&(n.key.as_str(), n.session_id.as_str())))
                .map(|n| n.session_id.clone()),
        );
        // A group's need draws its state unless the group's sentences cite it.
        for group in &groups {
            let cited = cited_by(&group.sentences);
            tellings.extend(
                group
                    .needs
                    .iter()
                    .filter(|n| !cited.contains(&n.session_id))
                    .map(|n| n.session_id.clone()),
            );
        }
        for need in report.needs.iter().filter(|n| n.key != "working") {
            let times = tellings.iter().filter(|id| **id == need.session_id).count();
            assert!(
                times <= 1,
                "NA1: the report at {} shows {} ({}) {times} times on Home",
                hhmm(row.posted_ms.unwrap_or_default()),
                need.name,
                need.key
            );
        }
    }
    println!("night: no report shows a need twice on Home");
}

/// The night's This Mac alerts (`[[night_away.mac_alerts]]`): `times` of
/// one alert, the first half an hour into the night (or `from_minutes_ago`
/// before now: AJ-E3715's day of notices after the reports) and then one
/// every `every_minutes`, each over after `lasts_minutes` (10). Each is
/// told over through This Mac's own path (`sources::machine_alerts`) at
/// the minute it ended, as the app tells it.
fn mac_alerts_of(night: &Value, look: i64, now: i64) -> Vec<EndedAlert> {
    let mut out = Vec::new();
    for alert in night["mac_alerts"].as_array().into_iter().flatten() {
        let every = alert["every_minutes"].as_i64().unwrap_or(60) * MIN;
        let first = alert["from_minutes_ago"]
            .as_i64()
            .map_or(look + 30 * MIN, |ago| now - ago * MIN);
        let lasts = alert["lasts_minutes"].as_i64().unwrap_or(10) * MIN;
        for n in 0..alert["times"].as_i64().unwrap_or(1) {
            let since_ms = first + n * every;
            let ended_ms = since_ms + lasts;
            if ended_ms > now {
                break;
            }
            out.push(EndedAlert {
                alert: OverloadAlertInfo {
                    key: alert["key"].as_str().unwrap().to_owned(),
                    kind: alert["key"].as_str().unwrap().to_owned(),
                    title: alert["title"].as_str().unwrap().to_owned(),
                    detail: alert["detail"].as_str().unwrap_or_default().to_owned(),
                    session_id: None,
                    place: None,
                    subject_name: None,
                    subject_bytes: None,
                    subject_estimate: false,
                    subject_cpu: None,
                    subject_windows: None,
                    other_apps: Vec::new(),
                    since_ms,
                },
                ended_ms,
            });
        }
    }
    out.sort_by_key(|ended| ended.ended_ms);
    out
}

/// One item per alert per local day on Home's All (NA1: ten "Over now:
/// your Mac is under memory pressure" cards; AJ-E3715: folded on the
/// server): the feed's This Mac items, read through the page command,
/// each standing for its day's repeats (`facts.times`), every alert told
/// over counted once across the pages.
fn one_card_per_alert(state: &Arc<AppState>, seeded: &[EndedAlert]) {
    if seeded.is_empty() {
        return;
    }
    let mut items = Vec::new();
    let mut request = PageRequest::default();
    for _ in 0..20 {
        let page = feed_page_impl(state, &request, &FeedFiltersInfo::default()).unwrap();
        items.extend(
            page.items
                .into_iter()
                .filter(|item| item.kind == "this_mac"),
        );
        let Some(next) = page.next_cursor else { break };
        request.cursor = Some(next);
    }
    let said: Vec<String> = items
        .iter()
        .map(|item| {
            format!(
                "{} ×{}",
                item.facts.line.as_deref().unwrap_or("one notice"),
                item.facts.times.unwrap_or(1)
            )
        })
        .collect();
    println!(
        "night: {} This Mac alerts over, {} on Home: {}",
        seeded.len(),
        items.len(),
        said.join(", ")
    );
    let told: u32 = items.iter().map(|item| item.facts.times.unwrap_or(1)).sum();
    assert_eq!(
        usize::try_from(told).unwrap(),
        seeded.len(),
        "NA1: every alert told over is in the feed, once"
    );
    let zone = jiff::tz::TimeZone::system();
    let days: std::collections::BTreeSet<(&str, i64)> = seeded
        .iter()
        .map(|ended| {
            let day = juggler_app::features::feed::usage_days::day_of(ended.ended_ms, &zone)
                .unwrap()
                .start_ms;
            (ended.alert.key.as_str(), day)
        })
        .collect();
    assert_eq!(
        items.len(),
        days.len(),
        "NA1: one item per alert a day, never one each: {said:?}"
    );
}

/// AJ-E3715 (NA1 after a day of notices): page one of All holds every
/// report posted since the last look, however many notices came after
/// them (the 0.5.9 lab: all seven were on page two, behind the day's
/// "Over now" notices).
fn reports_on_page_one(state: &Arc<AppState>, look: i64) {
    let request = PageRequest::first(juggler_app::features::feed::page::FEED_PAGE);
    let page = feed_page_impl(state, &request, &FeedFiltersInfo::default()).unwrap();
    let reports = page
        .items
        .iter()
        .filter(|item| item.kind == "bot_report")
        .count();
    let posted = usize::try_from(posted_since(state, look)).unwrap();
    println!(
        "night: page one of All holds {reports} of the {posted} reports since the last look, among {} items",
        page.items.len()
    );
    assert!(
        reports > 0 && reports == posted,
        "NA1: every report is on page one of All after a day of notices"
    );
}

/// The agent's note was asked, answered, and what it says is left is told.
fn note_walked(
    asker: &AnswersAtOnce,
    posted: &[juggler_core::storage::memory::reports::ReportRow],
) {
    let was_asked = !asker.asked.lock().unwrap().is_empty();
    assert!(
        was_asked,
        "NA1: the note's session was never asked for its note"
    );
    let left = asker
        .words
        .split("Left:")
        .nth(1)
        .map(|l| {
            l.trim()
                .trim_end_matches('.')
                .trim_start_matches("the ")
                .to_owned()
        })
        .unwrap_or_default();
    let told: Vec<String> = posted
        .iter()
        .flat_map(|row| serde_json::from_str::<Vec<Value>>(&row.sentences).unwrap_or_default())
        .filter_map(|s| s["text"].as_str().map(str::to_owned))
        .filter(|text| !left.is_empty() && text.contains(&left))
        .collect();
    println!("night: what the note says is left is told: {told:?}");
    assert!(
        !told.is_empty(),
        "NA1: no report tells what the note says is left ({left})"
    );
}

/// The night's events up to `at`, heard as the bus fans them out, from
/// `next` on; how many were heard from `away_from` on.
fn hear_until(
    state: &Arc<AppState>,
    events: &[(i64, String, Vec<Observed>)],
    next: &mut usize,
    at: i64,
    away_from: i64,
) -> u32 {
    let mut away = 0;
    while *next < events.len() && events[*next].0 <= at {
        let (when, key, words) = &events[*next];
        let observations: Vec<Observation> = words
            .iter()
            .map(|event| Observation {
                at_ms: *when,
                subject: Subject {
                    session: Some(key.clone()),
                    ..Subject::default()
                },
                event: event.clone(),
                replayed: false,
            })
            .collect();
        juggler_app::features::digest::runtime::heard(state, &observations);
        if *when >= away_from {
            away += 1;
        }
        *next += 1;
    }
    away
}

/// The reports posted since `since`.
fn posted_since(state: &Arc<AppState>, since: i64) -> u32 {
    state
        .storage
        .lock()
        .unwrap()
        .bot_reports()
        .posted_since(since)
        .unwrap()
}

/// 0.5.10: the user comes back at `now` after the night's last hours
/// away (from `away_from`), and AI Juggler restarts for an update as they
/// do: one report at once, as on a return, covering the whole time since
/// the last report seen; and only one.
fn back_after_an_update(
    state: &Arc<AppState>,
    asker: &AnswersAtOnce,
    briefs: &BriefsFromFacts,
    (away_from, now): (i64, i64),
) {
    let posted = |state: &Arc<AppState>| posted_since(state, away_from);
    let last_seen = shown_until(state).unwrap();
    restart_app(state, now);
    let before = posted(state);
    let model: &dyn BotModel = briefs;
    for at in [now, now + MIN, now + 2 * MIN] {
        let runner = Runner {
            model,
            asker,
            wait: Duration::ZERO,
            now_ms: at,
        };
        juggler_app::features::digest::runtime::due_now_on(state, at, Some(&runner));
    }
    let newest = state
        .storage
        .lock()
        .unwrap()
        .bot_reports()
        .page(None, now + 3 * MIN, 1)
        .unwrap()
        .into_iter()
        .next()
        .unwrap();
    println!(
        "night: back at {} after {} h away; restarted for an update; {} report(s) at once, from {}",
        hhmm(now),
        (now - away_from) / HOUR,
        posted(state) - before,
        hhmm(newest.window_start_ms),
    );
    assert_eq!(
        posted(state),
        before + 1,
        "NA1: one report at once after the restart on return, and only one"
    );
    assert_eq!(newest.trigger, "returned");
    assert_eq!(
        newest.window_start_ms, last_seen,
        "NA1: the report on return covers the whole time since the last one seen"
    );
}

/// Where the next report's window starts: the last report seen.
fn shown_until(state: &Arc<AppState>) -> Option<i64> {
    state
        .storage
        .lock()
        .unwrap()
        .bot_reports()
        .shown_until()
        .unwrap()
}

/// 0.5.10: AI Juggler quit and started again on the same data at `at`
/// (an update): what it held in memory is gone, its first tick resumes
/// the reports' window.
fn restart_app(state: &Arc<AppState>, at: i64) {
    // A second state in this process gets no memory writers: the reports'
    // memory is dropped instead, as a new run starts without it, and
    // read back from disk as the app's tick does at start.
    state.digests.forget();
    juggler_app::features::digest::runtime::started_at(state, at);
}

#[test]
#[ignore = "the night-away lab's replay: run by scripts/qa/lab_scenario.sh setup NA1"]
fn replay_the_night() {
    let Ok(seed_path) = std::env::var("AIJ_QA_SEED") else {
        return;
    };
    let seed: Value = serde_json::from_str(&std::fs::read_to_string(&seed_path).unwrap()).unwrap();
    let night = &seed["night_away"];
    if night.is_null() {
        return;
    }
    let home = std::path::PathBuf::from(std::env::var("HOME").unwrap());
    let state = Arc::new(
        AppState::init_with_registry(
            std::env::var("AIJ_QA_DATA").unwrap().into(),
            standing_in(&home),
        )
        .unwrap(),
    );
    let now = juggler_core::model::Timestamp::now().millis();
    // The minute the night starts, on a whole minute.
    let look = (now - night["last_look_hours"].as_i64().unwrap_or(11) * HOUR) / MIN * MIN;
    open_in_its_app(&state, &home, &seed, now);
    let times = settle(&state, night, look, now);
    let events = events_of(&state, night, now);
    let asker = asker_of(&state, night, now);
    let alerts = mac_alerts_of(night, look, now);
    let mut told_over = 0;
    // Most reports are briefed as a model briefs them; the third one
    // posted is drafted by a model that gives nothing, so the walk sees
    // code's own lines too.
    let briefs = BriefsFromFacts;
    let nothing = DraftsNothing;
    let fallback_at = night["fallback_report"].as_u64().unwrap_or(3);
    let posted = |state: &Arc<AppState>| posted_since(state, look);
    // 0.5.10 (the maintainer's install: no report for 10 hours after the
    // update to 0.5.9): the night's restarts. The app restarts once in the
    // night after an ask is heard and before its report (that report must
    // still come, from what the last run kept); and the user is away for the
    // night's last hours (`away_hours`: nothing is written for no one),
    // then the app restarts for an update as they come back: one report
    // at once covers the whole time.
    let away_from = now - night["away_hours"].as_i64().unwrap_or(3) * HOUR;
    let mut restarted_at: Option<i64> = None;
    let mut heard_while_away = 0;
    // The restart: five minutes after the night's first ask is heard,
    // before its report.
    let restart_at = events
        .iter()
        .find(|(_, _, words)| words.contains(&Observed::AskOpened))
        .map(|(when, _, _)| when + 5 * MIN)
        .filter(|at| *at < away_from)
        .expect("NA1: the night asks the user something before they're away");
    let mut posted_at_restart = 0;

    let mut at = look;
    let mut next = 0;
    while at <= now {
        heard_while_away += hear_until(&state, &events, &mut next, at, away_from);
        // The app's 30 s tick: the reports' window kept on disk.
        juggler_app::features::digest::runtime::started_at(&state, at);
        if at == restart_at {
            restart_app(&state, at);
            restarted_at = Some(at);
            posted_at_restart = posted(&state);
        }
        if restarted_at.is_some_and(|restarted| at == restarted + 30 * MIN) {
            println!(
                "night: restarted at {} with an ask heard and not yet reported; {} report(s) in the next 30 min",
                hhmm(restart_at),
                posted(&state) - posted_at_restart
            );
            assert!(
                posted(&state) > posted_at_restart,
                "NA1: what was heard before a restart still makes its report after"
            );
        }
        while told_over < alerts.len() && alerts[told_over].ended_ms <= at {
            let ended = &alerts[told_over];
            sources::machine_alerts(&state, std::slice::from_ref(ended), ended.ended_ms);
            told_over += 1;
        }
        // Away: the app writes nothing for no one; the bus still hears.
        if at >= away_from {
            at += MIN;
            continue;
        }
        let model: &dyn BotModel = if u64::from(posted(&state)) + 1 == fallback_at {
            &nothing
        } else {
            &briefs
        };
        let runner = Runner {
            model,
            asker: &asker,
            wait: Duration::ZERO,
            now_ms: at,
        };
        if times.contains(&at) {
            juggler_app::features::digest::runtime::slot_on(&state, at, Some(&runner));
        } else {
            juggler_app::features::digest::runtime::due_now_on(&state, at, Some(&runner));
        }
        at += MIN;
    }
    assert!(
        restarted_at.is_some(),
        "NA1: the night must hold a report time more than 45 minutes after a report, to restart before it"
    );

    // The user comes back and AI Juggler restarts for an update.
    assert!(
        heard_while_away > 0,
        "NA1: the night's last {} hours must hear something, for the report on return",
        (now - away_from) / HOUR
    );
    back_after_an_update(&state, &asker, &briefs, (away_from, now));

    switch(&state, night);
    check_night(&state, night, look, now, &asker);
    one_card_per_alert(&state, &alerts);
    reports_on_page_one(&state, look);
}

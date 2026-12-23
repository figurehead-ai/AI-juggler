//! The bank on the real engine: each case on a fresh fixture of its
//! persona, every turn of a topic through the same Bot topic (as a
//! user's follow-ups are), `here` set as the window sets it for the
//! case's screen. Writes one review file: per persona the fixture as
//! Bot can read it (with the spec-to-run time map and the seeding notes),
//! then per case each turn's shown words, rows and cards, the tools and
//! steps, and their timings, for a person to read. 0.5.11 (D-200): each
//! must-pass and memory row's case is also one JSON line for the gate's
//! scorer (`scripts/qa/bot_gate.py`), with code's checks.
//!
//! ```text
//! AIJ_APPLE_AI_HELPER=<built helper> cargo test --offline -p juggler-app --lib \
//!   features::bot::personas::harness -- --ignored --nocapture --test-threads=1
//! ```
//!
//! - `AIJ_BANK_SET`: `must,conversation,single,mood,memory` (default
//!   `must,conversation`).
//! - `AIJ_BANK_PERSONA`: `maya,devon,…` (default all five).
//! - `AIJ_BANK_ITEMS`: bank ids (`5,11,M-C2,D12,Angry`; default all).
//! - `AIJ_BANK_REQUESTS`: also write every request the engine gets (its
//!   instructions, prompt, shape and tools) to this JSONL file, with each
//!   draft; `AIJ_BANK_NO_MODEL=1` writes them without calling a model.
//! - `AIJ_BANK_OUT`: the review file (default a new file in the system's
//!   temporary folder; its path is printed). Never commit it.
//! - `AIJ_BANK_PROMPTS=1`: each step's prompt as sent, in the review.
//! - `AIJ_BANK_CASES`: the scored cases, one JSON line each, to this file
//!   (`scripts/qa/bot_gate.sh` sets it).
//! - `AIJ_BANK_DEBUG_LOG`: every turn's Bot debug log (what Bot was given,
//!   its tools, drafts, checks and the path to what was shown) to this
//!   file, started fresh, with no size cap, each turn tagged with its case;
//!   each scored case names its turns (`debug_turns`).
//!   `scripts/qa/bot_gate.sh` sets it to the run's evidence folder.
//!
//! 0.5.11, the maintainer's standing rule: every Bot evaluation runs with
//! the log on. Each turn is judged by AI reviewers who read the question,
//! the conversation, the turn's full log page
//! (`scripts/qa/bot_debug_page.py <log> --turn <id>`) and the fixture's
//! truth, and reason about it in their own words; code only adds up their
//! verdicts. A right answer whose log shows a missing part is a finding,
//! not a pass. Automated checks are for code only (the log changes no
//! request, privacy, layout), never for judging a Bot answer.
//!
//! Gate logs (the reviewer's retention rule): the full log stays on the
//! Mac that ran it and is never committed (large; the repository is
//! public). Committed with the evidence: the reviewers' verdicts and
//! reasons for every reply, the rendered page of each complaint row and
//! of each reply that failed or changed, and the full log's size and
//! SHA-256. Gate logs come from the persona fixtures only, never a real
//! install; pages pass the no-real-names scan before they are committed;
//! the full local logs are deleted once that release's Beta is out.

use std::fmt::Write as _;

use super::bank::{Case, Screen};
use super::{FIXTURES, Fixture};
use crate::features::ai::service::Service;
use crate::features::ai::tools::RefKind;
use crate::features::bot::dto::{BotHere, BotRef, BotTurnInfo};
use crate::features::bot::real_model_tests as rm;

/// A comma list from `var` (empty: everything).
fn listed(var: &str) -> Vec<String> {
    std::env::var(var)
        .unwrap_or_default()
        .split(',')
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
        .collect()
}

/// The cases the environment picks.
pub(super) fn picked() -> Vec<Case> {
    let sets = listed("AIJ_BANK_SET");
    let sets: Vec<String> = if sets.is_empty() {
        vec!["must".into(), "conversation".into()]
    } else {
        sets
    };
    let personas = listed("AIJ_BANK_PERSONA");
    let items = listed("AIJ_BANK_ITEMS");
    super::bank::all()
        .into_iter()
        .filter(|c| sets.iter().any(|s| s == c.set))
        .filter(|c| personas.is_empty() || personas.iter().any(|p| p == c.persona))
        .filter(|c| items.is_empty() || items.contains(&c.id))
        .collect()
}

fn re(kind: RefKind, id: &str, name: &str) -> BotRef {
    BotRef {
        kind,
        id: id.to_owned(),
        name: name.to_owned(),
        at: 0,
    }
}

/// What the window sends from `screen` (`ui/src/lib/bot-here.ts` and the
/// screens that call it): Home its filter and the posts it shows, Pools
/// the pools it lists, a pool's or session's page the record it is
/// about, a header screen its label. What Bot remembers sits inside the
/// Bot page and sets no place of its own: it sends "Bot".
pub(crate) fn here_of(fx: &Fixture, screen: &Screen) -> BotHere {
    let max = crate::features::bot::agent::given::HERE_MAX;
    let at = |name: &str| BotHere {
        screen: name.to_owned(),
        ..BotHere::default()
    };
    let feed = |filters: crate::features::feed::dto::FeedFiltersInfo| -> Vec<BotRef> {
        crate::features::feed::commands::feed_page_impl(
            &fx.state,
            &crate::paging::PageRequest::first(max),
            &filters,
        )
        .map(|page| page.items)
        .unwrap_or_default()
        .into_iter()
        .take(max)
        .map(|item| re(RefKind::FeedItem, &item.id, &item.subject))
        .collect()
    };
    match screen {
        Screen::Home => BotHere {
            visible: feed(crate::features::feed::dto::FeedFiltersInfo::default()),
            ..at("Home")
        },
        Screen::Reports => BotHere {
            filter: Some("Bot reports".to_owned()),
            visible: feed(crate::features::feed::dto::FeedFiltersInfo {
                category: Some("reports".to_owned()),
                include_mine: true,
                ..Default::default()
            }),
            ..at("Home")
        },
        Screen::Bot | Screen::Memory => at("Bot"),
        // 0.5.11 (the key reader on row 74): the Floor screen is open when
        // the user is on it, so its snapshot is built, as the window's own
        // read builds it, and Bot's context says what it shows.
        Screen::Named(name) if name == "Floor" => {
            crate::features::floor::current(&fx.state).expect("the Floor builds");
            at(name)
        }
        Screen::Named(name) => at(name),
        Screen::Pools => BotHere {
            visible: crate::features::pools::listed_pools(&fx.state.storage.lock().unwrap())
                .unwrap_or_default()
                .into_iter()
                .take(max)
                .map(|(pool, _)| re(RefKind::Pool, &pool.id, &pool.name))
                .collect(),
            ..at("Pools")
        },
        Screen::Pool(name) => BotHere {
            about: fx.pools.get(name).map(|id| re(RefKind::Pool, id, name)),
            ..at("Pool")
        },
        Screen::Session(name) => BotHere {
            about: fx
                .sessions
                .get(name)
                .map(|id| re(RefKind::Session, id, name)),
            ..at("Session")
        },
    }
}

/// A clock time as this Mac shows it ("Tue 3:10 PM"; with its date when
/// it is a week or more away: "Sun Nov 22 6:56 PM").
fn clock(ms: i64) -> String {
    let far = (crate::commands::now_millis() - ms).abs() >= 6 * super::DAY;
    let format = if far {
        "%a %b %d %I:%M %p"
    } else {
        "%a %I:%M %p"
    };
    jiff::Timestamp::from_millisecond(ms)
        .map(|t| {
            t.to_zoned(crate::features::schedule::zone::local())
                .strftime(format)
                .to_string()
                .replace(" 0", " ")
        })
        .unwrap_or_default()
}

/// The persona's section head: the time map, what Bot can read of the
/// fixture, and the seeding notes.
fn fixture_head(out: &mut String, fx: &Fixture) {
    let _ = writeln!(
        out,
        "\n## {} (fixture)\n\nSpec Now: {} \u{2192} this run: {} (this Mac's zone).\n",
        fx.persona,
        fx.spec_now,
        clock(fx.now)
    );
    let _ = writeln!(out, "| Spec time | This run |\n|---|---|");
    for (label, at) in &fx.anchors {
        let _ = writeln!(out, "| {label} | {} |", clock(*at));
    }
    if let Ok(world) = crate::features::bot::world::gather(&fx.state) {
        let _ = writeln!(out, "\nWhat Bot can read:\n");
        for row in world.accounts.iter() {
            let windows: Vec<String> = row
                .windows
                .iter()
                .map(|w| format!("{} {}%", w.window, w.used_percent))
                .collect();
            let _ = writeln!(out, "- account: {} ({})", row.title, windows.join(", "));
        }
        for row in world.sessions.iter() {
            let _ = writeln!(
                out,
                "- session: {} \u{b7} {:?} \u{b7} {} \u{b7} {} \u{b7} last {}",
                row.title,
                row.state,
                row.app_label.as_deref().unwrap_or("-"),
                row.project.as_deref().unwrap_or("-"),
                row.at_ms.map_or_else(String::new, clock),
            );
        }
        for row in world.pools.iter() {
            let _ = writeln!(out, "- pool: {}", row.title);
        }
        for row in world.tasks.iter() {
            let _ = writeln!(
                out,
                "- task: {} \u{b7} {:?} \u{b7} {}",
                row.title,
                row.state,
                row.pool.as_deref().unwrap_or("-")
            );
        }
    }
    if let Ok(memories) = crate::features::bot::memory::list(&fx.state) {
        let _ = writeln!(
            out,
            "- memory: {}",
            serde_json::to_string(&memories).unwrap_or_default()
        );
    }
    let _ = writeln!(out, "\nSeeding notes:\n");
    for note in &fx.notes {
        let _ = writeln!(out, "- {note}");
    }
}

/// One turn asked, and what the window would show for it.
/// One turn's answer as the gate keeps it, and how long it took.
type Asked = (crate::features::bot::gate_case::Kept, u128);

fn ask(
    fx: &Fixture,
    service: &Service,
    here: &BotHere,
    question: &str,
    follow_up: bool,
) -> (String, Option<Asked>) {
    // 0.5.11: the install-shaped fixture's old conversation is asked in,
    // as the maintainer asked in theirs.
    if !follow_up && fx.persona != super::install::IN_OLD_CONVERSATION {
        crate::features::bot::commands::bot_new_topic_impl(&fx.state).unwrap();
    }
    let model = rm::Watched::new(service, &fx.state);
    let mut input = rm::input(question, None);
    input.here = Some(here.clone());
    let mut out = format!("\n**You:** {question}\n\n");
    let turn = match crate::features::bot::commands::bot_ask_with(&fx.state, &input, &model) {
        Ok(turn) => turn,
        Err(error) => return (format!("{out}_ask failed: {error}_\n"), None),
    };
    let answer_ms = model.started.elapsed().as_millis();
    let kept =
        crate::features::bot::gate_case::Kept::of(&turn, rm::words_of(&turn), rm::cites_of(&turn));
    shown(&mut out, &turn);
    let steps = model.seen.borrow();
    // The run's kept steps: each tool it called, and how that went.
    let mut tools: Vec<String> = Vec::new();
    let mut answered = None;
    if let (Some(run), Ok(storage)) = (turn.looked.run.as_deref(), fx.state.storage.lock()) {
        for kept in storage.bot_jobs().steps(run, 0, 50).unwrap_or_default() {
            if kept.tool.as_deref() == Some("answer") {
                answered = Some(kept.outcome.clone());
            }
            tools.push(format!(
                "{}:{}",
                kept.tool.as_deref().unwrap_or(""),
                kept.outcome
            ));
        }
    }
    // 0.5.7: the turn's route, so a reader sees what answered: Bot's agent
    // loop (a run) or not, what it reached, and whether the words shown are
    // the model's or code's. The run's last answer step says it: a checked
    // draft (cited records or a plain reply with none, whole or its
    // passing sentences) is the model's; the last resort's lead line over
    // the records found, and its line that Bot couldn't answer, are
    // code's. The first bank run read a plain reply (no record cited) as
    // code's: 84 of 184.
    let by_model = answered.as_deref().is_some_and(|outcome| {
        matches!(
            outcome,
            "answer"
                | "answer_first_draft"
                | "answer_second_draft"
                | "answer_passing"
                // A build whose route leaves checked sentences out (main's,
                // the gate's other head) names its draft so.
                | "answer_checked_left"
                | "answer_draft"
        )
    });
    let model_name = crate::features::bot::model::words_model(&turn).unwrap_or_default();
    let route = format!(
        "{} \u{b7} reach {} \u{b7} words {}",
        if turn.looked.run.is_some() {
            "agent loop"
        } else {
            "no loop"
        },
        turn.looked.reach,
        if by_model {
            format!(
                "model ({model_name}{})",
                if turn.general.is_some() {
                    ", no record cited"
                } else {
                    ""
                }
            )
        } else {
            format!("code ({})", answered.as_deref().unwrap_or("no answer step"))
        },
    );
    let _ = writeln!(out, "\n- route: {route}");
    let _ = writeln!(
        out,
        "- outcome `{}` \u{b7} first step {} \u{b7} answer {:.1} s \u{b7} tools: {}",
        turn.outcome.code(),
        steps.first().map_or_else(
            || "-".to_owned(),
            |s| format!("{:.1} s", s.ms as f64 / 1000.0)
        ),
        answer_ms as f64 / 1000.0,
        if tools.is_empty() {
            "-".to_owned()
        } else {
            tools.join(", ")
        },
    );
    for (n, step) in steps.iter().enumerate() {
        let wrote: String = step
            .written
            .chars()
            .take(220)
            .collect::<String>()
            .replace('\n', " ");
        let _ = writeln!(
            out,
            "  - step {} at {:.1} s{}: `{}`",
            n + 1,
            step.ms as f64 / 1000.0,
            if step.failed { " (failed)" } else { "" },
            wrote.replace('`', "'")
        );
        // `AIJ_BANK_PROMPTS=1`: each step's prompt as sent, to read what
        // the model was given.
        if std::env::var_os("AIJ_BANK_PROMPTS").is_some() {
            let _ = writeln!(
                out,
                "\n<details><summary>step {} prompt</summary>\n\n```text\n{}\n```\n</details>\n",
                n + 1,
                step.request.prompt
            );
        }
    }
    drop(steps);
    (out, Some((kept, answer_ms)))
}

/// What the window shows for `turn`: its words, then its rows, then any
/// card, memory line, watch form or failure.
fn shown(out: &mut String, turn: &BotTurnInfo) {
    let words = rm::words_of(turn);
    if words.is_empty() {
        out.push_str("> _(no words)_\n");
    } else {
        for line in words.lines() {
            let _ = writeln!(out, "> {line}");
        }
        // 0.5.11 (the maintainer: a ~130-word paragraph of facts joined
        // by "; "): the reviewer reads readability beside the facts.
        let sentences: Vec<&str> = turn.written.as_ref().map_or_else(
            || words.lines().collect(),
            |w| w.parts.iter().map(|p| p.text.as_str()).collect(),
        );
        if let Some(why) = crate::features::bot::agent::answer::run_on(sentences) {
            let _ = writeln!(out, "\n- readability: hard to read ({why})");
        }
    }
    if let Some(unknown) = &turn.unknown {
        let _ = writeln!(
            out,
            "\n- unknown: {}",
            serde_json::to_string(unknown).unwrap_or_default()
        );
    }
    for row in &turn.rows {
        let _ = writeln!(
            out,
            "- row: {} \u{b7} {}{} {}",
            row.title,
            row.state.map(|s| format!("{s:?}")).unwrap_or_default(),
            // 0.5.7 (must 7): an Account's sign-in mark, as its row shows it.
            row.sign_in.as_deref().unwrap_or_default(),
            row.quote
                .as_deref()
                .map(|q| format!("\u{b7} \u{201c}{q}\u{201d}"))
                .unwrap_or_default()
        );
    }
    if turn.total > u32::try_from(turn.rows.len()).unwrap_or(u32::MAX) {
        let _ = writeln!(
            out,
            "- and {} more",
            turn.total - u32::try_from(turn.rows.len()).unwrap_or(0)
        );
    }
    for (label, value) in [
        (
            "memory",
            turn.memory
                .as_ref()
                .map(|m| serde_json::to_string(m).unwrap_or_default()),
        ),
        (
            "card",
            turn.card
                .as_ref()
                .map(|c| serde_json::to_string(c).unwrap_or_default()),
        ),
        (
            "watch form",
            turn.watch_draft
                .as_ref()
                .map(|w| serde_json::to_string(w).unwrap_or_default()),
        ),
        (
            "shortcut",
            turn.shortcut
                .as_ref()
                .map(|s| serde_json::to_string(s).unwrap_or_default()),
        ),
        ("failure", turn.failure.as_ref().map(|f| format!("{f:?}"))),
    ] {
        if let Some(value) = value {
            let _ = writeln!(out, "- {label}: {value}");
        }
    }
    if let Some(written) = &turn.written {
        let _ = writeln!(
            out,
            "- model: {}{}",
            written.model_name,
            if written.on_this_mac {
                " (on this Mac)"
            } else {
                ""
            }
        );
    }
}

/// 0.5.11 (D-200): the scored case a must-pass or memory row's turns
/// make, as one JSON line for `scripts/qa/bot_gate.py`: the last turn's
/// answer, code's checks (the real-model gate's, a "no memory" said where
/// the fixture holds memories, what Bot stored, a turn over 60 s), and
/// the row's key.
fn scored(
    fx: &Fixture,
    case: &Case,
    last: &Asked,
    slowest: u128,
    stored: Option<&Result<(), String>>,
) -> Option<serde_json::Value> {
    use crate::features::bot::gate_case::{Shape, disclaims_memory, structured};
    let key = case.key.as_ref()?;
    let (kept, _) = last;
    let answer = kept.answer();
    let question = case.turns.last().map_or("", String::as_str);
    let mut failed = structured(question, &answer, Shape::Replied);
    let held = memories(fx);
    if held > 0 && disclaims_memory(answer.words) {
        failed.push(format!("says it has no memory, while it holds {held}"));
    }
    if let Some(Err(why)) = stored {
        failed.push(format!("stored: {why}"));
    }
    if slowest > 60_000 {
        failed.push(format!(
            "a turn of {:.0} s, over 60 s (D-187)",
            slowest as f64 / 1000.0
        ));
    }
    Some(serde_json::json!({
        "bank": case.set,
        "row": case.id,
        "fixture": case.persona,
        "screen": case.screen.label(),
        "turns": case.turns,
        "question": question,
        "outcome": answer.outcome.code(),
        "cites": answer.cites,
        "reply": answer.words,
        "rows": answer.shown_rows,
        "structured": failed,
        "must": key.must,
        "fails_if": key.fails_if,
        "complaint": key.complaint,
        "ms": slowest,
    }))
}

/// 0.5.11: a case's Bot debug log turns (in the run's file, by id, for
/// `scripts/qa/bot_debug_page.py --turn`), when the run keeps the log.
fn with_turns(line: &mut serde_json::Value, logged: bool, turns: &[String]) {
    if logged && let Some(map) = line.as_object_mut() {
        map.insert("debug_turns".into(), serde_json::json!(turns));
    }
}

/// A scored row whose ask failed: a case with no reply, failed.
fn failed_case(case: &Case) -> Option<serde_json::Value> {
    let key = case.key.as_ref()?;
    Some(serde_json::json!({
        "bank": case.set,
        "row": case.id,
        "fixture": case.persona,
        "screen": case.screen.label(),
        "turns": case.turns,
        "question": case.turns.last(),
        "outcome": "failed",
        "cites": [],
        "reply": "",
        "rows": "",
        "structured": ["the ask failed"],
        "must": key.must,
        "fails_if": key.fails_if,
        "complaint": key.complaint,
        "ms": 0,
    }))
}

/// How many memories `fx` holds: the tiers, what the user told and what
/// Bot noticed, as What Bot remembers counts them.
fn memories(fx: &Fixture) -> u32 {
    let Ok(storage) = fx.state.storage.lock() else {
        return 0;
    };
    crate::features::bot::memory_screen::summary(&storage).map_or(0, |s| {
        s.short + s.mid + s.long + s.away + s.told + s.noticed
    })
}

/// The truth a fixture's cases are judged against, as one JSON line: the
/// long-running fixture's sheet as its seeding wrote it, a file for the
/// rest.
fn truth_line(fx: &Fixture) -> serde_json::Value {
    let mut line = truth_of(fx);
    line["now"] = serde_json::json!(super::clock_words(fx.spec_now));
    line
}

fn truth_of(fx: &Fixture) -> serde_json::Value {
    match fx.persona {
        "longrun" => {
            serde_json::json!({"fixture_truth": "longrun", "truth": super::longrun::truth(fx)})
        }
        "install" | "install_old" => {
            serde_json::json!({"fixture_truth": fx.persona, "truth": super::install::truth(fx)})
        }
        "gate" | "maintainer" => serde_json::json!({
            "fixture_truth": fx.persona,
            "file": "docs/qa/evidence/AJ-E3829/truth.md",
        }),
        other => serde_json::json!({
            "fixture_truth": other,
            "file": format!("docs/qa/bot-personas/{other}.md"),
        }),
    }
}

/// Writes `line` to stdout and, with `AIJ_BANK_CASES` set, to that file.
fn case_line(line: &serde_json::Value) {
    println!("{line}");
    if let Some(path) = std::env::var_os("AIJ_BANK_CASES") {
        use std::io::Write as _;
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
        {
            let _ = writeln!(file, "{line}");
        }
    }
}

/// Runs the picked cases and writes the review file.
#[test]
#[ignore = "needs the built helper and Apple Intelligence on; the persona bank's real-engine run"]
fn the_persona_bank_on_the_real_engine() {
    let cases = picked();
    let path = std::env::var_os("AIJ_BANK_OUT").map_or_else(
        || {
            std::env::temp_dir().join(format!(
                "bot-persona-bank-{}.md",
                crate::commands::now_millis()
            ))
        },
        std::path::PathBuf::from,
    );
    let service = rm::service();
    crate::features::ai::service::share_for_test(rm::service());
    // `AIJ_BANK_REQUESTS`: every request the engine gets, to a JSONL file
    // (`AIJ_BANK_NO_MODEL=1`: written, never sent).
    if let Some(requests) = std::env::var_os("AIJ_BANK_REQUESTS") {
        crate::features::ai::engines::record::start(
            std::path::Path::new(&requests),
            std::env::var("AIJ_BANK_NO_MODEL").is_ok_and(|v| v == "1"),
        );
    }
    // 0.5.11: `AIJ_BANK_DEBUG_LOG`: every turn's Bot debug log to the
    // run's own file (started fresh, no size cap, each turn tagged with its
    // case; never a fixture's or the app's), so each reply is judged with
    // what Bot was given and used.
    let debug_log = std::env::var_os("AIJ_BANK_DEBUG_LOG").map(std::path::PathBuf::from);
    if let Some(file) = &debug_log {
        let _ = std::fs::remove_file(file);
        crate::features::bot::debug_log::run_file::set(Some(file.clone()));
    }
    // `AIJ_BANK_QUESTIONS=off` (the ablation, AJ-E3886): the reasoning
    // questions left out; unset, as shipped (listed on every engine).
    let questions = std::env::var("AIJ_BANK_QUESTIONS").unwrap_or_default();
    {
        use crate::features::ai::world::ablation::{Piece, set_off};
        set_off(if questions == "off" {
            &[Piece::Questions]
        } else {
            &[]
        });
    }
    let mut out = format!(
        "# Bot persona bank, real engine (each scored row's case also goes to the gate's scorer)\n\nquestions {questions:?} \u{b7} commit {} \u{b7} {} cases \u{b7} sets {:?} \u{b7} personas {:?} \u{b7} items {:?}\n",
        option_env!("AIJ_COMMIT").unwrap_or("(see git log)"),
        cases.len(),
        listed("AIJ_BANK_SET"),
        listed("AIJ_BANK_PERSONA"),
        listed("AIJ_BANK_ITEMS"),
    );
    let started = std::time::Instant::now();
    // 0.5.10 (AJ-E3888): the memory rows' maintainer-shaped fixture too.
    if let Some(path) = std::env::var_os("AIJ_BANK_CASES") {
        let _ = std::fs::remove_file(path);
    }
    // 0.5.11 (D-200): every fixture runs on its own pinned clock; the
    // fixtures with no clock in their spec on the run's (`time`), and each
    // fixture's truth line names its own (`now`).
    case_line(&serde_json::json!({"run_facts": {
        "commit": option_env!("AIJ_COMMIT").unwrap_or("(see git log)"),
        "time": super::clock_words(super::RUN_CLOCK),
        "cases": cases.len(),
    }}));
    for persona in FIXTURES {
        let mine: Vec<&Case> = cases.iter().filter(|c| c.persona == persona).collect();
        if mine.is_empty() {
            continue;
        }
        let head = super::fixture(persona).unwrap();
        fixture_head(&mut out, &head);
        case_line(&truth_line(&head));
        drop(head);
        for case in mine {
            // A fresh fixture per topic: one topic's remember or forget
            // never reaches another's.
            let fx = super::fixture(persona).unwrap();
            let here = here_of(&fx, &case.screen);
            let _ = writeln!(
                out,
                "\n### {} {} \u{b7} {} \u{b7} {}\n\nhere: `{}`",
                case.set,
                case.id,
                persona,
                case.screen.label(),
                serde_json::json!({"screen": here.screen, "filter": here.filter, "about": here.about.as_ref().map(|a| format!("{}={}", a.name, a.id)), "visible": here.visible.len()}),
            );
            let mut last = None;
            let mut slowest = 0;
            let mut debug_turns: Vec<String> = Vec::new();
            for (n, turn) in case.turns.iter().enumerate() {
                crate::features::bot::debug_log::run_file::set_case(Some(format!(
                    "{} {} \u{b7} {} \u{b7} {} \u{b7} turn {}",
                    case.set,
                    case.id,
                    persona,
                    case.screen.label(),
                    n + 1
                )));
                let before = crate::features::bot::debug_log::run_file::last_turn();
                crate::features::ai::engines::record::case(&format!(
                    "{} {} \u{b7} {} \u{b7} {} \u{b7} turn {}: {:?}",
                    case.set,
                    case.id,
                    persona,
                    case.screen.label(),
                    n + 1,
                    turn
                ));
                let (one, asked) = ask(&fx, &service, &here, turn, n > 0);
                out.push_str(&one);
                let after = crate::features::bot::debug_log::run_file::last_turn();
                if let Some(id) = after.filter(|id| before.as_ref() != Some(id)) {
                    let _ = writeln!(out, "\n- Bot debug log turn: `{id}`");
                    debug_turns.push(id);
                }
                if let Some(asked) = asked {
                    slowest = slowest.max(asked.1);
                    last = Some(asked);
                }
                println!(
                    "bank: {} {} {} turn {} done ({:.0} s in)",
                    case.set,
                    case.id,
                    persona,
                    n + 1,
                    started.elapsed().as_secs_f64()
                );
            }
            // 0.5.9 (rows 63–65): what Bot stored, judged by code from
            // the store, never from the reply's words.
            let held = case.stored.as_ref().map(|stored| stored.holds(&fx.state));
            if let (Some(stored), Some(holds)) = (&case.stored, &held) {
                let verdict = match holds {
                    Ok(()) => format!("holds ({})", stored.label()),
                    Err(why) => format!("FAILS: {why}"),
                };
                let _ = writeln!(out, "\n- stored: {verdict}");
                println!("bank: {} {} stored: {verdict}", case.set, case.id);
            }
            // 0.5.11 (D-200): a scored row's case for the gate; a row
            // whose ask failed is a case too, with no reply.
            match &last {
                Some(asked) => {
                    if let Some(mut line) = scored(&fx, case, asked, slowest, held.as_ref()) {
                        with_turns(&mut line, debug_log.is_some(), &debug_turns);
                        case_line(&line);
                    }
                }
                None => {
                    if let Some(mut line) = failed_case(case) {
                        with_turns(&mut line, debug_log.is_some(), &debug_turns);
                        case_line(&line);
                    }
                }
            }
            std::fs::write(&path, &out).unwrap();
        }
    }
    let _ = writeln!(
        out,
        "\n---\nran {} cases in {:.0} s",
        cases.len(),
        started.elapsed().as_secs_f64()
    );
    std::fs::write(&path, &out).unwrap();
    service.release();
    println!("bank: review file {}", path.display());
}

/// 0.5.11: questions of one's own on the fixtures picked, each its own
/// topic on the Bot page (on `install_old`, in its old conversation) and
/// asked twice in a row, on the real engine: `AIJ_BANK_ASK` holds them, split by `|`;
/// `AIJ_BANK_PERSONA` the fixtures. Prints each reply as one JSON line
/// (`asked:`), for a person or a scorer to read. 0.5.11:
/// `AIJ_BANK_DEBUG_LOG` writes every turn's Bot debug log to the run's own
/// file, as the gate does; each line names its turn (`debug_turn`).
#[test]
#[ignore = "needs the built helper and Apple Intelligence on; questions of one's own"]
fn questions_of_ones_own_on_the_real_engine() {
    let asked: Vec<String> = std::env::var("AIJ_BANK_ASK")
        .unwrap_or_default()
        .split('|')
        .map(|q| q.trim().to_owned())
        .filter(|q| !q.is_empty())
        .collect();
    let service = rm::service();
    crate::features::ai::service::share_for_test(rm::service());
    if let Some(requests) = std::env::var_os("AIJ_BANK_REQUESTS") {
        crate::features::ai::engines::record::start(std::path::Path::new(&requests), false);
    }
    if let Some(file) = std::env::var_os("AIJ_BANK_DEBUG_LOG").map(std::path::PathBuf::from) {
        let _ = std::fs::remove_file(&file);
        crate::features::bot::debug_log::run_file::set(Some(file));
    }
    for persona in listed("AIJ_BANK_PERSONA") {
        for question in &asked {
            let fx = super::fixture(&persona).unwrap();
            let here = here_of(&fx, &Screen::Bot);
            crate::features::ai::engines::record::case(&format!(
                "asked \u{b7} {persona} \u{b7} {question:?}"
            ));
            // Each asked twice in a row, as the maintainer asked.
            for turn in 1..=2 {
                crate::features::bot::debug_log::run_file::set_case(Some(format!(
                    "asked \u{b7} {persona} \u{b7} {question:?} \u{b7} turn {turn}"
                )));
                let before = crate::features::bot::debug_log::run_file::last_turn();
                let (review, kept) = ask(&fx, &service, &here, question, turn > 1);
                let reply = kept.as_ref().map(|(kept, _)| kept.words.clone());
                let debug_turn = crate::features::bot::debug_log::run_file::last_turn()
                    .filter(|id| before.as_ref() != Some(id));
                println!(
                    "asked: {}",
                    serde_json::json!({"fixture": persona, "question": question, "turn": turn, "reply": reply, "review": review, "debug_turn": debug_turn})
                );
            }
        }
    }
    service.release();
}

/// 0.5.9 (rows 63–65, the coordinator's ruling): the bank's stored-key rows
/// are judged by the store. Offline, on Rosa's fixture, through Bot's own
/// turn (the tool drafts, the kept turn writes): a model that calls
/// `remember` with `reply_language` "de" for „Antworte mir bitte auf
/// Deutsch“ stores `lang:user` = `de` and row 63 holds; one that calls it
/// without a language for "the German shop matters most" stores no
/// `lang:user` and row 64 holds. Each row's check fails on the other
/// model's result, so it judges the store, not the words.
#[test]
fn the_banks_stored_rows_are_judged_by_the_store() {
    use crate::features::bot::fake::{Fake, ScriptStep};
    let rows: Vec<Case> = super::bank::all()
        .into_iter()
        // On their personas; the long-running fixture's copies are the gate's (D-200).
        .filter(|c| c.set == "must" && c.stored.is_some() && c.persona != "longrun")
        .collect();
    assert_eq!(
        rows.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(),
        ["63", "64", "65"]
    );
    let asked = |case: &Case, args: serde_json::Value| {
        let fx = super::fixture(case.persona).unwrap();
        let said = case.turns.last().unwrap();
        let model = Fake::steps(vec![
            ScriptStep::call("remember", args),
            ScriptStep::answer(&[("Got it.", &[])], true),
        ]);
        let mut input = rm::input(said, None);
        input.here = Some(here_of(&fx, &case.screen));
        let turn = crate::features::bot::commands::bot_ask_with(&fx.state, &input, &model).unwrap();
        assert!(turn.memory.is_some(), "{}: kept: {turn:?}", case.id);
        fx
    };
    let note = |said: &str| serde_json::json!({"text": said, "about": "", "reply_language": ""});
    for case in &rows {
        let said = case.turns.last().unwrap().as_str();
        // Row 63 asks for German; row 64 names a German thing; row 65
        // gives her name. Each right call, then a wrong one the store
        // check must catch.
        let calls = match case.id.as_str() {
            "63" => Some((
                serde_json::json!({"text": said, "about": "", "reply_language": "de"}),
                note(said),
            )),
            "64" => Some((
                note(said),
                serde_json::json!({"text": said, "about": "", "reply_language": "de"}),
            )),
            "65" => Some((
                serde_json::json!({"text": "Rosa", "about": "", "kind": "name"}),
                note(said),
            )),
            _ => None,
        };
        let Some((right, wrong)) = calls else {
            continue;
        };
        let stored = case.stored.as_ref().unwrap();
        let fx = asked(case, right);
        assert_eq!(stored.holds(&fx.state), Ok(()), "{}", case.id);
        let fx = asked(case, wrong);
        assert!(stored.holds(&fx.state).is_err(), "{}", case.id);
    }
}

/// 0.5.11 (row 74 on the Floor screen): asked from the Floor, Bot's
/// context says what the Floor shows now, never that its window hasn't
/// been opened; asked from the Bot page, it still says the window hasn't
/// been opened. The lines are printed for the gate's hand-back.
#[test]
fn asked_from_the_floor_the_context_says_the_floor_is_open() {
    use crate::features::bot::fake::{Fake, ScriptStep};
    for (screen, open) in [
        (Screen::Named("Floor".to_owned()), true),
        (Screen::Bot, false),
    ] {
        let fx = super::fixture("maya").unwrap();
        let model = Fake::steps(vec![ScriptStep::answer(&[("Noted.", &[])], false)]);
        let mut input = rm::input("Is anyone waiting on me on the Floor?", None);
        input.here = Some(here_of(&fx, &screen));
        crate::features::bot::commands::bot_ask_with(&fx.state, &input, &model).unwrap();
        let prompts: Vec<String> = model
            .requests
            .borrow()
            .iter()
            .map(|r| r.prompt.clone())
            .collect();
        let lines: Vec<&str> = prompts
            .iter()
            .flat_map(|p| p.lines())
            .filter(|l| l.contains("Floor window") || l.contains("On it now:"))
            .collect();
        println!("{screen:?}: {lines:#?}");
        assert!(
            !lines.is_empty(),
            "{screen:?}: no Floor line in {prompts:#?}"
        );
        assert_eq!(
            lines.iter().any(|l| l.contains("On it now:")),
            open,
            "{screen:?}: {lines:#?}"
        );
        assert_eq!(
            lines.iter().any(|l| l.contains("hasn't been opened")),
            !open,
            "{screen:?}: {lines:#?}"
        );
    }
}

/// The fixtures build, and each holds what its persona's questions are
/// about (read by code, no model). The heads go to the review file (its
/// writer above), never to the log: they name Accounts (CodeQL,
/// rust/cleartext-logging).
#[test]
fn each_persona_fixture_builds_with_its_records() {
    for persona in super::PERSONAS {
        let fx = super::fixture(persona).unwrap();
        let mut head = String::new();
        fixture_head(&mut head, &fx);
        assert!(!head.is_empty(), "{persona}: the fixture's head");
        let world = crate::features::bot::world::gather(&fx.state).unwrap();
        assert!(!world.accounts.is_empty(), "{persona}: accounts");
        assert!(!world.sessions.is_empty(), "{persona}: sessions");
        for case in super::bank::all().iter().filter(|c| c.persona == persona) {
            if let Screen::Session(name) | Screen::Pool(name) = &case.screen {
                let known = fx.sessions.contains_key(name) || fx.pools.contains_key(name);
                assert!(
                    known,
                    "{persona} {} asks from {name}, which the fixture lacks",
                    case.id
                );
            }
        }
    }
}

/// 0.5.7 (D-184): a fixture's records synced into its world model as a
/// turn syncs them, then every node a turn would embed: its kind and its
/// words ([`crate::features::bot::graph_meaning::words_of`]).
pub(super) fn graph_words(fx: &super::Fixture) -> Vec<(String, String)> {
    use crate::features::bot::graph_meaning;
    let world = crate::features::bot::world::gather(&fx.state).unwrap();
    crate::features::ai::world::maintain::sync_entities(&fx.state, &world, &|| false);
    let storage = fx.state.storage.lock().unwrap();
    storage
        .world()
        .by_vector(
            graph_meaning::embedded(),
            10_000,
            &std::collections::HashSet::new(),
            gyrus::store::Vectored::Missing,
        )
        .unwrap_or_default()
        .into_iter()
        .filter_map(|(_, key)| {
            let words = graph_meaning::words_of(&storage, &world, &key)?;
            Some((key.split_once(':').map_or("", |(k, _)| k).to_owned(), words))
        })
        .collect()
}

//! ADR-0040's amendment "Apple's agent mode is code-planned" (2026-12-03):
//! **code leads the plan, the model writes.** On a model whose `models`
//! entry says `tools: planned` (Apple's), before any generation code reads
//! the question's asked kinds (the kind registry) and its type (count,
//! list, which, state, find, when, how-to), chooses the tool steps and runs
//! them through the one registry, each step told to the window as it ends
//! (the live step list) and the run kept with its turn. The model then
//! writes the answer from what they gathered, through the checked writer
//! every answer goes through. A question about no records runs no step and
//! takes D-148's general path.
//!
//! **What each question reads:**
//! - a how-to question: `guide` (its section is the answer's grounding, on
//!   the general route);
//! - the settings: `settings_read`; a pool's messages: `pool_messages`
//!   (the pool found first when no chip names it);
//! - usage: `account_usage`; now and this computer: `clock_env`,
//!   `machine_status`;
//! - a count, and a list, which, state or find question about a kind with
//!   no rows of its own (Apps, watches, reminders, moves, processes, paired
//!   Macs, projects, Accounts): `count`, its code-made sentence the answer
//!   (the matrix's misses, 2026-12-03);
//! - sessions, tasks, pools: `search_records` for the kind and the words;
//! - each chip: a post's `feed_item`, a session's `get_record` and
//!   `session_turns`, any other's `get_record`.
//!
//! The model picks no tool here: the plan runs as code chose it (the
//! amendment's at-most-two picks for follow-ups aren't offered yet).

use std::sync::Arc;
use std::time::Instant;

use serde_json::{Value, json};

use super::agent::{StepKind, StepRecord};
use super::question::Reading;
use crate::features::ai::engine::ToolProtocol;
use crate::features::ai::kinds::Kind;
use crate::features::ai::tools::{ConfirmDraft, Issued, RefKind, RefTable, StepLine, ToolCx};
use crate::state::AppState;

/// The most planned steps a question runs.
const STEPS_MAX: usize = 5;
/// The most characters of one quoted text the writer is given.
pub(crate) const EXTRA_WORDS: usize = 600;

/// The planned path's compiled flag (the amendment: `bot_agent` on by
/// default for `planned` models once the real-model gate passes through
/// this path; it did on 2026-12-03, the report's `agent-path: ok` line).
/// Its own switch, so the free-choice loop (`bot_agent`) and the report
/// writer's route stay as they are; the remote file may only turn it off.
pub const BOT_AGENT_PLANNED: crate::features::flags::Flag = crate::features::flags::Flag {
    name: "bot_agent_planned",
    default: true,
    remote: juggler_remote_config::RemoteMode::OffOnly,
};

/// Whether this question is answered on the planned path: the planned
/// flag (or `bot_agent`) on, and a model whose agent mode is code-planned.
#[must_use]
pub fn on(model: &dyn super::model::BotModel) -> bool {
    !single_shot_forced()
        && (crate::features::flags::is_on(&BOT_AGENT_PLANNED) || super::run_turn::flag_on())
        && model.runs_steps()
        && model.tool_protocol() == ToolProtocol::Planned
}

#[cfg(test)]
thread_local! {
    /// A test's single-shot path on this thread (the accuracy round asks
    /// each question on both shipped paths, AJ-E3805 R5).
    static SINGLE_SHOT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The planned path off on this thread only (tests only).
#[cfg(test)]
pub(crate) fn force_single_shot(on: bool) {
    SINGLE_SHOT.with(|f| f.set(on));
}

#[cfg(test)]
fn single_shot_forced() -> bool {
    SINGLE_SHOT.with(std::cell::Cell::get)
}

/// Never outside the tests.
#[cfg(not(test))]
const fn single_shot_forced() -> bool {
    false
}

/// One step code chose.
#[derive(Clone, Debug, PartialEq)]
pub struct Call {
    /// The registered tool.
    pub tool: &'static str,
    /// Its arguments, in the tool's own shape.
    pub args: Value,
}

/// Code's plan for one question.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plan {
    /// The steps, in order.
    pub calls: Vec<Call>,
    /// A list, which, state or find question answered by the count's
    /// code-made sentence.
    pub as_count: bool,
    /// A how-to question.
    pub how_to: bool,
    /// Answered from what the reads said (a guide section, the settings, a
    /// pool's messages), on the general route.
    pub from_reads: bool,
}

/// Kinds with no rows of their own: what code holds of them is a count
/// and their names.
const COUNTED: [Kind; 14] = [
    Kind::App,
    Kind::Watch,
    Kind::Reminder,
    Kind::Move,
    Kind::Process,
    Kind::Mac,
    Kind::Project,
    Kind::Account,
    Kind::Subagent,
    Kind::Port,
    Kind::SignIn,
    Kind::Notification,
    Kind::Cap,
    Kind::Pr,
];

/// A search argument's kind word for a kind with rows.
const fn kind_arg(kind: Kind) -> Option<&'static str> {
    match kind {
        Kind::Session => Some("session"),
        Kind::Task => Some("task"),
        Kind::Pool => Some("pool"),
        _ => None,
    }
}

/// The handle a chip is issued as (`@1` first).
fn chip_handle(at: usize) -> String {
    format!("@{}", at + 1)
}

/// Whether `question` asks about what exists (it lists, finds, asks which,
/// whether or when) rather than asking Bot to set something up: such a
/// question is answered, never drafted as a watch or a reminder.
#[must_use]
pub fn asks_about(question: &str) -> bool {
    const ASKING: [&str; 21] = [
        "list", "show", "which", "what", "what's", "who", "is", "are", "find", "when", "how",
        "does", "did", "zeige", "liste", "welche", "welcher", "wie", "wann", "was", "finde",
    ];
    question
        .split_whitespace()
        .next()
        .map(|w| {
            w.trim_matches(|c: char| !c.is_alphanumeric() && c != '\'')
                .to_lowercase()
        })
        .is_some_and(|w| ASKING.contains(&w.as_str()))
}

/// A guide section as plain words for the writer: no markup to copy into
/// an answer (a reply with markup is never shown, D-148's plain rule).
fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    // "[words](link)" keeps its words.
    while let Some(open) = rest.find('[') {
        let Some(close) = rest[open..].find("](").map(|c| open + c) else {
            break;
        };
        let Some(end) = rest[close..].find(')').map(|e| close + e) else {
            break;
        };
        out.push_str(&rest[..open]);
        out.push_str(&rest[open + 1..close]);
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    out.replace("**", "")
        .replace('`', "")
        .lines()
        .map(|line| line.trim_start_matches('#').trim_start())
        .collect::<Vec<_>>()
        .join("\n")
}

/// The reads a question names itself: how Bot reports (a preference in
/// the user's words drafted by code, ADR-0042 §6.2, or how they are set),
/// the settings, a pool's messages.
fn read_reads(question: &str, chips: &[Issued]) -> Vec<Call> {
    let call = |tool: &'static str, args: Value| Call { tool, args };
    let mut out = Vec::new();
    if super::agent::asked::about_reports(question) {
        out.push(match report_pref(question) {
            Some((slot, value)) => call(
                "draft_report_prefs",
                json!({ "slot": slot, "subject": "", "value": value }),
            ),
            None => call("report_prefs", json!({})),
        });
    }
    if super::agent::asked::about_settings(question) {
        out.push(call("settings_read", json!({ "area": "all" })));
    } else if super::agent::asked::about_models(question) {
        // J22's follow-up: which model does which AI job.
        out.push(call("settings_read", json!({ "area": "ai" })));
    }
    // J22's follow-up: the figures a count can't say (cost and caps, the
    // Floor, cleanup, what shipped, alerts, notifications, backups).
    if let Some(area) = super::status::area_of(question) {
        out.push(call("status_read", json!({ "area": area })));
    }
    if super::agent::asked::about_messages(question) {
        if let Some(at) = chips.iter().position(|c| c.kind == RefKind::Pool) {
            out.push(call("pool_messages", json!({ "pool": chip_handle(at) })));
        } else {
            // "The Team pool" by its name; "my pool" (no name) is the one
            // its members wrote in last (`search_records` orders pools so
            // for a blank query). J22's second read: "query_of" carried the
            // question's other words and found "Release".
            out.push(call(
                "search_records",
                json!({ "query": pool_named(question), "kinds": ["pool"], "limit": 1 }),
            ));
            out.push(call("pool_messages", json!({ "pool": "r1" })));
        }
    }
    out
}

/// Each chip's own read: a post's `feed_item`, a session's record and
/// turns, any other's record.
fn chip_reads(chips: &[Issued]) -> Vec<Call> {
    let mut out = Vec::new();
    for (at, chip) in chips.iter().enumerate() {
        let handle = chip_handle(at);
        let call = |tool: &'static str, args: Value| Call { tool, args };
        match chip.kind {
            RefKind::FeedItem => out.push(call("feed_item", json!({ "ref": handle }))),
            RefKind::Session => {
                out.push(call("get_record", json!({ "ref": handle })));
                out.push(call("session_turns", json!({ "ref": handle, "last": 6 })));
            }
            _ => out.push(call("get_record", json!({ "ref": handle }))),
        }
    }
    out
}

/// A report preference in the user's own words, read by code: its slot
/// and the draft tool's value ("keep my reports short" → length short;
/// "more on failures" → emphasis; "at most 4 a day" → the daily cap).
fn report_pref(question: &str) -> Option<(&'static str, String)> {
    let words = super::check::words(question);
    let has = |w: &str| words.iter().any(|x| x == w);
    if has("short") || has("shorter") || has("brief") || has("kurz") {
        return Some(("length", "short".to_owned()));
    }
    if has("detailed") || has("longer") || has("ausführlich") {
        return Some(("length", "detailed".to_owned()));
    }
    for (way, after) in [("more", "on"), ("less", "about")] {
        if let Some(at) = words.iter().position(|w| w == way)
            && words.get(at + 1).is_some_and(|w| w == after)
            && let Some(what) = words.get(at + 2)
            && crate::features::reports::prefs::EMPHASIS.contains(&what.as_str())
        {
            return Some(("emphasis", format!("{way} {what}")));
        }
    }
    if let Some(at) = words.iter().position(|w| w == "most")
        && words.get(at.wrapping_sub(1)).is_some_and(|w| w == "at")
        && let Some(n) = words.get(at + 1).and_then(|w| w.parse::<u32>().ok())
    {
        return Some(("daily_cap", n.to_string()));
    }
    None
}

/// The words a question starts with (a report choice is said, not asked).
const ASKING: [&str; 24] = [
    "what", "which", "how", "when", "who", "why", "where", "is", "are", "do", "does", "did", "can",
    "could", "was", "were", "wie", "welche", "welcher", "wann", "wer", "was", "ist", "sind",
];

/// J22's second read ("Only web-app in my reports, and no reports before
/// 9." was said back as if done): a report choice the plan doesn't draft
/// (which records reports cover, their hours and times) is answered by
/// code with what Bot drafts and where the rest is set. A question about
/// reports, or a choice it drafts, is `None`.
#[must_use]
pub fn report_choice_not_drafted(question: &str, lang: super::dto::BotLang) -> Option<String> {
    let said = question.trim();
    let words = super::check::words(said);
    let asks = said.ends_with('?') || words.first().is_some_and(|w| ASKING.contains(&w.as_str()));
    if asks || !super::agent::asked::about_reports(said) || report_pref(said).is_some() {
        return None;
    }
    let choice = said.trim_end_matches(['.', '!', ' ']);
    Some(match lang {
        super::dto::BotLang::En => format!(
            "Bot can't draft \u{201c}{choice}\u{201d} as a report choice yet. Here it drafts a report's length (\u{201c}Keep my reports short\u{201d}), more on or less about a subject, and the most reports a day, each on a card you save. Which apps are in your reports is set in Settings \u{203a} Notifications, under Bot reports."
        ),
        super::dto::BotLang::De => format!(
            "\u{201e}{choice}\u{201c} kann Bot noch nicht als Berichtswahl entwerfen. Hier entwirft Bot die Länge der Berichte (\u{201e}Halte meine Berichte kurz\u{201c}), mehr oder weniger zu einem Thema und höchstens so viele Berichte am Tag, jeweils auf einer Karte, die du speicherst. Welche Apps in deinen Berichten sind, stellst du in Settings \u{203a} Notifications unter Bot reports ein."
        ),
    })
}

/// The words asking what sessions did or how they compare.
const EACH_WORDS: [&str; 7] = [
    "summarize",
    "summarise",
    "summary",
    "compare",
    "did",
    "zusammenfassung",
    "vergleiche",
];

/// The question asks what sessions did or how they compare: each one's
/// words are read.
fn reads_each(question: &str) -> bool {
    super::check::words(question)
        .iter()
        .any(|w| EACH_WORDS.contains(&w.as_str()))
}

/// The question asks about the user's work: its own words for work, a
/// state or a time (a name alone, "flurble wibbit", isn't: D-148).
fn about_records(reading: &Reading) -> bool {
    reading.work || !reading.states.is_empty() || reading.when != super::question::When::Any
}

/// The words of the question that name something (the reading's subject).
/// The pool a question names by the word before "pool" ("the Team pool")
/// or after "called"; blank for "my pool", "the pool" or none.
fn pool_named(question: &str) -> String {
    let words = super::check::words(question);
    let at = words
        .iter()
        .position(|w| matches!(w.as_str(), "pool" | "pools"));
    let before = at
        .and_then(|i| i.checked_sub(1))
        .and_then(|i| words.get(i))
        .map(String::as_str);
    match before {
        Some("my" | "the" | "a" | "our" | "this" | "each" | "any" | "every" | "in") | None => {
            String::new()
        }
        Some(name) => name.to_owned(),
    }
}

fn query_of(reading: &Reading) -> String {
    reading.subject.join(" ")
}

/// Code's plan for `question` (read as `reading`, with its chips): `None`
/// for a question about no records (D-148's general path).
#[must_use]
pub fn plan(question: &str, reading: &Reading, chips: &[Issued]) -> Option<Plan> {
    let kinds = super::agent::asked::kinds_of(question);
    let how_to = super::tools::guide::asks_how(question);
    let routes = super::agent::asked::routes(question);
    if chips.is_empty()
        && kinds.is_empty()
        && !how_to
        && !about_records(reading)
        && !reading.environment
        && reading.usage.is_none()
        && routes.iter().all(Option::is_none)
    {
        return None;
    }
    // J22's follow-up: a question with an area of its own ("how much of my
    // cap is left", "what's on the Floor", "how many unread notifications")
    // is answered from that area's figures, not a count or a search of the
    // kinds it names.
    let by_area =
        super::status::area_of(question).is_some() || super::agent::asked::about_models(question);
    // 0.5.5: a question code answers itself from the records (where a
    // session is, which started first, what changed last, a pool's tasks)
    // reads nothing more and is never counted (the round counted "which
    // project is api in?" as "how many projects").
    if chips.is_empty()
        && reading.lang == super::dto::BotLang::En
        && super::direct::shaped(question)
    {
        return Some(Plan::default());
    }
    let mut calls: Vec<Call> = Vec::new();
    let mut push = |tool: &'static str, args: Value| calls.push(Call { tool, args });
    for call in chip_reads(chips) {
        push(call.tool, call.args);
    }
    if how_to {
        push("guide", json!({ "query": question }));
        calls.truncate(STEPS_MAX);
        return Some(Plan {
            calls,
            as_count: false,
            how_to,
            from_reads: true,
        });
    }
    for call in read_reads(question, chips) {
        push(call.tool, call.args);
    }
    if reading.usage.is_some() {
        push("account_usage", json!({}));
    }
    if reading.environment {
        push("clock_env", json!({}));
        push("machine_status", json!({}));
    }
    let mut as_count = false;
    for kind in kinds.iter().filter(|_| !by_area) {
        let key = crate::features::ai::kinds::spec(*kind).key;
        // A usage question about Accounts is `account_usage`'s.
        if *kind == Kind::Account && reading.usage.is_some() {
            continue;
        }
        // "How much memory does this Mac have?" is about this computer:
        // its facts answer it, not a count of paired Macs (the gate's run
        // on the planned path, 2026-12-03).
        if matches!(kind, Kind::Mac | Kind::Process) && reading.environment && !reading.count {
            continue;
        }
        if reading.count || COUNTED.contains(kind) {
            push("count", json!({ "of": key }));
            as_count |= !reading.count;
        } else if *kind == Kind::Session && reads_each(question) {
            // Each session's own words, read one by one (the sub-agent
            // reads of ADR-0040 §5, planned): the two most recent found.
            // "Summarize" names no session: the search is for the rest.
            let query: Vec<&str> = reading
                .subject
                .iter()
                .map(String::as_str)
                .filter(|w| !EACH_WORDS.contains(w))
                .collect();
            push(
                "search_records",
                json!({ "query": query.join(" "), "kinds": ["session"], "limit": 8 }),
            );
            for at in 1..=TURN_READS_EACH {
                push(
                    "session_turns",
                    json!({ "ref": format!("r{at}"), "last": 6 }),
                );
            }
        } else if let Some(arg) = kind_arg(*kind) {
            push(
                "search_records",
                json!({ "query": query_of(reading), "kinds": [arg], "limit": 8 }),
            );
        }
    }
    if calls.is_empty() && about_records(reading) {
        calls.push(Call {
            tool: "search_records",
            args: json!({ "query": query_of(reading), "limit": 8 }),
        });
    }
    calls.truncate(STEPS_MAX);
    let from_reads = super::agent::asked::about_settings(question)
        || super::agent::asked::about_messages(question)
        || super::agent::asked::about_reports(question)
        || by_area;
    Some(Plan {
        calls,
        as_count: as_count && !from_reads,
        how_to,
        from_reads,
    })
}

/// What the planned steps gathered for the writer.
#[derive(Debug, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "four independent facts of one plan's reads, each read on its own by the turn"
)]
pub struct Gathered {
    /// The steps, as kept and told.
    pub steps: Vec<StepRecord>,
    /// The run's handles (the chips and every row a step returned).
    pub refs: RefTable,
    /// What the reads said beyond rows, as data lines for the writer.
    pub extra: Vec<String>,
    /// A list question answered by its count.
    pub as_count: bool,
    /// A how-to question.
    pub how_to: bool,
    /// Answered from what the reads said (see [`Plan::from_reads`]).
    pub from_reads: bool,
    /// A Draft step's card (code drafted a report preference from the
    /// user's words): the turn's row 3, saved only by the user.
    pub draft: Option<ConfirmDraft>,
    /// The kind its count step counted (`apps`), when one did.
    pub count_of: Option<String>,
    /// Item 1 of the coordinator's 2026-12-03 round: more was found than a
    /// turn reads (each of the sessions a summary names, past the two a
    /// turn reads), so the turn offers to keep working in the background
    /// ([`job_plan`] reads each one there).
    pub offer_job: bool,
}

impl Gathered {
    /// The distinct records the steps returned.
    #[must_use]
    pub fn records(&self) -> u32 {
        u32::try_from(self.refs.rows().count()).unwrap_or(u32::MAX)
    }

    /// The steps that read (the "N steps" a turn shows).
    #[must_use]
    pub fn reads(&self) -> u32 {
        u32::try_from(self.steps.len()).unwrap_or(u32::MAX)
    }
}

/// What every planned step reads with besides the run's handles.
pub struct Base<'a> {
    /// The read-only services.
    pub reads: &'a dyn crate::features::ai::tools::reads::Reads,
    /// The engine runs on this computer.
    pub on_device: bool,
    /// Last messages is on.
    pub last_messages: bool,
    /// The run's stop.
    pub stop: &'a crate::features::ai::engine::Stop,
    /// Now, epoch ms.
    pub now_ms: i64,
    /// The question's language.
    pub lang: super::dto::BotLang,
    /// The user's own words.
    pub user_words: &'a [String],
}

/// Runs `plan`'s steps through the registry, each step recorded and told
/// to the window under `live`'s ask id; a step that fails is recorded with
/// its outcome and the rest still run.
pub fn run(
    plan: &Plan,
    base: &Base<'_>,
    refs: &mut RefTable,
    (live, after): (Option<&(String, String)>, usize),
) -> (Vec<StepRecord>, Vec<String>, Vec<ConfirmDraft>) {
    let registry = crate::features::ai::tools::registry::shared();
    let mut steps = Vec::new();
    let mut extra = Vec::new();
    let mut drafts = Vec::new();
    for (seq, call) in plan.calls.iter().enumerate() {
        let seq = seq + after;
        let started = Instant::now();
        let Some(tool) = registry.get(call.tool) else {
            continue;
        };
        // A pool looked for by the question's words and not found ("my
        // pool"): the pools themselves, the first one read.
        let args = if call.tool == "search_records"
            && call.args["kinds"] == json!(["pool"])
            && base.reads.world().is_ok_and(|w| {
                !w.pools.iter().any(|p| {
                    let name = p.title.to_lowercase();
                    call.args["query"]
                        .as_str()
                        .is_some_and(|q| !q.is_empty() && name.contains(&q.to_lowercase()))
                })
            }) {
            json!({ "query": "", "kinds": ["pool"], "limit": 1 })
        } else {
            call.args.clone()
        };
        let result = tool.call(
            &args,
            &ToolCx {
                reads: base.reads,
                refs,
                on_device: base.on_device,
                last_messages: base.last_messages,
                stop: base.stop,
                now_ms: base.now_ms,
                lang: base.lang,
                user_words: base.user_words,
            },
        );
        let ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        let mut step = StepRecord {
            seq: u32::try_from(seq + 1).unwrap_or(u32::MAX),
            kind: Some(StepKind::Tool),
            tool: Some(call.tool.to_owned()),
            args: serde_json::to_string(&args).ok(),
            ms,
            ..StepRecord::default()
        };
        match result {
            Ok(out) => {
                if out.draft.is_some() {
                    drafts.extend(out.draft.clone());
                }
                let handles: Vec<String> = out.rows.iter().map(|row| refs.issue(row)).collect();
                "ok".clone_into(&mut step.outcome);
                step.count = Some(out.total);
                step.refs = handles;
                step.untrusted = out.untrusted;
                step.line = out.line.clone();
                let said: Vec<String> = out
                    .facts
                    .iter()
                    .cloned()
                    .chain(out.quoted.iter().map(|q| {
                        format!(
                            "\u{201c}{}\u{201d}",
                            plain(&q.text).chars().take(EXTRA_WORDS).collect::<String>()
                        )
                    }))
                    .collect();
                // What the step said, kept with it: a background job's
                // writer reads it back after its slices (`job_plan`).
                step.summary = (!said.is_empty()).then(|| said.join("\n"));
                extra.extend(said);
            }
            Err(error) => {
                error.code().clone_into(&mut step.outcome);
                step.line = StepLine {
                    key: "read_record",
                    args: Vec::new(),
                };
            }
        }
        if let Some((ask, topic)) = live {
            super::background::tell(&super::background::BotRunChanged {
                run_id: ask.clone(),
                conversation_id: topic.clone(),
                state: "running".to_owned(),
                step: Some(super::background::step_line(&step)),
            });
        }
        steps.push(step);
    }
    (steps, extra, drafts)
}

/// Plans and runs `question`'s reads (see the module); `None` for a
/// question about no records.
#[must_use]
pub fn gather(
    state: &Arc<AppState>,
    (question, reading): (&str, &Reading),
    chips: Vec<Issued>,
    on_device: bool,
    live: Option<&(String, String)>,
    stop: &crate::features::ai::engine::Stop,
    picker: Option<&dyn super::model::BotModel>,
) -> Option<Gathered> {
    let plan = plan(question, reading, &chips)?;
    let now = state.notifier.clock().now;
    let reads = super::tools::app_reads::AppReads::new(state, now);
    let mut refs = RefTable::with_chips(chips);
    let words = vec![question.to_owned()];
    let base = Base {
        reads: &reads,
        on_device,
        last_messages: crate::features::conversations::last_messages::enabled(state),
        stop,
        now_ms: now,
        lang: reading.lang,
        user_words: &words,
    };
    let (mut steps, mut extra, drafts) = run(&plan, &base, &mut refs, (live, 0));
    // The amendment's point 2: in a follow-up the model may add at most two
    // reads from a set code narrowed to the records in play; a pick outside
    // it is ignored.
    if let Some(model) = picker {
        let asked_for = picks(model, question, &refs, stop);
        if !asked_for.is_empty() {
            let more = Plan {
                calls: asked_for,
                ..Plan::default()
            };
            let (picked_steps, picked_extra, _) = run(&more, &base, &mut refs, (live, steps.len()));
            steps.extend(picked_steps);
            extra.extend(picked_extra);
        }
    }
    let count_of = plan
        .calls
        .iter()
        .find(|c| c.tool == "count")
        .and_then(|c| c.args["of"].as_str().map(str::to_owned));
    let offer_job = reads_each(question)
        && refs
            .rows()
            .filter(|r| r.kind == super::dto::BotRowKind::Session)
            .count()
            > TURN_READS_EACH;
    Some(Gathered {
        offer_job,
        draft: drafts.into_iter().next(),
        count_of,
        steps,
        refs,
        extra,
        as_count: plan.as_count,
        how_to: plan.how_to,
        from_reads: plan.from_reads,
    })
}

/// The sessions a turn reads one by one for a summary; a background job
/// reads each one found, up to [`JOB_READS_EACH`].
pub const TURN_READS_EACH: usize = 2;
/// The sessions a background job reads one by one.
pub const JOB_READS_EACH: usize = 8;

/// A background job's plan (item 1 of the coordinator's 2026-12-03
/// round): the turn's own plan, then, for a summary or a comparison, each
/// session found read one by one ([`JOB_READS_EACH`], not the turn's two),
/// over the handles `refs` has issued so far. It is planned again at each
/// slice, so the reads a search issued are read in the slices after it.
#[must_use]
pub fn job_plan(
    question: &str,
    reading: &Reading,
    chips: &[Issued],
    refs: &RefTable,
) -> Option<Plan> {
    let mut plan = plan(question, reading, chips)?;
    if reads_each(question) {
        plan.calls.retain(|c| {
            c.tool != "session_turns" || !c.args["ref"].as_str().is_some_and(|r| r.starts_with('r'))
        });
        let each = refs
            .rows()
            .enumerate()
            .filter(|(_, r)| r.kind == super::dto::BotRowKind::Session)
            .take(JOB_READS_EACH)
            .map(|(at, _)| Call {
                tool: "session_turns",
                args: json!({ "ref": format!("r{}", at + 1), "last": 6 }),
            })
            .collect::<Vec<_>>();
        plan.calls.extend(each);
    }
    Some(plan)
}

/// The most tools the model may add to code's plan (the amendment).
pub const PICKS_MAX: usize = 2;

/// The code-narrowed set the model may pick from: a record's own read for
/// the records in play (a session's turns, a post, a pool's messages and
/// tasks), and any record by its handle.
#[must_use]
pub fn pick_set(refs: &RefTable) -> Vec<&'static str> {
    let has = |kind: RefKind| {
        refs.chips().iter().any(|c| c.kind == kind)
            || refs.rows().any(|r| RefKind::of_row(r.kind) == kind)
    };
    let mut set = vec!["get_record"];
    if has(RefKind::Session) {
        set.push("session_turns");
    }
    if has(RefKind::FeedItem) {
        set.push("feed_item");
    }
    if has(RefKind::Pool) {
        set.extend(["pool_messages", "tasks"]);
    }
    set
}

/// The model's picks for a follow-up: one generation offered only
/// [`pick_set`], at most [`PICKS_MAX`] calls kept, each by a tool in the
/// set (anything else is ignored and code's plan stands).
pub fn picks(
    model: &dyn super::model::BotModel,
    question: &str,
    refs: &RefTable,
    stop: &crate::features::ai::engine::Stop,
) -> Vec<Call> {
    use super::agent::protocol::{Offered, parse, step_shape, tool_offer};
    let registry = crate::features::ai::tools::registry::shared();
    let set = pick_set(refs);
    let offered: Vec<Offered> = set
        .iter()
        .filter_map(|name| registry.get(name))
        .map(|tool| {
            let spec = tool.spec();
            Offered {
                name: spec.name,
                summary: spec.summary,
                args: (spec.args)(),
            }
        })
        .collect();
    let handles: Vec<String> = refs
        .chips()
        .iter()
        .enumerate()
        .map(|(i, c)| format!("@{}: {} \u{201c}{}\u{201d}", i + 1, c.kind.word(), c.name))
        .chain(refs.rows().enumerate().map(|(i, r)| {
            format!(
                "r{}: {} \u{201c}{}\u{201d}",
                i + 1,
                RefKind::of_row(r.kind).word(),
                r.title
            )
        }))
        .take(12)
        .collect();
    if handles.is_empty() {
        return Vec::new();
    }
    let request = crate::features::ai::engine::Request {
        instructions: "AI Juggler has already read records for the user's follow-up question. You may ask for at most two more reads of the records listed, by their handles, if they would help answer it; ask for none if what was read is enough.".to_owned(),
        prompt: format!(
            "Records in play:\n{}\n\nFollow-up question: \u{201c}{question}\u{201d}\n\nYour reads:",
            handles.join("\n")
        ),
        shape: Some(step_shape(&offered)),
        max_tokens: 120,
        decoding: crate::features::ai::engine::Decoding::Tested,
        tools: Some(tool_offer(&offered, model.tool_protocol())),
    };
    let Ok(generated) = model.generate(&request, stop) else {
        return Vec::new();
    };
    parse(&generated.draft, &offered)
        .unwrap_or_default()
        .into_iter()
        .filter(|call| set.contains(&call.name.as_str()))
        .filter_map(|call| {
            let tool = set.iter().copied().find(|n| *n == call.name)?;
            Some(Call {
                tool,
                args: call.arguments,
            })
        })
        .take(PICKS_MAX)
        .collect()
}

#[cfg(test)]
#[path = "planned_tests.rs"]
mod tests;

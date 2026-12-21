//! 0.5.6 (`docs/design/bot-north-star.md` §4, the coordinator's ruling):
//! **one fixed, small tool set on every step**, whatever the question
//! says. Code never chooses which tools exist by the question's words
//! (the old `asked::routes`); the model chooses, and the arguments name
//! what to read. Each tool here is a thin front over the reads that were
//! already built and checked (`records`, `count`, `session_turns`, …), so
//! the checks, refs and rows stay theirs.
//!
//! | Tool | What it reads |
//! |---|---|
//! | `records` | counts, finds and opens the user's records; usage, settings, status, history, a pool's messages |
//! | `world` | what Bot knows and was told (memories, facts, rules), by relevance |
//! | `draft` | a watch, a reminder, a report setting or (AJ-E3871) a setup step for the user's confirm (their own words only) |
//! | `remember`, `forget` | keep in mind, or forget, what the user asks to (their words; a memory's handle) |
//!
//! `about_bot` and `guide` are their own tools ([`super::about`],
//! [`super::guide`]).

use serde::Deserialize;
use serde_json::{Value, json};

use crate::features::ai::tools::{
    AgentTool, Cost, RefKind, ToolCx, ToolError, ToolOutput, ToolSpec, given, shape,
};

/// What `records` may do.
pub const ACTIONS: [&str; 13] = [
    "count",
    "find",
    "open",
    "out_of_usage",
    "near_limit",
    "resets",
    "most_room",
    "usage",
    "settings",
    "status",
    "history",
    "messages",
    "spend",
];

/// The kinds `records` reads (the kind registry's words, `count`'s).
pub const KINDS: [&str; 18] = [
    "records",
    "sessions",
    "tasks",
    "accounts",
    "apps",
    "projects",
    "pools",
    "watches",
    "reminders",
    "moves",
    "processes",
    "macs",
    "subagents",
    "ports",
    "signins",
    "notifications",
    "caps",
    "prs",
];

/// The states `records` narrows by.
pub const STATES: [&str; 12] = [
    "any",
    "needs_you",
    "open",
    "waiting_on_you",
    "asks_you",
    "working",
    "stuck",
    "blocked",
    "failed",
    "finished",
    "in_review",
    "idle",
];

/// `records`' arguments.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct RecordsArgs {
    /// One of [`ACTIONS`].
    pub action: String,
    /// One of [`KINDS`].
    pub kind: String,
    /// One of [`STATES`].
    pub state: String,
    /// Words to match, or an area (settings, status, history).
    pub words: String,
    /// A record's handle (r1, @1), or blank.
    #[serde(rename = "ref")]
    pub handle: String,
    /// 0.5.11 (no keyword routing): a find's time window, one of
    /// [`super::SINCE_WORDS`] ("this week" chosen by the model, never read
    /// from the words).
    pub since: String,
    /// 0.5.11: a find's `all` records, or only those their screens list
    /// (`listed`, as a count counts them).
    pub listed: String,
}

impl Default for RecordsArgs {
    fn default() -> Self {
        Self {
            action: "find".to_owned(),
            kind: "records".to_owned(),
            state: "any".to_owned(),
            words: String::new(),
            handle: String::new(),
            since: "any".to_owned(),
            listed: "all".to_owned(),
        }
    }
}

const RECORDS: ToolSpec = ToolSpec::read(
    "records",
    "The user's records: count or find a kind, open one by handle (last turns, a post, pool messages), usage (an Account's handle: that one), spend, settings, status, history.",
    || {
        shape::object(
            "Records",
            &[
                ("action", "What to do.", shape::one_of("Action", &ACTIONS)),
                ("kind", "Which kind.", shape::one_of("Kind", &KINDS)),
                (
                    "state",
                    "Which state, or any; needs_you: what needs the user; open: not over.",
                    shape::one_of("State", &STATES),
                ),
                (
                    "words",
                    "A find's name words (states and times go in state and since); the area of settings, status or history; spend's period (today, yesterday, this_week, this_month, last_month, all); else blank.",
                    shape::text(),
                ),
                (
                    "ref",
                    "A record's handle (r1, @1) or exact name to open, or an Account's for usage; else blank.",
                    shape::text(),
                ),
                ("since", "A find's time, or any.", super::since_shape()),
                (
                    "listed",
                    "A find's all, or listed: only what their screens list.",
                    super::listed_shape(),
                ),
            ],
        )
    },
    Cost::Cheap,
    400,
);

/// `records`.
pub struct Records;

/// The search's kind for `kind` (none: a kind only counted and named).
fn row_kind(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "sessions" => "session",
        "tasks" => "task",
        "accounts" => "account",
        "pools" => "pool",
        "projects" => "project",
        "apps" => "app",
        _ => return None,
    })
}

/// The handle kind of a search's kind, by its own word (none: any record).
fn ref_kind(kind: &str) -> Option<RefKind> {
    [
        RefKind::Session,
        RefKind::Task,
        RefKind::Account,
        RefKind::Pool,
        RefKind::Project,
        RefKind::App,
    ]
    .into_iter()
    .find(|k| k.word() == kind)
}

/// The search's states for `records`' `state` word: `needs_you` and
/// `open` as themselves, any other as the count's own grouping
/// ([`Said`](crate::features::bot::count::Said): "blocked" is waiting on
/// someone, "finished" finished or done), so a find and a count of one
/// state agree; empty: any.
fn row_states(state: &str) -> Vec<&'static str> {
    use crate::features::bot::count::Said;
    use crate::features::bot::dto::BotState;
    match state {
        "needs_you" => vec!["needs_you"],
        "open" => vec!["open"],
        other => serde_json::from_value::<Said>(json!(other))
            .map(|said| said.states().0.into_iter().map(BotState::code).collect())
            .unwrap_or_default(),
    }
}

/// 0.5.7 (control run, must 19: "`bad_args`: `area` one of the areas
/// offered" named an argument `records` doesn't have and no area): the
/// areas a settings or status read takes, said where its area goes.
const SETTINGS_AREAS: &str = "names the area: all, notifications, privacy or ai";
/// See [`SETTINGS_AREAS`].
const STATUS_AREAS: &str =
    "names the area: cost, floor, cleanup, shipped, alerts, notification_centre or backups";

/// A settings or status read's wrong area. 0.5.10 (run 10, 127: "Is Last
/// messages on?" read status with `words: "Write the release notes"`, got
/// `bad_args`, and the reply said "I cannot read the area named “cost,
/// floor, cleanup, …”"): a result, never an error: what was named is no
/// area, the areas there are, and every setting, read.
fn in_words(
    read: Result<ToolOutput, ToolError>,
    given: &str,
    areas: &'static str,
    cx: &ToolCx<'_>,
) -> Result<ToolOutput, ToolError> {
    match read {
        Err(ToolError::BadArgs { field, .. }) if field == "area" => {
            let mut out = super::settings::SettingsRead.call(&json!({ "area": "all" }), cx)?;
            out.facts.insert(
                0,
                format!(
                    "\u{201c}{}\u{201d} is no area this reads (the areas: {}); every setting, read instead:",
                    given.trim(),
                    areas.trim_start_matches("names the area: ")
                ),
            );
            Ok(out)
        }
        other => other,
    }
}

/// What `open` does for the user, said with what it read (0.5.11).
pub const OPENED: &str = "Opened: its row is under your answer, and one click on that row opens its page, so say it's there";

fn bad(field: &str, why: &'static str) -> ToolError {
    ToolError::BadArgs {
        field: field.to_owned(),
        why,
    }
}

impl Records {
    fn open(args: &RecordsArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        // 0.5.11 (the gate, must 53: "open my personal max" passed `ref:
        // "session"` and the name in `words`, was told only "open needs a
        // record's handle", and said it couldn't open it): the model's own
        // `words` name the record when `ref` is blank, and the error says
        // what to pass.
        let handle = Some(args.handle.trim())
            .filter(|h| !h.is_empty())
            .unwrap_or_else(|| args.words.trim());
        if handle.is_empty() {
            return Err(bad(
                "ref",
                "open needs ref: the record's handle from what you were given (r1) or its exact name",
            ));
        }
        // A name several records share reads each of them (`GetRecord`).
        let kind = match cx.resolve(handle) {
            Ok(issued) => issued.kind,
            Err(ToolError::Candidates { .. }) => {
                return super::records::GetRecord.call(&json!({ "ref": handle }), cx);
            }
            Err(other) => return Err(other),
        };
        let mut out = match kind {
            RefKind::Session => super::more::SessionTurns.call(&json!({ "ref": handle }), cx),
            RefKind::FeedItem => super::feed::FeedItem.call(&json!({ "ref": handle }), cx),
            RefKind::Pool => {
                super::pool_messages::PoolMessages.call(&json!({ "pool": handle }), cx)
            }
            _ => super::records::GetRecord.call(&json!({ "ref": handle }), cx),
        }?;
        // What opening it does for the user, as data: the record read is
        // shown as a row under the answer, and that row opens its page.
        if !out.rows.is_empty() {
            out.facts.push(OPENED.to_owned());
        }
        Ok(out)
    }

    fn find(args: &RecordsArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        let Some(kind) = row_kind(&args.kind).or_else(|| (args.kind == "records").then_some(""))
        else {
            // A kind only counted and named (watches, processes, …): its
            // count names them.
            return Self::count(args, cx);
        };
        // 0.5.7 (control run, must 39: "find Alder · Claude, needs_you"
        // matched nothing in that state and handed back every record in
        // it, Birch): a record named in `ref` is the one found, as it is
        // now, whatever state was asked.
        let handle = args.handle.trim();
        if !handle.is_empty() {
            // 0.5.10 (run 8, 14 and 55: "Find the app called web." came
            // back with the session and the pool named web): a name asked
            // of one kind finds only that kind; none of it says so.
            if let Some(asked) = ref_kind(kind)
                && cx.refs.get(handle).is_none()
                && let Some(answered) = Self::of_kind(asked, handle, cx)
            {
                return Ok(answered);
            }
            let mut one = super::records::GetRecord.call(&json!({ "ref": handle }), cx)?;
            // A name several records share: those of the kind asked (a
            // pool's or a project's read gives what it holds, kept whole).
            if let Some(asked) = ref_kind(kind)
                .filter(|k| matches!(k, RefKind::Session | RefKind::Task | RefKind::Account))
                && one.rows.iter().any(|r| r.kind == asked.row_kind())
            {
                one.rows.retain(|r| r.kind == asked.row_kind());
                one.total = u32::try_from(one.rows.len()).unwrap_or(u32::MAX);
            }
            if !args.state.trim().is_empty() && args.state != "any" {
                one.facts.insert(
                    0,
                    "the record named, as it is now (one named record comes back whatever its state)".to_owned(),
                );
            }
            return Ok(one);
        }
        let mut search = json!({
            "query": args.words.trim(),
            "limit": 8,
            "since": given(&args.since).unwrap_or("any"),
            "listed": given(&args.listed).unwrap_or("all"),
        });
        if !kind.is_empty() {
            search["kinds"] = json!([kind]);
        }
        let states = row_states(&args.state);
        if !states.is_empty() {
            search["states"] = json!(states);
        }
        let mut out = super::records::SearchRecords.call(&search, cx)?;
        // 0.5.7 (must 43 on Bot: needs_you with the words "stuff" came back
        // empty): with a state given, words that match nothing never hide
        // the records in that state. They come back, and the words are said
        // to have matched nothing.
        let words = args.words.trim();
        if out.rows.is_empty() && !states.is_empty() && !words.is_empty() {
            search["query"] = json!("");
            let all = super::records::SearchRecords.call(&search, cx)?;
            if !all.rows.is_empty() {
                out = all;
                out.facts.insert(0, format!("words: nothing matched “{words}”; every record in that state follows instead"));
            }
        }
        // An asking session found comes with what it asks.
        for row in &mut out.rows {
            if row.quote.is_none() {
                row.quote = super::count::waiting_on(cx.reads, row, cx.last_messages);
            }
        }
        Ok(out)
    }

    /// A find by name of the `asked` kind, answered in code when the name
    /// is no record of it ("no app is called “web”") or, for Apps (which
    /// only their listing names), when it is; `None`: read it as before.
    fn of_kind(asked: RefKind, name: &str, cx: &ToolCx<'_>) -> Option<ToolOutput> {
        let words = crate::features::bot::agent::given::lowered_words;
        let none = || {
            let mut out = ToolOutput::default();
            out.facts.push(format!(
                "no {} is called \u{201c}{name}\u{201d}",
                asked.word()
            ));
            out
        };
        if asked == RefKind::App {
            let listed = cx
                .reads
                .listed(crate::features::bot::count::Of::Apps)
                .ok()?;
            let said = words(name);
            let rows: Vec<_> = listed
                .rows
                .iter()
                .filter(|row| {
                    row.title.eq_ignore_ascii_case(name) || words(&row.title).contains(&said)
                })
                .cloned()
                .collect();
            if rows.is_empty() {
                return Some(none());
            }
            let total = u32::try_from(rows.len()).unwrap_or(u32::MAX);
            return Some(ToolOutput {
                rows,
                total,
                ..ToolOutput::default()
            });
        }
        let of_kind = match cx.resolve(name) {
            Ok(issued) => issued.kind == asked,
            Err(ToolError::Candidates { of, .. }) => of.iter().any(|i| i.kind == asked),
            // A name nothing has stays the read's own error.
            Err(_) => return None,
        };
        (!of_kind).then(none)
    }

    fn count(args: &RecordsArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        if args.state == "needs_you" && (args.kind == "records" || row_kind(&args.kind).is_some()) {
            // What needs the user is a search across states; its total is
            // the count.
            return Self::find(args, cx);
        }
        let state = if args.state.is_empty() {
            "any"
        } else {
            args.state.as_str()
        };
        super::count::CountTool.call(&json!({ "of": args.kind, "state": state }), cx)
    }

    /// A status read. 0.5.11 (the gate, must 13 and 19 on Apple's model:
    /// "is it stuck?" called status with `ref: "blog-rss"`, was handed
    /// every setting, and said nothing of the session): a status of a
    /// record the call's `ref` names, no area named, is that record read.
    fn status(args: &RecordsArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        let read = super::status::StatusRead.call(&json!({ "area": args.words.trim() }), cx);
        let handle = args.handle.trim();
        if matches!(&read, Err(ToolError::BadArgs { field, .. }) if field == "area")
            && !handle.is_empty()
            && cx.resolve(handle).is_ok()
        {
            let mut out = super::records::GetRecord.call(&json!({ "ref": handle }), cx)?;
            out.facts.insert(0, format!("\u{201c}{}\u{201d} is no area of AI Juggler's status; the record it names, read instead:", args.words.trim()));
            return Ok(out);
        }
        in_words(read, &args.words, STATUS_AREAS, cx)
    }

    fn usage(ask: &str, args: &RecordsArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        super::facts::AccountUsage.call(&usage_of(ask, &args.handle), cx)
    }
}

fn usage_of(ask: &str, handle: &str) -> Value {
    json!({ "account": handle.trim(), "ask": ask })
}

/// `account_usage`'s arguments for a `records` call that reads usage
/// (none for any other call): the loop keeps that read's verdict, so an
/// answer about Accounts is checked against it (D-160).
#[must_use]
pub fn usage_args(args: &Value) -> Option<Value> {
    let ask = match args.get("action")?.as_str()? {
        "out_of_usage" => "out",
        "near_limit" => "near",
        "resets" => "resets",
        "most_room" => "most_room",
        "usage" => "left",
        _ => return None,
    };
    Some(usage_of(
        ask,
        args.get("ref").and_then(Value::as_str).unwrap_or(""),
    ))
}

impl AgentTool for Records {
    fn spec(&self) -> &ToolSpec {
        &RECORDS
    }

    fn call(&self, args: &Value, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        let mut args: RecordsArgs = if args.is_null() {
            RecordsArgs::default()
        } else {
            serde_json::from_value(args.clone())
                .map_err(|e| crate::features::ai::tools::bad_args(&e))?
        };
        if !KINDS.contains(&args.kind.as_str()) {
            return Err(bad("kind", "one of the kinds"));
        }
        // 0.5.7 (the coordinator's control run: "checkout-tests" or a
        // tool's name passed as `ref` read the wrong record or searched a
        // made-up one): a handle no result gave is an error the model
        // retries, never a read of something else.
        let handle = args.handle.trim();
        if !handle.is_empty()
            && let Err(refused) = cx.resolve(handle)
        {
            // The final bank (must 4, 8: `ref: "pools"` refused twice, and
            // "the pools record" said to the user): a kind's own name that
            // names no record means every record of that kind.
            let lower = handle.to_lowercase();
            // Only the call's own kind: "pools" for pools reads every
            // pool; any other name stays an error the model retries.
            let kind = args.kind.as_str();
            let a_kind = lower == kind || kind.strip_suffix('s') == Some(lower.as_str());
            // A name several records share: find and open read each of
            // them (`GetRecord`).
            let shared = matches!(refused, ToolError::Candidates { .. })
                && matches!(args.action.as_str(), "find" | "open");
            if a_kind {
                args.handle.clear();
            } else if !shared {
                return Err(refused);
            }
        }
        match args.action.as_str() {
            "count" => Self::count(&args, cx),
            "find" => Self::find(&args, cx),
            "open" => Self::open(&args, cx),
            "out_of_usage" => Self::usage("out", &args, cx),
            "near_limit" => Self::usage("near", &args, cx),
            "resets" => Self::usage("resets", &args, cx),
            "most_room" => Self::usage("most_room", &args, cx),
            // 0.5.7: one Account's usage (its handle in `ref`), or each's.
            "usage" => Self::usage("left", &args, cx),
            "settings" => in_words(
                super::settings::SettingsRead.call(&json!({ "area": args.words.trim() }), cx),
                &args.words,
                SETTINGS_AREAS,
                cx,
            ),
            "status" => Self::status(&args, cx),
            "history" => super::feed::History.call(&json!({ "about": args.handle.trim() }), cx),
            // 0.5.7 (class E): what the user pays and spends; the period in
            // `words`, an Account's or a project's handle in `ref`.
            "spend" => super::spend::SpendRead.call(
                &json!({
                    "ref": args.handle.trim(),
                    "period": args.words.trim(),
                    "by": if args.kind == "projects" && args.handle.trim().is_empty() { "projects" } else { "accounts" },
                }),
                cx,
            ),
            "messages" => super::pool_messages::PoolMessages
                .call(&json!({ "pool": if args.handle.trim().is_empty() { args.words.trim() } else { args.handle.trim() } }), cx),
            _ => Err(bad("action", "one of the actions")),
        }
    }
}

/// `world`'s arguments.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct WorldArgs {
    /// What to recall.
    pub words: String,
    /// A record's handle it is about, or blank.
    #[serde(rename = "ref")]
    pub handle: String,
}

const WORLD: ToolSpec = ToolSpec::read(
    "world",
    "Memories, facts and rules on one subject, by the user's words. All your memory: about_bot.",
    || {
        shape::object(
            "World",
            &[
                (
                    "words",
                    "The subject, in the user's words (a project, a name).",
                    shape::text(),
                ),
                (
                    "ref",
                    "A record's handle from your context (r1, @1), or blank.",
                    shape::text(),
                ),
            ],
        )
    },
    Cost::Cheap,
    320,
);

/// `world`.
pub struct World;

impl AgentTool for World {
    fn spec(&self) -> &ToolSpec {
        &WORLD
    }

    fn call(&self, args: &Value, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        let args: WorldArgs = if args.is_null() {
            WorldArgs::default()
        } else {
            serde_json::from_value(args.clone())
                .map_err(|e| crate::features::ai::tools::bad_args(&e))?
        };
        // A handle no result gave (a tool's name, "pools") is an error the
        // model retries (0.5.7, the coordinator's control run), never a
        // search on a made-up handle.
        let mut about = args.handle.trim();
        if !about.is_empty() {
            match cx.resolve(about) {
                Ok(_) => {}
                // A name several records share (rosa 41: "Tidewater", a
                // project, its pool and an account): the words search
                // what each connects to.
                Err(ToolError::Candidates { .. }) => about = "",
                Err(other) => return Err(other),
            }
        }
        let mut out = super::more::WorldTool
            .call(&json!({ "query": args.words.trim(), "about": about }), cx)?;
        // Stated and observed memories by relevance, beside the graph's
        // nodes (north star §3: memories reach answers).
        if let Ok(memories) = super::more::MemoryRecall
            .call(&json!({ "query": args.words.trim(), "about": about }), cx)
        {
            out.rows.extend(memories.rows);
            out.total = out.total.saturating_add(memories.total);
            if out.verdict.is_none() {
                out.verdict = memories.verdict;
            }
        }
        Ok(out)
    }
}

/// `draft`'s argument names, as the model writes them: a reply that
/// sets them out as labels ("What: … Ref: … Slot: …") pasted the tool's
/// call, not an answer (`agent::answer`'s internals check, case 68).
pub const DRAFT_FIELDS: [&str; 5] = ["what", "ref", "words", "when", "slot"];

/// `draft`'s arguments.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct DraftArgs {
    /// `watch`, `reminder`, `report` or (AJ-E3871) `setup`.
    pub what: String,
    /// A report's setting to change (`reports::prefs::SLOTS`), or blank.
    pub slot: String,
    /// The record it's on (a watch's session), or blank.
    #[serde(rename = "ref")]
    pub handle: String,
    /// What to watch for or to be reminded of, in the user's words.
    pub words: String,
    /// When, in the user's words (a reminder).
    pub when: String,
    /// 0.5.11: a watch's condition code ([`super::more::watch_codes`]), or
    /// none.
    pub code: String,
    /// 0.5.11: a watch's minutes or percent its code takes, else 0.
    pub amount: u32,
}

const DRAFT: ToolSpec = ToolSpec::draft(
    "draft",
    "Offer a watch, a reminder, a change to Bot's reports or a setup step, in the user's words. They confirm it on a card.",
    || {
        let mut slots = vec!["none"];
        slots.extend(crate::features::reports::prefs::SLOTS);
        shape::object(
            "Draft",
            &[
                (
                    "what",
                    "watch, reminder, report or setup.",
                    shape::one_of("DraftWhat", &["watch", "reminder", "report", "setup"]),
                ),
                (
                    "ref",
                    "A watch's session or account; a report setting's project, App, Account or pool; else blank.",
                    shape::text(),
                ),
                (
                    "words",
                    "What to watch for or be reminded of, in the user's words; a report setting's value (short, normal or detailed; a number; 09:00-19:00; 09:00,17:00); setup: start, a step's id, skip <id>, skip or later; else blank.",
                    shape::text(),
                ),
                (
                    "when",
                    "When, in the user's words (a reminder); else blank.",
                    shape::text(),
                ),
                (
                    "slot",
                    "The report setting to change (a report), else none.",
                    shape::one_of("ReportSlot", &slots),
                ),
                (
                    "code",
                    "A watch's condition code, else none.",
                    shape::one_of("WatchCode", &super::more::watch_codes()),
                ),
                (
                    "amount",
                    "Minutes or a percent a watch's code takes, else 0.",
                    shape::integer(0, 480),
                ),
            ],
        )
    },
);

/// `draft`.
pub struct Draft;

impl AgentTool for Draft {
    fn spec(&self) -> &ToolSpec {
        &DRAFT
    }

    fn call(&self, args: &Value, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        let args: DraftArgs = if args.is_null() {
            DraftArgs::default()
        } else {
            serde_json::from_value(args.clone())
                .map_err(|e| crate::features::ai::tools::bad_args(&e))?
        };
        match args.what.as_str() {
            "watch" => super::more::DraftWatch.call(
                &json!({
                    "target": args.handle.trim(),
                    "condition": args.words.trim(),
                    "code": args.code.trim(),
                    "amount": args.amount,
                }),
                cx,
            ),
            "reminder" => super::more::DraftReminder.call(
                &json!({ "when_words": args.when.trim(), "about": args.handle.trim(), "what": args.words.trim() }),
                cx,
            ),
            "report" => super::report_draft::DraftReportPrefs.call(
                &json!({ "slot": args.slot.trim(), "subject": args.handle.trim(), "value": args.words.trim() }),
                cx,
            ),
            // AJ-E3871: a step of setting AI Juggler up with Bot.
            "setup" => super::setup_draft::draft(&args.words, cx),
            _ => Err(bad("what", "watch, reminder, report or setup")),
        }
    }
}

/// The fixed set's names, in the order a step offers them (the read
/// tools, then the Draft tools where drafts may be offered).
pub const FIXED: [&str; 7] = [
    "records",
    "world",
    "about_bot",
    "guide",
    "draft",
    "remember",
    "forget",
];

#[cfg(test)]
mod area_tests {
    /// Every area a settings or status read takes is in what a wrong one
    /// is told.
    #[test]
    fn a_wrong_area_is_told_every_area() {
        for area in crate::features::bot::tools::settings::AREAS {
            assert!(super::SETTINGS_AREAS.contains(area), "{area}");
        }
        for area in crate::features::bot::status::AREAS {
            assert!(super::STATUS_AREAS.contains(area), "{area}");
        }
    }

    /// 0.5.10 (run 10, 127: "Is Last messages on?" read status with a
    /// task's name as its area; `bad_args` quoted the areas, and the reply
    /// said "I cannot read the area named “cost, floor, …”"): a wrong area
    /// is a result naming it and the areas, with every setting read.
    #[test]
    #[allow(
        clippy::unwrap_used,
        clippy::indexing_slicing,
        reason = "a test: a failed step fails the test"
    )]
    fn a_wrong_area_is_a_result_not_an_error() {
        use crate::features::bot::tools::tests::{Fixture, cx, stop};
        let fixture = Fixture::new();
        let refs = crate::features::ai::tools::RefTable::default();
        let stop = stop();
        let registry = crate::features::ai::tools::registry::register_all().unwrap();
        let records = registry.get("records").unwrap();
        for action in ["status", "settings"] {
            let out = records
                .call(
                    &serde_json::json!({"action": action, "kind": "sessions", "words": "Write the release notes"}),
                    &cx(&fixture, &refs, &stop, true),
                )
                .unwrap();
            let head = &out.facts[0];
            assert!(
                head.contains("\u{201c}Write the release notes\u{201d} is no area")
                    && head.contains("every setting"),
                "{action}: {head}"
            );
        }
    }

    /// 0.5.11 (the gate, must 13: "is it stuck?" called status with
    /// `ref: "blog-rss"` and got every setting): a status of a record the
    /// `ref` names is that record read; with no record named it stays the
    /// settings read.
    #[test]
    #[allow(
        clippy::unwrap_used,
        clippy::indexing_slicing,
        reason = "a test: a failed step fails the test"
    )]
    fn a_status_of_a_named_record_reads_it() {
        use crate::features::bot::tools::tests::{Fixture, cx, stop};
        let fixture = Fixture::new();
        let mut refs = crate::features::ai::tools::RefTable::default();
        let handle = refs.issue(&fixture.world.sessions[0]);
        let stop = stop();
        let registry = crate::features::ai::tools::registry::register_all().unwrap();
        let records = registry.get("records").unwrap();
        let out = records
            .call(
                &serde_json::json!({"action": "status", "kind": "sessions", "ref": handle, "words": "blog-rss"}),
                &cx(&fixture, &refs, &stop, true),
            )
            .unwrap();
        assert!(
            out.facts[0].contains("the record it names, read instead"),
            "{:?}",
            out.facts
        );
        assert!(
            !out.facts.iter().any(|f| f.contains("every setting")),
            "{:?}",
            out.facts
        );
        assert!(
            out.rows
                .iter()
                .any(|r| r.id == fixture.world.sessions[0].id),
            "{:?}",
            out.rows
        );
    }
}

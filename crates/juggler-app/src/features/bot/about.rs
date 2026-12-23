//! 0.5.6: what Bot itself is, as facts read from the app
//! (the `about_bot` tool's reads, through `tools::app_reads`, and the
//! smart context's about-Bot retrieval): Bot's memory tiers and counts,
//! its reports (times, triggers, quiet hours, preferences, how one is
//! built, and 0.5.7: the last reports and the next), what Bot reads and
//! sends (privacy) and the model each Bot job runs on. Reads only.
//!
//! Bot v3 (principle 2: context is data, not answers): every line is one
//! short plain fact about Bot in the third person ("Bot keeps 0 things the
//! user told it, 3 it noticed and 8 patterns."), never a first-person
//! sentence for the model to recite, never a `key=value` field (the gate
//! on slices 2-4: Apple's model copied "learning is on, but `days_watched`
//! is 0" into answers), and never one saying Bot's memory is empty.

use std::sync::Arc;

use super::keyed::Keyed;
use crate::features::ai::world::pack::Sort;
use crate::state::AppState;

/// What the user has of each kind now, by the world model's kind word
/// (`account`, `session`, …): what Bot's map of their work is said
/// against ("8 of your 13 accounts"). Empty: no totals known.
pub type Totals = [(&'static str, usize)];

/// The lines for `topic`, read from the app at `now_ms`.
#[must_use]
pub fn lines(
    state: &Arc<AppState>,
    topic: &str,
    on_device: bool,
    now_ms: i64,
    totals: &Totals,
) -> Vec<String> {
    let all = topic == "all";
    let mut out = Vec::new();
    if all || topic == "memory" {
        out.extend(
            memory_lines(state, on_device, totals)
                .lines
                .into_iter()
                .map(|(_, line)| line.text),
        );
    }
    if all || topic == "reports" {
        // 0.5.7 (the control run, must 6: "is it working or what?" had
        // which reports went out 4th and 5th of 7, under the schedule):
        // what happened to them first, then how they are made.
        super::about_reports::history_lines(state, now_ms, &mut out);
        report_lines(state, now_ms, &mut out);
    }
    if all || topic == "privacy" {
        super::about_reports::privacy_lines(state, on_device, &mut out);
    }
    if all || topic == "model" {
        model_lines(state, &mut out);
    }
    out
}

/// "Bot's map holds 8 of 13 accounts and 5 sessions.": what the world model holds of the
/// user's records, each against what they have now. 0.5.7 (D-184): never
/// "linked to what we talked about": the map holds every record the
/// upkeep synced, talked about or not.
fn map_line(held: &[(String, u64)], totals: &Totals) -> Option<String> {
    const KINDS: [(&str, &str); 6] = [
        ("account", "accounts"),
        ("session", "sessions"),
        ("project", "projects"),
        ("task", "tasks"),
        ("pool", "pools"),
        ("app", "apps"),
    ];
    let parts: Vec<String> = KINDS
        .iter()
        .filter_map(|(kind, many)| {
            let nodes = held.iter().find(|(k, _)| k == kind).map(|(_, n)| *n)?;
            // Pools are said by whose they are, never as "your 7 pools"
            // (the bank, rosa 2: that counted the automatic ones as hers,
            // and the answer repeating it went back for who made them).
            if *kind == "pool" {
                return (nodes > 0).then(|| format!("{many} made by you and AI Juggler"));
            }
            let total = totals
                .iter()
                .find(|(k, _)| k == kind)
                .map(|(_, n)| u64::try_from(*n).unwrap_or(u64::MAX));
            match total {
                Some(0) => None,
                Some(total) if nodes < total => Some(format!("{nodes} of {total} {many}")),
                Some(total) => Some(format!("{total} {many}")),
                None => Some(format!("{nodes} {many}")),
            }
        })
        .collect();
    (!parts.is_empty()).then(|| {
        format!(
            "- Bot's map holds {}, and how they connect.",
            super::cost::joined(&parts)
        )
    })
}

/// Where a line of Bot's own facts came from, as the smart context labels
/// it (the bank, rosa 2 and 3: under one shared "About you, Bot" label,
/// told items were said back as noticed, "I noticed you follow …"): each
/// source has words of its own, so the model can't merge them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// What the user told Bot (notes and preferences).
    Told,
    /// What Bot noticed from what the user does.
    Noticed,
    /// The user's own acts, as Bot noticed them (said to "you": "You
    /// acted on …").
    Acts,
    /// A fact or rule Bot keeps (the memory screen's Facts and Rules).
    Kept,
    /// How Bot works and what it keeps besides.
    Bot,
    /// Bot's map of the user's work.
    Map,
    /// Bot's reports, privacy or model, said as Bot's own words (D-184,
    /// the bank3 ablation: under "How Bot works", in the third person,
    /// rosa 6 lost "mostly" and items 22 and 36 what Bot reads).
    Topic,
}

/// The label each source's lines carry, so told and noticed stay apart
/// (and the user's own acts read as theirs); the other topics to Bot as
/// "you".
pub const LABELS: [&str; 6] = [
    "You told Bot",
    "Bot noticed",
    "How Bot works",
    "About you, Bot",
    "Your own acts, as Bot noticed them",
    "A fact Bot keeps",
];

/// How a line of Bot's own `topic` starts ("About you, Bot (reports):").
/// Bot v3: no "in your own words": the lines are fields, nothing to
/// recite.
#[must_use]
pub fn topic_lead(topic: &str) -> String {
    format!("{} ({topic}):", LABELS[3])
}

impl Source {
    /// Its label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Told => LABELS[0],
            Self::Noticed => LABELS[1],
            Self::Bot | Self::Map => LABELS[2],
            Self::Topic => LABELS[3],
            Self::Acts => LABELS[4],
            Self::Kept => LABELS[5],
        }
    }
}

/// The most rows of one sort of the memory screen Bot's memory topic reads
/// (far more than it names; the rest are counted).
const ROWS_READ: u32 = 100;

/// The most memories of one sort (patterns, facts, rules, Bot's own ideas,
/// things noticed) the topic names, the most recently used first; the rest
/// are counted, with where they all are.
const NAMED_MAX: usize = 8;

/// What the memory topic read: its lines, each with its source, and the
/// world-model keys of every memory they say (named, or said as the told
/// item it repeats), so the smart context's walk doesn't say one again.
#[derive(Clone, Debug, Default)]
pub struct MemoryRead {
    /// The lines, in order, each with the nodes it names (0.5.11, item 7:
    /// a habit's, its Pattern's or learned record's key).
    pub lines: Vec<(Source, Keyed)>,
    /// The node keys the lines cover.
    pub covered: Vec<String>,
}

/// Each thing told, newest first, a line of its own, every one (the name
/// and language aside: the `<user>` block says them); a report choice with
/// what it is set to now ([`told_said`]); then how long it is kept or,
/// with nothing told, how to have Bot keep something.
fn told_lines(
    told: &[juggler_core::storage::memory::Record],
    prefs: &crate::features::reports::prefs::ReportPrefs,
    (now, anything): (i64, bool),
    out: &mut Vec<(Source, Keyed)>,
) {
    // 0.5.11 (item 7): each carries its memory's key.
    out.extend(told.iter().map(|record| {
        (
            Source::Told,
            Keyed::new(
                format!(
                    "- {} ({})",
                    told_said(record, prefs),
                    crate::features::ai::world::resolve::age_words(now, record.created_ms)
                ),
                vec![juggler_core::storage::memory::world::memory_key(
                    &record.subject_id,
                )],
            ),
        )
    }));
    if anything {
        out.push(tag(
            Source::Bot,
            "- What you tell Bot is kept until you change or forget it.".to_owned(),
        ));
    } else {
        // 0.5.9 (complaints audit, 42): how to have Bot keep something,
        // a line of its own.
        out.push(tag(
            Source::Bot,
            "- You haven't told Bot anything to keep yet.".to_owned(),
        ));
        out.push(tag(Source::Bot, TRY_SAYING.to_owned()));
    }
}

/// 0.5.7 (the maintainer: "Whats in your memory?" got a generic line):
/// what Bot actually keeps, by where it came from. Bot v3 (the
/// maintainer's "I have no memory of what you've done", 2026-12-18): every
/// count said, the zeros of told and noticed too, and no line says the
/// memory is empty.
///
/// 0.5.11 (the control run on rows 1–3 and 42, five fixtures): **one
/// place, one reader, one voice.**
/// - The counts and the memories named come from the What Bot remembers
///   screen's own reader ([`super::memory_screen::summary`],
///   [`super::memory_screen::listed_for_bot`]): told, noticed, patterns,
///   facts, rules and Bot's own ideas, each counted as the screen counts
///   it. Every kind counted is named here, up to [`NAMED_MAX`] each, the
///   rest counted as more, with where they all are. Events aren't counted:
///   the screen lists none (each is its pattern's evidence).
/// - Every thing told is a line of its own, once (it used to be split: the
///   newest three on the `<user>` block, all again here). A fact that is a
///   told setting said again (the name, a report choice) is said once, as
///   told.
/// - Watches, as the screen and the guide say, aren't part of Bot's
///   memory: their count is said apart, with where they are.
/// - The user is "you", Bot is "Bot", in every line.
fn memory_lines(state: &Arc<AppState>, on_device: bool, totals: &Totals) -> MemoryRead {
    use super::memory::{LANG_KEY, NAME_KEY};
    use super::memory_screen::summary;
    use super::user_card::{TOLD_READ, told_records};
    let mut read = MemoryRead::default();
    let Ok(storage) = state.storage.lock() else {
        read.lines.push(tag(
            Source::Bot,
            "- Bot's memory couldn't be read just now.".to_owned(),
        ));
        return read;
    };
    let now = crate::commands::now_millis();
    // Every thing told read once, up to far more than anyone tells Bot;
    // the name and language are the `<user>` block's.
    let (own, told): (Vec<_>, Vec<_>) = told_records(&storage, TOLD_READ)
        .into_iter()
        .partition(|r| r.subject_key == NAME_KEY || r.subject_key == LANG_KEY);
    let learning = crate::features::learning::enabled(&storage);
    let counts = summary(&storage).ok();
    let kinds = screen_kinds(&storage, counts.as_ref(), now, &mut read.covered);
    let out = &mut read.lines;
    let noticed = if learning {
        counts
            .as_ref()
            .map_or(0, |c| usize::try_from(c.noticed).unwrap_or(0))
    } else {
        0
    };
    let kept = tag(
        Source::Bot,
        kept_line(
            (own.iter().map(|r| r.subject_key.as_str()), told.len()),
            noticed,
            &kinds
                .iter()
                .map(|(n, words, _)| (*n, *words))
                .collect::<Vec<_>>(),
        ),
    );
    let first_act = learning_since(&storage);
    let anything_told = !(own.is_empty() && told.is_empty());
    // 0.5.11 (the reviewer: a copying model reads the first line first):
    // with something told, the counts lead; with nothing told ("Bot keeps
    // 0 things you told it …"), they follow what Bot noticed, beside the
    // line that nothing was told. Order only, by whether anything was told.
    let mut kept = Some(kept);
    if anything_told {
        out.extend(kept.take());
    }
    let any_row = kinds.iter().any(|(n, _, _)| *n > 0);
    // 0.5.11 (the maintainer's "What do you know about me ?" answered "I
    // have no memory of what you've done"): "Bot keeps nothing about you"
    // only when the user has no records either; with Accounts, projects or
    // sessions, Bot knows those (the `<user>` block says them), and the
    // counts line says the memories are at 0.
    let holds_records = totals.iter().any(|(_, n)| *n > 0);
    if !anything_told && noticed == 0 && !any_row && !holds_records {
        out.push(tag(Source::Bot, nothing_kept_line(learning, first_act)));
    }
    let prefs = crate::features::reports::prefs::read(&storage).unwrap_or_default();
    // What was told comes first; with nothing told, that nothing was and
    // how to tell Bot something come after what Bot noticed (what Bot
    // knows first, what it doesn't after; by whether anything was told,
    // never by the question's words).
    if anything_told {
        told_lines(&told, &prefs, (now, anything_told), out);
    }
    // 0.5.7 (class F, must 1 and 3): how long learning has run.
    out.push(tag(
        Source::Noticed,
        if learning {
            learning_line(first_act, now)
        } else {
            "- Learning from what you do is off.".to_owned()
        },
    ));
    noticed_lines(&storage, (noticed, on_device, now), out);
    for (n, words, listed) in &kinds {
        for l in listed.iter().take(NAMED_MAX) {
            out.push(kept_said(&l.item, now));
        }
        more_line(*n, listed.len().min(NAMED_MAX), *words, out);
    }
    out.extend(kept.take());
    if !anything_told {
        told_lines(&told, &prefs, (now, anything_told), out);
    }
    let watches = counts.as_ref().map_or(0, |c| c.watches);
    closing_lines(&storage, (noticed > 0 || any_row, watches), totals, out);
    read
}

/// One kind of memory the screen lists, as Bot's memory topic says it:
/// how many (the screen's count), its words (one, many) and its rows.
type ScreenKind = (
    usize,
    (&'static str, &'static str),
    Vec<super::memory_screen::BotListed>,
);

/// The patterns, facts, rules and Bot's own ideas the What Bot remembers
/// screen lists, each counted as the screen counts it and read through
/// its reader, the most recently used first: what Bot noticed from what
/// the user does (a Pattern row there) is left to its own lines, and a
/// fact that is a told setting said again (the name, a report choice) is
/// left to the told item it repeats. Every row read, told and watches
/// too, goes into `covered`.
fn screen_kinds(
    storage: &juggler_core::storage::Storage,
    counts: Option<&super::memory_screen::BotMemorySummaryInfo>,
    now: i64,
    covered: &mut Vec<String>,
) -> [ScreenKind; 4] {
    use super::memory_screen::{listed_for_bot, listed_for_bot_keys};
    use crate::features::ai::world::{memories, pack};
    let count = |code: &str| {
        counts
            .and_then(|c| c.sorts.iter().find(|s| s.sort == code))
            .map_or(0, |s| usize::try_from(s.count).unwrap_or(0))
    };
    let rows = |code: &str| listed_for_bot(storage, code, ROWS_READ, now);
    // 0.5.11 (the reviewer): the strongest Patterns over every one, by
    // count then strength, as the card picks them, the user's own named
    // before the feed's, each read until full: never the list's latest
    // page re-sorted, nor the feed's many ahead of the user's habits.
    let (own, feed) = memories::strongest_own_and_feed(
        &storage.world(),
        now,
        ((NAMED_MAX, NAMED_MAX), 0),
        &mut |row, _| {
            listed_for_bot_keys(storage, std::slice::from_ref(&row.key), now)
                .into_iter()
                .find(|l| l.item.noticed_key.is_none())
        },
    );
    // The list's pattern sort shows what Bot learned (an observed record,
    // `noticed_key`) beside the Patterns: those are said as noticed, and
    // only counted out here.
    let seen: Vec<_> = rows(Sort::Pattern.code())
        .into_iter()
        .filter(|l| l.item.noticed_key.is_some())
        .collect();
    let (patterns, facts, rules, ideas) = (
        own.into_iter().chain(feed).collect::<Vec<_>>(),
        rows(Sort::State.code()),
        rows(Sort::Procedure.code()),
        rows(pack::REFLECTION),
    );
    for listed in [&seen, &patterns, &facts, &rules, &ideas]
        .into_iter()
        .chain([&rows(Sort::Note.code()), &rows(Sort::Commitment.code())])
    {
        covered.extend(listed.iter().map(|l| l.item.key.clone()));
    }
    // 0.5.11 (the reviewers on "What do you know about me ?": Team's 6
    // limit hits and Work's 4 were behind "16 more patterns" while
    // twice-seen ones were named): in the strongest's order; the screen
    // keeps its own.
    let (mirrors, facts): (Vec<_>, Vec<_>) = facts
        .into_iter()
        .partition(|l| l.predicate.as_deref().is_some_and(pack::about_you));
    [
        (
            count(Sort::Pattern.code()).saturating_sub(seen.len()),
            ("pattern", "patterns"),
            patterns,
        ),
        (
            count(Sort::State.code()).saturating_sub(mirrors.len()),
            ("fact", "facts"),
            facts,
        ),
        (count(Sort::Procedure.code()), ("rule", "rules"), rules),
        (
            count(pack::REFLECTION),
            ("idea of Bot's own", "ideas of Bot's own"),
            ideas,
        ),
    ]
}

/// What Bot learned from what the user does, each with why and how sure
/// Bot is: named for an engine on this computer only (ADR-0042 §7.5),
/// elsewhere counted, with where it is.
fn noticed_lines(
    storage: &juggler_core::storage::Storage,
    (noticed, on_device, now): (usize, bool, i64),
    out: &mut Vec<(Source, Keyed)>,
) {
    use juggler_core::storage::memory::Kind;
    if noticed == 0 {
        return;
    }
    if !on_device {
        out.push(tag(
            Source::Bot,
            format!(
                "- Bot's {noticed} {} noticed from what you do go only to an engine on this computer: they're on What Bot remembers.",
                if noticed == 1 { "thing" } else { "things" }
            ),
        ));
        return;
    }
    let records = storage
        .memory()
        .current_of_kind(Kind::Observed, None, u32::try_from(NAMED_MAX).unwrap_or(8))
        .unwrap_or_default();
    out.extend(records.iter().map(|r| {
        (
            Source::Noticed,
            Keyed::new(
                format!("- {}.", super::user_card::learned_line(r, now)),
                vec![juggler_core::storage::memory::world::memory_key(
                    &r.subject_id,
                )],
            ),
        )
    }));
    more_line(noticed, records.len(), ("thing", "things"), out);
}

/// The memory topic's closing lines: that what the user tells wins (when
/// anything was noticed or learned), where every item is seen, corrected
/// and forgotten, the watches apart (as the screen's foot and the guide
/// say: not part of Bot's memory), the map (privacy only) and the
/// conversation.
fn closing_lines(
    storage: &juggler_core::storage::Storage,
    (learned, watches): (bool, u32),
    totals: &Totals,
    out: &mut Vec<(Source, Keyed)>,
) {
    if learned {
        out.push(tag(
            Source::Bot,
            "- What you tell Bot always wins over what Bot noticed.".to_owned(),
        ));
    }
    // The final bank, must 1: the pointer follows what was told and
    // noticed. Where it is, as the app names it (Bot's ⋯ menu and the Bot
    // page's tab, "What Bot remembers"; each item's Correct and Forget).
    out.push(tag(Source::Bot, WHERE_LINE.to_owned()));
    if watches > 0 {
        out.push(tag(
            Source::Bot,
            format!(
                "- You have {watches} {}. Watches aren't part of Bot's memory: What Bot remembers links to them, and they're on the Watches page.",
                if watches == 1 { "watch" } else { "watches" }
            ),
        ));
    }
    let held = if storage.world().installed() {
        let entities: Vec<&str> = crate::features::ai::world::pack::entity_kinds().collect();
        storage
            .memory_screen()
            .record_nodes(&entities)
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    out.extend(map_line(&held, totals).map(|line| tag(Source::Map, line)));
    out.push(tag(
        Source::Bot,
        "- This conversation is kept while it lasts.".to_owned(),
    ));
}

/// A memory the screen lists, under its source's label: the user's own
/// acts as theirs, a pattern or Bot's own idea as noticed, a fact or rule
/// as kept, with who said it when it was the user, and when (a pattern:
/// when it last happened, as the screen dates its row).
fn kept_said(item: &super::memory_screen::BotMemoryItemInfo, now: i64) -> (Source, Keyed) {
    use super::user_card::own_act;
    use crate::features::ai::world::pack;
    let text = item.text.trim().trim_end_matches('.');
    let age = crate::features::ai::world::resolve::age_words(now, item.at_ms);
    if item.sort == pack::REFLECTION {
        return tag(
            Source::Noticed,
            format!("- {text} (Bot's own idea from what keeps happening, {age})."),
        );
    }
    if item.sort == Sort::Pattern.code() {
        let source = if own_act(text) {
            Source::Acts
        } else {
            Source::Noticed
        };
        // 0.5.11 (item 7): a habit's line carries its Pattern's key.
        return (
            source,
            Keyed::new(
                format!("- {text} (last time {age})."),
                vec![item.key.clone()],
            ),
        );
    }
    let who = if item.permanent {
        format!("you told Bot, {age}")
    } else {
        age
    };
    tag(Source::Kept, format!("- {text} ({who})."))
}

/// A memory topic's line naming no node (yet), under its source.
fn tag(source: Source, text: String) -> (Source, Keyed) {
    (source, Keyed::from(text))
}

/// "3 more patterns are on What Bot remembers.": what of a kind wasn't
/// named, counted, with where it all is; nothing when all was.
fn more_line(
    total: usize,
    named: usize,
    (one, many): (&str, &str),
    out: &mut Vec<(Source, Keyed)>,
) {
    let more = total.saturating_sub(named);
    if more > 0 {
        let (words, verb) = if more == 1 {
            (one, "is")
        } else {
            (many, "are")
        };
        out.push(tag(
            Source::Bot,
            format!("- {more} more {words} {verb} on What Bot remembers."),
        ));
    }
}

/// Where the user sees, corrects and forgets what Bot keeps, as the app
/// names it: "What Bot remembers", in Bot's More menu (⋯) and as a tab of
/// the Bot page, each item there with Correct and Forget
/// (`ui/src/components/bot/BotHead.tsx`, `BotPage.tsx`,
/// `memory/MemoryList.tsx`).
pub const WHERE_LINE: &str = "- Each item can be seen, corrected or forgotten on What Bot remembers, in Bot's More menu (\u{22ef}) or as a tab of the Bot page, with Correct and Forget on each.";

/// With nothing kept at all, that nothing is, and why: nothing told yet,
/// and learning from what the user does just started, found nothing yet,
/// or is turned off.
fn nothing_kept_line(learning: bool, first_act: Option<i64>) -> String {
    let why = match (learning, first_act) {
        (false, _) => "learning from what you do is turned off",
        (true, None) => "learning from what you do has just started",
        (true, Some(_)) => "learning from what you do has found nothing to keep yet",
    };
    format!("- Bot keeps nothing about you yet: you haven't told it anything, and {why}.")
}

/// What Bot keeps, every kind the screen lists counted, in one plain
/// sentence (0.5.7, class F: grouped by where it came from; v3: the zeros
/// of told and noticed too, under Bot's own label: run 8, case 227 read a
/// line under "You told Bot" as something told). `own`: the name's and
/// language's keys (the `<user>` block says them), `told` the other
/// things told; `kinds`: each other kind's count and words, said when
/// there are any.
fn kept_line<'a>(
    (own, told): (impl Iterator<Item = &'a str>, usize),
    noticed: usize,
    kinds: &[(usize, (&str, &str))],
) -> String {
    use super::memory::NAME_KEY;
    let things = |n: usize| if n == 1 { "thing" } else { "things" };
    let own: Vec<String> = own
        .map(|key| {
            if key == NAME_KEY {
                "your name".to_owned()
            } else {
                "the language for your answers".to_owned()
            }
        })
        .collect();
    let told = if own.is_empty() {
        format!("{told} {} you told it", things(told))
    } else if told == 0 {
        format!("{}, as you told it", super::cost::joined(&own))
    } else {
        format!(
            "{} and {told} other {} you told it",
            own.join(", "),
            things(told)
        )
    };
    let mut kept = vec![
        told,
        format!("{noticed} {} it noticed from what you do", things(noticed)),
    ];
    kept.extend(
        kinds
            .iter()
            .filter(|(n, _)| *n > 0)
            .map(|(n, (one, many))| format!("{n} {}", if *n == 1 { one } else { many })),
    );
    format!("- Bot keeps {}.", super::cost::joined(&kept))
}

/// When learning kept its first act of the user's (none yet: `None`).
fn learning_since(storage: &juggler_core::storage::Storage) -> Option<i64> {
    storage
        .observations()
        .since(0, 1)
        .ok()
        .and_then(|seen| seen.first().map(|o| o.at_ms))
}

/// How long learning from what the user does has run, a plain sentence:
/// since the first act it kept (`first`), in days (none kept yet: just
/// started).
fn learning_line(first: Option<i64>, now_ms: i64) -> String {
    const DAY_MS: i64 = 86_400_000;
    let days = first.map_or(0, |at| {
        u64::try_from((now_ms - at).max(0) / DAY_MS + 1).unwrap_or(1)
    });
    match days {
        0 => {
            "- Learning from what you do is on and has just started, with nothing kept from it yet."
                .to_owned()
        }
        1 => "- Learning from what you do is on and has watched for 1 day so far.".to_owned(),
        _ => format!("- Learning from what you do is on and has watched for {days} days so far."),
    }
}

/// How to have Bot keep something (0.5.7, class F, must-pass 1), a plain
/// sentence.
const TRY_SAYING: &str = "- To have Bot keep something, you say so, for example \u{201c}remember that I review pull requests in the morning\u{201d}.";

/// One thing the user told Bot, in words when it names something: a
/// name they gave a record (`name “the stripe one” for “checkout-tests”`),
/// what matters most (`“web” matters most`), else the note quoted.
pub(crate) fn told_words(record: &juggler_core::storage::memory::Record) -> String {
    let info = super::memory::info_of(record, 0);
    match (info.slot.as_str(), info.about.as_deref()) {
        ("alias", Some(about)) => format!(
            "name \u{201c}{}\u{201d} for \u{201c}{about}\u{201d}",
            info.text
        ),
        ("focus", Some(about)) => format!("\u{201c}{about}\u{201d} matters most"),
        _ => format!("\u{201c}{}\u{201d}", info.text),
    }
}

/// 0.5.11 (the control run: "Reports at 3 times weekdays" was all a
/// request said of the times): [`told_words`], and for a report choice
/// whose name doesn't say its whole value, what the setting holds now,
/// read by the reports' own reader
/// ([`crate::features::reports::prefs::set_to`]), beside the quote and
/// never in place of it: `“Reports at 3 times weekdays”, set to 8:30 AM,
/// 12:30 PM and 5:30 PM on weekdays`.
pub(crate) fn told_said(
    record: &juggler_core::storage::memory::Record,
    prefs: &crate::features::reports::prefs::ReportPrefs,
) -> String {
    let words = told_words(record);
    let slot = (record
        .payload
        .get("slot")
        .and_then(serde_json::Value::as_str)
        == Some("report"))
    .then(|| {
        record
            .payload
            .get("report_slot")
            .and_then(serde_json::Value::as_str)
    })
    .flatten();
    match slot.and_then(|slot| crate::features::reports::prefs::set_to(prefs, slot)) {
        Some(value) => format!("{words}, set to {value}"),
        None => words,
    }
}

/// The reports' schedule as their feature node reads it now
/// ([`super::features::report_facts`]: the scheduler's own rows, the
/// window each covers, only when something new happened, the progress
/// note), then how one is built and the user's report choices, a plain
/// sentence each.
fn report_lines(state: &Arc<AppState>, now_ms: i64, out: &mut Vec<String>) {
    out.extend(
        super::features::report_facts(state, now_ms, false)
            .into_iter()
            .map(|fact| format!("- {fact}.")),
    );
    out.push(
        "- A report is built from what changed since the last one, a short line per project, each checked against what AI Juggler knows before it posts."
            .to_owned(),
    );
    let prefs = state
        .storage
        .lock()
        .ok()
        .and_then(|storage| crate::features::reports::prefs::read(&storage).ok())
        .unwrap_or_default();
    for (_, label) in &prefs.rows {
        out.push(format!("- The user asked this of reports: {label}."));
    }
}

fn model_lines(state: &Arc<AppState>, out: &mut Vec<String>) {
    use crate::features::ai::dto::{AiJob, AiJobState};
    let Ok((jobs, _)) = crate::features::ai::service::jobs_now(state) else {
        out.push("- The models couldn't be read just now.".to_owned());
        return;
    };
    // The model this answer runs on is the step's given line; the
    // reports' own model is a field apart.
    for info in jobs.into_iter().filter(|info| info.job == AiJob::Report) {
        out.push(match (info.state, info.model_name) {
            (AiJobState::Ready | AiJobState::Waiting, Some(model)) => {
                format!("- Reports are written on {model}.")
            }
            (AiJobState::NoEngine, _) => "- Reports have no AI set up.".to_owned(),
            _ => "- Reports are off.".to_owned(),
        });
    }
}

/// Bot's own topics as smart context sections (0.5.6: retrieval, never
/// routing: a matched topic's lines join the step's context; the tools
/// offered stay the same), seeded like every section ([`super::seed`]).
pub(crate) const TOPICS: [super::seed::Section; 4] = [
    super::seed::Section {
        key: "memory",
        label: "Bot's memory: what Bot remembers, knows and learned about the user, short-term and long-term, notes, preferences, memories",
        screens: &[],
    },
    super::seed::Section {
        key: "reports",
        // "schedule", never "times": "what time is it" is no question
        // about reports (gate runs 51 and 52).
        // 0.5.9 (AJ-E3872, the maintainer: "How often do you create bot
        // reports?"): how often they come and when one is created.
        label: "Bot's reports: report schedule, how often reports come and when Bot creates one, the next report, triggers, quiet hours, how a report is built or written, the last report, whether reports are working",
        screens: &[],
    },
    // 0.5.7 (class E, must-pass 21 and 22): what Bot reads, keeps and
    // sends, and whether talking to it uses the user's plans.
    super::seed::Section {
        key: "privacy",
        label: "Bot's privacy: whether Bot sends data anywhere, what it reads and keeps, whether talking to Bot uses up a Claude or ChatGPT plan",
        screens: &[],
    },
    super::seed::Section {
        key: "model",
        label: "Bot's model: the AI engine or model Bot runs on",
        screens: &[],
    },
];

/// The topics `question` matches by its words.
#[must_use]
pub fn topics_matched(question: &str) -> Vec<&'static str> {
    topics_meant(question, None)
}

/// The topics `question` matches, by its meaning (0.5.7, when the engine
/// has embeddings) and its words.
#[must_use]
pub fn topics_meant(
    question: &str,
    meaning: Option<&super::meaning::Meaning>,
) -> Vec<&'static str> {
    // 0.5.10 (AJ-E3886's walk: "who is working in Release 3.2?" brought
    // a dozen lines about Bot's reports by "working" alone): by words
    // alone, a topic about Bot itself needs more than half of the
    // question's words; one word of two needs the meaning too, as it does
    // with an engine that has one.
    TOPICS
        .iter()
        .filter(|topic| {
            super::seed::seeded_by(topic, question, super::seed::Here::default(), meaning).is_some()
                && (meaning.is_some()
                    || super::seed::score(topic, question, None) > super::seed::RANKS)
        })
        .map(|topic| topic.key)
        .collect()
}

/// The `about_bot` lines a question's words bring into the step's
/// context, each with why it came in. Bot v3 §3.4: a question whose
/// meaning is about the user (`about_user`, by embeddings, never a word
/// list) brings Bot's memory topic in too, after the question's own: what they told Bot and
/// what it noticed. 0.5.11: with the world-model keys of the memories the
/// memory topic says ([`MemoryRead::covered`]), so the smart context's walk
/// says none of them again (one fact, one slot).
#[must_use]
pub fn retrieved(
    state: &Arc<AppState>,
    question: &str,
    (on_device, about_user): (bool, bool),
    now_ms: i64,
    totals: &Totals,
    meaning: Option<&super::meaning::Meaning>,
) -> (Vec<Keyed>, Vec<String>) {
    let mut out: Vec<Keyed> = Vec::new();
    let mut covered = Vec::new();
    let mut topics = topics_meant(question, meaning);
    // 0.5.11 (the gate's 0.5.70 run, must 26, 29 and 73: the memory topic,
    // 7 to 30 lines, went first, ahead of the lines that answer): it comes
    // after the question's own topics.
    if about_user && !topics.contains(&"memory") {
        topics.push("memory");
    }
    // The map of the user's work comes in only when the question is about
    // what Bot keeps (privacy's meaning, "what it reads and keeps"), not
    // for "what do you remember about me" (the bank, rosa 2: "I keep a
    // map …" padded the told and noticed lines).
    let keeps = topics.contains(&"privacy");
    for topic in topics {
        let tagged: Vec<(Source, Keyed)> = if topic == "memory" {
            let read = memory_lines(state, on_device, totals);
            covered.extend(read.covered);
            read.lines
        } else {
            // 0.5.11 (the coordinator's ruling: retrieval may add, never
            // route): a clock time found in the question adds the reports
            // written then (none, or which) as data lines, first; the
            // model's `about_bot` `at` reads the same (0.5.10's must 69
            // wrote an answer sentence here; the gate's 0.5.46 run, with
            // nothing added, invented a 7:40 report).
            let asked = (topic == "reports")
                .then(|| {
                    super::tools::about::report_asked(
                        question,
                        super::features::report_schedule(state).as_ref(),
                        super::features::report_triggers(state),
                    )
                })
                .flatten();
            asked
                .into_iter()
                .chain(lines(state, topic, on_device, now_ms, totals))
                .map(|line| tag(Source::Topic, line))
                .collect()
        };
        for (source, line) in tagged {
            if source == Source::Map && !keeps {
                continue;
            }
            let text = line.text.trim_start_matches("- ").trim();
            let text = if source == Source::Topic {
                format!("{} {text}", topic_lead(topic))
            } else {
                format!("{} ({topic}): {text}", source.label())
            };
            out.push(Keyed::new(text, line.nodes));
        }
    }
    (out, covered)
}

#[cfg(test)]
mod tests {
    use super::topics_matched;

    /// The bank, rosa 2: the map says whose the pools are, never "your 7
    /// pools", which counted the automatic ones as the user's.
    #[test]
    fn the_map_says_whose_the_pools_are() {
        let held = [("account".to_owned(), 5), ("pool".to_owned(), 7)];
        let line = super::map_line(&held, &[("account", 5), ("pool", 7)]).unwrap();
        assert_eq!(
            line,
            "- Bot's map holds 5 accounts and pools made by you and AI Juggler, and how they connect."
        );
    }

    /// The maintainer's questions bring Bot's own facts in by their
    /// words; a question about records brings none.
    #[test]
    fn a_question_about_bot_brings_its_topic_in() {
        assert_eq!(topics_matched("What's in your memory?"), ["memory"]);
        // 0.5.10: one shared word of two is no question about Bot.
        assert!(topics_matched("who is working in Release 3.2?").is_empty());
        // 0.5.7: the maintainer's other phrasings of the same question.
        assert_eq!(topics_matched("What do you remember about me?"), ["memory"]);
        assert_eq!(
            topics_matched("What have you learned about me?"),
            ["memory"]
        );
        assert_eq!(
            topics_matched("Tell me about your short and long term memory"),
            ["memory"]
        );
        assert_eq!(
            topics_matched("How are reports built and what is their schedule?"),
            ["reports"]
        );
        assert_eq!(topics_matched("Which model do you run on?"), ["model"]);
        // 0.5.9 (AJ-E3872): the maintainer's own words reach the reports'
        // live facts (their times and what starts one).
        assert!(topics_matched("How often do you create bot reports?").contains(&"reports"));
        assert!(topics_matched("When do Bot reports come?").contains(&"reports"));
        assert!(topics_matched("How many pools are there?").is_empty());
        assert!(topics_matched("what is 3+5").is_empty());
        assert!(topics_matched("what time is it").is_empty());
    }

    /// 0.5.11 (the gate's 0.5.70 run, must 29: Bot's whole memory went
    /// first, ahead of the reports' lines that answer): a turn about the
    /// user brings the memory topic after the question's own topics.
    #[test]
    fn the_memory_topic_follows_the_questions_own() {
        #![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]
        let (_dir, state) = crate::features::bot::tests::state();
        let totals = [("account", 3), ("session", 2)];
        let (lines, _) = super::retrieved(
            &state,
            "When do Bot reports come?",
            (true, true),
            0,
            &totals,
            None,
        );
        let at = |tag: &str| lines.iter().position(|l| l.text.contains(tag));
        let (reports, memory) = (at("(reports)"), at("(memory)"));
        assert!(reports.is_some() && memory.is_some(), "{lines:?}");
        assert!(reports < memory, "{lines:?}");
    }

    /// Bot v3 (the maintainer's "I have no memory of what you've done",
    /// 2026-12-18): Bot's memory reaches the model as fields, the counts
    /// first, each thing told a line of its own, the conversation last;
    /// never a line saying the memory is empty, nor a first-person
    /// sentence to recite.
    #[test]
    fn its_memory_is_fields_never_an_empty_memory_line() {
        #![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]
        let (_dir, state) = crate::features::bot::tests::state();
        let totals = [("account", 3), ("session", 2)];
        let said = super::lines(&state, "memory", true, 0, &totals);
        // Nothing told or noticed: the counts say so, with how to have Bot
        // keep something, and where all of it is. 0.5.11: the user has
        // records (3 Accounts, 2 sessions), so no line says Bot keeps
        // nothing about them; with none, it does, and why.
        // Nothing told: the counts follow what Bot noticed, never first.
        let counts = said
            .iter()
            .position(|l| l.starts_with("- Bot keeps 0 things you told it and 0 things it noticed"))
            .unwrap();
        assert!(
            counts
                > said
                    .iter()
                    .position(|l| l.starts_with("- Learning from what you do"))
                    .unwrap(),
            "{said:?}"
        );
        assert!(
            !said.iter().any(|l| l.contains("keeps nothing about you")),
            "{said:?}"
        );
        let bare = super::lines(&state, "memory", true, 0, &[]);
        assert_eq!(
            bare.first().map(String::as_str),
            Some(
                "- Bot keeps nothing about you yet: you haven't told it anything, and learning from what you do has just started."
            )
        );
        // That nothing was told comes after what Bot noticed.
        let at = |line: &str| said.iter().position(|l| l == line).unwrap();
        assert!(
            at("- You haven't told Bot anything to keep yet.")
                > said
                    .iter()
                    .position(|l| l.starts_with("- Learning from what you do"))
                    .unwrap(),
            "{said:?}"
        );
        assert!(said.contains(&super::TRY_SAYING.to_owned()), "{said:?}");
        assert!(said.contains(&super::WHERE_LINE.to_owned()), "{said:?}");
        assert!(
            said.iter()
                .any(|l| l.starts_with("- Learning from what you do is on and has just started")),
            "{said:?}"
        );
        assert_eq!(
            said.last().map(String::as_str),
            Some("- This conversation is kept while it lasts.")
        );
        let pointer = said
            .iter()
            .position(|l| l.contains("What Bot remembers"))
            .unwrap();
        assert!(pointer < said.len() - 1, "{said:?}");
        for line in said.iter().filter(|l| l.as_str() != super::TRY_SAYING) {
            assert!(!line.to_lowercase().contains("empty"), "{line}");
            assert!(
                !line.contains(" I ") && !line.contains(" my ") && !line.contains("I'"),
                "{line}"
            );
            // Plain sentences, never a field to copy.
            assert!(!line.contains('='), "{line}");
        }
        tell_one(&state);
        let said = super::lines(&state, "memory", true, 0, &totals);
        assert!(
            said[0].starts_with("- Bot keeps 1 thing you told it and 0 things"),
            "{said:?}"
        );
        assert!(
            said[1].starts_with("- \u{201c}") && said[1].contains("short answers"),
            "{said:?}"
        );
        assert!(
            said.contains(&"- What you tell Bot is kept until you change or forget it.".to_owned()),
            "{said:?}"
        );
    }

    /// With nothing kept, why: learning turned off, just started, or
    /// nothing found yet; never a line saying the memory is empty.
    #[test]
    fn nothing_kept_says_why() {
        let off = super::nothing_kept_line(false, None);
        assert!(
            off.ends_with("learning from what you do is turned off."),
            "{off}"
        );
        let new = super::nothing_kept_line(true, None);
        assert!(new.ends_with("has just started."), "{new}");
        let none = super::nothing_kept_line(true, Some(1));
        assert!(none.ends_with("has found nothing to keep yet."), "{none}");
        for line in [off, new, none] {
            assert!(!line.to_lowercase().contains("empty"), "{line}");
        }
    }

    /// The user tells Bot one thing to keep.
    fn tell_one(state: &std::sync::Arc<super::AppState>) {
        #![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]
        let world = crate::features::bot::world::gather(state).unwrap();
        crate::features::bot::memory::remember(state, &world, "I like short answers", "t1")
            .unwrap()
            .unwrap();
    }

    /// Run 8, case 227 ("what did I ask you to remember?" answered "You
    /// asked to remember something"): an empty memory was labelled "You
    /// told Bot (memory)". Nothing told, nothing under that label: the
    /// counts are Bot's own; each thing told is under it.
    #[test]
    fn an_empty_memory_is_not_labelled_as_told() {
        #![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]
        let (_dir, state) = crate::features::bot::tests::state();
        let tagged = super::memory_lines(&state, true, &[]).lines;
        assert!(
            tagged
                .iter()
                .all(|(source, _)| *source != super::Source::Told),
            "{tagged:?}"
        );
        assert!(
            tagged
                .iter()
                .any(|(_, l)| l.text.starts_with("- Bot keeps 0 things")),
            "{tagged:?}"
        );
        tell_one(&state);
        let tagged = super::memory_lines(&state, true, &[]).lines;
        assert_eq!(tagged[0].0, super::Source::Bot, "{tagged:?}");
        assert_eq!(tagged[1].0, super::Source::Told, "{tagged:?}");
    }
}

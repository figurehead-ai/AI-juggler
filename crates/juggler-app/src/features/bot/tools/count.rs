//! 0.5.5 J16: `count`, a how-many over every record, counted by code
//! ([`crate::features::bot::count`]): the total, the first rows to cite
//! and the sentence code wrote. The answer's check accepts a number
//! only as this count holds it (`agent::answer`'s count route), never a
//! number the model added up.

use serde::Deserialize;

use crate::features::ai::tools::{
    Cost, StepLine, ToolCx, ToolError, ToolOutput, ToolSpec, TypedTool, shape,
};
use crate::features::bot::count::{Ask, Count, Of, Said, count};

/// `count`'s arguments.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CountArgs {
    /// What to count.
    pub of: Of,
    /// In what state (blank: any).
    #[serde(default)]
    pub state: Said,
}

/// `count`.
pub struct CountTool;

const OF_WORDS: [&str; 18] = [
    "accounts",
    "sessions",
    "tasks",
    "records",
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

const STATE_WORDS: [&str; 13] = [
    "any",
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
    "parked",
    "background",
];

const COUNT: ToolSpec = ToolSpec::read(
    "count",
    "How many there are of any kind AI Juggler holds, in all or in a state: counted over every record, with the sentence to say.",
    || {
        shape::object(
            "Count",
            &[
                (
                    "of",
                    "What to count (records: sessions and tasks).",
                    shape::one_of("Of", &OF_WORDS),
                ),
                (
                    "state",
                    "A state to count in, or any.",
                    shape::one_of("Said", &STATE_WORDS),
                ),
            ],
        )
    },
    Cost::Cheap,
    300,
);

/// The count for `args` over this run's records: the tool's result, and
/// what the answer's check reads back.
///
/// # Errors
///
/// The records (or the Apps) can't be read; a count the records can't
/// make (an Account's state, an App's).
pub fn verdict(args: &CountArgs, cx: &ToolCx<'_>) -> Result<Count, ToolError> {
    let mut world = (*cx.reads.world()?).clone();
    if args.of.kinds_read().is_none() && !matches!(args.of, Of::Projects | Of::Pools) {
        world.listed = Some(cx.reads.listed(args.of)?);
    }
    let ask = Ask::any_time(args.of, args.state, cx.lang);
    count(&ask, &world, None).ok_or(ToolError::BadArgs {
        field: "state".to_owned(),
        why: "can't be counted for that kind",
    })
}

impl TypedTool for CountTool {
    type Args = CountArgs;

    fn spec(&self) -> &ToolSpec {
        &COUNT
    }

    fn run(&self, args: CountArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        let counted = verdict(&args, cx)?;
        let more = usize::try_from(counted.total).unwrap_or(usize::MAX) > counted.rows.len();
        Ok(ToolOutput {
            total: counted.total,
            more,
            // The code-made sentence with the rows it names (row indexes
            // here; the loop says them as the rows' handles), as
            // `account_usage` gives its own.
            verdict: Some(serde_json::json!({
                "of": counted.ask.of.word(),
                "total": counted.total,
                "sentences": [{
                    "text": counted.sentence,
                    "rows": counted.cites.iter().map(|n| n.saturating_sub(1)).collect::<Vec<u32>>(),
                }],
            })),
            rows: counted.rows,
            line: StepLine {
                key: "counted",
                args: vec![args.of.said()],
            },
            ..ToolOutput::default()
        })
    }
}

/// 0.5.5 J22 §2.2: the capability card, written by code at the run's
/// start and given with every step: each kind the registry holds with its
/// live count (sessions open, tasks blocked beside them), so "How many
/// pools are there?" is read off the card, never a tool the model must
/// find. Counts only, no names (but the user's own pools, up to three,
/// and none hidden). A count that couldn't be read says so,
/// never 0. Each count is also returned, so an answer saying it is checked
/// against it as a `count` result is. Bot v3 §3.1: a kind with none is
/// left out of the card (0.5.11, no keyword routing: whatever the
/// question's words say; `count` reads it).
#[must_use]
pub fn card(
    reads: &dyn crate::features::ai::tools::reads::Reads,
    lang: crate::features::bot::dto::BotLang,
) -> (Vec<String>, Vec<Count>) {
    let (lines, counts, _) = card_by(reads, lang, None);
    (lines, counts)
}

/// A listing this long or more is slow (`card_slow` in the log).
const SLOW_LISTING_MS: u64 = 100;

/// How long each kind's last listing took, by its place in `KINDS`
/// (`u64::MAX`: never timed): the app's, or a test thread's own (tests run
/// at once).
#[cfg(not(test))]
static LISTINGS: [std::sync::atomic::AtomicU64; crate::features::ai::kinds::KINDS.len()] =
    [const { std::sync::atomic::AtomicU64::new(u64::MAX) };
        crate::features::ai::kinds::KINDS.len()];

#[cfg(test)]
thread_local! {
    static LISTINGS: [std::cell::Cell<u64>; crate::features::ai::kinds::KINDS.len()] =
        const { [const { std::cell::Cell::new(u64::MAX) }; crate::features::ai::kinds::KINDS.len()] };
}

/// `key`'s place in `KINDS`.
fn place(key: &str) -> Option<usize> {
    crate::features::ai::kinds::KINDS
        .iter()
        .position(|s| s.key == key)
}

/// Notes that `key`'s listing took `ms`.
pub(crate) fn listing_took(key: &str, ms: u64) {
    let Some(at) = place(key) else { return };
    #[cfg(not(test))]
    if let Some(slot) = LISTINGS.get(at) {
        slot.store(ms, std::sync::atomic::Ordering::Relaxed);
    }
    #[cfg(test)]
    LISTINGS.with(|all| {
        if let Some(slot) = all.get(at) {
            slot.set(ms);
        }
    });
}

/// Forgets every listing's time (this test thread's).
#[cfg(test)]
pub(crate) fn forget_listings() {
    LISTINGS.with(|all| all.iter().for_each(|slot| slot.set(u64::MAX)));
}

/// How long `key`'s last listing took; `None`: never timed.
fn listing_ms(key: &str) -> Option<u64> {
    let at = place(key)?;
    #[cfg(not(test))]
    let ms = LISTINGS
        .get(at)
        .map(|slot| slot.load(std::sync::atomic::Ordering::Relaxed));
    #[cfg(test)]
    let ms = LISTINGS.with(|all| all.get(at).map(std::cell::Cell::get));
    ms.filter(|ms| *ms != u64::MAX)
}

/// The kinds the card reads by listing whose listing was never timed.
#[must_use]
pub fn untimed() -> Vec<Of> {
    crate::features::ai::kinds::KINDS
        .iter()
        .map(|spec| (spec, Of::of_kind(spec.kind)))
        .filter(|(spec, of)| {
            of.kinds_read().is_none()
                && !matches!(of, Of::Projects | Of::Pools)
                && listing_ms(spec.key).is_none()
        })
        .map(|(_, of)| of)
        .collect()
}

/// Times each untimed kind's listing, one at a time, off the turn (the
/// coordinator, 2026-12-23: turns that all start past the gathering limit
/// never time one, so it stays "not read yet" for good). Before each,
/// `give_way` is asked; true (another question started) ends it at once.
/// Each listing holds what it reads only while it reads. How many were
/// timed.
pub fn time_untimed(
    reads: &dyn crate::features::ai::tools::reads::Reads,
    give_way: &dyn Fn() -> bool,
) -> usize {
    let mut timed = 0;
    for of in untimed() {
        if give_way() {
            break;
        }
        let Some(spec) = crate::features::ai::kinds::KINDS
            .iter()
            .find(|s| Of::of_kind(s.kind) == of)
        else {
            continue;
        };
        let read = std::time::Instant::now();
        let _ = reads.listed(of);
        #[cfg(test)]
        if let Some((_, ms)) = SLOW_LATER.with(|slow| slow.get().filter(|(k, _)| *k == spec.key)) {
            std::thread::sleep(std::time::Duration::from_millis(ms));
        }
        let ms = u64::try_from(read.elapsed().as_millis()).unwrap_or(u64::MAX);
        if ms > LISTING_LONG_MS {
            tracing::warn!(kind = spec.key, ms, "bot: a timed listing ran past 60 s");
        }
        listing_took(spec.key, ms);
        timed += 1;
    }
    timed
}

/// A timed listing this long is logged (the reviewer, 2026-12-23).
const LISTING_LONG_MS: u64 = 60_000;

/// The one listing timer ([`time_off_turn`]): at most one runs at a time,
/// across every answer, so a slow or stuck listing never piles up
/// threads (the reviewer, 2026-12-23).
#[derive(Debug, Default)]
pub struct OneTimer(std::sync::atomic::AtomicBool);

impl OneTimer {
    /// No timer running.
    #[must_use]
    pub const fn new() -> Self {
        Self(std::sync::atomic::AtomicBool::new(false))
    }

    /// Whether a timer runs now.
    #[must_use]
    pub fn running(&self) -> bool {
        self.0.load(std::sync::atomic::Ordering::Acquire)
    }

    /// Takes the timer, `None` when one runs.
    fn take(&'static self) -> Option<TimerHeld> {
        self.0
            .compare_exchange(
                false,
                true,
                std::sync::atomic::Ordering::AcqRel,
                std::sync::atomic::Ordering::Acquire,
            )
            .ok()
            .map(|_| TimerHeld(&self.0))
    }
}

/// A taken [`OneTimer`], let go when dropped: at the timer's end, on its
/// panic, or when its thread couldn't start.
struct TimerHeld(&'static std::sync::atomic::AtomicBool);

impl Drop for TimerHeld {
    fn drop(&mut self) {
        self.0.store(false, std::sync::atomic::Ordering::Release);
    }
}

/// The app's listing timer.
pub static TIMER: OneTimer = OneTimer::new();

/// Starts [`time_untimed`] on its own thread over the reads `reads`
/// makes, unless `timer` already runs; whether it started. A listing
/// that never returns holds the timer, so background timing stops until
/// the app restarts (accepted: one thread, never one per answer).
pub fn time_off_turn<R, F>(timer: &'static OneTimer, reads: F, give_way: fn() -> bool) -> bool
where
    R: crate::features::ai::tools::reads::Reads,
    F: FnOnce() -> R + Send + 'static,
{
    let Some(held) = timer.take() else {
        return false;
    };
    std::thread::Builder::new()
        .name("bot-listing-times".to_owned())
        .spawn(move || {
            let _held = held;
            let reads = reads();
            time_untimed(&reads, &give_way);
        })
        .is_ok()
}

#[cfg(test)]
thread_local! {
    /// A test's switches for the listing timer: run it on the turn's own
    /// thread after the answer (its listing times are the thread's), and
    /// make one kind's listing take this long there.
    static LATER_HERE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static SLOW_LATER: std::cell::Cell<Option<(&'static str, u64)>> =
        const { std::cell::Cell::new(None) };
    /// The questions being answered on this test's thread.
    static ASKING: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// In this test, the listing timer runs on the turn's thread after its
/// answer, and `slow`'s listing takes its ms there.
#[cfg(test)]
pub(crate) fn time_later_here(slow: Option<(&'static str, u64)>) {
    LATER_HERE.with(|here| here.set(true));
    SLOW_LATER.with(|later| later.set(slow));
}

/// Whether this test runs the listing timer on its own thread.
#[cfg(test)]
pub(crate) fn later_here() -> bool {
    LATER_HERE.with(std::cell::Cell::get)
}

/// Questions being answered now ([`asking`]).
#[cfg(not(test))]
static ASKING: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// While it lives, a question is being answered: the listing timer gives
/// way ([`time_untimed`], [`asking_now`]).
#[must_use]
pub fn asking() -> Asking {
    #[cfg(not(test))]
    ASKING.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
    #[cfg(test)]
    ASKING.with(|n| n.set(n.get() + 1));
    Asking(())
}

/// [`asking`]'s guard.
pub struct Asking(());

impl Drop for Asking {
    fn drop(&mut self) {
        #[cfg(not(test))]
        ASKING.fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
        #[cfg(test)]
        ASKING.with(|n| n.set(n.get().saturating_sub(1)));
    }
}

/// Whether a question is being answered now.
#[must_use]
pub fn asking_now() -> bool {
    #[cfg(not(test))]
    let now = ASKING.load(std::sync::atomic::Ordering::Acquire) > 0;
    #[cfg(test)]
    let now = ASKING.with(std::cell::Cell::get) > 0;
    now
}

/// A kind the card has no count of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unread {
    /// Its key.
    pub key: &'static str,
    /// Left out past the gathering limit (else its read failed).
    pub by_limit: bool,
}

/// [`card`], its listings read only until `by` (a chat turn's gathering
/// limit, the coordinator's ruling of 2026-12-23): past it, a kind whose
/// listing is known slow or was never timed says "not read yet" on the
/// card, never a count or none; a quick one is still read. Each kind with
/// no count (left out, or its read failed) is returned.
#[must_use]
pub fn card_by(
    reads: &dyn crate::features::ai::tools::reads::Reads,
    lang: crate::features::bot::dto::BotLang,
    by: Option<std::time::Instant>,
) -> (Vec<String>, Vec<Count>, Vec<Unread>) {
    use crate::features::ai::kinds::KINDS;
    let mut not_read: Vec<Unread> = Vec::new();
    // Their names on the card, in one line.
    let mut unread: Vec<String> = Vec::new();
    let world = reads.world().ok().map(|w| (*w).clone());
    let mut said: Vec<String> = Vec::new();
    let mut counts: Vec<Count> = Vec::new();
    // Kinds with none, by the card's key.
    let mut none: Vec<String> = Vec::new();
    // 0.5.11 (the gate, must 85: "Wie viele Umzüge gibt es?" read "moves
    // 2" as nothing it asked about and said three): in German the card
    // names each kind in German too, its key kept for the `count` tool.
    let key_of = |spec: &crate::features::ai::kinds::KindSpec| match lang {
        crate::features::bot::dto::BotLang::De => format!("{} ({})", spec.de.1, spec.key),
        crate::features::bot::dto::BotLang::En => spec.key.to_owned(),
    };
    let mut counted = |of: Of, state: Said, world: &crate::features::bot::world::World| {
        let ask = Ask::any_time(of, state, lang);
        let made = count(&ask, world, None);
        if let Some(c) = &made {
            counts.push(c.clone());
        }
        made.map(|c| c.total)
    };
    for spec in KINDS {
        let of = Of::of_kind(spec.kind);
        let Some(mut world) = world.clone() else {
            said.push(format!("{} couldn't read", spec.key));
            not_read.push(Unread {
                key: spec.key,
                by_limit: false,
            });
            continue;
        };
        if of.kinds_read().is_none() && !matches!(of, Of::Projects | Of::Pools) {
            // Past the limit, a kind whose last listing was quick is still
            // read (the reviewer's first condition: the quick parts are
            // never cut); one known slow, or never timed, is left out.
            if by.is_some_and(|by| std::time::Instant::now() >= by)
                && listing_ms(spec.key).is_none_or(|ms| ms >= SLOW_LISTING_MS)
            {
                not_read.push(Unread {
                    key: spec.key,
                    by_limit: true,
                });
                unread.push(key_of(spec));
                continue;
            }
            let read = std::time::Instant::now();
            world.listed = reads.listed(of).ok();
            let ms = read.elapsed().as_millis();
            listing_took(spec.key, u64::try_from(ms).unwrap_or(u64::MAX));
            if ms >= u128::from(SLOW_LISTING_MS) {
                crate::features::bot::debug_log::note(
                    "card_slow",
                    || serde_json::json!({ "kind": spec.key, "ms": u64::try_from(ms).unwrap_or(u64::MAX) }),
                );
            }
        }
        let Some(total) = counted(of, Said::Any, &world) else {
            said.push(format!("{} couldn't read", spec.key));
            not_read.push(Unread {
                key: spec.key,
                by_limit: false,
            });
            continue;
        };
        // Bot v3 §3.1 (the gate: "how are things" ended on "0 ports, 0
        // signins, 0 caps, 0 prs"): a kind with none never reaches the
        // model as a count of its own. 0.5.11 (the gate, must 85: "Wie
        // viele Umzüge gibt es?" with no moves answered "5 Projekte"):
        // the kinds with none are named once, on the card's last line.
        // Its count stays the run's, so an answer that says one is still
        // checked.
        if total == 0 {
            none.push(key_of(spec));
            continue;
        }
        let beside = match of {
            Of::Sessions => counted(of, Said::Open, &world).map(|n| format!(" ({n} open)")),
            Of::Tasks => counted(of, Said::Blocked, &world).map(|n| format!(" ({n} blocked)")),
            // 0.5.7 (class C): the pools Pools lists, by who made them.
            Of::Pools => pools_beside(&world),
            Of::Projects => projects_beside(&world),
            _ => None,
        };
        said.push(format!(
            "{} {total}{}",
            key_of(spec),
            beside.unwrap_or_default()
        ));
    }
    let mut lines: Vec<String> = said.chunks(4).map(|chunk| chunk.join(" \u{b7} ")).collect();
    if !none.is_empty() {
        lines.push(format!("none: {}", none.join(", ")));
    }
    if !unread.is_empty() {
        lines.push(format!("not read yet: {}", unread.join(", ")));
    }
    (lines, counts, not_read)
}

/// The most projects the card names.
const PROJECTS_NAMED: usize = 3;

/// 0.5.11 (the gate, must 80: "Is any project stuck right now?" had no
/// project in its context, and the answers said one was): the card's
/// projects beside their total, by name, the latest worked in first (up
/// to [`PROJECTS_NAMED`], and any other with a session that needs the
/// user), and that a project never has a state of its own (only its
/// sessions do; run 8's case 218: a listing of states read as the
/// project's).
/// `None` with no project.
pub(crate) fn projects_beside(world: &crate::features::bot::world::World) -> Option<String> {
    let mut projects: Vec<(&str, usize, i64)> = Vec::new();
    for project in &world.projects {
        let (mut needing, mut latest) = (0, 0);
        for session in world
            .sessions
            .iter()
            .filter(|s| s.project_id.as_deref() == Some(project.id.as_str()))
        {
            if session.state.is_some_and(|state| state.level() >= 2) {
                needing += 1;
            }
            latest = latest.max(session.at_ms.unwrap_or(0));
        }
        projects.push((project.name.as_str(), needing, latest));
    }
    if projects.is_empty() {
        return None;
    }
    projects.sort_by_key(|(_, _, latest)| std::cmp::Reverse(*latest));
    let shown: Vec<&(&str, usize, i64)> = projects
        .iter()
        .enumerate()
        .filter(|(at, (_, needing, _))| *at < PROJECTS_NAMED || *needing > 0)
        .map(|(_, p)| p)
        .collect();
    let mut named: Vec<String> = shown
        .iter()
        .map(|(name, n, _)| match n {
            0 => format!("\u{201c}{name}\u{201d}"),
            1 => format!("\u{201c}{name}\u{201d} with a session that needs the user"),
            n => format!("\u{201c}{name}\u{201d} with {n} sessions that need the user"),
        })
        .collect();
    let more = projects.len().saturating_sub(shown.len());
    if more > 0 {
        named.push(format!("{more} more"));
    }
    let listed = match named.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
        None => String::new(),
    };
    Some(format!(
        " ({listed}: a project never has a state of its own, only its sessions do)"
    ))
}

/// The card's pools beside their total: who made them, the user's own
/// named (up to three, none hidden: the final bank, must 4 and 8, said
/// "1 made by you" and never "Release 3.2"); `None` when every pool is
/// the user's. 0.5.11: of the pools Pools lists (`world::gather` reads no
/// other), so the card's total is the screen's.
pub(crate) fn pools_beside(world: &crate::features::bot::world::World) -> Option<String> {
    let mine: Vec<&str> = world
        .pools
        .iter()
        .filter(|p| !p.made_by_app)
        .map(|p| (!p.name_hidden).then_some(p.title.as_str()))
        .collect::<Option<Vec<_>>>()
        .unwrap_or_default();
    let made = world.pools.iter().filter(|p| !p.made_by_app).count();
    let kept = world.pools.len() - made;
    (kept > 0).then(|| {
        let named = if (1..=3).contains(&mine.len()) {
            let quoted: Vec<String> = mine
                .iter()
                .map(|t| format!("\u{201c}{t}\u{201d}"))
                .collect();
            match quoted.split_last() {
                Some((last, [])) => format!(": {last}"),
                Some((last, rest)) => format!(": {} and {last}", rest.join(", ")),
                None => String::new(),
            }
        } else {
            String::new()
        };
        // Bot v3 (principle 2): never "; "-joined.
        format!(
            " ({made} made by the user{named}, {kept} project pool{} made automatically and shown on Pools)",
            if kept == 1 { "" } else { "s" }
        )
    })
}

/// What needs the user, as a smart context section (the coordinator's
/// ruling: seeded like every section, never by a word list of its own):
/// its label's words, and Home, where Needs you is, ranking it first.
pub const NEEDS_SECTION: crate::features::bot::seed::Section =
    crate::features::bot::seed::Section {
        key: "needs",
        // 0.5.7: the section's own description, which the whole question
        // is ranked against (`seed::relevance`), never a list of triggers.
        // 0.5.7 (P2): and what finished lately, which its line says
        // after the needs ("what happened overnight", "anything I missed",
        // "how are things": must 9, 44, 45).
        label: "What needs you: what is waiting on you, anything you should look at, answer or do; what asks you, is blocked or stuck; what failed, ran out or runs low; what happened or finished lately, anything missed, how things are; attention; overnight (was braucht oder wartet)",
        screens: &["Home"],
    };

/// The needs alone, without what finished: a question this ranks for
/// keeps the needs line beside what finished.
pub const NEEDS_ONLY: crate::features::bot::seed::Section = crate::features::bot::seed::Section {
    key: "needs-only",
    label: "What needs you: what is waiting on you, anything you should look at, answer or do; what asks you, is blocked or stuck; what failed, ran out or runs low; anything missed, how things are; attention; overnight (was braucht oder wartet)",
    screens: &[],
};

/// What finished lately: a question this ranks for by its own words, and
/// [`NEEDS_ONLY`] doesn't, gets the finished line alone.
pub const FINISHED_SECTION: crate::features::bot::seed::Section =
    crate::features::bot::seed::Section {
        key: "finished",
        label: "What finished: what finished, got done or completed lately, today or yesterday (was fertig ist)",
        screens: &[],
    };

/// The most records of one state the needs line names; the rest of that
/// state are counted in its sentence ("4 sessions failed: “a”, “b”, “c”
/// and 1 more.").
const NEEDS_NAMED: usize = 3;

/// The most records the needs line names in all; a state past them is
/// said by kind and count ("Also, 2 tasks are blocked.").
const NEEDS_TOLD: usize = 4;

/// The most needs given handles when they are seeded whole.
pub const NEEDS_HANDLED: usize = 8;

/// A needs-line group: (noun, its state for one, for many) and the
/// titles in that state.
type NeedsGroup<'a> = ((&'a str, String, String), Vec<String>);

/// The most finished records the needs section names.
pub const FINISHED_NAMED: usize = 3;

/// How far back the needs section's "finished" reaches: a day.
const FINISHED_SINCE_MS: i64 = 24 * 3_600_000;

/// 0.5.6 ("what needs me" in one step, under ~8 s): what needs the user
/// now, read by code from the world (sessions, tasks, Accounts, pools in
/// a state that waits on them: asks, stuck, at its limit, failed,
/// blocked), the first few named; "nothing" when none. A session that is
/// only working is never in it. In the goal of a question that asks it
/// (0.5.6, the coordinator's ruling: in every question's smart context,
/// never gated on the question's words), so the model answers from it instead of reading
/// every kind.
#[must_use]
pub fn needs_line(
    reads: &dyn crate::features::ai::tools::reads::Reads,
    last_messages: bool,
) -> Option<String> {
    let now_ms = reads.world().ok()?.now_ms;
    Some(needs_line_of(&needing(reads, last_messages), &[], now_ms))
}

/// A need's state in the needs line's words: (for one, for many). 0.5.7
/// (P2, must 5 and 10: "billing-migration out until 3:10 PM" was never
/// in the prompt): a session out of usage says until when, its
/// Account's window resetting then.
fn need_words(row: &crate::features::bot::dto::BotRowInfo, now_ms: i64) -> (String, String) {
    use crate::features::bot::dto::{BotRowKind, BotState};
    use crate::features::sessions::need;
    // A session by its own need (Needs you's kinds), whatever its state.
    let state = match (row.kind, row.need) {
        (BotRowKind::Session, Some(need::STUCK)) => Some(BotState::Stuck),
        (BotRowKind::Session, Some(need::LIMIT)) => Some(BotState::Limit),
        (BotRowKind::Session, Some(need::FAILED)) => Some(BotState::Failed),
        (BotRowKind::Session, Some(need::RESUME)) => {
            return (
                "has room again and can carry on".to_owned(),
                "have room again and can carry on".to_owned(),
            );
        }
        (BotRowKind::Session, Some(need::REVIEW)) => {
            return (
                "finished and waits for your review".to_owned(),
                "finished and wait for your review".to_owned(),
            );
        }
        _ => row.state,
    };
    let (one, many) = match state {
        Some(BotState::AsksYou) => ("is waiting on you", "are waiting on you"),
        Some(BotState::Stuck) => ("looks stuck", "look stuck"),
        Some(BotState::Limit) => match row.resets_at_ms.filter(|at| *at > now_ms) {
            Some(at) => {
                let when = crate::features::bot::environment::time_words(at, now_ms);
                return (
                    format!("is out of usage until {when}"),
                    format!("are out of usage until {when}"),
                );
            }
            None => ("reached its limit", "reached their limit"),
        },
        Some(BotState::Failed) => ("failed", "failed"),
        _ if row.kind == BotRowKind::Account => ("runs low", "run low"),
        _ => ("is blocked", "are blocked"),
    };
    (one.to_owned(), many.to_owned())
}

/// 0.5.7 (P2, must 9 and 45: "what happened overnight" and "anything I
/// missed" want what finished as well as what needs the user; it was
/// never in the prompt): the sessions and tasks that finished in the
/// last day, newest first.
#[must_use]
pub fn finished_lately(
    world: &crate::features::bot::world::World,
) -> Vec<crate::features::bot::dto::BotRowInfo> {
    use crate::features::bot::dto::BotState;
    let since = world.now_ms - FINISHED_SINCE_MS;
    let mut rows: Vec<_> = world
        .sessions
        .iter()
        .chain(&world.tasks)
        .filter(|row| matches!(row.state, Some(BotState::Finished | BotState::Done)))
        .filter(|row| {
            row.at_ms
                .is_some_and(|at| at >= since && at <= world.now_ms)
        })
        .cloned()
        .collect();
    rows.sort_by_key(|row| std::cmp::Reverse(row.at_ms));
    rows
}

/// The most characters of a finished record's last words said.
const FINISHED_WORDS: usize = 90;

/// What finished, after the needs: the first few of `rows` (newest
/// first) named with their handles from `handles`, when, and the agent's
/// last words (P6, must 11: "14 tests pass" never reached the prompt;
/// only while Last messages is on), the rest counted, and how many of
/// them today ("only one" today, beside yesterday's); `None` when none
/// finished.
#[must_use]
pub fn finished_line_of(
    rows: &[crate::features::bot::dto::BotRowInfo],
    handles: &[String],
    now_ms: i64,
) -> Option<String> {
    let named: Vec<String> = rows
        .iter()
        .take(FINISHED_NAMED)
        .enumerate()
        .map(|(at, row)| {
            let cite = handles.get(at).map_or(String::new(), |h| format!(" [{h}]"));
            let name = row.title.split(" \u{b7} ").next().unwrap_or(&row.title);
            let title: String = name.chars().take(48).collect();
            let when = row.at_ms.map_or(String::new(), |at| {
                format!(
                    " ({})",
                    crate::features::bot::environment::time_words(at, now_ms)
                )
            });
            let words = row.quote.as_deref().map_or(String::new(), |q| {
                let q: String = q.chars().take(FINISHED_WORDS).collect();
                format!(": \u{201c}{}\u{201d}", q.trim())
            });
            format!(
                "the {} \u{201c}{title}\u{201d}{cite}{when}{words}",
                kind_noun(row.kind)
            )
        })
        .collect();
    if named.is_empty() {
        return None;
    }
    let joined = |names: &[String], more: usize| -> String {
        let Some((last, head)) = names.split_last() else {
            return format!("{more} more");
        };
        match (head.is_empty(), more) {
            (true, 0) => last.clone(),
            (true, _) => format!("{last} and {more} more"),
            (false, 0) => format!("{} and {last}", head.join(", ")),
            (false, _) => format!("{}, {last} and {more} more", head.join(", ")),
        }
    };
    let all = rows.len();
    let today = rows
        .iter()
        .filter(|row| {
            row.at_ms.is_some_and(|at| {
                crate::features::bot::environment::time_words(at, now_ms).ends_with("today")
            })
        })
        .count();
    let rest = all - named.len();
    // 0.5.7 (the control run, must 11: "1 of them today" in brackets was
    // answered "two sessions finished today or yesterday"): some today and
    // some before, each said apart, newest first.
    if today > 0 && today < all && today <= named.len() {
        let (on_day, before) = named.split_at(today);
        let today_words = if today == 1 {
            "only one".to_owned()
        } else {
            today.to_string()
        };
        return Some(format!(
            "Finished in the last day ({all}, newest first). Today {today_words}: {}. Before today: {}.",
            joined(on_day, 0),
            joined(before, rest)
        ));
    }
    let said = joined(&named, rest);
    Some(format!(
        "Finished in the last day ({all}, newest first; {today} of them today): {said}."
    ))
}

/// The counts [`finished_line_of`]'s line in `given` says: (finished in
/// the last day, of them today). The answer check holds "N finished
/// today" to the second (the control run, must 11: "I found two finished
/// sessions today" over "Today only one").
#[must_use]
pub fn finished_counts(given: &str) -> Option<(u64, u64)> {
    const HEAD: &str = "Finished in the last day (";
    let rest = &given[given.find(HEAD)? + HEAD.len()..];
    let line = rest.lines().next()?;
    let lead = |text: &str| -> Option<u64> {
        text.split(|c: char| !c.is_ascii_digit())
            .next()?
            .parse()
            .ok()
    };
    let all = lead(line)?;
    let today = if line.contains("). Today only one:") {
        1
    } else if let Some(at) = line.find("). Today ") {
        lead(&line[at + "). Today ".len()..])?
    } else {
        let at = line.find("newest first; ")?;
        lead(&line[at + "newest first; ".len()..])?
    };
    Some((all, today))
}

/// The needs line of `needs`, each named record with its handle from
/// `handles` (in the same order; a record past them is named without
/// one) so an answer cites it without a read. 0.5.7: each state says its
/// exact count in one sentence (the control run: "what failed?" got "…
/// failed. And 3 more." and read again), and nothing is a bare number
/// (class D: "And 3 more." came back as "3 more sessions failed" where
/// one had): a state past the named ones is said by kind and count.
#[must_use]
pub fn needs_line_of(
    needs: &[crate::features::bot::dto::BotRowInfo],
    handles: &[String],
    now_ms: i64,
) -> String {
    use crate::features::bot::dto::BotState;
    if needs.is_empty() {
        return "What needs you now (read by code, complete): nothing.".to_owned();
    }
    // 0.5.6 (the gate): sentences in Bot's words, an asking session named
    // with what it asks, alike states grouped ("2 tasks are blocked: …"),
    // no record field (no time, no pool) to paste.
    let mut said: Vec<String> = Vec::new();
    let mut told = 0_usize;
    let mut asks_named = 0_usize;
    let mut asks_rest: Vec<&str> = Vec::new();
    let mut groups: Vec<NeedsGroup<'_>> = Vec::new();
    for (at, row) in needs.iter().enumerate() {
        let cite = handles.get(at).map_or(String::new(), |h| format!(" [{h}]"));
        // The name alone: a row's title carries its detail after " · "
        // ("api · started 10:21 PM"), which the model then pasted.
        let name = row.title.split(" \u{b7} ").next().unwrap_or(&row.title);
        let title: String = name.chars().take(48).collect();
        let noun = kind_noun(row.kind);
        // A session asks by its own need; any other record by its state.
        let asks = if row.kind == crate::features::bot::dto::BotRowKind::Session {
            row.need == Some(crate::features::sessions::need::ASKS)
        } else {
            row.state == Some(BotState::AsksYou)
        };
        if asks {
            if told >= NEEDS_TOLD || asks_named >= NEEDS_NAMED {
                asks_rest.push(noun);
                continue;
            }
            told += 1;
            asks_named += 1;
            // 0.5.11 (the 0.5.70 gate's dropped facts, devon 44 and maya
            // 26: "how long has it waited" was in no request): how long it
            // has waited, a sentence of its own after what it asks.
            let waited = row
                .at_ms
                .filter(|at| *at <= now_ms)
                .map_or(String::new(), |at| {
                    format!(
                        " It has waited since {} ({}).",
                        crate::features::bot::environment::time_words(at, now_ms),
                        crate::features::ai::world::resolve::age_words(now_ms, at)
                    )
                });
            said.push(
                row.quote.as_deref().map_or_else(
                    // Named as every other item is ("The session “e2e-flake”
                    // [r1] …"): the final bank, must 9 and 15, "The login-flow
                    // session [r4] asks" was the one item left out.
                    || {
                        let waits = if row.probably {
                            "probably needs your reply"
                        } else {
                            "is waiting on you"
                        };
                        format!("The {noun} \u{201c}{title}\u{201d}{cite} {waits}.")
                    },
                    |quote| {
                        let asks = if row.probably { "probably asks" } else { "asks" };
                        format!(
                            "The {noun} \u{201c}{title}\u{201d}{cite} {asks}: \u{201c}{quote}\u{201d}"
                        )
                    },
                ) + &waited,
            );
            continue;
        }
        let (one, many) = need_words(row, now_ms);
        let key = (noun, one, many);
        match groups.iter_mut().find(|(k, _)| *k == key) {
            Some((_, titles)) => titles.push(format!("{title}\u{201d}{cite}")),
            None => groups.push((key, vec![format!("{title}\u{201d}{cite}")])),
        }
    }
    let mut also: Vec<String> = Vec::new();
    for noun in kinds_in_order(&asks_rest) {
        let n = asks_rest.iter().filter(|k| **k == noun).count();
        let more = if asks_named > 0 { " more" } else { "" };
        also.push(if n == 1 {
            format!("1{more} {noun} is waiting on you")
        } else {
            format!("{n}{more} {noun}s are waiting on you")
        });
    }
    for ((noun, one, many), titles) in groups {
        let all = titles.len();
        let room = NEEDS_NAMED.min(NEEDS_TOLD.saturating_sub(told));
        if room == 0 {
            also.push(if all == 1 {
                format!("1 {noun} {one}")
            } else {
                format!("{all} {noun}s {many}")
            });
            continue;
        }
        let quoted: Vec<String> = titles
            .iter()
            .take(room)
            .map(|t| format!("\u{201c}{t}"))
            .collect();
        told += quoted.len();
        let rest = all - quoted.len();
        said.push(match (quoted.as_slice(), rest) {
            ([only], 0) => format!("The {noun} {only} {one}."),
            ([head @ .., last], 0) => {
                format!("{all} {noun}s {many}: {} and {last}.", head.join(", "))
            }
            (named, _) => format!(
                "{all} {noun}s {many}: {} and {rest} more.",
                named.join(", ")
            ),
        });
    }
    if let Some((last, head)) = also.split_last() {
        said.push(if head.is_empty() {
            format!("Also, {last}.")
        } else {
            format!("Also, {} and {last}.", head.join(", "))
        });
    }
    format!(
        "What needs you now (read by code, complete): {}",
        said.join(" ")
    )
}

/// The distinct nouns of `nouns`, first seen first.
fn kinds_in_order<'a>(nouns: &[&'a str]) -> Vec<&'a str> {
    let mut out: Vec<&str> = Vec::new();
    for noun in nouns {
        if !out.contains(noun) {
            out.push(noun);
        }
    }
    out
}

/// What needs the user now (the needs line's records, at most 8): the
/// rows a "what needs me" answer shows under it.
#[must_use]
pub fn needs_rows(
    reads: &dyn crate::features::ai::tools::reads::Reads,
    last_messages: bool,
) -> Vec<crate::features::bot::dto::BotRowInfo> {
    let mut rows = needing(reads, last_messages);
    rows.truncate(8);
    rows
}

/// Every record whose state waits on the user, sessions first, an asking
/// session with what it asks ([`waiting_on`]).
pub(crate) fn needing(
    reads: &dyn crate::features::ai::tools::reads::Reads,
    last_messages: bool,
) -> Vec<crate::features::bot::dto::BotRowInfo> {
    let Ok(world) = reads.world() else {
        return Vec::new();
    };
    world
        .sessions
        .iter()
        .chain(&world.tasks)
        .chain(&world.accounts)
        .chain(&world.pools)
        .filter(|row| super::StateArg::NeedsYou.holds(row))
        .cloned()
        .map(|mut row| {
            if row.quote.is_none() {
                row.quote = waiting_on(reads, &row, last_messages);
            }
            row
        })
        .collect()
}

/// The most characters of what an asking session asks.
const ASKS_MAX: usize = 160;

/// 0.5.6 (the gate: the model reopened an asking session to learn what it
/// asks): what a session asking the user waits on, its agent's last turn:
/// the question it ends on, else its last sentence, short. Only while
/// Last messages is on, and none when the guard removed anything (agent
/// words are quoted data, never an order).
#[must_use]
pub fn waiting_on(
    reads: &dyn crate::features::ai::tools::reads::Reads,
    row: &crate::features::bot::dto::BotRowInfo,
    last_messages: bool,
) -> Option<String> {
    use crate::features::bot::dto::BotState;
    said_in(reads, row, last_messages, &[BotState::AsksYou])
}

/// A session's last words while it is in one of `states` and Last
/// messages is on: what an asking one asks ([`waiting_on`]), what a
/// finished one said last (0.5.7, the control run, must 11: the finished
/// line had no words, so "14 tests pass" never reached the prompt).
#[must_use]
pub fn said_in(
    reads: &dyn crate::features::ai::tools::reads::Reads,
    row: &crate::features::bot::dto::BotRowInfo,
    last_messages: bool,
    states: &[crate::features::bot::dto::BotState],
) -> Option<String> {
    let session = row.kind == crate::features::bot::dto::BotRowKind::Session;
    if !last_messages || !session || !row.state.is_some_and(|s| states.contains(&s)) {
        return None;
    }
    last_said(reads, &row.id)
}

/// A session's agent's last turn, guarded: the question it ends on, else
/// its last sentence, with the one before when both fit; none when the
/// guard removed anything (agent words are quoted data, never an order).
fn last_said(reads: &dyn crate::features::ai::tools::reads::Reads, id: &str) -> Option<String> {
    let turns = reads.session_turns(id, 2, true).ok().flatten()?;
    let said = turns
        .iter()
        .rev()
        .find(|t| t.speaker == "assistant" && !t.words.trim().is_empty())?;
    let guarded = crate::features::bot::guard::guard(&said.words);
    if !guarded.removed.is_empty() {
        return None;
    }
    let text = guarded
        .cleaned
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let mut parts: Vec<&str> = Vec::new();
    let mut start = 0;
    for (at, c) in text.char_indices() {
        let end = at + c.len_utf8();
        if matches!(c, '.' | '!' | '?') && (end == text.len() || text[end..].starts_with(' ')) {
            parts.push(text[start..end].trim());
            start = end;
        }
    }
    if start < text.len() {
        parts.push(text[start..].trim());
    }
    let at = parts
        .iter()
        .rposition(|p| p.ends_with('?'))
        .or_else(|| parts.len().checked_sub(1))?;
    // The sentence before it too, when both fit: "Should I run it?" says
    // what "it" is only after "I drafted the migration."
    let picked = match at
        .checked_sub(1)
        .map(|before| format!("{} {}", parts[before], parts[at]))
    {
        Some(both) if both.chars().count() <= ASKS_MAX => both,
        _ => parts[at].to_owned(),
    };
    let mut short: String = picked.chars().take(ASKS_MAX).collect();
    if picked.chars().count() > ASKS_MAX {
        short.push('\u{2026}');
    }
    (!short.is_empty()).then_some(short)
}

/// A record kind's noun in Bot's words ("session", "account").
pub(crate) fn kind_noun(kind: crate::features::bot::dto::BotRowKind) -> &'static str {
    use crate::features::bot::dto::BotRowKind;
    match kind {
        BotRowKind::Session => "session",
        BotRowKind::Task => "task",
        BotRowKind::Account => "account",
        BotRowKind::Pool => "pool",
        _ => "record",
    }
}

#[cfg(test)]
mod card_tests {
    /// J22's follow-up: with every kind the registry holds, at its widest
    /// (four-digit counts, both beside-counts), the card still fits the
    /// 200-token share the smaller context gives it.
    #[test]
    fn the_card_with_every_kind_fits_its_share() {
        use crate::features::ai::kinds::KINDS;
        let said: Vec<String> = KINDS
            .iter()
            .map(|spec| match spec.key {
                "sessions" => "sessions 9999 (9999 open)".to_owned(),
                "tasks" => "tasks 9999 (9999 blocked)".to_owned(),
                key => format!("{key} 9999"),
            })
            .collect();
        let lines: Vec<String> = said.chunks(4).map(|c| c.join(" \u{b7} ")).collect();
        let tokens = crate::features::ai::run::estimate(&lines.join("\n"));
        assert!(tokens <= 180, "the card takes {tokens} tokens");
    }
}

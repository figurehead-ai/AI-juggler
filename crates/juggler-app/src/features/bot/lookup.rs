//! The look-up (AJ-E3805): a question read by code, run over the records,
//! and the rows that answer it, each its own source. Pure: the same
//! question over the same records gives the same rows.
//!
//! - **The scope rides on the question** (D-136 point 3): with a chip,
//!   only that session, App, project, pool or Account is looked at.
//! - **A subject is matched, never guessed:** every word the question
//!   names must be in one record's names. Nothing holds them: "I don't
//!   know", with the nearest screen, never a nearby answer.
//! - **What isn't recorded is said so** (test times, test results, costs,
//!   authors), with the nearest record labelled as such.
//! - **States follow the facts:** each row carries its own; the window's
//!   lead counts them one clause per state.

use super::dto::{
    BotLooked, BotRowInfo, BotRowKind, BotScope, BotScopeKind, BotShortcut, BotState, BotTally,
    BotUnknown,
};
use super::question::{Reading, When};
use super::world::World;

/// The records `text` asks about, looked up now and kept nowhere: the
/// public entry for Search (⌘K, AJ-E3824, D-144), which shows the rows
/// themselves, while Bot's AI uses the same look-up only to ground and
/// cite its answers. Nothing is written: no turn, no memory, no log.
///
/// # Errors
///
/// The records can't be read.
pub fn find_records(
    state: &std::sync::Arc<crate::state::AppState>,
    text: &str,
    scope: Option<&BotScope>,
) -> crate::error::AppResult<Found> {
    let world = super::world::gather(state)?;
    Ok(look_up(&super::question::read(text), &world, scope))
}

/// The most rows an answer shows (ADR-0034 §6.2).
pub const SHOWN: usize = 8;

/// What a look-up found.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    /// The rows, at most [`SHOWN`].
    pub rows: Vec<BotRowInfo>,
    /// How many matched.
    pub total: u32,
    /// Every match counted by kind and state (the lead's numbers).
    pub tallies: Vec<BotTally>,
    /// Why Bot doesn't know, if it doesn't.
    pub unknown: Option<BotUnknown>,
    /// The nearest screen.
    pub shortcut: Option<BotShortcut>,
    /// What it looked at.
    pub looked: BotLooked,
}

fn in_scope(row: &BotRowInfo, scope: &BotScope) -> bool {
    match scope.kind {
        BotScopeKind::Session => row.kind == BotRowKind::Session && row.id == scope.id,
        BotScopeKind::App => {
            row.kind == BotRowKind::Session
                && (scope.sessions.contains(&row.id)
                    || row.app_id.as_deref() == Some(scope.id.as_str()))
        }
        BotScopeKind::Project => {
            row.kind != BotRowKind::Account && row.project_id.as_deref() == Some(scope.id.as_str())
        }
        BotScopeKind::Pool => {
            row.kind == BotRowKind::Task && row.pool_id.as_deref() == Some(scope.id.as_str())
        }
        BotScopeKind::Account => row.kind == BotRowKind::Account && row.id == scope.id,
    }
}

/// A text's words, lower case (letters and digits of any script): one
/// splitting for names, the guide's questions and the rest of Bot.
pub(crate) fn name_words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// A question's word against a name's: the same, or one the start of
/// the other when both are four letters or more ("login" and "logins").
fn word_matches(asked: &str, name: &str) -> bool {
    asked == name
        || (asked.chars().count() >= 4
            && name.chars().count() >= 4
            && (name.starts_with(asked) || asked.starts_with(name)))
}

/// The words of the names a row is known by ([`super::check::names_of`]),
/// and (0.5.7, class E of the persona bank: "how much room on my claude"
/// was answered "I don't know what claude is") the everyday name of the
/// tool it runs on or signs in to: a provider id's first word ("claude"
/// of `claude-code`, `codex`, `gemini` of `gemini-cli`), never "code".
fn names_of(row: &BotRowInfo) -> Vec<String> {
    let tool = row
        .provider
        .as_deref()
        .and_then(|id| id.split(['-', '_']).next())
        .filter(|word| word.chars().count() >= 3);
    super::check::names_of(row)
        .chain(tool)
        .flat_map(name_words)
        .collect()
}

/// Whether the row holds every subject word in its names.
fn holds(row: &BotRowInfo, subject: &[String]) -> bool {
    let names = names_of(row);
    subject.iter().all(|asked| {
        let asked_words = name_words(asked);
        asked_words
            .iter()
            .all(|a| names.iter().any(|n| word_matches(a, n)))
    })
}

/// 0.5.11 (no keyword routing): a find's words read as names only, by
/// the records' own names (the look-up's match), never as cues: of
/// `query`'s words (its joining words and bare numbers aside), those some
/// record's names hold, then those none holds. A word naming one of the
/// find's own kinds ("sessions", "accounts") is neither: the kinds are
/// its typed argument.
#[must_use]
pub fn named_words(query: &str, world: &World) -> (Vec<String>, Vec<String>) {
    use crate::features::ai::kinds::{Kind, of_word};
    let rows: Vec<&BotRowInfo> = world
        .sessions
        .iter()
        .chain(&world.tasks)
        .chain(&world.accounts)
        .chain(&world.pools)
        .collect();
    super::question::content_words(query)
        .into_iter()
        .filter(|w| {
            !matches!(
                of_word(w),
                Some(Kind::Session | Kind::Task | Kind::Account | Kind::Pool)
            )
        })
        .partition(|w| rows.iter().any(|row| holds(row, std::slice::from_ref(w))))
}

/// 0.5.11: whether `row`'s names hold every word of `subject`, the
/// look-up's own match, for a find by typed arguments.
#[must_use]
pub fn names_hold(row: &BotRowInfo, subject: &[String]) -> bool {
    holds(row, subject)
}

/// The window a time word names, as `[from, to)`: the tools' own
/// windows ([`super::tools::Since::bounds`], one reckoning of a day and a
/// week), open-ended but yesterday.
fn window(when: When, now_ms: i64, offset_hours: i64) -> Option<(i64, i64)> {
    use super::tools::Since;
    let since = match when {
        When::Any => Since::Any,
        When::Today => Since::Today,
        When::Yesterday => Since::Yesterday,
        When::ThisWeek => Since::ThisWeek,
    };
    let (from, to) = since.bounds(now_ms, offset_hours)?;
    Some((
        from,
        if when == When::Yesterday {
            to
        } else {
            i64::MAX
        },
    ))
}

/// The order rows are shown in: what needs you first, then the most
/// recent.
const fn rank(state: Option<BotState>) -> u8 {
    match state {
        Some(BotState::AsksYou) => 0,
        Some(BotState::Stuck) => 1,
        Some(BotState::Limit) => 2,
        Some(BotState::Failed) => 3,
        Some(BotState::Blocked) => 4,
        Some(BotState::InReview) => 5,
        Some(BotState::Working) => 6,
        Some(BotState::Idle) => 7,
        Some(BotState::Finished) => 8,
        Some(BotState::Done) => 9,
        Some(BotState::Ended) => 10,
        _ => 11,
    }
}

fn shortcut_for(reading: &Reading) -> BotShortcut {
    if reading.unknown == Some(BotUnknown::Costs) {
        BotShortcut::Usage
    } else if reading.kinds.accounts {
        BotShortcut::Runway
    } else if reading.states.iter().any(|s| s.level() >= 1) {
        BotShortcut::NeedsMe
    } else if reading.states.contains(&BotState::Working) {
        BotShortcut::Running
    } else {
        BotShortcut::FinishedToday
    }
}

fn looked(reach: &str, scope: Option<BotScope>) -> BotLooked {
    BotLooked {
        reach: reach.to_owned(),
        scope,
        memories: 0,
        run: None,
        steps: None,
        records: None,
        counted: None,
    }
}

/// The rows a question may be about: the kinds it names (sessions and
/// tasks when it names none), within the chip.
fn candidates<'w>(
    reading: &Reading,
    world: &'w World,
    scope: Option<&BotScope>,
) -> Vec<&'w BotRowInfo> {
    let kinds = reading.kinds;
    let mut pool: Vec<&BotRowInfo> = Vec::new();
    if kinds.accounts && !kinds.sessions && !kinds.tasks && !kinds.pools {
        pool.extend(&world.accounts);
    } else {
        if kinds.sessions || !kinds.any() {
            pool.extend(&world.sessions);
        }
        // 0.5.5 J21: a pool is its own kind; its tasks come with it.
        if kinds.pools {
            pool.extend(&world.pools);
        }
        if kinds.tasks || kinds.pools || !kinds.any() {
            pool.extend(&world.tasks);
        }
        if kinds.accounts || scope.is_some_and(|s| s.kind == BotScopeKind::Account) {
            pool.extend(&world.accounts);
        }
    }
    if let Some(scope) = scope {
        pool.retain(|row| in_scope(row, scope));
    }
    // 0.5.11 (the maintainer's ruling: Bot's counts match the screens): a
    // count, or a whole list, is of what its screen lists; a record its
    // screen leaves out (an archived session, a forgotten project's, one
    // in an app turned off) is found by its name or its time only.
    if reading.count {
        pool.retain(|row| row.unlisted.is_none());
    }
    pool
}

/// 0.5.2 G59: a chip on one record (a session, an Account: the post's
/// own, by its key) is what the question is about: its words name no
/// other record to match, so none of them leaves it out. Ask Bot from a
/// post sent the post's sentence as the question, and its words, matched
/// as names, found nothing ("Nothing matches “post claude code cli …”").
fn of_scope(reading: &Reading, scope: Option<&BotScope>) -> Option<Reading> {
    scope
        .filter(|s| matches!(s.kind, BotScopeKind::Session | BotScopeKind::Account))
        .filter(|_| !reading.subject.is_empty())
        .map(|_| Reading {
            subject: Vec::new(),
            ..reading.clone()
        })
}

/// 0.5.2 G58 (RW1 F-RW2-11): at most `room` of `rows`, in their order,
/// each tool (Claude Code, Codex, …) not among `shown` first, its first
/// row, then the rest in order: with four of AI Juggler's Claude Code
/// sessions newer than two Codex threads, "what are my sessions" named no
/// Codex thread at all.
fn each_tool_kept<'w>(
    rows: Vec<&'w BotRowInfo>,
    shown: &[&BotRowInfo],
    room: usize,
) -> Vec<&'w BotRowInfo> {
    let mut tools: Vec<Option<&str>> = shown.iter().map(|r| r.provider.as_deref()).collect();
    let mut taken = 0;
    let mut picked: Vec<bool> = rows
        .iter()
        .map(|row| {
            let tool = row.provider.as_deref();
            let first = taken < room && !tools.contains(&tool);
            if first {
                tools.push(tool);
                taken += 1;
            }
            first
        })
        .collect();
    for flag in &mut picked {
        if taken < room && !*flag {
            *flag = true;
            taken += 1;
        }
    }
    rows.into_iter()
        .zip(picked)
        .filter_map(|(row, kept)| kept.then_some(row))
        .collect()
}

/// The question names Accounts and no other kind of record.
const fn accounts_only(reading: &Reading) -> bool {
    let kinds = reading.kinds;
    kinds.accounts && !kinds.sessions && !kinds.tasks && !kinds.pools
}

/// The question over the records.
#[must_use]
pub fn look_up(reading: &Reading, world: &World, scope: Option<&BotScope>) -> Found {
    let scoped = of_scope(reading, scope);
    let reading = scoped.as_ref().unwrap_or(reading);
    let accounts_only = accounts_only(reading);
    // AJ-E3829: an Accounts question whose other words name no Account is
    // asked of every Account ("which accounts are out of usage" answered
    // "Nothing matches “out”" in 0.5.3).
    let unnamed = (accounts_only
        && scope.is_none()
        && reading.unknown.is_none()
        && !reading.subject.is_empty()
        && !world
            .accounts
            .iter()
            .any(|row| holds(row, &reading.subject)))
    .then(|| Reading {
        subject: Vec::new(),
        ..reading.clone()
    });
    let reading = unnamed.as_ref().unwrap_or(reading);
    let pool = candidates(reading, world, scope);
    // An Account named by name answers "how much of Work did I use".
    let subject = &reading.subject;
    let mut matched: Vec<&BotRowInfo> = if subject.is_empty() {
        pool.clone()
    } else {
        let mut hit: Vec<&BotRowInfo> = pool
            .iter()
            .copied()
            .filter(|row| holds(row, subject))
            .collect();
        if hit.is_empty() && scope.is_none() && !accounts_only {
            hit = world
                .accounts
                .iter()
                .filter(|row| holds(row, subject))
                .collect();
        }
        hit
    };
    let reach_scope = scope.cloned();
    let reach = if reach_scope.is_some() {
        "scope"
    } else if accounts_only {
        "accounts"
    } else {
        "everything"
    };
    // The subject's own record, for "Looked at" and the nearest record.
    let subject_scope = (!subject.is_empty() && reach_scope.is_none())
        .then(|| subject_named(&matched, subject))
        .flatten();
    if let Some(unknown) = reading.unknown {
        matched.truncate(1);
        let nearest: Vec<BotRowInfo> = matched.into_iter().cloned().collect();
        let reach = if subject_scope.is_some() {
            "subject"
        } else {
            reach
        };
        return Found {
            total: u32::try_from(nearest.len()).unwrap_or(0),
            tallies: Vec::new(),
            rows: nearest,
            unknown: Some(unknown),
            shortcut: Some(shortcut_for(reading)),
            looked: looked(reach, subject_scope.or(reach_scope)),
        };
    }
    if !subject.is_empty() && matched.is_empty() {
        return Found {
            rows: Vec::new(),
            total: 0,
            tallies: Vec::new(),
            unknown: Some(BotUnknown::NothingFound),
            shortcut: Some(shortcut_for(reading)),
            looked: looked("searched", reach_scope),
        };
    }
    let answer = narrow(reading, world, scope, matched, accounts_only);
    let total = u32::try_from(answer.len()).unwrap_or(u32::MAX);
    let tallies = tally(&answer);
    let rows = answer.into_iter().take(SHOWN).cloned().collect();
    let reach = if subject_scope.is_some() {
        "subject"
    } else {
        reach
    };
    Found {
        rows,
        total,
        tallies,
        unknown: None,
        shortcut: None,
        looked: looked(reach, subject_scope.or(reach_scope)),
    }
}

/// The most nearest records an answer gets when nothing is in the state
/// asked about (G15): few, so a short answer can name each one.
pub const NEAREST: usize = 3;

/// Every matched row counted by kind and state, in first-seen order.
pub(crate) fn tally(answer: &[&BotRowInfo]) -> Vec<BotTally> {
    let mut out: Vec<BotTally> = Vec::new();
    for row in answer {
        match out
            .iter_mut()
            .find(|c| c.kind == row.kind && c.state == row.state)
        {
            Some(c) => c.n = c.n.saturating_add(1),
            None => out.push(BotTally {
                kind: row.kind,
                state: row.state,
                n: 1,
            }),
        }
    }
    out
}

/// G18: a state "needs me" asks about: for a session, Home's Needs you
/// (its `need`) decides, never the state alone (a parked limit is calm);
/// G37: for a task too (in review, or a change held for the user: a
/// blocked task waits on another task, not on the user).
const fn needs_state(state: Option<BotState>) -> bool {
    matches!(
        state,
        Some(
            BotState::AsksYou
                | BotState::Stuck
                | BotState::Limit
                | BotState::Blocked
                | BotState::InReview
        )
    )
}

/// Whether "needs me" is read of `row` by Home's rule (its `need`): a
/// session (G18) or a task (G37).
fn by_need(row: &BotRowInfo) -> bool {
    matches!(row.kind, BotRowKind::Session | BotRowKind::Task)
}

/// The matched rows narrowed by the question's states and time, in the
/// order they are shown.
fn narrow<'w>(
    reading: &Reading,
    world: &World,
    scope: Option<&BotScope>,
    matched: Vec<&'w BotRowInfo>,
    accounts_only: bool,
) -> Vec<&'w BotRowInfo> {
    let subject = &reading.subject;
    let by_subject = !subject.is_empty();
    let mut answer: Vec<&BotRowInfo> = matched.clone();
    if !reading.states.is_empty() {
        answer.retain(|row| {
            row.kind == BotRowKind::Account
                || (reading.needs && by_need(row) && row.need.is_some())
                || (!(reading.needs && by_need(row) && needs_state(row.state))
                    && row.state.is_some_and(|s| reading.states.contains(&s)))
        });
    }
    if let Some((from, to)) = window(reading.when, world.now_ms, world.offset_hours) {
        answer.retain(|row| {
            row.kind == BotRowKind::Account || row.at_ms.is_some_and(|at| at >= from && at < to)
        });
    }
    // A named record whose state isn't the one asked about still answers
    // the question ("Is the login redirect stuck?": it finished).
    if answer.is_empty() && by_subject {
        answer = matched;
    }
    // 0.5.5 J16: a count is of every match, never only what is open.
    if !by_subject
        && !reading.count
        && reading.states.is_empty()
        && reading.when == When::Any
        && scope.is_none()
        && !accounts_only
    {
        // "What's going on?": what is open now, never every past session.
        let open = |row: &&BotRowInfo| super::tools::StateArg::Open.holds(row);
        let mut recent: Vec<&BotRowInfo> = answer
            .iter()
            .copied()
            .filter(|row| row.kind == BotRowKind::Session && !open(row) && row.state.is_some())
            .collect();
        answer.retain(open);
        // 0.5.2 G45 (G15's bound): "what are my sessions" names the open
        // ones first, then the most recent others, a few (none open: the
        // nearest records, G15's note).
        if reading.kinds.sessions && !answer.is_empty() {
            recent.sort_by_key(|row| std::cmp::Reverse(row.at_ms.unwrap_or(0)));
            let room = SHOWN.saturating_sub(answer.len()).min(NEAREST);
            let mut open_first: Vec<&BotRowInfo> = std::mem::take(&mut answer);
            open_first
                .sort_by_key(|row| (rank(row.state), std::cmp::Reverse(row.at_ms.unwrap_or(0))));
            let kept = each_tool_kept(recent, &open_first, room);
            open_first.extend(kept);
            return open_first;
        }
    }
    if reading.most_room || accounts_only {
        answer.sort_by_key(|row| (row.used_percent.unwrap_or(101), row.title.to_lowercase()));
    } else {
        answer.sort_by_key(|row| (rank(row.state), std::cmp::Reverse(row.at_ms.unwrap_or(0))));
    }
    answer
}

/// The record the question's words name, as a scope for "Looked at":
/// one row named by its own name, or a project every match is in.
fn subject_named(matched: &[&BotRowInfo], subject: &[String]) -> Option<BotScope> {
    let own: Vec<&&BotRowInfo> = matched
        .iter()
        .filter(|row| {
            let names = name_words(&row.title);
            subject.iter().all(|a| {
                name_words(a)
                    .iter()
                    .all(|w| names.iter().any(|n| word_matches(w, n)))
            })
        })
        .collect();
    if let [row] = own.as_slice()
        && row.kind != BotRowKind::Task
    {
        return Some(BotScope {
            kind: if row.kind == BotRowKind::Account {
                BotScopeKind::Account
            } else {
                BotScopeKind::Session
            },
            id: row.id.clone(),
            name: row.title.clone(),
            sessions: Vec::new(),
        });
    }
    let project = matched
        .first()
        .and_then(|row| row.project.clone().zip(row.project_id.clone()))?;
    let names = name_words(&project.0);
    let all_in = matched
        .iter()
        .all(|row| row.project_id.as_deref() == Some(project.1.as_str()));
    let project_named = subject
        .iter()
        .all(|a| names.iter().any(|n| word_matches(a, n)));
    (all_in && project_named).then(|| BotScope {
        kind: BotScopeKind::Project,
        id: project.1,
        name: project.0,
        sessions: Vec::new(),
    })
}

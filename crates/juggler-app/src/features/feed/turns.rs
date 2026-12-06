//! AJ-E3705 (0.5.3): each turn's end, and what the turn was, read from
//! its conversation's own transcript: the request, the agent's words, its
//! calls and its tests ([`FeedTurnInfo`]). One reading serves every post
//! about a transcript: another app's conversation (the Claude app's Code
//! tab, the Codex app, a terminal the user opened) and AI Juggler's own
//! sessions alike, through the readers the turn review and the feed's
//! summary use (`review::turn`, `feed::line::assemble`; the page's
//! last-messages reader underneath, redacted).
//!
//! **Gates.** Read only for a tool whose adapter declares the turn ends of
//! that kind of App (`review::read::sees_turn_ends`) and only while Last
//! messages is on (the agent's words are read): off, nothing is read and
//! what was kept is dropped.
//!
//! **Speed** (instant-and-paged). A transcript is read from its end (the
//! last-messages reader's windows: 256 KB first, never the whole file),
//! kept by its stamp (size and modification time), and when it grew only
//! what was appended is parsed (AJ-E805 R3: the reading goes on,
//! [`Following`], holding its turns from the newest turn end's request
//! on; a file written over, replaced or shorter is read again from its
//! end; a store's conversation is read again from its newest request on).
//! A page spends at most [`PAGE_BUDGET`] on transcripts it hasn't read;
//! past it, the rest are told without their facts until a later read
//! finds them kept. Kept in memory only, never written anywhere.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use juggler_adapters::turn_changes::SLACK_MS;

use super::dto::{FeedItemInfo, FeedTasksInfo, FeedToolInfo, FeedTurnInfo};
use crate::features::bot::guard::guard;
use crate::features::conversations::feed::dto::TurnInfo;
use crate::features::conversations::last_messages::{self, Ask, Following, TURNS_MAX};
use crate::features::digest::rollup::{cap, first_sentence};
use crate::features::review::read::sees_turn_ends;
use crate::features::review::turn::{TurnRead, ends_in, not_done_in, read_in, shown};
use crate::state::AppState;

/// The most time a page spends reading transcripts it hasn't read.
pub const PAGE_BUDGET: Duration = Duration::from_millis(250);

/// AJ-E805 R3 (idle CPU, 0.5.3): while its session works, a transcript's
/// newest turn is open (its post comes when it ends), and the file grows
/// with every step: read again from the turn's request on at every page,
/// it cost the feed 200 to 650 ms a page (0.5.2's page: 48 ms), growing
/// with the turn (`docs/qa/evidence/AJ-E805/idle-0.5.3.md`). So while it
/// works its transcript is read at most this often (a new request that
/// ends the turn before it is told within it), and at once when it stops.
pub const AT_WORK_EVERY: Duration = Duration::from_secs(60);

/// The most transcripts kept.
const KEPT_MAX: usize = 256;

/// The most turn ends told of one transcript (its newest).
pub const ENDS_MAX: usize = 24;

/// A request's words kept, at most.
const REQUEST_MAX: usize = 200;

/// The reply's first sentence kept, at most.
const SAID_MAX: usize = 240;

/// A failed command kept, at most.
const COMMAND_MAX: usize = 120;

/// One turn's end in a transcript.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TurnEnd {
    /// Where its request starts in the file: the turn, as a key (it stays
    /// while the turn grows).
    pub offset: u64,
    /// When the agent's last answer in it was written, epoch ms.
    pub at_ms: i64,
    /// Nothing came after it: the transcript's last turn.
    pub last: bool,
    /// It ends on the agent's words (a turn at work ends on its calls).
    pub on_words: bool,
    /// What the turn was (left unread while [`Self::pending`]).
    pub facts: FeedTurnInfo,
    /// AJ-E805 R3: its facts aren't read yet. The transcript's last turn
    /// ending on its calls is at work: no post tells it, and reading what
    /// it was at every page cost the feed 16 to 50 ms a working session
    /// (its words, calls and tests, all of the open turn), growing with
    /// the turn. A post that asks for it reads them then ([`attach`]).
    pub pending: bool,
}

impl TurnEnd {
    /// It ended: another request came after it, or it ends on the
    /// agent's words while its conversation isn't at work (`at_work`: the
    /// index's live look says working or asking).
    #[must_use]
    pub const fn ended(&self, at_work: bool) -> bool {
        // 0.5.5 J18: a turn the tool stopped at a limit ended there, even
        // while its app still reads as at work.
        !self.last || (self.on_words && (!at_work || self.facts.limit.is_some()))
    }
}

/// A page's time for reading transcripts it hasn't read.
#[derive(Clone, Copy, Debug)]
pub struct Budget {
    started: Instant,
    limit: Duration,
}

impl Budget {
    /// A page's: [`PAGE_BUDGET`] from now.
    #[must_use]
    pub fn page() -> Self {
        Self::of(PAGE_BUDGET)
    }

    /// `limit` from now.
    #[must_use]
    pub fn of(limit: Duration) -> Self {
        Self {
            started: Instant::now(),
            limit,
        }
    }

    fn left(&self) -> bool {
        self.started.elapsed() < self.limit
    }
}

/// The most transcripts whose reading goes on ([`Following`]) at once:
/// the ones read most lately (a working session's, read at every page),
/// each holding only its newest turns.
const FOLLOWS_MAX: usize = 48;

struct Kept {
    stamp: String,
    len: u64,
    ends: Arc<Vec<TurnEnd>>,
    /// When it was read.
    read: Instant,
    /// AJ-E805 R3: its reading, to go on from when the file grows: its
    /// turns from its newest turn end's request on.
    following: Option<Box<Following>>,
}

/// What was kept of a transcript, without its reading.
struct Was {
    len: u64,
    ends: Arc<Vec<TurnEnd>>,
}

static KEPT: LazyLock<Mutex<HashMap<PathBuf, Kept>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// What a file is now: its stamp and its length.
fn now_of(path: &Path) -> Option<(String, u64)> {
    let stamp = juggler_adapters::last_turns::stamp(path).ok()?;
    let len = stamp.split(':').next()?.parse().ok()?;
    Some((stamp, len))
}

/// The turn ends of the transcript at `path` as last read, when the file
/// hasn't changed since (nothing is read).
#[must_use]
pub fn kept(path: &Path) -> Option<Arc<Vec<TurnEnd>>> {
    let (stamp, _) = now_of(path)?;
    let kept = KEPT.lock().ok()?;
    kept.get(path)
        .filter(|was| was.stamp == stamp)
        .map(|was| Arc::clone(&was.ends))
}

/// The tests that turn Last messages off forget what every other test
/// kept (it is one memory): they hold this for writing, the tests that
/// count what a read parses hold it for reading.
#[cfg(test)]
pub(crate) static FORGETTING: std::sync::RwLock<()> = std::sync::RwLock::new(());

/// Forgets every transcript read (Last messages turned off, the cache
/// cleared: `feed::excerpts`).
pub fn forget() {
    if let Ok(mut kept) = KEPT.lock() {
        kept.clear();
    }
}

/// AJ-E3708: the bytes of words the kept reads hold (each turn's request,
/// excerpt, question and lead), for the cache's size.
#[must_use]
pub fn kept_bytes() -> usize {
    let words = |facts: &FeedTurnInfo| {
        [
            &facts.request,
            &facts.excerpt,
            &facts.excerpt_failed,
            &facts.question,
            &facts.said,
            &facts.not_done,
            &facts.failed_command,
        ]
        .iter()
        .map(|text| text.as_ref().map_or(0, String::len))
        .sum::<usize>()
    };
    KEPT.lock().map_or(0, |kept| {
        kept.values()
            .flat_map(|was| was.ends.iter())
            .map(|end| words(&end.facts))
            .sum()
    })
}

/// Whether a read of the transcript at `path` is kept (a test's own
/// transcript: other tests keep theirs at the same time).
#[cfg(test)]
pub(crate) fn kept_of(path: &Path) -> bool {
    KEPT.lock().is_ok_and(|kept| kept.contains_key(path))
}

/// AJ-E3708: the turn-end hook's words came for the transcript at
/// `path`: what was kept of it is let go, so its next read quotes them
/// (once per turn end of a session launched with reports; read from the
/// file's end, within the page's budget).
pub fn reread(path: &Path) {
    if let Ok(mut kept) = KEPT.lock() {
        let real = path.canonicalize().ok();
        kept.retain(|at, _| !(at == path || real.as_deref().is_some_and(|real| at == real)));
    }
}

/// The turn ends of the transcript at `path`, oldest first, at most
/// [`ENDS_MAX`]: kept while the file is unchanged; when it grew, only
/// what was appended is read (the reading goes on, [`Following`]; a
/// store's conversation is read again from its newest request on); else
/// read from its end, while `budget` lasts. `None` when it can't be read
/// (gone, stored compressed, no turns) or the budget is spent.
#[must_use]
pub fn ends_of(path: &Path, budget: &Budget) -> Option<Arc<Vec<TurnEnd>>> {
    ends_while(path, budget, false)
}

/// [`ends_of`], for a conversation `at_work` (its live look says working
/// or asking): what was read stands while its newest turn is still the
/// open one it read and [`AT_WORK_EVERY`] hasn't passed (that turn isn't
/// told while it works; the turns before it are as read).
#[must_use]
pub fn ends_while(path: &Path, budget: &Budget, at_work: bool) -> Option<Arc<Vec<TurnEnd>>> {
    let (stamp, len) = now_of(path)?;
    let (was, following) = {
        let mut kept = KEPT.lock().ok()?;
        match kept.get_mut(path) {
            Some(was)
                if was.stamp == stamp
                    || (at_work
                        && len > was.len
                        && was.ends.last().is_some_and(|end| end.last)
                        && was.read.elapsed() < AT_WORK_EVERY) =>
            {
                return Some(Arc::clone(&was.ends));
            }
            _ if !budget.left() => return None,
            Some(was) => (
                Some(Was {
                    len: was.len,
                    ends: Arc::clone(&was.ends),
                }),
                was.following.take(),
            ),
            None => (None, None),
        }
    };
    let store = juggler_adapters::stored_turns::is_store(path);
    let read = match (was, following) {
        (Some(was), Some(following)) if len > was.len => followed(path, &was, following),
        // A store's session grows by its parts too, its message count
        // the same.
        (Some(was), None) if len > was.len || (store && len >= was.len) => grown(path, &was),
        _ => None,
    };
    let (ends, following) = read.or_else(|| whole_following(path))?;
    if let Ok(mut kept) = KEPT.lock() {
        if kept.len() >= KEPT_MAX && !kept.contains_key(path) {
            kept.clear();
        }
        if following.is_some() {
            make_room(&mut kept, path);
        }
        kept.insert(
            path.to_path_buf(),
            Kept {
                stamp,
                len,
                ends: Arc::clone(&ends),
                read: Instant::now(),
                following,
            },
        );
    }
    Some(ends)
}

/// Room for a reading of `path`: at most [`FOLLOWS_MAX`] are kept, the
/// one read longest ago let go first.
fn make_room(kept: &mut HashMap<PathBuf, Kept>, path: &Path) {
    let mut others: Vec<&mut Kept> = kept
        .iter_mut()
        .filter(|(at, was)| at.as_path() != path && was.following.is_some())
        .map(|(_, was)| was)
        .collect();
    if others.len() < FOLLOWS_MAX {
        return;
    }
    if let Some(oldest) = others.iter_mut().min_by_key(|was| was.read) {
        oldest.following = None;
    }
}

/// What was read, and the reading that goes on from it.
type Reading = (Arc<Vec<TurnEnd>>, Option<Box<Following>>);

/// The transcript's last turns, read from its end (the tests' reference).
#[cfg(test)]
fn whole(path: &Path) -> Option<Vec<TurnEnd>> {
    whole_following(path).map(|(ends, _)| ends.as_ref().clone())
}

/// [`whole`], with the reading that goes on from it.
fn whole_following(path: &Path) -> Option<Reading> {
    let (page, following) = last_messages::read_following(
        path,
        &Ask {
            max: Some(TURNS_MAX),
            ..Ask::default()
        },
    );
    let mut ends = ends_from(path, shown(&page).ok()?);
    keep_newest(&mut ends);
    Some(trimmed(ends, following))
}

/// The ends, and the reading cut to the newest one's request on (the
/// turns before it stand as told).
fn trimmed(ends: Vec<TurnEnd>, following: Option<Following>) -> Reading {
    let following = following.map(|mut following| {
        if let Some(end) = ends.last() {
            following.keep_from(end.offset);
        }
        Box::new(following)
    });
    (Arc::new(ends), following)
}

/// AJ-E805 R3: a grown transcript whose reading goes on: what was kept
/// before the reading's first turn, and every turn from it, fed only what
/// was appended. `None` when the file isn't read on, or the reading no
/// longer starts at the newest end's request (its bound let it go): read
/// it whole.
fn followed(path: &Path, was: &Was, mut following: Box<Following>) -> Option<Reading> {
    let Some(page) = last_messages::read_on(path, &mut following)? else {
        // No line came whole since: the turns are as they were.
        return Some((Arc::clone(&was.ends), Some(following)));
    };
    let turns = shown(&page).ok()?;
    let first = turns.first()?.offset;
    if was.ends.last().is_some_and(|end| end.offset != first) {
        return None;
    }
    let mut ends: Vec<TurnEnd> = was
        .ends
        .iter()
        .filter(|end| end.offset < first)
        .cloned()
        .collect();
    ends.extend(ends_from(path, turns));
    keep_newest(&mut ends);
    let (ends, following) = trimmed(ends, Some(*following));
    Some((ends, following))
}

/// A grown transcript with no reading kept (a store's conversation, or
/// one let go): what was kept before its newest request, and every turn
/// from that request on, read forward, the reading kept to go on from.
/// `None` when the read doesn't start at that request (the file was
/// written over): read it whole.
fn grown(path: &Path, was: &Was) -> Option<Reading> {
    let from = was.ends.last()?.offset;
    let ask = Ask {
        from: Some(from),
        max: Some(TURNS_MAX),
        ..Ask::default()
    };
    let (page, following) = if juggler_adapters::stored_turns::is_store(path) {
        (last_messages::read(Some(path), &ask), None)
    } else {
        last_messages::read_following(path, &ask)
    };
    let turns = shown(&page).ok()?;
    if turns.first().is_none_or(|turn| turn.offset != from) {
        return None;
    }
    let mut ends: Vec<TurnEnd> = was
        .ends
        .iter()
        .filter(|end| end.offset < from)
        .cloned()
        .collect();
    ends.extend(ends_from(path, turns));
    keep_newest(&mut ends);
    Some(trimmed(ends, following))
}

fn keep_newest(ends: &mut Vec<TurnEnd>) {
    let over = ends.len().saturating_sub(ENDS_MAX);
    ends.drain(..over);
}

/// Each turn of a read of the transcript at `path` with its request and
/// an answer, as a turn end; the last one's facts left
/// [`TurnEnd::pending`] while it ends on its calls (at work).
fn ends_from(path: &Path, turns: &[TurnInfo]) -> Vec<TurnEnd> {
    let found = ends_in(turns);
    let times: Vec<Option<i64>> = found.iter().map(|end| turns[end.end].at_ms).collect();
    found
        .iter()
        .enumerate()
        .filter_map(|(n, end)| {
            let pending = end.last && !end.on_words;
            let at_ms = times[n]?;
            let next = times.get(n + 1).copied().flatten();
            Some(TurnEnd {
                offset: turns[end.start].offset,
                at_ms,
                last: end.last,
                on_words: end.on_words,
                facts: if pending {
                    FeedTurnInfo::default()
                } else {
                    facts_from(
                        path,
                        read_in(turns, Some(end.start), end.end),
                        at_ms,
                        next,
                        end.last,
                    )
                },
                pending,
            })
        })
        .collect()
}

/// AJ-E3708: a turn's facts from the sources its adapter declares: the
/// turn-end hook's words in place of the transcript's reply when they
/// came for it, and, for the transcript's newest turn whose calls wrote
/// no task list, the list its tool keeps beside the session.
fn facts_from(
    path: &Path,
    mut turn: TurnRead,
    at_ms: i64,
    next_ms: Option<i64>,
    newest: bool,
) -> FeedTurnInfo {
    // J18: a turn stopped at a limit has no reply: the hook's words for
    // it are the limit's message, never the agent's.
    if turn.limit.is_none()
        && let Some(words) = super::excerpts::hook_words(path, at_ms, next_ms)
    {
        turn.reply = Some(words);
    }
    let mut facts = facts_of(turn);
    if newest && facts.tasks.is_none() {
        facts.tasks = juggler_adapters::task_lists::beside(path).map(FeedTasksInfo::from);
    }
    facts
}

/// The facts of `end`, one of the transcript at `path`'s turn ends: as
/// kept, or, while [`TurnEnd::pending`], read now from the transcript's
/// end and kept with its ends while the file is unchanged.
pub(crate) fn facts_at(path: &Path, end: &TurnEnd) -> Option<FeedTurnInfo> {
    if !end.pending {
        return Some(end.facts.clone());
    }
    let (stamp, _) = now_of(path)?;
    let page = last_messages::read(
        Some(path),
        &Ask {
            max: Some(TURNS_MAX),
            ..Ask::default()
        },
    );
    let turns = shown(&page).ok()?;
    let found = ends_in(turns)
        .into_iter()
        .find(|at| turns[at.start].offset == end.offset)?;
    let facts = facts_from(
        path,
        read_in(turns, Some(found.start), found.end),
        end.at_ms,
        None,
        end.last,
    );
    if let Ok(mut kept) = KEPT.lock()
        && let Some(was) = kept.get_mut(path)
        && was.stamp == stamp
    {
        let mut ends = was.ends.as_ref().clone();
        if let Some(kept_end) = ends
            .iter_mut()
            .find(|at| at.offset == end.offset && at.pending)
        {
            kept_end.facts = facts.clone();
            kept_end.pending = false;
        }
        was.ends = Arc::new(ends);
    }
    Some(facts)
}

/// A turn's facts, through the summary's reading (its words guarded, its
/// tests results first).
#[must_use]
pub fn facts_of(turn: TurnRead) -> FeedTurnInfo {
    let request = turn
        .request
        .as_deref()
        .map(|request| cap(guard(request).cleaned.trim(), REQUEST_MAX))
        .filter(|request| !request.is_empty());
    let runs = turn.runs.clone();
    let limit = turn.limit.clone();
    let view = super::line::assemble(turn, None, false);
    let tests = view.as_ref().map_or_else(
        || runs.tests(None).map(|tests| tests.key().to_owned()),
        |view| view.facts.tests.clone(),
    );
    let said = view
        .as_ref()
        .map(|view| first_sentence(view.reply()))
        .filter(|said| !said.is_empty())
        .map(|said| cap(&said, SAID_MAX));
    let excerpt = view.as_ref().and_then(super::line::plain);
    let failed_command = runs
        .commands
        .last()
        .filter(|(_, failed)| *failed)
        .map(|(command, _)| cap(command, COMMAND_MAX));
    FeedTurnInfo {
        request,
        excerpt_failed: view
            .as_ref()
            .and_then(|view| super::line::plain_as(view, true))
            .filter(|failed| excerpt.as_ref() != Some(failed)),
        excerpt,
        question: view.as_ref().and_then(|view| view.question.clone()),
        said,
        not_done: view
            .as_ref()
            .and_then(|view| not_done_in(view.reply()))
            .map(|words| cap(&words, SAID_MAX)),
        undone: view.as_ref().is_some_and(super::line::TurnView::undone),
        failed_command,
        tests_count: view
            .as_ref()
            .and_then(super::line::tests_count)
            .and_then(|count| u32::try_from(count).ok()),
        tools: runs
            .by_tool
            .iter()
            .map(|(tool, calls)| FeedToolInfo {
                tool: tool.clone(),
                calls: *calls,
            })
            .collect(),
        commands: u32::try_from(runs.commands.len()).unwrap_or(u32::MAX),
        commands_failed: u32::try_from(runs.commands.iter().filter(|(_, failed)| *failed).count())
            .unwrap_or(u32::MAX),
        tests,
        test_runs: runs.test_runs,
        tasks: runs.tasks.map(FeedTasksInfo::from),
        shipped: super::dto::FeedShippedInfo::of(&runs.shipped),
        limit,
    }
}

/// The turn that ended by `until`: the newest end at or before it (the
/// review's rule, `review::turn::read`).
#[must_use]
pub fn at(ends: &[TurnEnd], until: i64) -> Option<&TurnEnd> {
    ends.iter().rev().find(|end| end.at_ms <= until + SLACK_MS)
}

/// Whether each item's App's turn ends are seen: another app's
/// conversation's by its kind (set where it is made, `c:` items), AI
/// Juggler's own sessions as the terminal sessions they are (the review's
/// `locate`).
pub fn mark(state: &AppState, items: &mut [FeedItemInfo]) {
    for item in items.iter_mut() {
        if item.author.kind != "app" || item.id.starts_with("c:") {
            continue;
        }
        if let Some(provider) = item.author.provider.as_deref() {
            item.author.turn_ends = sees_turn_ends(state, provider, false);
        }
    }
}

/// Gives each turn's post of `items` its turn's facts, when its App's
/// turn ends are seen ([`mark`]) and Last messages is on; a post that has
/// them (another app's, read with its turns) is left as it is.
pub fn attach(state: &Arc<AppState>, items: &mut [FeedItemInfo], budget: &Budget) {
    if !last_messages::enabled(state) {
        super::excerpts::forget();
        return;
    }
    let wanted: Vec<usize> = items
        .iter()
        .enumerate()
        .filter(|(_, item)| {
            item.author.turn_ends
                && item.facts.turn.is_none()
                && item.kind != "worked"
                && super::changes::TURN_KINDS.contains(&item.kind.as_str())
        })
        .map(|(at, _)| at)
        .collect();
    if wanted.is_empty() {
        return;
    }
    let sessions = super::changes::session_transcripts(state, wanted.iter().map(|at| &items[*at]));
    for at in wanted {
        let item = &mut items[at];
        let Some(path) = super::changes::path_of(state, item, &sessions) else {
            continue;
        };
        if let Some(ends) = ends_of(&path, budget) {
            item.facts.turn = self::at(&ends, item.at_ms).and_then(|end| facts_at(&path, end));
            // R6c: a turn that ended failed opens on its failure.
            if matches!(item.kind.as_str(), "failed" | "crashed")
                && let Some(turn) = item.facts.turn.as_mut()
                && let Some(failed) = turn.excerpt_failed.take()
            {
                turn.excerpt = Some(failed);
            }
        }
    }
}

#[cfg(test)]
#[path = "turns_tests.rs"]
pub(crate) mod tests;

#[cfg(test)]
#[path = "turns_stored_tests.rs"]
pub(crate) mod stored_tests;

#[cfg(test)]
#[path = "turns_muse_tests.rs"]
mod muse_tests;

#[cfg(test)]
#[path = "turns_limit_tests.rs"]
mod limit_tests;

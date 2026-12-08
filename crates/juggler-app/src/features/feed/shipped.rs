//! AJ-E3706 (`docs/research/home-feed/git-and-pr-sources.md`): what agents
//! shipped, as the feed's `pr` and `commits` items.
//!
//! - **A pull request** is one Earlier notice per state it is seen in
//!   (`pr:{host}/{repo}#{n}:{state}`), coalesced into one card per pull
//!   request (`pr:{host}/{repo}#{n}`), so nothing is rewritten:
//!   - *opened*, at the turn that opened it ([`note_turn_prs`]: a turn
//!     post's shipped facts), or, from the Claude app's record of the
//!     session, at that session's last activity ([`records_seen`]);
//!   - *merged* or *closed*, when the Claude app's record (it keeps the
//!     state current itself) is seen to change from open, at the time it
//!     was seen (the record keeps no time per pull request: never told as
//!     a merge time); or when the user looks it up ([`look_up`]: their
//!     own `gh`, on their click only).
//! - **Commits** ([`commits_at_end`]): once at a session's end, only when
//!   none of its commands were read for what they shipped (a tool that
//!   doesn't declare `SHIPPED`, or Last messages off): the folder's own
//!   git, read-only, under `os_prompts::may_read`, within
//!   [`crate::worktree::COMMITS_TIMEOUT`]; exact from the session's start
//!   commit when its tool recorded one (Codex's `threads.git_sha`), else
//!   by time. Said as the folder's ("while it ran"), never the agent's.
//!
//! Nothing here calls `gh` or the network by itself, and nothing runs on
//! a timer: the reads ride the page, the places pass and a session's end.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use juggler_adapter::shipped::{PrState, PullRequest};
use juggler_core::storage::{NOTICE_KEEP_MS, NewNotice};
use serde::{Deserialize, Serialize};

use super::dto::{FeedAuthorInfo, FeedCommitsInfo, FeedItemInfo, FeedPrInfo};
use crate::features::notifications::centre::NoticeTarget;
use crate::state::AppState;

/// The notice kind of a pull request's state.
pub const PR: &str = "pr";
/// The notice kind of a folder's commits at a session's end.
pub const COMMITS: &str = "commits";

/// What a `pr` or `commits` notice keeps beside its target: the facts
/// and who it is by (an App), in its `data` under `shipped`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShippedData {
    /// The pull request, its state as seen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pr: Option<FeedPrInfo>,
    /// The folder's commits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commits: Option<FeedCommitsInfo>,
    /// The App's tool.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    /// Its Account folder, by id and name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
    /// See `folder`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder_label: Option<String>,
    /// It runs on the desktop (the Claude app).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub desktop: bool,
    /// The App, as its rail row is keyed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app: Option<String>,
}

#[derive(Serialize, Deserialize, Default)]
struct Data {
    #[serde(default)]
    target: NoticeTarget,
    #[serde(default)]
    shipped: ShippedData,
}

/// A pull request's notice key for `state` (`opened`, `merged`, `closed`).
#[must_use]
pub fn pr_key(pr: &FeedPrInfo, state: &str) -> String {
    format!("pr:{}/{}#{}:{state}", pr.host, pr.repo, pr.number)
}

/// The card a pull request's notices share.
#[must_use]
pub fn pr_card(pr: &FeedPrInfo) -> String {
    format!("pr:{}/{}#{}", pr.host, pr.repo, pr.number)
}

/// What this run told and saw of pull requests, held by the app's state
/// ([`crate::state::AppState::shipped`]), never the process: 0.5.7 (the
/// coordinator's flake: two app states in one test binary shared it, and
/// the second seeded fewer notices).
#[derive(Debug, Default)]
pub struct Memory {
    /// The keys written (or found written) this run: a page's turns are
    /// read again and again, and are told once.
    told: HashSet<String>,
    /// The state each record's pull request was seen in this run: a
    /// change from open is told; the first sight is the baseline.
    seen: HashMap<String, PrState>,
}

/// The plain line the bell's Earlier list shows (the feed words its own).
fn pr_line(pr: &FeedPrInfo, state: &str) -> String {
    match state {
        "opened" => format!("Opened pull request #{} in {}", pr.number, pr.repo),
        state => format!("Pull request #{} in {} is {state}", pr.number, pr.repo),
    }
}

/// One pull request notice to write: its key, when, and its data.
struct PrNote {
    key: String,
    at_ms: i64,
    title: String,
    data: String,
}

fn pr_note(
    pr: &FeedPrInfo,
    state: &str,
    at_ms: i64,
    target: &NoticeTarget,
    who: &ShippedData,
) -> PrNote {
    let mut pr = pr.clone();
    if state != "opened" {
        pr.state = Some(state.to_owned());
    }
    let data = Data {
        target: target.clone(),
        shipped: ShippedData {
            pr: Some(pr.clone()),
            ..who.clone()
        },
    };
    PrNote {
        key: pr_key(&pr, state),
        at_ms,
        title: pr_line(&pr, state),
        data: serde_json::to_string(&data).unwrap_or_else(|_| "{}".to_owned()),
    }
}

/// Writes `notes` once each (a key already kept is never written again),
/// in one storage lock; a key written this run is passed over unread.
fn write(state: &AppState, notes: Vec<PrNote>, now: i64) {
    let fresh: Vec<PrNote> = {
        let Ok(memory) = state.shipped.lock() else {
            return;
        };
        notes
            .into_iter()
            .filter(|note| !memory.told.contains(&note.key) && note.at_ms > now - NOTICE_KEEP_MS)
            .collect()
    };
    if fresh.is_empty() {
        return;
    }
    let Ok(storage) = state.storage.lock() else {
        return;
    };
    let repo = storage.notices();
    for note in fresh {
        let notice = NewNotice {
            key: note.key.clone(),
            kind: PR.to_owned(),
            origin: "app".to_owned(),
            title: note.title,
            data: note.data,
            ..NewNotice::default()
        };
        if repo.record(&notice, note.at_ms).is_ok()
            && let Ok(mut memory) = state.shipped.lock()
        {
            memory.told.insert(note.key);
        }
    }
}

/// Who an item is by, as a notice keeps it.
fn who_of(author: &FeedAuthorInfo) -> ShippedData {
    ShippedData {
        provider: author.provider.clone(),
        folder: author.folder.clone(),
        folder_label: author.folder_label.clone(),
        desktop: author.desktop,
        app: author.app.clone(),
        ..ShippedData::default()
    }
}

/// The pull requests the page's turn posts opened, each written once as
/// opened at its turn's time (a turn older than notices are kept is
/// passed over). Run with no storage lock held.
pub fn note_turn_prs(state: &AppState, items: &[FeedItemInfo]) {
    let notes: Vec<PrNote> = items
        .iter()
        .filter(|item| item.author.kind == "app")
        .flat_map(|item| {
            let prs = item
                .facts
                .turn
                .as_ref()
                .and_then(|turn| turn.shipped.as_ref())
                .map(|shipped| shipped.prs.as_slice())
                .unwrap_or_default();
            let who = who_of(&item.author);
            prs.iter()
                .map(move |pr| pr_note(pr, "opened", item.at_ms, &item.target, &who))
                .collect::<Vec<_>>()
        })
        .collect();
    if !notes.is_empty() {
        write(state, notes, crate::commands::now_millis());
    }
}

/// The pull requests in a desktop app's records of its conversations
/// (`records`, the app's own state for each), on each places pass:
/// - first seen open, from a session active within the notices' keep:
///   opened, at its last activity;
/// - seen to change from open to merged or closed: that state, now.
///
/// The first sight of one already merged or closed is the baseline only
/// (never told as news). `harness` is the tool, `folder` the Account
/// folder the app runs under.
pub fn records_seen(
    state: &AppState,
    harness: &str,
    folder: Option<&str>,
    records: &[juggler_adapter::live::HostRecord],
) {
    records_seen_at(
        state,
        harness,
        folder,
        records,
        crate::commands::now_millis(),
    );
}

/// [`records_seen`] at `now` (epoch ms), the time a change is seen: the
/// persona bank's fixtures see a merge at their own clock (0.5.7: the
/// run's clock said every merge happened "now").
pub fn records_seen_at(
    state: &AppState,
    harness: &str,
    folder: Option<&str>,
    records: &[juggler_adapter::live::HostRecord],
    now: i64,
) {
    let mut notes = Vec::new();
    {
        let Ok(mut memory) = state.shipped.lock() else {
            return;
        };
        let seen = &mut memory.seen;
        for record in records {
            for held in &record.prs {
                let pr = FeedPrInfo {
                    auto_fix: held.auto_fix,
                    ..FeedPrInfo::from(&held.pr)
                };
                let target = NoticeTarget {
                    conversation_id: Some(record.id.clone()),
                    account_id: folder.map(str::to_owned),
                    ..NoticeTarget::default()
                };
                let who = ShippedData {
                    provider: Some(harness.to_owned()),
                    folder: folder.map(str::to_owned),
                    desktop: true,
                    ..ShippedData::default()
                };
                match seen.insert(held.pr.key(), held.state) {
                    None if held.state == PrState::Open => {
                        if let Some(at) = record.last_activity_ms {
                            notes.push(pr_note(&pr, "opened", at, &target, &who));
                        }
                    }
                    Some(PrState::Open) if held.state != PrState::Open => {
                        notes.push(pr_note(&pr, held.state.word(), now, &target, &who));
                    }
                    _ => {}
                }
            }
        }
    }
    if !notes.is_empty() {
        write(state, notes, now);
    }
}

/// A `pr` or `commits` notice's item: who it is by and its facts, from
/// the notice's `shipped` data (`raw`).
pub fn dress(out: &mut FeedItemInfo, raw: &str, key: &str) {
    let data: Data = serde_json::from_str(raw).unwrap_or_default();
    let shipped = data.shipped;
    if out.author.kind != "app" && shipped.provider.is_some() {
        out.author = FeedAuthorInfo {
            kind: "app".to_owned(),
            name: None,
            provider: shipped.provider.clone(),
            folder: shipped.folder.clone(),
            folder_label: shipped.folder_label.clone(),
            desktop: shipped.desktop,
            turn_ends: false,
            app: shipped.app.clone(),
        };
    }
    if let Some(pr) = shipped.pr {
        out.subject = format!("PR #{}", pr.number);
        out.level = u8::from(key.ends_with(":opened"));
        out.coalesce = Some(pr_card(&pr));
        out.facts.pr = Some(pr);
    }
    if let Some(commits) = shipped.commits {
        out.facts.commits = Some(commits);
    }
}

/// The user's click on a pull request's "Check its state": looked up
/// through their own `gh` (`tasks::issues`, the same rules: GitHub only,
/// its sign-in never read, a 10 s bound), and a merge or a close seen
/// written as its state, now. The pull request with its state.
///
/// # Errors
///
/// In words: not a GitHub pull request, no `gh`, or it couldn't look it
/// up (offline or signed out). The link still opens.
pub fn look_up(state: &Arc<AppState>, url: &str) -> crate::error::AppResult<FeedPrInfo> {
    let pr = PullRequest::from_url(url).ok_or_else(|| {
        crate::error::AppError::Refused("That isn't a pull request's link".to_owned())
    })?;
    let (title, found) = crate::features::tasks::issues::look_up_pr(state, &pr)?;
    let mut info = FeedPrInfo::from(&pr);
    info.title = Some(title);
    info.state = Some(found.clone());
    if found == "merged" {
        // ADR-0042 §2.1: a pull request seen merged is progress.
        crate::features::digest::runtime::progressed(
            state,
            &format!("pr:{}/{}#{}", pr.host, pr.repo, pr.number),
            crate::features::digest::scheduler::POINTS_MERGED,
        );
    }
    if found != "open" {
        let note = pr_note(
            &info,
            &found,
            crate::commands::now_millis(),
            &NoticeTarget::default(),
            &ShippedData::default(),
        );
        write(state, vec![note], crate::commands::now_millis());
    }
    Ok(info)
}

/// What a session's end needs to count its folder's commits.
struct Ended {
    cwd: std::path::PathBuf,
    started_ms: i64,
    project_id: Option<String>,
    tool: String,
    folder: String,
    folder_label: String,
    state_dir: std::path::PathBuf,
    conversation: Option<String>,
    read: bool,
}

fn ended_of(state: &AppState, id: &juggler_core::model::SessionId) -> Option<Ended> {
    let storage = state.storage.lock().ok()?;
    let record = storage.sessions().get(id).ok()?;
    let profile = storage.profiles().get(&record.profile).ok()?;
    let account = storage.accounts().get(&profile.account).ok()?;
    Some(Ended {
        cwd: record.cwd,
        started_ms: record.started_at.millis(),
        project_id: record.project.map(|project| project.as_str().to_owned()),
        tool: account.harness.as_str().to_owned(),
        folder: account.id.as_str().to_owned(),
        folder_label: account.label,
        state_dir: account.state_dir,
        conversation: record
            .transcript_ref
            .as_ref()
            .and_then(|link| link.native_id.clone()),
        read: record.transcript_ref.is_some(),
    })
}

/// Whether `tool`'s commands are read for what they shipped: its adapter
/// declares `SHIPPED` (the feed's turn facts then say its commits).
fn ships(state: &AppState, tool: &str) -> bool {
    state
        .registry
        .get(&juggler_core::model::HarnessId::new(tool))
        .is_some_and(|adapter| {
            adapter
                .excerpt_sources()
                .contains(juggler_adapter::excerpts::ExcerptSources::SHIPPED)
        })
}

/// The folder's commits at the end of session `session` (ended at
/// `ended_ms`), written once as a `commits` notice when it gained any;
/// read only when none of its commands were read for what they shipped
/// (its tool doesn't declare `SHIPPED`, it has no transcript, or Last
/// messages is off). Off the caller's thread (a session's end). `true`
/// when a notice was written.
pub fn commits_at_end(
    state: &Arc<AppState>,
    session: &juggler_core::model::SessionId,
    ended_ms: i64,
) -> bool {
    let Some(ended) = ended_of(state, session) else {
        return false;
    };
    let commands_read = ended.read
        && ships(state, &ended.tool)
        && crate::features::conversations::last_messages::enabled(state);
    if commands_read {
        return false;
    }
    let start = ended.conversation.as_deref().and_then(|conversation| {
        state
            .registry
            .get(&juggler_core::model::HarnessId::new(ended.tool.as_str()))?
            .start_commit(&ended.state_dir, conversation)
    });
    let from_start = start.is_some();
    let since = start.map_or(
        crate::worktree::CommitsSince::Between(ended.started_ms, ended_ms),
        crate::worktree::CommitsSince::Commit,
    );
    let Some(count) = crate::worktree::commits_since(&ended.cwd, &since).filter(|n| *n > 0) else {
        return false;
    };
    let branch = crate::worktree::branch_of(&ended.cwd);
    let commits = FeedCommitsInfo {
        count,
        branch: branch.clone(),
        from_start,
    };
    let data = Data {
        target: NoticeTarget {
            session_id: Some(session.as_str().to_owned()),
            project_id: ended.project_id.clone(),
            ..NoticeTarget::default()
        },
        shipped: ShippedData {
            commits: Some(commits),
            provider: Some(ended.tool),
            folder: Some(ended.folder),
            folder_label: Some(ended.folder_label).filter(|label| !label.is_empty()),
            ..ShippedData::default()
        },
    };
    let title = match branch {
        Some(branch) => format!("{count} new commits on {branch} while it ran"),
        None => format!("{count} new commits while it ran"),
    };
    let notice = NewNotice {
        key: format!("commits:{}", session.as_str()),
        kind: COMMITS.to_owned(),
        origin: "app".to_owned(),
        title,
        project_id: ended.project_id,
        data: serde_json::to_string(&data).unwrap_or_else(|_| "{}".to_owned()),
        ..NewNotice::default()
    };
    state
        .storage
        .lock()
        .is_ok_and(|storage| matches!(storage.notices().record(&notice, ended_ms), Ok(Some(_))))
}

#[cfg(test)]
#[path = "shipped_tests.rs"]
mod tests;

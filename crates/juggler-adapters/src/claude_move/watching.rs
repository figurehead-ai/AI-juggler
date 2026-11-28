//! AJ-E2329: whose a conversation is (the claude.ai account and
//! organization, by their ids), and what an older move to another
//! account left watching ([`left_watching`]) and its repair
//! ([`stop_watching`]): the same one line a move adds now
//! (`monitors.rs`), as a step of its own.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use juggler_adapter::moving::{
    Carried, HoldWhy, Left, LeftWatching, MemberSide, MoveMember, MovePlan, MoveSide, MoveStep,
    Moved, Refusal,
};

use super::monitors;

use super::publishers::{self, Owner, Story};

/// AJ-E2329: the account-bound fields that are the claude.ai account's
/// own rather than the profile's: kept when both sides are one account
/// (the published Artifacts the conversation lists stay its own there).
pub(super) const ACCOUNT_OWNED: [&str; 1] = ["publishedArtifacts"];

/// AJ-E2329: the claude.ai account and organization an app records
/// folder (`<account>/<org>/`) is.
pub(super) fn folder_owner(folder: &Path) -> Option<Owner> {
    let org = folder.file_name()?.to_str()?.to_owned();
    let account = folder.parent()?.file_name()?.to_str()?.to_owned();
    Some((account, org))
}

/// AJ-E2329: the claude.ai account and organization a Claude Code folder
/// is signed in to (two ids, nothing else read).
fn signed_in_owner(tool_dir: &Path) -> Option<Owner> {
    crate::claude_limits::profile_limits(tool_dir)
        .and_then(|limits| limits.sign_in)
        .map(|sign_in| (sign_in.account, sign_in.org))
}

/// AJ-E2329: whose the conversation is on `side`: the account folder its
/// app record is in (`record`), else the account the side's Claude Code
/// folder is signed in to.
fn owner_of(side: &MoveSide, record: Option<&Path>) -> Option<Owner> {
    match (side.host_dir.as_ref(), record) {
        (Some(_), Some(folder)) => folder_owner(folder),
        _ => signed_in_owner(&side.tool_dir),
    }
}

/// AJ-E2329 R9: whose `member` was on each side of an older `moved`: the
/// account folders its record left and went to (an app move), else the
/// accounts the two Claude Code folders are signed in to.
fn old_owners(moved: &Moved, member: &MoveMember) -> (Option<Owner>, Option<Owner>) {
    let ours = |path: &Path| {
        member.record_id.is_some()
            && path.file_stem().and_then(|stem| stem.to_str()) == member.record_id.as_deref()
    };
    let folder = |path: &Path| path.parent().and_then(folder_owner);
    let steps = &moved.plan.steps;
    let target = steps
        .iter()
        .find_map(|step| match step {
            MoveStep::WriteRecord { path, .. } if ours(path) => folder(path),
            _ => None,
        })
        .or_else(|| {
            moved
                .request
                .target
                .host_dir
                .is_none()
                .then(|| signed_in_owner(&moved.request.target.tool_dir))
                .flatten()
        });
    let source = steps
        .iter()
        .find_map(|step| match step {
            MoveStep::Hold {
                path,
                why: HoldWhy::RetiredRecord,
            } if ours(path) => folder(path),
            _ => None,
        })
        .or_else(|| {
            moved
                .request
                .source
                .host_dir
                .is_none()
                .then(|| signed_in_owner(&moved.request.source.tool_dir))
                .flatten()
        });
    (source, target)
}

/// AJ-E2329 R11: what AI Juggler's journal (`earlier`, oldest first) says
/// of `conversation`'s history: where each move cut it and whose each part
/// is (`now`: whose it is when no move took it yet), and every line AI
/// Juggler added to it (a move's or a repair's).
pub(super) fn story(conversation: &str, earlier: &[Moved], now: Option<Owner>) -> Story {
    let mut story = Story::default();
    for moved in earlier {
        let ids = |path: &Path| {
            let renamed = moved.plan.steps.iter().find_map(|step| match step {
                MoveStep::Rename { from, to, .. } if to == path => Some(from.as_path()),
                _ => None,
            });
            let at = renamed.unwrap_or(path);
            moved.at_move.iter().find(|(p, _)| p == at).map(|(_, n)| *n)
        };
        if let Some(member) = moved
            .plan
            .members
            .iter()
            .find(|m| m.side == MemberSide::Source && m.conversation == conversation)
            && let Some(at) = member.transcript.as_deref().and_then(ids)
        {
            let (source, target) = old_owners(moved, member);
            if story.parts.is_empty() {
                story.parts.push((0, source));
            }
            story.parts.push((at, target));
        }
        let ours = moved.plan.conversation == conversation
            || moved
                .plan
                .members
                .iter()
                .any(|m| m.conversation == conversation);
        for step in moved.plan.steps.iter().filter(|_| ours) {
            if let MoveStep::AppendLine { path, line } = step
                && line.contains(&format!("\"sessionId\":\"{conversation}\""))
                && let Some(at) = ids(path)
            {
                let mut bytes = line.as_bytes().to_vec();
                bytes.push(b'\n');
                story.ours.push((at, bytes));
            }
        }
    }
    if story.parts.is_empty() {
        story.parts.push((0, now));
    }
    story
}

pub(super) fn left_watching(moves: &[Moved]) -> Vec<LeftWatching> {
    // Each conversation's latest move is the one that counts.
    let mut latest: BTreeMap<&str, (&Moved, &MoveMember)> = BTreeMap::new();
    for moved in moves {
        for member in moved
            .plan
            .members
            .iter()
            .filter(|m| m.side == MemberSide::Source)
        {
            latest.insert(member.conversation.as_str(), (moved, member));
        }
    }
    let mut out = Vec::new();
    for (conversation, (moved, member)) in latest {
        let Some(history) = &member.transcript_to else {
            continue;
        };
        if !history.is_file() {
            continue;
        }
        // R11: the pages that aren't the holding account's (a page first
        // watched there is its own; the old account's are stale).
        let (_, holder) = old_owners(moved, member);
        let owned = publishers::owned(history, conversation, &story(conversation, moves, None));
        let stale = owned.not_of(holder.as_ref());
        if stale.is_empty() {
            continue;
        }
        out.push(LeftWatching {
            key: format!("watches:{conversation}"),
            conversation: conversation.to_owned(),
            title: member.title.clone(),
            history: history.clone(),
            pages: stale.len(),
            stale,
            called: "Artifact".to_owned(),
            tool_dir: moved.request.target.tool_dir.clone(),
            host: moved.request.target.host_dir.clone(),
            left: moved.request.source.host_dir.clone(),
            unknown: owned.unknown,
        });
    }
    out
}

pub(super) fn stop_watching(found: &LeftWatching) -> MovePlan {
    let mut plan = MovePlan {
        conversation: found.conversation.clone(),
        resume: found.conversation.clone(),
        roots: std::iter::once(found.tool_dir.clone())
            .chain(found.host.clone())
            .collect(),
        members: vec![MoveMember {
            record_id: None,
            conversation: found.conversation.clone(),
            parent: None,
            title: found.title.clone(),
            archived: false,
            side: MemberSide::Target,
            transcript: Some(found.history.clone()),
            transcript_to: None,
            subagents: 0,
            bytes: 0,
            folder_missing: false,
        }],
        ..MovePlan::default()
    };
    let (now, unknown) = monitors::state(&found.history, &found.conversation);
    let stops: BTreeSet<String> = monitors::armed(&now)
        .into_iter()
        .filter(|page| found.stale.contains(page))
        .collect();
    if unknown {
        plan.refusals.push(Refusal::setup(
            "this conversation keeps its Artifacts' comment replies in a form AI Juggler doesn't know, so nothing was changed",
        ));
    } else if stops.is_empty() {
        plan.refusals.push(Refusal::setup(
            "it no longer watches Artifacts from the account it left; there is nothing to stop",
        ));
    } else {
        plan.steps.push(MoveStep::AppendLine {
            path: found.history.clone(),
            line: monitors::line_of(&found.conversation, &now, &stops, &BTreeMap::new()),
        });
        plan.left.push(Left::CommentReplies {
            pages: stops.len(),
            called: found.called.clone(),
        });
    }
    plan
}

/// What a move's watch lines changed, across its family, for the words.
#[derive(Default)]
pub(super) struct Tally {
    /// The pages stopped (not the target account's).
    pub stopped: BTreeSet<String>,
    /// The pages brought back (the target account's, stopped by AI Juggler).
    pub back: BTreeSet<String>,
}

impl Tally {
    /// The words' facts in `plan`: what stays with the account it leaves,
    /// and (R11) what answers again on the one it goes to.
    pub(super) fn into_plan(self, plan: &mut MovePlan) {
        if !self.stopped.is_empty() {
            plan.left.push(Left::CommentReplies {
                pages: self.stopped.len(),
                called: "Artifact".to_owned(),
            });
        }
        if !self.back.is_empty() {
            plan.carried.push(Carried::CommentReplies {
                pages: self.back.len(),
                called: "Artifact".to_owned(),
            });
        }
    }
}

/// AJ-E2329: a moved history `history` (going to `to`) gets the line that
/// stops what isn't the target account's and (R11) brings back what AI
/// Juggler stopped that is; one in a format the move doesn't know gets
/// nothing, and the notes say so.
pub(super) fn leave(
    b: &mut super::Builder<'_>,
    (history, to): (&Path, &Path),
    (conversation, name): (&str, &str),
    (earlier, owners): (&[Moved], &Owners),
    tally: &mut Tally,
) {
    let story = story(conversation, earlier, owners.0.clone());
    let owned = publishers::owned(history, conversation, &story);
    if owned.unknown {
        if !monitors::armed(&owned.now).is_empty() {
            b.note(format!(
                "“{name}” keeps its Artifacts' comment replies in a form AI Juggler doesn't know, so the other account may say once per Artifact that they couldn't restart"
            ));
        }
        return;
    }
    if let Some(change) = owned.change_for(conversation, owners.1.as_ref()) {
        b.plan.steps.push(MoveStep::AppendLine {
            path: to.to_path_buf(),
            line: change.line,
        });
        tally.stopped.extend(change.stops);
        tally.back.extend(change.back);
    }
}

/// The two sides' accounts: (source, target).
pub(super) type Owners = (Option<Owner>, Option<Owner>);

/// AJ-E2329: whose `request`'s two sides are (`record`: the moved
/// conversation's app record in the source). Two sides are one account
/// only when both are known and equal.
pub(super) fn owners(request: &super::MoveRequest, record: Option<&Path>) -> Owners {
    let source = owner_of(&request.source, record.and_then(Path::parent));
    let folder = request
        .target
        .host_dir
        .as_deref()
        .and_then(|host| super::target_records_folder(request, host).ok());
    (source, owner_of(&request.target, folder.as_deref()))
}

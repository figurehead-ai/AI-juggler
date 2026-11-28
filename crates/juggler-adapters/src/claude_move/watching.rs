//! AJ-E2329: whose a conversation is (the claude.ai account and
//! organization, by their ids), and what an older move to another
//! account left watching ([`left_watching`]) and its repair
//! ([`stop_watching`]): the same one line a move adds now
//! (`monitors.rs`), as a step of its own.

use std::collections::BTreeMap;
use std::path::Path;

use juggler_adapter::moving::{
    HoldWhy, Left, LeftWatching, MemberSide, MoveMember, MovePlan, MoveSide, MoveStep, Moved,
    Refusal,
};

use super::monitors;

/// AJ-E2329: a claude.ai account and organization, by their ids.
type Owner = (String, String);

/// AJ-E2329: the claude.ai account and organization an app records
/// folder (`<account>/<org>/`) is.
pub(super) fn folder_owner(folder: &Path) -> Option<Owner> {
    let org = folder.file_name()?.to_str()?.to_owned();
    let account = folder.parent()?.file_name()?.to_str()?.to_owned();
    Some((account, org))
}

/// AJ-E2329: the claude.ai account and organization a Claude Code folder
/// is signed in to (two ids, nothing else read).
fn signed_in_owner(tool_dir: &Path) -> Option<(String, String)> {
    crate::claude_limits::profile_limits(tool_dir)
        .and_then(|limits| limits.sign_in)
        .map(|sign_in| (sign_in.account, sign_in.org))
}

/// AJ-E2329: whose the conversation is on `side`: the account folder its
/// app record is in (`record`), else the account the side's Claude Code
/// folder is signed in to.
fn owner_of(side: &MoveSide, record: Option<&Path>) -> Option<(String, String)> {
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
        let (Some(from), Some(history)) = (&member.transcript, &member.transcript_to) else {
            continue;
        };
        let (source, target) = old_owners(moved, member);
        if source.is_some() && source == target || !history.is_file() {
            continue;
        }
        let Some(at) = moved
            .at_move
            .iter()
            .find(|(p, _)| p == from)
            .map(|(_, n)| *n)
        else {
            continue;
        };
        let found = monitors::left(history, conversation, at);
        if found.stale.is_empty() {
            continue;
        }
        out.push(LeftWatching {
            key: format!("watches:{conversation}"),
            conversation: conversation.to_owned(),
            title: member.title.clone(),
            history: history.clone(),
            bytes_at_move: at,
            pages: found.stale.len(),
            called: "Artifact".to_owned(),
            tool_dir: moved.request.target.tool_dir.clone(),
            host: moved.request.target.host_dir.clone(),
            left: moved.request.source.host_dir.clone(),
            unknown: found.unknown,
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
    let left = monitors::left(&found.history, &found.conversation, found.bytes_at_move);
    match left.line {
        _ if left.unknown => plan.refusals.push(Refusal::setup(
            "this conversation keeps its Artifacts' comment replies in a form AI Juggler doesn't know, so nothing was changed",
        )),
        None => plan.refusals.push(Refusal::setup(
            "it no longer watches Artifacts from the account it left; there is nothing to stop",
        )),
        Some(line) => {
            plan.steps.push(MoveStep::AppendLine {
                path: found.history.clone(),
                line,
            });
            plan.left.push(Left::CommentReplies {
                pages: left.stale.len(),
                called: found.called.clone(),
            });
        }
    }
    plan
}

/// AJ-E2329: a moved history `history` (going to `to`) that still
/// watches pages gets the line that stops them (their ids added to
/// `left`); one in a format the move doesn't know gets nothing, and the
/// notes say so.
pub(super) fn leave(
    b: &mut super::Builder<'_>,
    history: &Path,
    to: &Path,
    conversation: &str,
    name: &str,
    left: &mut std::collections::BTreeSet<String>,
) {
    let watches = monitors::read(history, conversation);
    if let Some(line) = watches.line {
        b.plan.steps.push(MoveStep::AppendLine {
            path: to.to_path_buf(),
            line,
        });
        left.extend(watches.armed);
    } else if watches.unknown {
        b.note(format!(
            "“{name}” keeps its Artifacts' comment replies in a form AI Juggler doesn't know, so the other account may say once per Artifact that they couldn't restart"
        ));
    }
}

/// AJ-E2329: whether `request`'s two sides are one claude.ai account
/// and organization (`record`: the moved conversation's app record in the
/// source). What a conversation published belongs to the account it was
/// made under; unknown on either side counts as two.
pub(super) fn one_account(request: &super::MoveRequest, record: Option<&Path>) -> bool {
    let source = owner_of(&request.source, record.and_then(Path::parent));
    let folder = request
        .target
        .host_dir
        .as_deref()
        .and_then(|host| super::target_records_folder(request, host).ok());
    let target = owner_of(&request.target, folder.as_deref());
    source.is_some() && source == target
}

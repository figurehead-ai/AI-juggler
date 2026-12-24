//! AJ-E1520 (0.3): a project's subagents — the same tree as a session's
//! page, over its newest sessions together: each is a row, what it started
//! under it. Each session is read by its own reader as its page would read
//! it (its saved index first), within a share of the page's budget, so a
//! project with many long sessions fills in over a few asks.

use std::sync::Arc;

use super::dto::{SubagentsInfo, SubagentsQuery};
use super::{parts, started, tree, without};
use crate::error::AppResult;
use crate::paging::PageRequest;
use crate::state::AppState;

/// The project's newest sessions read (the rest: in each session's own
/// tab).
pub const SESSIONS_MAX: usize = 24;

/// A project's subagents, a page of rows at a time.
///
/// # Errors
///
/// Storage errors; a cursor this app didn't make.
pub fn project_impl(
    state: &Arc<AppState>,
    project_id: &str,
    query: &SubagentsQuery,
    request: &PageRequest,
) -> AppResult<SubagentsInfo> {
    let (root, homes) = {
        let storage = crate::commands::lock_storage_arc(state)?;
        let project = storage
            .projects()
            .get(&juggler_core::model::ProjectId::new(project_id.to_owned()))?;
        (project.root, storage.projects().worktree_homes()?)
    };
    let root = std::fs::canonicalize(&root).unwrap_or(root);
    let sessions: Vec<_> = state
        .conversations
        .all()?
        .into_iter()
        .filter(|conversation| {
            conversation.folder.as_deref().is_some_and(|folder| {
                let folder_root = juggler_core::storage::project_root_with(folder, &homes);
                std::fs::canonicalize(&folder_root).unwrap_or(folder_root) == root
            })
        })
        .take(SESSIONS_MAX)
        .collect();
    let roots: Vec<started::Root> = sessions
        .into_iter()
        .map(|conversation| started::Root {
            account: conversation.account_id.clone(),
            key: (conversation.tool.clone(), conversation.summary.id.clone()),
            conversation: Some(conversation),
        })
        .collect();
    let (parts, _) = parts(state, &roots, query, false)?;
    if parts
        .iter()
        .all(|part| part.found.is_none() && !part.session.started)
    {
        return Ok(without(super::Missing::None));
    }
    let zone = crate::features::schedule::zone::local();
    let mut info = tree::listed(&parts, query, request, &zone)?;
    // Followed while its page shows: a session may open any moment.
    info.live = true;
    Ok(info)
}

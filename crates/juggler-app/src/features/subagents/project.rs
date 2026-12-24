//! AJ-E1520 (0.3): a project's subagents — the same tree as a session's
//! page, over its newest sessions together: each is a row, what it started
//! under it. Each session is read by its own reader as its page would read
//! it (its saved index first), within a share of the page's budget, so a
//! project with many long sessions fills in over a few asks.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use super::dto::{SubagentsInfo, SubagentsQuery};
use super::{Parts, READ_FOR, parts, started, tree, without};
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
    within(state, project_id, query, request, READ_FOR)
}

/// [`project_impl`], reading sessions for the first time for `read_for`.
fn within(
    state: &Arc<AppState>,
    project_id: &str,
    query: &SubagentsQuery,
    request: &PageRequest,
    read_for: Duration,
) -> AppResult<SubagentsInfo> {
    let (root, homes) = {
        let storage = crate::commands::lock_storage_arc(state)?;
        let project = storage
            .projects()
            .get(&juggler_core::model::ProjectId::new(project_id.to_owned()))?;
        (project.root, storage.projects().worktree_homes()?)
    };
    let root = std::fs::canonicalize(&root).unwrap_or(root);
    // Thousands of conversations share a few folders: each looked up once.
    let mut ours: HashMap<std::path::PathBuf, bool> = HashMap::new();
    let sessions: Vec<_> = state
        .conversations
        .all()?
        .into_iter()
        .filter(|conversation| {
            conversation.folder.as_deref().is_some_and(|folder| {
                if let Some(known) = ours.get(folder) {
                    return *known;
                }
                let folder_root = juggler_core::storage::project_root_with(folder, &homes);
                let is = std::fs::canonicalize(&folder_root).unwrap_or(folder_root) == root;
                ours.insert(folder.to_path_buf(), is);
                is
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
    let Parts {
        listed: parts,
        more,
        ..
    } = parts(state, &roots, query, false, read_for)?;
    if !more
        && parts
            .iter()
            .all(|part| part.found.is_none() && !part.session.started)
    {
        return Ok(without(super::Missing::None));
    }
    let zone = crate::features::schedule::zone::local();
    let mut info = tree::listed(&parts, query, request, &zone)?;
    // Followed while its page shows: a session may open any moment.
    info.live = true;
    info.reading |= more;
    Ok(info)
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        reason = "a fixture that fails to build is a failed test"
    )]

    use super::*;

    /// The real walk of 2026-12-24: 24 long sessions took one ask 80 s, the
    /// window gave up at 12 s, and "Try again" started the same over.
    #[test]
    fn an_ask_out_of_time_shows_what_it_read_and_the_next_ones_go_on() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let state = crate::test_support::claude_repo(&root, &["a", "b", "c"], &|id, repo| {
            let line = |kind: &str, content: serde_json::Value| {
                serde_json::json!({"type": kind, "sessionId": id, "cwd": repo,
                    "timestamp": "2026-10-27T10:00:00Z",
                    "message": {"role": kind, "content": content}})
                .to_string()
                    + "\n"
            };
            line("user", id.into())
                + &line(
                    "assistant",
                    serde_json::json!([{"type": "tool_use", "id": "t1", "name": "Agent",
                        "input": {"description": "Map the parsers", "prompt": "p"}}]),
                )
        });
        crate::features::conversations::tick(&state).unwrap();
        let project = {
            let storage = state.storage.lock().unwrap();
            let project = storage.projects().ensure(&root.join("Dev/app")).unwrap();
            project.id.to_string()
        };
        let ask = |read_for| {
            let (query, page) = (SubagentsQuery::default(), PageRequest::first(100));
            let info = within(&state, &project, &query, &page, read_for).unwrap();
            (info.state, info.summary.total, info.reading)
        };
        let listed = |total, reading| ("listed".to_owned(), total, reading);
        assert_eq!(ask(Duration::ZERO), listed(1, true), "one, and says more");
        assert_eq!(ask(Duration::ZERO), listed(2, true), "what it had stays");
        assert_eq!(ask(Duration::ZERO), listed(3, false), "all of them");
        assert_eq!(ask(Duration::ZERO), listed(3, false));
    }
}

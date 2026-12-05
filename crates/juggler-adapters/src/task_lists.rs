//! AJ-E3708: an agent's task list or plan as a count ("3 of 7 tasks
//! done"), read from what its tool already writes, for the readers that
//! know no tool (the feed's turn facts).
//!
//! Two routes, each its tool's own record, read-only:
//! - **In the turn's calls** ([`tally`]): the call that writes the whole
//!   list, read by the conversation reader as it reads the call, through
//!   the one task-list reading the handover uses
//!   ([`crate::tool_summary::task_list`]: Claude Code's `TodoWrite`, the
//!   `OpenCode` family's `todowrite`, Codex's `update_plan`). A store's
//!   reader counts the same `todos` list in its query
//!   (`common::store_turns`). Each adapter's
//!   [`juggler_adapter::ToolTranscripts::task_tally`] answers with it for
//!   its own tool's call.
//! - **Beside the session** ([`beside`]): a list the tool keeps apart from
//!   the conversation (Claude Code's task tools, which replace
//!   `TodoWrite` on current models, keep one file per task in
//!   `<config>/tasks/<session>/`, [`crate::claude_tasks`]).

use std::path::Path;

use juggler_adapter::excerpts::TaskTally;
use serde_json::Value;

/// A list item's status that counts as done.
pub const DONE: &str = "completed";

/// The count of the task list the call `tool` with `input` wrote; `None`
/// for a call that writes none, or an empty list.
#[must_use]
pub fn tally(tool: &str, input: &Value) -> Option<TaskTally> {
    let items = crate::tool_summary::task_list(tool, input)?;
    let done = items.iter().filter(|item| item.done).count();
    let total = items.len();
    (total > 0).then(|| TaskTally {
        done: u32::try_from(done).unwrap_or(u32::MAX),
        total: u32::try_from(total).unwrap_or(u32::MAX),
    })
}

/// An adapter's excerpt declaration in its `ToolTranscripts` impl: its
/// sources and the calls of its tool that write a task list
/// (`excerpt_sources`, `task_tally`), so each adapter states it in one
/// line and reads every list through [`tally`]; with `SHIPPED`, what its
/// commands shipped through the one parser (`shipped`, AJ-E3706). A tool
/// whose list is read its own way names its reader (`tally = path`).
macro_rules! declare_excerpts {
    (@tally $sources:expr, |$tool:ident, $input:ident| $tally:expr) => {
        fn excerpt_sources(&self) -> juggler_adapter::excerpts::ExcerptSources {
            $sources
        }
        fn task_tally(
            &self,
            $tool: &str,
            $input: &serde_json::Value,
        ) -> Option<juggler_adapter::excerpts::TaskTally> {
            $tally
        }
        fn shipped(
            &self,
            command: &str,
            exit: Option<i64>,
            output: &str,
        ) -> Vec<juggler_adapter::shipped::Shipped> {
            if ($sources).contains(juggler_adapter::excerpts::ExcerptSources::SHIPPED) {
                crate::common::shipped::parse(command, exit, output)
            } else {
                Vec::new()
            }
        }
    };
    ($sources:expr, [$($tool:literal),*]) => {
        crate::task_lists::declare_excerpts!(@tally $sources, |tool, input| {
            let tools: &[&str] = &[$($tool),*];
            tools
                .contains(&tool)
                .then(|| crate::task_lists::tally(tool, input))
                .flatten()
        });
    };
    ($sources:expr, tally = $tally:path) => {
        crate::task_lists::declare_excerpts!(@tally $sources, |tool, input| $tally(tool, input));
    };
}
pub(crate) use declare_excerpts;

/// The task list the tool keeps beside the session at `transcript` (its
/// link), as it stands now; `None` when its tool keeps none apart from
/// the conversation, or there is none for this session.
#[must_use]
pub fn beside(transcript: &Path) -> Option<TaskTally> {
    crate::claude_tasks::list_of(transcript)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_list_counts_its_done_items_and_leaves_cancelled_ones_out() {
        let todos = json!({"todos": [
            {"content": "a", "status": "completed", "activeForm": "A"},
            {"content": "b", "status": "in_progress"},
            {"content": "c", "status": "pending"},
            {"content": "d", "status": "cancelled"},
        ]});
        for tool in ["TodoWrite", "todowrite"] {
            assert_eq!(tally(tool, &todos), Some(TaskTally { done: 1, total: 3 }));
        }
        let plan = json!({"plan": [
            {"step": "a", "status": "completed"},
            {"step": "b", "status": "completed"},
        ]});
        assert_eq!(
            tally("update_plan", &plan),
            Some(TaskTally { done: 2, total: 2 })
        );
        assert_eq!(tally("TodoWrite", &json!({"todos": []})), None);
        assert_eq!(tally("Bash", &todos), None, "another call writes no list");
    }
}

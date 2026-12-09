//! 0.5.7 (the G step audit, the coordinator's ruling): a `records` find on
//! a record the smart context already handed the model answers at once
//! from that line, "already in your context: …", instead of a full read.
//! Of the G cases' 64 extra steps, 30 were reads of records the context
//! held (about 146 s); the loop stays on and the model still decides, but
//! a fact it was given costs it no new read. The context says so too
//! ([`super::given::world_piece`]).

use crate::features::ai::engine::ToolCallDraft;
use crate::features::ai::tools::{AgentTool, StepLine, ToolCx, ToolError, ToolOutput, line_quote};

/// `call` on `tool`, or its answer from the context's `world` lines when
/// it reads a record they already carry ([`given`]).
pub(super) fn call(
    tool: &dyn AgentTool,
    call: &ToolCallDraft,
    cx: &ToolCx<'_>,
    world: &[String],
) -> Result<ToolOutput, ToolError> {
    given(call, cx, world).map_or_else(|| tool.call(&call.arguments, cx), Ok)
}

/// The answer to `call` from the smart context's `world` lines, when it
/// is a `records` find of one record whose handle a line already carries;
/// `None` runs the tool.
fn given(call: &ToolCallDraft, cx: &ToolCx<'_>, world: &[String]) -> Option<ToolOutput> {
    if call.name != "records" {
        return None;
    }
    let args = &call.arguments;
    if args.get("action").and_then(|a| a.as_str()) != Some("find") {
        return None;
    }
    let said = args.get("ref").and_then(|r| r.as_str())?.trim();
    if said.is_empty() {
        return None;
    }
    let issued = cx.resolve(said).ok()?;
    let handle = cx.refs.handle_of(issued.kind, &issued.id)?;
    let mark = format!("[{handle}]");
    let sentence = world
        .iter()
        .flat_map(|line| super::given::sentences(line))
        .find(|s| s.contains(&mark))?;
    Some(ToolOutput {
        rows: cx.refs.row(&handle).cloned().into_iter().collect(),
        total: 1,
        facts: vec![format!("already in your context: {sentence}")],
        line: StepLine {
            key: "read_record",
            args: vec![line_quote(&issued.name)],
        },
        ..ToolOutput::default()
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::given;
    use crate::features::ai::engine::ToolCallDraft;
    use crate::features::ai::tools::RefTable;
    use crate::features::bot::tools::tests::{Fixture, cx, stop};

    fn find(said: &str) -> ToolCallDraft {
        ToolCallDraft {
            name: "records".to_owned(),
            arguments: json!({"action": "find", "kind": "sessions", "ref": said}),
        }
    }

    /// The G step audit (rosa 5: "calendar-sync" read again though the
    /// needs line held it): a find of a record the context's lines carry,
    /// by its name or handle, answers from that line; one they don't
    /// carry, and every other action, runs the tool.
    #[test]
    fn a_record_the_context_holds_is_answered_from_its_line() {
        let fixture = Fixture::new();
        let mut refs = RefTable::default();
        let web = fixture.world.sessions[0].clone();
        let handle = refs.issue(&web);
        let world = vec![format!(
            "What needs you now (read by code, complete): The session \u{201c}web\u{201d} [{handle}] is waiting on you. Also, 1 account runs low. (why: the question says \u{201c}needs\u{201d})"
        )];
        let stop = stop();
        let tcx = cx(&fixture, &refs, &stop, true);
        for said in ["web", handle.as_str()] {
            let out = given(&find(said), &tcx, &world).expect(said);
            assert_eq!(
                out.facts,
                [format!(
                    "already in your context: What needs you now (read by code, complete): The session \u{201c}web\u{201d} [{handle}] is waiting on you."
                )]
            );
            assert_eq!(out.rows.len(), 1);
        }
        assert!(
            given(&find("api"), &tcx, &world).is_none(),
            "not in the context"
        );
        let open = ToolCallDraft {
            name: "records".to_owned(),
            arguments: json!({"action": "open", "kind": "sessions", "ref": "web"}),
        };
        assert!(given(&open, &tcx, &world).is_none(), "its turns are new");
    }
}

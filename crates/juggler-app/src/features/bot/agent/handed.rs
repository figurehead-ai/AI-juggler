//! 0.5.7 (the G step audit, the coordinator's ruling): a `records` find on
//! a record the smart context already handed the model answers at once
//! from that line, "already in your context: …", instead of a full read.
//! Of the G cases' 64 extra steps, 30 were reads of records the context
//! held (about 146 s); the loop stays on and the model still decides, but
//! a fact it was given costs it no new read. The context says so too
//! ([`super::given::world_piece`]).

use crate::features::ai::engine::ToolCallDraft;
use crate::features::ai::tools::{
    AgentTool, Embedder, StepLine, ToolCx, ToolError, ToolOutput, line_quote,
};

impl super::Run<'_, '_> {
    /// `call` on `tool` with this step's reach ([`answered`]): the run's
    /// services and refs, and its engine's sentence embedding for a
    /// lookup by meaning (Bot v3, the control run's dog case; English
    /// only, as the vectors the graph keeps are). A usage read's and a
    /// count's verdicts are kept for the answer's check.
    pub(super) fn handed(
        &mut self,
        tool: &dyn AgentTool,
        call: &ToolCallDraft,
    ) -> Result<ToolOutput, ToolError> {
        let model = self.model;
        let embed = |text: &str| crate::features::bot::graph_meaning::sentence(model, text);
        let english = self.goal.lang == crate::features::bot::dto::BotLang::En;
        let tcx = ToolCx {
            reads: self.cx.reads,
            refs: &self.refs,
            on_device: self.cx.on_device,
            last_messages: self.cx.last_messages,
            stop: self.cx.stop,
            now_ms: self.cx.now_ms,
            lang: self.goal.lang,
            user_words: self.cx.user_words,
            model: self.engine_name.as_deref(),
            embed: english.then_some(&embed as Embedder<'_>),
        };
        let result = answered(tool, call, &tcx, &self.world);
        // D-160: a usage read's verdict is kept for the answer's check
        // (`records`' usage actions read it too, 0.5.6).
        let usage = if call.name == "account_usage" {
            Some(call.arguments.clone())
        } else if call.name == "records" {
            crate::features::bot::tools::fixed::usage_args(&call.arguments)
        } else {
            None
        };
        if result.is_ok()
            && let Some(usage) = usage
        {
            self.usage = serde_json::from_value(usage)
                .ok()
                .and_then(|args| crate::features::bot::tools::facts::verdict(&args, &tcx).ok());
        }
        // 0.5.5 J16: a count the answer's check reads back.
        if result.is_ok()
            && call.name == "count"
            && let Some(counted) = serde_json::from_value(call.arguments.clone())
                .ok()
                .and_then(|args| crate::features::bot::tools::count::verdict(&args, &tcx).ok())
        {
            self.counts.push(counted);
        }
        // A kind the card left unread, counted in full now (`count`, or
        // `records`' count action): a none of it is a fact, no longer a
        // denial of what wasn't read ([`super::counted::denies_unread`]).
        if result.is_ok()
            && let Some(kind) = counted_kind(call)
        {
            self.unread_kinds &= !super::counted::kind_bit(kind);
        }
        result
    }
}

/// The kind a `count` call, or a `records` count action, counts in full:
/// in any state, with no words or record narrowing it (the reviewer,
/// 2026-12-23: a 0 of stuck processes is no read of every process).
fn counted_kind(call: &ToolCallDraft) -> Option<crate::features::ai::kinds::Kind> {
    let args = &call.arguments;
    let blank = |field: &str| args[field].as_str().is_none_or(|v| v.trim().is_empty());
    let any_state = args["state"]
        .as_str()
        .is_none_or(|v| v.trim().is_empty() || v.trim() == "any");
    let of = match call.name.as_str() {
        "count" if any_state => args["of"].as_str(),
        "records" if args["action"] == "count" && any_state && blank("words") && blank("ref") => {
            args["kind"].as_str()
        }
        _ => None,
    }?;
    let of: crate::features::bot::count::Of = serde_json::from_value(serde_json::json!(of)).ok()?;
    of.kind()
}

/// `call` on `tool`, or its answer from the context's `world` lines when
/// it reads a record they already carry ([`given`]).
fn answered(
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

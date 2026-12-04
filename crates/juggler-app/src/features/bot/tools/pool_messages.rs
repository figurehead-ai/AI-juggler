//! 0.5.5 J22 (`docs/research/bot-capability-context.md` §4):
//! **`pool_messages`**, a pool's newest messages: on this computer's
//! engine only and only while Last messages is on (the maintainer,
//! 2026-12-03), read without marking anything read (the thread view
//! marks its messages read as it opens; this read never does). The words
//! are agents' and people's: cleaned, guarded and framed as quoted data
//! (ADR-0040 §9), and the step is marked untrusted.

use serde::Deserialize;

use super::handle_shape;
use crate::features::ai::tools::{
    Cost, RefKind, StepLine, ToolCx, ToolError, ToolOutput, ToolSpec, TypedTool, line_quote, shape,
};
use crate::features::bot::dto::BotRowKind;

/// The most messages one call reads.
const MESSAGES_MAX: u32 = 8;
/// The most characters of one message kept.
const MESSAGE_WORDS: usize = 400;

/// "4 min", "2 h", "3 days": how long ago, code's words.
fn ago(ms: i64) -> String {
    let min = ms.max(0) / 60_000;
    match min {
        0..=59 => format!("{min} min"),
        60..=2879 => format!("{} h", min / 60),
        _ => format!("{} days", min / 1440),
    }
}

/// `pool_messages`' arguments.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct PoolMessagesArgs {
    /// The pool's handle.
    pub pool: String,
}

/// `pool_messages`.
pub struct PoolMessages;

const POOL_MESSAGES: ToolSpec = ToolSpec::read(
    "pool_messages",
    "A pool's newest messages between its members (who wrote, when, what).",
    || {
        shape::object(
            "PoolMessages",
            &[("pool", "The pool's handle.", handle_shape())],
        )
    },
    Cost::Heavy,
    700,
)
.on_device_only();

impl TypedTool for PoolMessages {
    type Args = PoolMessagesArgs;

    fn spec(&self) -> &ToolSpec {
        &POOL_MESSAGES
    }

    fn run(&self, args: PoolMessagesArgs, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
        let issued = super::on_device_ref(
            cx,
            &args.pool,
            RefKind::Pool,
            ("pool", "must be a pool's handle"),
        )?;
        let world = cx.reads.world()?;
        let row = super::row_now(&world.pools, &issued, BotRowKind::Pool);
        let line = StepLine {
            key: "read_pool_messages",
            args: vec![line_quote(&issued.name)],
        };
        if !cx.last_messages {
            return Ok(super::quoted_output(
                row,
                Vec::new(),
                vec!["- Last messages is off: the pool's messages aren't read.".to_owned()],
                Vec::new(),
                line,
            ));
        }
        let messages = cx.reads.pool_messages(&issued.id, MESSAGES_MAX)?;
        let mut removed = Vec::new();
        let mut quoted = Vec::new();
        // An empty pool is said plainly ("who wrote the last message?"
        // has an answer: no one yet).
        let mut facts = vec![if messages.is_empty() {
            format!(
                "- No message has been sent in the pool \u{201c}{}\u{201d} yet.",
                crate::features::bot::guard::guard_name(&issued.name).cleaned
            )
        } else {
            format!("- {} messages read", messages.len())
        }];
        for (at, (thread, sender, at_ms, body)) in messages.iter().enumerate() {
            let sender = crate::features::bot::guard::guard_name(sender).cleaned;
            let thread = crate::features::bot::guard::guard_name(thread).cleaned;
            // Newest first, the newest said so ("who wrote the last
            // message" was answered "both api and web").
            facts.push(format!(
                "- {} {sender} wrote in \u{201c}{thread}\u{201d}, {} ago",
                if at == 0 {
                    "The newest message:"
                } else {
                    "Before it:"
                },
                ago(cx.now_ms.saturating_sub(*at_ms))
            ));
            quoted.extend(super::quote(body, "agent", MESSAGE_WORDS, &mut removed));
        }
        Ok(super::quoted_output(row, quoted, facts, removed, line))
    }
}

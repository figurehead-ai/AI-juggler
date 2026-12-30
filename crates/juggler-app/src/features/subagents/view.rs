//! AJ-E1520 (0.3): one session's subagents as the tree their records make:
//! who started whom, each one's status word, its tokens (its own, and with
//! the ones it started) and how long it ran.
//!
//! Pure: it takes what the readers listed and the words already redacted
//! (`clean.rs`), and reads nothing. A parent's tokens are its own and
//! its children's together (its own are said apart). Tokens are a split of
//! the session's: their share is of the session's own and theirs together,
//! never added on top. The page's rows are `tree.rs`'s.

use std::collections::HashMap;
use std::sync::Arc;

use juggler_adapter::subagents::{
    Subagent, SubagentStatus, SubagentSupport, SubagentTokens, TokensCounted,
};

use super::clean::Clean;
use super::dto::{SubagentInfo, SubagentSessionInfo};
use crate::features::conversations::still_running::left_on;

/// Deeper than this, a loop in the records is assumed.
const DEEPEST: usize = 32;

/// What the readers found, ready to show.
pub struct Found {
    /// What its tool's adapter answered.
    pub support: SubagentSupport,
    /// The session is open now.
    pub live: bool,
    /// A long session is still being read.
    pub reading: bool,
    /// Every subagent read.
    pub agents: Vec<Subagent>,
    /// Their words, redacted, by id.
    pub cleans: HashMap<String, Arc<Clean>>,
    /// The session's own tokens (without its subagents').
    pub session_tokens: Option<SubagentTokens>,
    /// How its subagents' tokens relate to the session's.
    pub counted: TokensCounted,
    /// The tool's name.
    pub tool: String,
    /// Now, epoch ms.
    pub now_ms: i64,
}

/// Where a status stands on the page: running only while the session is
/// open (D-06), and `left` when it was left on (`still_running::left_on`,
/// the rail's and the state's own rule).
#[must_use]
pub fn status_word(status: SubagentStatus, live: bool, left: bool) -> &'static str {
    match status {
        SubagentStatus::Running if live && left => "left",
        SubagentStatus::Running if live => "running",
        SubagentStatus::Running | SubagentStatus::Unknown => "unknown",
        SubagentStatus::Done => "done",
        SubagentStatus::Failed => "failed",
        SubagentStatus::Stopped => "stopped",
    }
}

/// One subagent in the tree.
pub struct Node<'a> {
    /// Its record.
    pub agent: &'a Subagent,
    /// Its words, redacted.
    pub clean: Arc<Clean>,
    /// Its status word.
    pub status: &'static str,
    /// The subagent that started it.
    pub parent: Option<usize>,
    /// The ones it started.
    pub children: Vec<usize>,
    /// Its own tokens.
    pub own: Option<u64>,
    /// Its tokens with its children's.
    pub subtree: Option<u64>,
    /// How long it ran (or has run), ms.
    pub duration: Option<i64>,
}

/// Every subagent as a tree, by id.
pub struct Tree<'a> {
    /// Every subagent.
    pub nodes: Vec<Node<'a>>,
    /// Each one's place in `nodes`, by id.
    pub by_id: HashMap<&'a str, usize>,
}

impl<'a> Tree<'a> {
    /// The tree `found`'s records make.
    #[must_use]
    pub fn new(found: &'a Found) -> Self {
        let by_id: HashMap<&str, usize> = found
            .agents
            .iter()
            .enumerate()
            .map(|(n, agent)| (agent.id.as_str(), n))
            .collect();
        let mut nodes: Vec<Node<'a>> = found
            .agents
            .iter()
            .map(|agent| {
                let seen = agent.last_seen_ms();
                let status = status_word(agent.status, found.live, left_on(seen, found.now_ms));
                let duration = match (agent.started_ms, agent.ended_ms) {
                    (Some(start), Some(end)) if agent.status.is_final() => Some(end - start),
                    (Some(start), _) if status == "running" => Some(found.now_ms - start),
                    (Some(start), _) if status == "left" => seen.map(|seen| seen - start),
                    _ => agent.details.duration_ms,
                }
                .map(|ms| ms.max(0));
                Node {
                    agent,
                    clean: found.cleans.get(&agent.id).cloned().unwrap_or_default(),
                    status,
                    parent: None,
                    children: Vec::new(),
                    own: agent.details.tokens.map(SubagentTokens::total),
                    subtree: None,
                    duration,
                }
            })
            .collect();
        // Parents, with a loop in the records cut where it closes.
        for n in 0..nodes.len() {
            let Some(&parent) = nodes[n].agent.parent.as_deref().and_then(|p| by_id.get(p)) else {
                continue;
            };
            let mut at = Some(parent);
            let mut steps = 0;
            let mut cycle = false;
            while let Some(up) = at {
                if up == n || steps > DEEPEST {
                    cycle = true;
                    break;
                }
                steps += 1;
                at = nodes[up].parent;
            }
            if !cycle {
                nodes[n].parent = Some(parent);
                nodes[parent].children.push(n);
            }
        }
        let roots: Vec<usize> = (0..nodes.len())
            .filter(|n| nodes[*n].parent.is_none())
            .collect();
        let mut tree = Self { nodes, by_id };
        for root in roots {
            tree.total(root, 0);
        }
        tree
    }

    /// A node's tokens with its children's.
    fn total(&mut self, n: usize, depth: usize) -> Option<u64> {
        let mut sum = self.nodes[n].own;
        if depth < DEEPEST {
            for child in self.nodes[n].children.clone() {
                if let Some(tokens) = self.total(child, depth + 1) {
                    sum = Some(sum.unwrap_or(0).saturating_add(tokens));
                }
            }
        }
        self.nodes[n].subtree = sum;
        sum
    }

    /// `n`'s ancestors, nearest first.
    #[must_use]
    pub fn ancestors(&self, n: usize) -> Vec<usize> {
        let mut out = Vec::new();
        let mut at = self.nodes[n].parent;
        while let Some(up) = at {
            if out.len() > DEEPEST {
                break;
            }
            out.push(up);
            at = self.nodes[up].parent;
        }
        out
    }

    /// The row a node shows as, in `session` when that isn't the page's.
    #[must_use]
    pub fn info(
        &self,
        n: usize,
        conversations: bool,
        session: Option<SubagentSessionInfo>,
    ) -> SubagentInfo {
        let node = &self.nodes[n];
        let agent = node.agent;
        SubagentInfo {
            id: agent.id.clone(),
            kind: agent.kind.clone(),
            task: node.clean.task.clone(),
            status: node.status.to_owned(),
            started_ms: agent.started_ms,
            ended_ms: agent.ended_ms.filter(|_| agent.status.is_final()),
            duration_ms: node.duration,
            last_activity_ms: agent.details.last_activity_ms,
            parent: node.parent.map(|p| self.nodes[p].agent.id.clone()),
            depth: agent.depth.max(1),
            background: agent.background,
            has_conversation: conversations && agent.transcript.is_some(),
            tokens: node.subtree,
            own_tokens: node.own,
            model: agent.details.model.clone(),
            children: u32::try_from(node.children.len()).unwrap_or(u32::MAX),
            parent_unrecorded: agent.depth > 1 && node.parent.is_none(),
            session,
        }
    }
}

/// The share `part` is of `whole`, 0–100.
#[must_use]
#[allow(clippy::cast_precision_loss)] // a percentage
pub fn share(part: u64, whole: u64) -> Option<f64> {
    (whole > 0).then(|| (part as f64 / whole as f64 * 100.0).clamp(0.0, 100.0))
}

/// How a tool's subagents' tokens relate to the session's, as a word.
#[must_use]
pub fn counted_word(counted: TokensCounted) -> &'static str {
    match counted {
        TokensCounted::InSession => "in_session",
        TokensCounted::Separate => "separate",
        TokensCounted::NotRecorded => "none",
    }
}

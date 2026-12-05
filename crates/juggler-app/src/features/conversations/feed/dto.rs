//! The conversation feed's wire types (ADR-0024): a turn with its id,
//! what a page is given when it starts following, each change after, and
//! a page of earlier turns. Built from the adapters' turns, which the
//! feed's log already redacted.

use juggler_adapters::conversation_feed::{
    Block, Detail, FeedTurn, ImageKind, ImageRef, Layout, PlanCard, Speaker, Step, StepRun,
};

/// AJ-E3401: a picture in a conversation, by reference (never its
/// pixels): the page asks for them with `conversations_image` when it
/// scrolls into view.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct TurnImageInfo {
    /// Where its line starts in the transcript.
    #[ts(type = "number")]
    pub line: u64,
    /// Which picture of that line.
    pub nth: u16,
    /// Its media type, when known (told from its header).
    pub media_type: Option<String>,
    /// Its width and height, when its header says (the page holds its
    /// space before it loads).
    pub width: Option<u32>,
    /// See `width`.
    pub height: Option<u32>,
    /// `inline` (in the transcript), `file` (a file on this Mac) or `web`
    /// (a web address: a link, never fetched).
    pub kind: String,
    /// A `web` picture's address, redacted.
    pub url: Option<String>,
}

/// AJ-E3401: a call's detail by reference, with the counts its line
/// shows before it is opened (`conversations_call_detail` reads it).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct CallDetailRefInfo {
    /// `output`, `diff`, `plan` or `web`.
    pub kind: String,
    /// Where the call's line starts.
    #[ts(type = "number | null")]
    pub call_line: Option<u64>,
    /// Where its result's line starts, once it came.
    #[ts(type = "number | null")]
    pub result_line: Option<u64>,
    /// An edit's lines added and removed.
    pub added: Option<u32>,
    /// See `added`.
    pub removed: Option<u32>,
    /// How many lines it printed.
    pub lines: Option<u32>,
    /// Its exit code, when its tool records it.
    #[ts(type = "number | null")]
    pub exit_code: Option<i64>,
}

/// AJ-E3401: a task list or plan a call wrote.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct PlanInfo {
    /// Its items, in order.
    pub items: Vec<PlanItemInfo>,
    /// Items past those sent.
    pub hidden: u32,
    /// What the plan says about itself, redacted.
    pub explanation: Option<String>,
}

/// One item of a plan.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct PlanItemInfo {
    /// What it says, redacted.
    pub text: String,
    /// It's done.
    pub done: bool,
    /// It's the one being worked on.
    pub doing: bool,
}

/// 0.5.5 J18: the tool stopped an agent turn at a limit, as its own
/// record says (the adapter's reading: never the limit's words).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct TurnLimitInfo {
    /// The window that ran out: `five_hour` (the session's 5 hours),
    /// `weekly` or `monthly`; none when the record doesn't name it.
    #[ts(optional = nullable)]
    pub window: Option<String>,
    /// When it resets, epoch ms, when the record names it.
    #[ts(type = "number | null")]
    pub resets_at_ms: Option<i64>,
}

impl TurnLimitInfo {
    /// The wire form of an adapter's limit stop.
    #[must_use]
    pub fn of(hit: &juggler_adapter::live::LimitHit) -> Self {
        Self {
            window: hit.window.map(|window| window.as_str().to_owned()),
            resets_at_ms: hit.resets_at_ms,
        }
    }
}

/// AJ-E3401: the tokens an assistant turn used, and their price when
/// its model is priced (millionths of a dollar).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct TurnUsageInfo {
    /// Fresh input tokens.
    #[ts(type = "number")]
    pub input: u64,
    /// Output tokens.
    #[ts(type = "number")]
    pub output: u64,
    /// Input read from the cache.
    #[ts(type = "number")]
    pub cache_read: u64,
    /// Input written to the cache.
    #[ts(type = "number")]
    pub cache_write: u64,
    /// The price at its model's list rates, in millionths of a dollar;
    /// `null` when its model isn't priced.
    #[ts(type = "number | null")]
    pub cost_micros: Option<u64>,
}

/// One tool call in a run of work: what a renderer needs to title and
/// draw it (redacted).
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct TurnCallInfo {
    /// The tool's name as the transcript gives it.
    pub tool: String,
    /// What it did in a few words (`ran "pnpm test"`, `Edit a.ts`).
    pub line: String,
    /// The call's own short description, when it has one.
    pub description: Option<String>,
    /// A command it ran.
    pub command: Option<String>,
    /// A file it read or wrote.
    pub file_path: Option<String>,
    /// A folder it looked in.
    pub path: Option<String>,
    /// What a search looked for.
    pub pattern: Option<String>,
    /// A web search's words.
    pub query: Option<String>,
    /// A subagent's kind.
    pub subagent_type: Option<String>,
    /// Its result came.
    pub done: bool,
    /// It failed.
    pub failed: bool,
    /// What it did to a file (`create`, `update`), when it says.
    pub result_kind: Option<String>,
    /// When it was made (epoch ms).
    #[ts(type = "number | null")]
    pub at_ms: Option<i64>,
    /// AJ-E3708: the task list it wrote, as a count, when it writes one.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub tasks: Option<crate::features::feed::dto::FeedTasksInfo>,
    /// AJ-E3401: its id (its detail is asked for by it).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub call_id: Option<String>,
    /// AJ-E3401: its detail by reference (output, diff, plan, web).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub detail: Option<CallDetailRefInfo>,
    /// AJ-E3401: the task list or plan it wrote.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub plan: Option<PlanInfo>,
    /// AJ-E3706: what it shipped (a commit, a pull request), for the
    /// feed's turn facts; never sent to a page.
    #[serde(skip)]
    #[ts(skip)]
    pub shipped: Vec<juggler_adapter::shipped::Shipped>,
    /// AJ-E3401: pictures it showed or got back.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub images: Option<Vec<TurnImageInfo>>,
}

/// A part of a turn.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct TurnBlockInfo {
    /// `text` (words), `narration` (thinking its tool shows like words)
    /// or `steps` (a run of work: tool calls and the thinking among them).
    pub kind: String,
    /// The words (markdown as written), redacted; empty for `steps`.
    pub text: String,
    /// One line per call (`ran "pnpm test"`, `Edit a.ts`), redacted;
    /// empty unless `steps`.
    pub steps: Vec<String>,
    /// Earlier calls in this run not kept.
    pub hidden: u32,
    /// The calls, one per line of `steps`.
    pub calls: Vec<TurnCallInfo>,
    /// What the model thought in this run, when the transcript keeps it.
    pub thoughts: Vec<String>,
    /// The run's title as the tool's own app writes it, when its app
    /// draws one (`Ran 3 commands`, `Recorded the case`).
    pub title: Option<String>,
    /// The same while the run is going (`Recording the case`).
    pub title_running: Option<String>,
    /// It began right after the model thought.
    pub after_thinking: bool,
    /// The message it began with.
    pub message_id: Option<String>,
    /// When it was last written (epoch ms).
    #[ts(type = "number | null")]
    pub at_ms: Option<i64>,
    /// AJ-E3106 Req.3: the tool marked these words its turn's reply
    /// (Codex's `final_answer`): the page shows them as the reply, and
    /// what it said around them folds with the work.
    pub final_answer: bool,
    /// AJ-E3401: an `image` block's picture.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub image: Option<TurnImageInfo>,
}

/// One turn, redacted, with its id.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct TurnInfo {
    /// `"{generation}:{offset}"`: the same in every read of this file.
    pub id: String,
    /// Grows each time the turn is written to.
    pub revision: u32,
    /// Where it starts in its transcript (pages back from here).
    #[ts(type = "number")]
    pub offset: u64,
    /// The last turn, and nothing has ended it: it may still grow.
    pub open: bool,
    /// `you` or `assistant`.
    pub speaker: String,
    /// Its parts, in order.
    pub blocks: Vec<TurnBlockInfo>,
    /// Earlier parts of a very long turn not kept.
    pub blocks_hidden: u32,
    /// When its last message was written (epoch ms), when known.
    #[ts(type = "number | null")]
    pub at_ms: Option<i64>,
    /// The model an assistant turn ran on, when the transcript says.
    pub model: Option<String>,
    /// Keys or tokens taken out of it.
    pub redacted: u32,
    /// AJ-E3401: the tokens an assistant turn used, when its lines say.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub usage: Option<TurnUsageInfo>,
    /// AJ-E3706: the pull requests its tool linked the session to while
    /// it ran (Claude Code's `pr-link` lines), for the feed's turn facts;
    /// never sent to a page.
    #[serde(skip)]
    #[ts(skip)]
    pub linked_prs: Vec<juggler_adapter::shipped::PullRequest>,
    /// 0.5.5 J18: the tool stopped it at a limit (an agent turn): drawn
    /// as a stop, its words never shown as a reply.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional = nullable)]
    pub limit: Option<TurnLimitInfo>,
}

/// What a page is given when it starts following a conversation.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct ConversationSnapshotInfo {
    /// `shown`; or why there's nothing: `off` (the setting), `none` (no
    /// transcript on this Mac), `compressed` (a finished rollout stored
    /// compressed), `unreadable`.
    pub state: String,
    /// What to unfollow with; changes come on the page's channel under
    /// it. `null` unless `shown`.
    #[ts(type = "number | null")]
    pub subscription: Option<u64>,
    /// The transcript read: a change of file or a rewrite is another.
    pub generation: u32,
    /// The feed's revision now; each change after is one more.
    #[ts(type = "number")]
    pub revision: u64,
    /// `stretches` (every text, each run of work one titled line: the
    /// Claude app) or `folded` (a turn's work in one row: `ChatGPT`'s Codex).
    pub layout: String,
    /// The latest turns, oldest first.
    pub turns: Vec<TurnInfo>,
    /// Where they start: read before it for earlier ones; `null` at the
    /// conversation's start.
    #[ts(type = "number | null")]
    pub earlier: Option<u64>,
    /// `ended` (stored compressed now: no more changes), `gone` (its
    /// file is gone) or `unreadable` (tried again): said over the turns.
    pub status: Option<String>,
    /// Lines too long to read (a huge tool output) passed over.
    pub skipped: u32,
}

/// A change to a followed conversation.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct ConversationDeltaInfo {
    /// The follow it's for.
    #[ts(type = "number")]
    pub subscription: u64,
    /// The transcript read (a `reset` brings another).
    pub generation: u32,
    /// One more than the last change: a gap means one was missed.
    #[ts(type = "number")]
    pub revision: u64,
    /// `append` (turns new or grown), `reset` (the conversation read
    /// again: these turns replace all) or `state` (its status changed).
    pub kind: String,
    /// The turns new or changed, oldest first (a `reset`: the latest).
    pub upserts: Vec<TurnInfo>,
    /// Turns before this offset were let go (the feed's bound).
    #[ts(type = "number | null")]
    pub dropped_before: Option<u64>,
    /// After a `reset`: where its turns start.
    #[ts(type = "number | null")]
    pub earlier: Option<u64>,
    /// As the snapshot's.
    pub layout: String,
    /// `ended`, `gone`, `unreadable`, `off`; `null`: read as usual.
    pub status: Option<String>,
    /// Lines passed over as too long, so far.
    pub skipped: u32,
}

/// A page of earlier turns.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct EarlierPageInfo {
    /// `shown`; `gone` (the follow ended: follow again); `unreadable`.
    pub state: String,
    /// The transcript read: turns of another are dropped.
    pub generation: u32,
    /// The turns, oldest first; none with `earlier` set means a long
    /// stretch with no turn was passed: read on from `earlier`.
    pub turns: Vec<TurnInfo>,
    /// Where these start; `null` at the conversation's start.
    #[ts(type = "number | null")]
    pub earlier: Option<u64>,
}

impl EarlierPageInfo {
    pub(crate) fn without(state: &str) -> Self {
        Self {
            state: state.to_owned(),
            generation: 0,
            turns: Vec::new(),
            earlier: None,
        }
    }
}

/// The wire name of a layout.
#[must_use]
pub fn layout_name(layout: Layout) -> &'static str {
    match layout {
        Layout::Stretches => "stretches",
        Layout::Folded => "folded",
    }
}

/// A turn on the wire.
#[must_use]
pub fn turn_info(turn: &FeedTurn, generation: u32, open: bool, layout: Layout) -> TurnInfo {
    TurnInfo {
        id: format!("{generation}:{}", turn.offset),
        revision: turn.revision,
        offset: turn.offset,
        open,
        speaker: match turn.speaker {
            Speaker::You => "you",
            Speaker::Assistant => "assistant",
        }
        .to_owned(),
        blocks: turn
            .blocks
            .iter()
            .map(|block| block_info(block, layout))
            .collect(),
        blocks_hidden: count(turn.blocks_hidden),
        at_ms: turn.at_ms,
        model: turn.model.clone(),
        redacted: turn.redacted,
        usage: turn.usage.map(|usage| TurnUsageInfo {
            input: usage.input,
            output: usage.output + usage.reasoning,
            cache_read: usage.cache_read,
            cache_write: usage.cache_write,
            cost_micros: None,
        }),
        linked_prs: turn.linked_prs.clone(),
        limit: turn.limit.as_ref().map(TurnLimitInfo::of),
    }
}

/// AJ-E3401: prices a turn's tokens (an assistant turn's, its model's
/// list rates at its time) with `price`.
pub fn priced(info: &mut TurnInfo, turn: &FeedTurn, price: &super::Pricer) {
    let (Some(usage), Some(model)) = (turn.usage, turn.model.as_deref()) else {
        return;
    };
    if let Some(shown) = info.usage.as_mut() {
        shown.cost_micros = price(model, turn.at_ms.unwrap_or_default(), usage)
            .filter(|usd| usd.is_finite() && *usd >= 0.0)
            .map(|usd| {
                // Whole millionths of a dollar; a turn costs far less than
                // u64 can hold.
                #[allow(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "finite, non-negative and rounded: whole millionths fit u64"
                )]
                let micros = (usd * 1_000_000.0).round() as u64;
                micros
            });
    }
}

/// A picture on the wire.
fn image_info(image: &ImageRef) -> TurnImageInfo {
    TurnImageInfo {
        line: image.line,
        nth: image.nth,
        media_type: image.media_type.clone(),
        width: image.size.map(|(width, _)| width),
        height: image.size.map(|(_, height)| height),
        kind: match image.kind {
            ImageKind::Inline => "inline",
            ImageKind::File => "file",
            ImageKind::Web(_) => "web",
        }
        .to_owned(),
        url: match &image.kind {
            ImageKind::Web(url) => Some(url.clone()),
            _ => None,
        },
    }
}

fn detail_info(detail: &Detail) -> CallDetailRefInfo {
    CallDetailRefInfo {
        kind: detail.kind.name().to_owned(),
        call_line: detail.call_line,
        result_line: detail.result_line,
        added: detail.diff.map(|diff| diff.added),
        removed: detail.diff.map(|diff| diff.removed),
        lines: detail.lines,
        exit_code: detail.exit_code,
    }
}

fn plan_info(plan: &PlanCard) -> PlanInfo {
    PlanInfo {
        items: plan
            .items
            .iter()
            .map(|item| PlanItemInfo {
                text: item.text.clone(),
                done: item.done,
                doing: item.doing,
            })
            .collect(),
        hidden: plan.hidden,
        explanation: plan.explanation.clone(),
    }
}

fn count(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

fn block_info(block: &Block, layout: Layout) -> TurnBlockInfo {
    let empty = TurnBlockInfo::default();
    match block {
        Block::Text(text) | Block::Narration(text) => TurnBlockInfo {
            kind: if matches!(block, Block::Text(_)) {
                "text"
            } else {
                "narration"
            }
            .to_owned(),
            text: text.text(),
            after_thinking: text.after_thinking,
            message_id: text.message_id.clone(),
            at_ms: text.at_ms,
            final_answer: text.final_answer && matches!(block, Block::Text(_)),
            ..empty
        },
        Block::Steps(run) => steps_info(run, layout, empty),
        Block::Image(image) => TurnBlockInfo {
            kind: "image".to_owned(),
            image: Some(image_info(image)),
            ..empty
        },
    }
}

fn steps_info(run: &StepRun, layout: Layout, empty: TurnBlockInfo) -> TurnBlockInfo {
    let titles = juggler_adapters::conversation_feed::fold_title(layout, run);
    TurnBlockInfo {
        kind: "steps".to_owned(),
        steps: run.steps.iter().map(|step| step.line.clone()).collect(),
        hidden: count(run.hidden),
        calls: run.steps.iter().map(call_info).collect(),
        thoughts: run.thoughts.clone(),
        at_ms: run.steps.last().and_then(|step| step.at_ms),
        title: titles.as_ref().map(|(done, _)| done.clone()),
        title_running: titles.map(|(_, going)| going),
        ..empty
    }
}

fn call_info(step: &Step) -> TurnCallInfo {
    let input = &step.input;
    TurnCallInfo {
        tool: step.tool.clone(),
        line: step.line.clone(),
        description: input.description.clone(),
        command: input.command.clone(),
        file_path: input.file_path.clone(),
        path: input.path.clone(),
        pattern: input.pattern.clone(),
        query: input.query.clone(),
        subagent_type: input.subagent_type.clone(),
        done: step.result.is_some(),
        failed: step.result.as_ref().is_some_and(|result| result.failed),
        result_kind: step.result.as_ref().and_then(|result| result.kind.clone()),
        at_ms: step.at_ms,
        tasks: input
            .tasks
            .map(crate::features::feed::dto::FeedTasksInfo::from),
        call_id: step.call_id.clone(),
        detail: step.detail.as_ref().map(detail_info),
        plan: step.plan.as_ref().map(plan_info),
        shipped: step
            .result
            .as_ref()
            .map(|result| result.shipped.clone())
            .unwrap_or_default(),
        images: (!step.images.is_empty()).then(|| step.images.iter().map(image_info).collect()),
    }
}

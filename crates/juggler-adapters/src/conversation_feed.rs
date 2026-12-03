//! The conversation feed (0.3.5, ADR-0024): a transcript's turns, built a
//! line at a time from whole lines and where each starts in the file.
//!
//! One builder, [`TurnLog`], serves every read of a conversation: the
//! page opening (fed forward from a turn boundary the backward scan
//! found, [`crate::last_turns::scan_back`]), following it as it grows
//! (fed what a [`crate::transcript_tail::TranscriptTail`] appends) and
//! "Show earlier" (another scan, the same builder). So turn boundaries
//! never disagree, and a turn's id, the offset of its first line, is the
//! same in every read: an appended tool call extends the open turn under
//! its id ([`FeedTurn::revision`] goes up) instead of making a new list.
//!
//! The rules, in one place: who spoke (`conversation_lines`);
//! consecutive messages of one speaker are one turn, its parts in the
//! order they came; a line the tool put in the conversation (a task's
//! notification, a command's output: a `<tag>` line of yours) ends the
//! turn before it; a message the person sent mid-turn is theirs and the
//! work after it a new turn; a subagent's lines are left out of a
//! session's conversation. A turn's parts are words, narration (thinking
//! the tool marks to be shown like words) and runs of work: the tool
//! calls between two texts, with the thinking among them, as one
//! [`StepRun`] (the Claude app's fold; its title from the tool's own
//! rules, [`fold_title`]).
//!
//! Bounded: a line longer than [`LINE_HOLD_MAX`] once its inline image
//! data is left out (`crate::inline_data`: a pasted screenshot's base64,
//! never drawn, only counted by its part) is passed over and counted;
//! text keeps its end ([`BLOCK_CHARS`]), a run its latest calls
//! ([`STEPS_MAX`]) and thoughts, a turn its latest blocks
//! ([`BLOCKS_MAX`]); the log keeps at most [`Limits`] (turns and bytes),
//! dropping its oldest turns first (they stay a "Show earlier" away).
//! With a [`Scrub`], text is redacted as it is read, so what the log
//! holds was never raw past one line.

use std::collections::{BTreeSet, HashSet, VecDeque};
use std::sync::Arc;

use juggler_core::model::TokenCounts;
use serde_json::Value;

pub use crate::conversation_detail::{DetailKind, DiffCount};
use crate::conversation_lines::{self, Call, CallResult, Message, Part, Said};
use crate::conversation_media::{Seen, SeenKind};
use crate::transcript::{TranscriptFormat, line_format};

/// The most characters one text block keeps (its end).
pub const BLOCK_CHARS: usize = 16_000;

/// The most characters one thought keeps.
pub const THOUGHT_CHARS: usize = 2_000;

/// The most thoughts one run keeps (the latest).
pub const THOUGHTS_MAX: usize = 8;

/// The most tool calls one run of them keeps (the latest).
pub const STEPS_MAX: usize = 40;

/// The most blocks one turn keeps (its latest).
pub const BLOCKS_MAX: usize = 200;

/// The longest line read, once its inline image data is left out; a
/// longer one (a huge text or tool output) is passed over and counted
/// ([`TurnLog::skipped`]).
pub const LINE_HOLD_MAX: usize = 8 * 1024 * 1024;

/// How many line ids are remembered to read a repeated line once.
const SEEN_MAX: usize = 4_096;

/// How many turns back a call's result is looked for.
const RESULT_TURNS: usize = 3;

/// Who spoke.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speaker {
    /// The person (or, in a subagent's conversation, the session that
    /// asked it).
    You,
    /// The tool's model.
    Assistant,
}

/// Which lines are the conversation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lines {
    /// A session's: a subagent's lines are left out.
    #[default]
    Session,
    /// A subagent's own transcript: its lines are the conversation.
    Subagent,
}

/// How the tool's own app draws a turn, so the page can draw it alike
/// without knowing which tool it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    /// Every text in full and each run of work as one titled line (the
    /// Claude app's Code tab).
    Stretches,
    /// A finished turn's work as one "Worked for" row, then its reply
    /// (`ChatGPT`'s Codex).
    Folded,
}

/// The inputs of a call a title needs (raw from the transcript, then
/// redacted).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CallInput {
    /// The call's own short description (a command's, a subagent's task).
    pub description: Option<String>,
    /// A command.
    pub command: Option<String>,
    /// A file.
    pub file_path: Option<String>,
    /// A folder.
    pub path: Option<String>,
    /// What a search looks for.
    pub pattern: Option<String>,
    /// A web search's words.
    pub query: Option<String>,
    /// A subagent's kind.
    pub subagent_type: Option<String>,
    /// What a call does among its kinds (`left_click`), when it says: a
    /// plain identifier only, never words.
    pub action: Option<String>,
    /// A batch's actions in order, each its name and its own action
    /// (plain identifiers, else empty).
    pub batch: Vec<(String, String)>,
    /// It opens a page by its address alone (no server's name).
    pub url_without_name: bool,
    /// AJ-E3708: the task list or plan it wrote, as a count ("3 of 7
    /// done"), when it writes one in a shape its tool's reader knows.
    pub tasks: Option<juggler_adapter::excerpts::TaskTally>,
}

impl CallInput {
    fn pieces_mut(&mut self) -> [&mut Option<String>; 7] {
        [
            &mut self.description,
            &mut self.command,
            &mut self.file_path,
            &mut self.path,
            &mut self.pattern,
            &mut self.query,
            &mut self.subagent_type,
        ]
    }

    fn bytes(&self) -> usize {
        [
            &self.description,
            &self.command,
            &self.file_path,
            &self.path,
            &self.pattern,
            &self.query,
            &self.subagent_type,
        ]
        .iter()
        .map(|piece| piece.as_ref().map_or(0, String::len))
        .sum::<usize>()
            + self.action.as_ref().map_or(0, String::len)
            + self
                .batch
                .iter()
                .map(|(name, action)| name.len() + action.len())
                .sum::<usize>()
    }
}

/// How a call ended, once its result came.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StepResult {
    /// It failed.
    pub failed: bool,
    /// What it did to a file (`create`, `update`), when it says;
    /// `blocked` when the tool didn't run it (pending approval, a sandbox
    /// refusal, the user's no: 0.5.2 G48); [`OUTCOME_UNKNOWN`] when its
    /// result doesn't say whether it worked (AJ-E1616).
    pub kind: Option<String>,
    /// AJ-E3706: what it shipped (a commit, a pull request), read from
    /// its command and the head of its output by the one parser
    /// (`common::shipped`), redacted as every turn's words are.
    pub shipped: Vec<juggler_adapter::shipped::Shipped>,
}

/// AJ-E3401: a picture in a conversation, by reference: the line it is
/// in and which picture of that line, its kind and size read from its
/// header. Never its pixels: the page asks for them when it scrolls into
/// view (`crate::conversation_media::image_at`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageRef {
    /// Where its line starts in the file.
    pub line: u64,
    /// Which picture of that line.
    pub nth: u16,
    /// Its media type (told from its header when the line holds it).
    pub media_type: Option<String>,
    /// Its width and height, when its header says.
    pub size: Option<(u32, u32)>,
    /// Where it is.
    pub kind: ImageKind,
}

/// Where a picture is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImageKind {
    /// In the transcript.
    Inline,
    /// A file on this Mac (read only inside the session's folder).
    File,
    /// On the web, by its address (redacted): a link, never fetched.
    Web(String),
}

impl ImageRef {
    fn of(line: u64, seen: Seen) -> Self {
        Self {
            line,
            nth: seen.nth,
            media_type: seen.media_type,
            size: seen.size,
            kind: match seen.kind {
                SeenKind::Inline => ImageKind::Inline,
                SeenKind::File => ImageKind::File,
                SeenKind::Web(url) => ImageKind::Web(url),
            },
        }
    }

    fn bytes(&self) -> usize {
        48 + match &self.kind {
            ImageKind::Web(url) => url.len(),
            _ => 0,
        }
    }
}

/// AJ-E3401: a call's detail, by where its lines start: read when the
/// reader opens it (`crate::conversation_detail::call_detail`), with the
/// counts a line shows before.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Detail {
    /// What it is.
    pub kind: DetailKind,
    /// Where the call's line starts.
    pub call_line: Option<u64>,
    /// Where its result's line starts, once it came.
    pub result_line: Option<u64>,
    /// An edit's size.
    pub diff: Option<DiffCount>,
    /// How many lines it printed.
    pub lines: Option<u32>,
    /// Its exit code, when the tool records it.
    pub exit_code: Option<i64>,
}

/// AJ-E3401: a task list or plan a call wrote, as items.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlanCard {
    /// Its items, in order (the first [`PLAN_ITEMS`]).
    pub items: Vec<PlanItem>,
    /// Items past those kept.
    pub hidden: u32,
    /// What the plan says about itself (Codex's `explanation`).
    pub explanation: Option<String>,
}

/// One item of a plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanItem {
    /// What it says.
    pub text: String,
    /// It's done.
    pub done: bool,
    /// It's the one being worked on.
    pub doing: bool,
}

/// The most items of a plan a card keeps.
pub const PLAN_ITEMS: usize = 50;

impl PlanCard {
    fn bytes(&self) -> usize {
        self.items
            .iter()
            .map(|item| item.text.len() + 2)
            .sum::<usize>()
            + self.explanation.as_ref().map_or(0, String::len)
    }
}

/// AJ-E1616: a step's result kind when the result came but doesn't say
/// whether it worked (a store that keeps a command's exit only in its
/// free text): neither failed nor passed.
pub const OUTCOME_UNKNOWN: &str = "unknown";

/// One tool call in a run of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// What it did in a few words (`ran "pnpm test"`, `Edit a.ts`).
    pub line: String,
    /// The tool's name as the transcript gives it.
    pub tool: String,
    /// Its id (its result names it).
    pub call_id: Option<String>,
    /// The inputs a title needs.
    pub input: CallInput,
    /// When it was made (epoch ms), when the line says.
    pub at_ms: Option<i64>,
    /// How it ended; `None` while it runs (or its result was not read).
    pub result: Option<StepResult>,
    /// AJ-E3401: where the call's line starts.
    pub at: Option<u64>,
    /// AJ-E3401: its detail by reference (output, diff, plan, web).
    pub detail: Option<Detail>,
    /// AJ-E3401: the task list or plan it wrote.
    pub plan: Option<PlanCard>,
    /// AJ-E3401: pictures it showed or got back (a screenshot).
    pub images: Vec<ImageRef>,
}

impl Step {
    fn bytes(&self) -> usize {
        self.line.len()
            + self.tool.len()
            + self.input.bytes()
            + self.plan.as_ref().map_or(0, PlanCard::bytes)
            + self.images.iter().map(ImageRef::bytes).sum::<usize>()
    }
}

/// Words, at most `max` characters (their end).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextBlock {
    kept: String,
    cut: bool,
    /// It began right after the model thought.
    pub after_thinking: bool,
    /// The id of the message it began with.
    pub message_id: Option<String>,
    /// When its latest words were written (epoch ms).
    pub at_ms: Option<i64>,
    /// AJ-E3106 Req.3: the tool marked these words its turn's reply.
    pub final_answer: bool,
}

impl TextBlock {
    /// The words, after `…` when their start was cut.
    #[must_use]
    pub fn text(&self) -> String {
        if self.cut {
            format!("…{}", self.kept.trim_start())
        } else {
            self.kept.clone()
        }
    }

    /// 0.5.5 J18: its last message's words are `words` (a message said
    /// again right after: joined, it read twice).
    fn ends_with(&self, words: &str) -> bool {
        let words = words.trim();
        !words.is_empty()
            && (self.kept.trim() == words
                || self
                    .kept
                    .strip_suffix(words)
                    .is_some_and(|head| head.ends_with("\n\n")))
    }

    fn push(&mut self, words: &str, max: usize) {
        if !self.kept.is_empty() {
            self.kept.push_str("\n\n");
        }
        self.kept.push_str(words);
        let count = self.kept.chars().count();
        if count > max {
            self.kept = self.kept.chars().skip(count - max).collect();
            self.cut = true;
        }
    }
}

/// A run of work between two texts: its tool calls and the thinking
/// among them (one fold line in the Claude app).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StepRun {
    /// The calls, the latest [`STEPS_MAX`].
    pub steps: Vec<Step>,
    /// Earlier calls in this run not kept.
    pub hidden: usize,
    /// What the model thought in it, the latest [`THOUGHTS_MAX`] (words
    /// only when the transcript keeps them).
    pub thoughts: Vec<String>,
}

/// A part of a turn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Block {
    /// Words.
    Text(TextBlock),
    /// Thinking the tool marks to be shown like words.
    Narration(TextBlock),
    /// A run of work.
    Steps(StepRun),
    /// AJ-E3401: a picture in the message (yours, pasted), by reference.
    Image(ImageRef),
}

impl Block {
    fn bytes(&self) -> usize {
        match self {
            Self::Text(text) | Self::Narration(text) => text.kept.len(),
            Self::Steps(run) => {
                run.steps.iter().map(Step::bytes).sum::<usize>()
                    + run.thoughts.iter().map(String::len).sum::<usize>()
            }
            Self::Image(image) => image.bytes(),
        }
    }
}

/// One turn: who spoke, what they wrote and did, and where it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeedTurn {
    /// Who spoke.
    pub speaker: Speaker,
    /// Its parts, in order.
    pub blocks: Vec<Block>,
    /// Earlier blocks of a very long turn not kept.
    pub blocks_hidden: usize,
    /// When its last message was written (epoch ms), when known.
    pub at_ms: Option<i64>,
    /// The model an assistant turn ran on, when the transcript says.
    pub model: Option<String>,
    /// Where its first line starts in the file: its id.
    pub offset: u64,
    /// Where its last line ends.
    pub end: u64,
    /// How many times it was written to (an open turn grows).
    pub revision: u32,
    /// Keys or tokens taken out of it.
    pub redacted: u32,
    /// AJ-E3401: the tokens an assistant turn used, when its lines say.
    pub usage: Option<TokenCounts>,
    /// AJ-E3706: the pull requests the tool linked the session to while
    /// this turn ran (Claude Code's `pr-link` lines), each once.
    pub linked_prs: Vec<juggler_adapter::shipped::PullRequest>,
    /// 0.5.5 J18: the tool stopped this agent turn at a limit (its own
    /// record of it: [`crate::conversation_lines`]), and nothing of the
    /// model's came after: a stop with its window and reset, never words.
    pub limit: Option<juggler_adapter::live::LimitHit>,
    /// The last message counted into `usage` (Claude Code repeats a
    /// message's usage on each of its lines: counted once, its latest).
    usage_last: Option<(Option<String>, TokenCounts)>,
    bytes: usize,
}

impl FeedTurn {
    /// A new turn of `speaker` starting at `offset`.
    fn starting(speaker: Speaker, offset: u64, end: u64) -> Self {
        Self {
            speaker,
            blocks: Vec::new(),
            blocks_hidden: 0,
            at_ms: None,
            model: None,
            offset,
            end,
            revision: 0,
            redacted: 0,
            usage: None,
            linked_prs: Vec::new(),
            limit: None,
            usage_last: None,
            bytes: 0,
        }
    }

    /// Counts `usage`, message `id`'s: a repeat of the last message
    /// counted replaces its count.
    fn count_usage(&mut self, id: Option<&str>, usage: TokenCounts) {
        let mut total = self.usage.unwrap_or_default();
        if let Some((last, counted)) = &self.usage_last
            && id.is_some()
            && last.as_deref() == id
        {
            total = minus(total, *counted);
        }
        total = plus(total, usage);
        self.usage = Some(total);
        self.usage_last = Some((id.map(str::to_owned), usage));
    }

    /// The turn's words, its text blocks joined.
    #[must_use]
    pub fn text(&self) -> String {
        self.blocks
            .iter()
            .filter_map(|block| match block {
                Block::Text(text) => Some(text.text()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n\n")
    }
}

fn plus(a: TokenCounts, b: TokenCounts) -> TokenCounts {
    TokenCounts {
        input: a.input.saturating_add(b.input),
        output: a.output.saturating_add(b.output),
        cache_read: a.cache_read.saturating_add(b.cache_read),
        cache_write: a.cache_write.saturating_add(b.cache_write),
        reasoning: a.reasoning.saturating_add(b.reasoning),
    }
}

fn minus(a: TokenCounts, b: TokenCounts) -> TokenCounts {
    TokenCounts {
        input: a.input.saturating_sub(b.input),
        output: a.output.saturating_sub(b.output),
        cache_read: a.cache_read.saturating_sub(b.cache_read),
        cache_write: a.cache_write.saturating_sub(b.cache_write),
        reasoning: a.reasoning.saturating_sub(b.reasoning),
    }
}

/// What changed since the last [`TurnLog::take_delta`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TurnDelta {
    /// The turns written to (new, grown, or closed), oldest first.
    pub upserts: Vec<FeedTurn>,
    /// Turns before this offset were dropped (the log's bound).
    pub dropped_before: Option<u64>,
}

impl TurnDelta {
    /// Nothing changed.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.upserts.is_empty() && self.dropped_before.is_none()
    }
}

/// How much a log keeps; past either, its oldest turns go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Turns.
    pub turns: usize,
    /// Bytes of text, thoughts and call inputs.
    pub bytes: usize,
}

impl Limits {
    /// The turns a log keeps unless told otherwise.
    pub const DEFAULT_TURNS: usize = 300;
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            turns: Self::DEFAULT_TURNS,
            bytes: 4 * 1024 * 1024,
        }
    }
}

/// Takes keys and tokens out of pieces of text (the app's D-14
/// patterns).
pub trait Scrub: Send + Sync {
    /// Cleans `pieces` in place; how many it took out.
    fn scrub(&self, pieces: &mut [String]) -> u32;
}

/// A run's title as the tool's own app writes it: done, and while it
/// runs. `None` for a tool whose app draws no such line.
#[must_use]
pub fn fold_title(layout: Layout, run: &StepRun) -> Option<(String, String)> {
    match layout {
        Layout::Stretches => Some((
            crate::claude_folds::title(run, false),
            crate::claude_folds::title(run, true),
        )),
        Layout::Folded => None,
    }
}

/// A conversation's turns, built from whole lines (see the module docs).
#[derive(Clone, Default)]
pub struct TurnLog {
    lines: Lines,
    format: Option<TranscriptFormat>,
    turns: VecDeque<FeedTurn>,
    /// A line ended the last turn: the next message starts another.
    ended: bool,
    /// The model thought since the last words or call.
    thinking: bool,
    /// The model a rollout's last `turn_context` named.
    model: Option<String>,
    seen: VecDeque<String>,
    seen_set: HashSet<String>,
    changed: BTreeSet<u64>,
    dropped: Option<u64>,
    /// Turns were dropped from the front (bound, page or scan).
    trimmed: bool,
    /// Where the first line read starts.
    start: Option<u64>,
    /// Where the next bytes [`TailLog::feed`] gets start.
    next: u64,
    skipped: u32,
    limits: Limits,
    held: usize,
    scrub: Option<Arc<dyn Scrub>>,
    /// AJ-E3706: the pull requests a `pr-link` line named so far (the
    /// tool writes a link more than once: told once).
    linked: HashSet<String>,
    /// 0.5.5 J18: the limit the last reading found used up (a rollout's
    /// `token_count`), for a stop whose record names none.
    spent: Option<juggler_adapter::live::LimitHit>,
}

impl std::fmt::Debug for TurnLog {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TurnLog")
            .field("lines", &self.lines)
            .field("turns", &self.turns.len())
            .field("start", &self.start)
            .field("skipped", &self.skipped)
            .finish_non_exhaustive()
    }
}

impl TurnLog {
    /// An empty log of `lines`.
    #[must_use]
    pub fn new(lines: Lines) -> Self {
        Self {
            lines,
            ..Self::default()
        }
    }

    /// The same, redacting what it reads with `scrub`.
    #[must_use]
    pub fn with_scrub(mut self, scrub: Arc<dyn Scrub>) -> Self {
        self.scrub = Some(scrub);
        self
    }

    /// The same, keeping at most `limits`.
    #[must_use]
    pub fn with_limits(mut self, limits: Limits) -> Self {
        self.limits = limits;
        self
    }

    /// A new empty log read the same way (its lines, limits and scrub).
    #[must_use]
    pub fn fresh(&self) -> Self {
        Self {
            lines: self.lines,
            limits: self.limits,
            scrub: self.scrub.clone(),
            ..Self::default()
        }
    }

    /// Which lines it reads.
    #[must_use]
    pub fn lines(&self) -> Lines {
        self.lines
    }

    /// How the tool's own app draws this conversation's turns (known
    /// once a line was read; Claude's until then).
    #[must_use]
    pub fn layout(&self) -> Layout {
        match self.format {
            Some(TranscriptFormat::CodexRollout) => Layout::Folded,
            _ => Layout::Stretches,
        }
    }

    /// The turns it keeps, oldest first.
    #[must_use]
    pub fn turns(&self) -> &VecDeque<FeedTurn> {
        &self.turns
    }

    /// Whether its last turn can still grow (no line has ended it).
    #[must_use]
    pub fn last_open(&self) -> bool {
        !self.ended && !self.turns.is_empty()
    }

    /// Where the turns it keeps start, when there may be earlier ones
    /// (read before it for them); `None` when it holds the
    /// conversation's start.
    #[must_use]
    pub fn earlier(&self) -> Option<u64> {
        if self.start.unwrap_or(0) == 0 && !self.trimmed {
            return None;
        }
        self.turns
            .front()
            .map(|turn| turn.offset)
            .or(self.start)
            .filter(|at| *at > 0)
    }

    /// Lines passed over as longer than [`LINE_HOLD_MAX`].
    #[must_use]
    pub fn skipped(&self) -> u32 {
        self.skipped
    }

    /// The turns written to since the last call, and where turns were
    /// dropped.
    pub fn take_delta(&mut self) -> TurnDelta {
        let changed = std::mem::take(&mut self.changed);
        TurnDelta {
            upserts: self
                .turns
                .iter()
                .filter(|turn| changed.contains(&turn.offset))
                .cloned()
                .collect(),
            dropped_before: self.dropped.take(),
        }
    }

    /// Notes that reading starts at `at` (before any line is fed): a
    /// read that finds no whole line there still knows where it began.
    pub fn begin_at(&mut self, at: u64) {
        self.start.get_or_insert(at);
    }

    /// Forgets what changed: what it holds now is what the page was
    /// given (a snapshot), not news.
    pub fn settle(&mut self) {
        self.changed.clear();
        self.dropped = None;
    }

    /// Drops its first turn: one a read began in the middle of.
    pub fn drop_first(&mut self) {
        if let Some(turn) = self.turns.pop_front() {
            self.held = self.held.saturating_sub(turn.bytes);
            self.changed.remove(&turn.offset);
            self.trimmed = true;
            self.dropped = self.turns.front().map(|first| first.offset);
        }
    }

    /// Keeps only its last `count` turns.
    pub fn keep_last(&mut self, count: usize) {
        while self.turns.len() > count {
            self.drop_first();
        }
    }

    /// One whole line (without its `\n`) that starts at `at` and ends at
    /// `end` (after its `\n`).
    pub fn line(&mut self, at: u64, end: u64, bytes: &[u8]) {
        if bytes.len() > LINE_HOLD_MAX {
            self.skipped += 1;
            return;
        }
        if bytes.iter().all(u8::is_ascii_whitespace) {
            return;
        }
        let Ok(value) = serde_json::from_slice::<Value>(bytes) else {
            return;
        };
        let format = *self.format.get_or_insert_with(|| line_format(&value));
        let said = match format {
            TranscriptFormat::ClaudeCode => conversation_lines::claude(&value),
            TranscriptFormat::CodexRollout => {
                conversation_lines::codex(&value, self.model.as_deref())
            }
        };
        match said {
            Said::Nothing => {}
            Said::Model(model) => self.model = Some(model),
            Said::Message(message) => self.message(at, end, message),
            Said::Usage { usage, spent } => {
                if let Some(usage) = usage {
                    self.usage(usage);
                }
                self.spent = spent;
            }
            Said::Results { results, sidechain } => {
                if !(sidechain && self.lines == Lines::Session) {
                    self.results(at, results);
                }
            }
            Said::PrLink { pr, at_ms } => self.pr_link(pr, at_ms),
            Said::Limit {
                hit,
                sidechain,
                uuid,
            } => {
                if !(sidechain && self.lines == Lines::Session) {
                    self.limit(at, end, hit, uuid.as_deref());
                }
            }
        }
    }

    /// 0.5.5 J18: the tool stopped the turn at a limit: the agent's turn
    /// (a new one after the person's request) holds the stop. Another stop
    /// before anything of the model's replaces it (each retry at the limit
    /// writes one): said once, never as words.
    fn limit(
        &mut self,
        at: u64,
        end: u64,
        mut hit: juggler_adapter::live::LimitHit,
        uuid: Option<&str>,
    ) {
        if let Some(uuid) = uuid
            && !self.first_sight(uuid)
        {
            return;
        }
        // A stop that names no window (Codex's) takes the reading's before it.
        if hit.window.is_none()
            && hit.resets_at_ms.is_none()
            && let Some(spent) = self.spent
        {
            hit.window = spent.window;
            hit.resets_at_ms = spent.resets_at_ms;
        }
        let new_turn = std::mem::take(&mut self.ended)
            || self
                .turns
                .back()
                .is_none_or(|last| last.speaker != Speaker::Assistant);
        if new_turn {
            if let Some(last) = self.turns.back() {
                self.changed.insert(last.offset);
            }
            self.turns
                .push_back(FeedTurn::starting(Speaker::Assistant, at, end));
        }
        let Some(turn) = self.turns.back_mut() else {
            return;
        };
        turn.end = end;
        if hit.at_ms > 0 {
            turn.at_ms = Some(hit.at_ms);
        }
        turn.limit = Some(hit);
        self.thinking = false;
        self.touched_last();
    }

    /// AJ-E3706: a pull request the tool linked the session to, kept on
    /// the turn that ran when the line was written: the first agent turn
    /// that ended at or after it, else the newest turn while it is the
    /// agent's (still running); either only with its request read before
    /// that time, so a link from before the window is never put on a
    /// later turn. Told once per pull request.
    fn pr_link(&mut self, pr: juggler_adapter::shipped::PullRequest, at_ms: Option<i64>) {
        const SLACK_MS: i64 = 2_000;
        let Some(at) = at_ms else {
            return;
        };
        if self.linked.contains(&pr.key()) {
            return;
        }
        let ends_after = self.turns.iter().position(|turn| {
            turn.speaker == Speaker::Assistant && turn.at_ms.is_some_and(|end| end >= at - SLACK_MS)
        });
        let running = self
            .turns
            .back()
            .filter(|turn| turn.speaker == Speaker::Assistant)
            .map(|_| self.turns.len() - 1);
        let Some(index) = ends_after.or(running) else {
            return;
        };
        let asked_before = self.turns.iter().take(index).any(|turn| {
            turn.speaker == Speaker::You && turn.at_ms.is_some_and(|asked| asked <= at)
        });
        if !asked_before {
            return;
        }
        self.linked.insert(pr.key());
        let turn = &mut self.turns[index];
        turn.linked_prs.push(pr);
        turn.revision = turn.revision.saturating_add(1);
        self.changed.insert(turn.offset);
    }

    fn message(&mut self, at: u64, end: u64, message: Message) {
        if message.sidechain && self.lines == Lines::Session {
            return;
        }
        if let Some(uuid) = &message.uuid
            && !self.first_sight(uuid)
        {
            return;
        }
        // A tool's own line in the conversation (`<command-name>`, a
        // task's notification) isn't shown, but ends the turn before it.
        if message.speaker == Speaker::You && message.text().starts_with('<') {
            if !self.ended
                && let Some(last) = self.turns.back()
            {
                // It closes: said again so the page knows.
                self.changed.insert(last.offset);
            }
            self.ended = true;
            return;
        }
        // Thinking kept in no words (a rollout's reasoning) is a mark only.
        let shown = message.parts.iter().any(|part| match part {
            Part::Thought { text, .. } => !text.is_empty(),
            Part::Text(_) | Part::Call(_) | Part::Image(_) => true,
        });
        if !shown {
            self.thinking = true;
            return;
        }
        let Message {
            speaker,
            parts,
            message_id,
            model,
            at_ms,
            final_answer,
            usage,
            ..
        } = message;
        let (parts, redacted) = self.scrubbed(parts);
        let new_turn = std::mem::take(&mut self.ended)
            || self.turns.back().is_none_or(|last| last.speaker != speaker);
        if new_turn {
            if let Some(last) = self.turns.back() {
                self.changed.insert(last.offset);
            }
            self.turns.push_back(FeedTurn::starting(speaker, at, end));
            // J18: a reading from before the person's request is the last turn's.
            if speaker == Speaker::You {
                self.spent = None;
            }
        }
        let Some(turn) = self.turns.back_mut() else {
            return;
        };
        turn.end = end;
        turn.at_ms = at_ms.or(turn.at_ms);
        // J18: the model wrote after a stop: the turn carried on.
        if speaker == Speaker::Assistant {
            turn.limit = None;
        }
        if model.is_some() {
            turn.model = model;
        }
        if let Some(usage) = usage {
            turn.count_usage(message_id.as_deref(), usage);
        }
        let said = Origin {
            message_id,
            at_ms,
            final_answer,
        };
        for part in parts {
            match part {
                Part::Text(text) => {
                    push_text(turn, &text, self.thinking, &said);
                    self.thinking = false;
                }
                Part::Thought { text, narration } => {
                    if narration && !text.is_empty() {
                        push_narration(turn, &text, &said);
                    } else if !text.is_empty() {
                        push_thought(turn, &text);
                    }
                    self.thinking = true;
                }
                Part::Call(call) => {
                    push_step(turn, call, at_ms, Some(at));
                    self.thinking = false;
                }
                Part::Image(seen) => turn.blocks.push(Block::Image(ImageRef::of(at, seen))),
            }
        }
        if turn.blocks.len() > BLOCKS_MAX {
            let cut = turn.blocks.len() - BLOCKS_MAX;
            turn.blocks.drain(..cut);
            turn.blocks_hidden += cut;
        }
        turn.redacted = turn.redacted.saturating_add(redacted);
        self.touched_last();
    }

    /// AJ-E3401: tokens the last reply used (a rollout's count, after
    /// it): the last turn's, when it is the model's.
    fn usage(&mut self, usage: TokenCounts) {
        if let Some(turn) = self.turns.back_mut()
            && turn.speaker == Speaker::Assistant
        {
            turn.count_usage(None, usage);
            turn.revision = turn.revision.saturating_add(1);
            self.changed.insert(turn.offset);
        }
    }

    /// The calls `results` (on the line at `at`) answer, marked done
    /// (looked for in the last few turns, where their calls are), with
    /// their output's reference and their pictures.
    fn results(&mut self, at: u64, results: Vec<CallResult>) {
        let scrub = self.scrub.clone();
        for result in results {
            let found =
                self.turns
                    .iter_mut()
                    .rev()
                    .take(RESULT_TURNS)
                    .find_map(|turn| {
                        let step = turn.blocks.iter_mut().rev().find_map(|block| match block {
                            Block::Steps(run) => run.steps.iter_mut().rev().find(|step| {
                                step.call_id.as_deref() == Some(result.call_id.as_str())
                            }),
                            _ => None,
                        })?;
                        let (shipped, redacted) = shipped_by(step, &result, scrub.as_deref());
                        step.result = Some(StepResult {
                            failed: result.failed,
                            kind: result.kind.clone(),
                            shipped,
                        });
                        answered(step, at, &result);
                        turn.redacted = turn.redacted.saturating_add(redacted);
                        turn.revision = turn.revision.saturating_add(1);
                        Some(turn.offset)
                    });
            if let Some(offset) = found {
                self.changed.insert(offset);
            }
        }
    }

    /// The last turn was written to: its revision, its size, the bound.
    fn touched_last(&mut self) {
        let Some(turn) = self.turns.back_mut() else {
            return;
        };
        turn.revision = turn.revision.saturating_add(1);
        let bytes: usize = turn.blocks.iter().map(Block::bytes).sum();
        self.held = self.held.saturating_sub(turn.bytes) + bytes;
        turn.bytes = bytes;
        self.changed.insert(turn.offset);
        while self.turns.len() > 1
            && (self.turns.len() > self.limits.turns || self.held > self.limits.bytes)
        {
            self.drop_first();
        }
    }

    /// `parts`, each cut to what a block keeps and redacted when the log
    /// scrubs; how many keys or tokens were taken out.
    fn scrubbed(&self, parts: Vec<Part>) -> (Vec<Part>, u32) {
        // A margin past what a block keeps: a key at the cut stays whole
        // enough to be found.
        let mut parts: Vec<Part> = parts
            .into_iter()
            .map(|part| match part {
                Part::Text(text) => Part::Text(end_of(&text, BLOCK_CHARS + 1_024)),
                Part::Thought { text, narration } => Part::Thought {
                    text: end_of(&text, THOUGHT_CHARS + 1_024),
                    narration,
                },
                other => other,
            })
            .collect();
        let Some(scrub) = &self.scrub else {
            return (parts, 0);
        };
        let mut pieces: Vec<String> = Vec::new();
        for part in &mut parts {
            match part {
                Part::Text(text) | Part::Thought { text, .. } => pieces.push(std::mem::take(text)),
                Part::Call(call) => {
                    pieces.push(std::mem::take(&mut call.line));
                    for piece in call.input.pieces_mut() {
                        pieces.push(piece.take().unwrap_or_default());
                    }
                    for piece in plan_pieces(call.plan.as_mut()) {
                        pieces.push(std::mem::take(piece));
                    }
                }
                Part::Image(seen) => {
                    if let SeenKind::Web(url) = &mut seen.kind {
                        pieces.push(std::mem::take(url));
                    }
                }
            }
        }
        let redacted = scrub.scrub(&mut pieces);
        let mut pieces = pieces.into_iter();
        let mut next = || pieces.next().unwrap_or_default();
        for part in &mut parts {
            match part {
                Part::Text(text) | Part::Thought { text, .. } => *text = next(),
                Part::Call(call) => {
                    call.line = next();
                    for piece in call.input.pieces_mut() {
                        let words = next();
                        *piece = (!words.is_empty()).then_some(words);
                    }
                    for piece in plan_pieces(call.plan.as_mut()) {
                        *piece = next();
                    }
                }
                Part::Image(seen) => {
                    if let SeenKind::Web(url) = &mut seen.kind {
                        *url = next();
                    }
                }
            }
        }
        (parts, redacted)
    }

    /// Whether the line id `uuid` is new (it's remembered, bounded).
    fn first_sight(&mut self, uuid: &str) -> bool {
        if self.seen_set.contains(uuid) {
            return false;
        }
        if self.seen.len() >= SEEN_MAX
            && let Some(old) = self.seen.pop_front()
        {
            self.seen_set.remove(&old);
        }
        self.seen.push_back(uuid.to_owned());
        self.seen_set.insert(uuid.to_owned());
        true
    }
}

/// A plan's words, in order, to redact in place.
fn plan_pieces(plan: Option<&mut PlanCard>) -> Vec<&mut String> {
    let Some(plan) = plan else {
        return Vec::new();
    };
    let mut pieces: Vec<&mut String> = plan.items.iter_mut().map(|item| &mut item.text).collect();
    if let Some(explanation) = plan.explanation.as_mut() {
        pieces.push(explanation);
    }
    pieces
}

/// A call's result came (on the line at `at`): its output's reference
/// and its pictures.
fn answered(step: &mut Step, at: u64, result: &CallResult) {
    step.images.extend(
        result
            .images
            .iter()
            .cloned()
            .map(|seen| ImageRef::of(at, seen)),
    );
    if let Some(detail) = step.detail.as_mut() {
        detail.result_line = Some(at);
        if let Some(output) = result.output {
            detail.lines = detail.lines.or(Some(output.lines));
            detail.exit_code = output.exit_code;
        }
    } else if let Some(output) = result.output {
        step.detail = Some(Detail {
            kind: DetailKind::Output,
            call_line: step.at,
            result_line: Some(at),
            diff: None,
            lines: Some(output.lines),
            exit_code: output.exit_code,
        });
    }
}

/// Where a message's words came from: its id and time.
struct Origin {
    message_id: Option<String>,
    at_ms: Option<i64>,
    final_answer: bool,
}

/// `text`'s end, at most `max` characters.
pub(crate) fn end_of(text: &str, max: usize) -> String {
    let count = text.chars().count();
    if count <= max {
        return text.to_owned();
    }
    text.chars().skip(count - max).collect()
}

fn push_text(turn: &mut FeedTurn, text: &str, thought: bool, said: &Origin) {
    if text.is_empty() {
        return;
    }
    // A reply the tool marked never joins its commentary, nor the reverse.
    if let Some(Block::Text(last)) = turn.blocks.last_mut()
        && last.final_answer == said.final_answer
    {
        // 0.5.5 J18: the same words again, right after (a retry's), once.
        if last.ends_with(text) {
            last.at_ms = said.at_ms.or(last.at_ms);
            return;
        }
        last.push(text, BLOCK_CHARS);
        last.at_ms = said.at_ms.or(last.at_ms);
        return;
    }
    let mut block = TextBlock {
        after_thinking: thought,
        message_id: said.message_id.clone(),
        at_ms: said.at_ms,
        final_answer: said.final_answer,
        ..TextBlock::default()
    };
    block.push(text, BLOCK_CHARS);
    turn.blocks.push(Block::Text(block));
}

fn push_narration(turn: &mut FeedTurn, text: &str, said: &Origin) {
    let mut block = TextBlock {
        after_thinking: true,
        message_id: said.message_id.clone(),
        at_ms: said.at_ms,
        ..TextBlock::default()
    };
    block.push(text, BLOCK_CHARS);
    turn.blocks.push(Block::Narration(block));
}

/// The run of work the next call or thought joins: the last block when
/// it is one, else a new one.
fn run_of(turn: &mut FeedTurn) -> Option<&mut StepRun> {
    if !matches!(turn.blocks.last(), Some(Block::Steps(_))) {
        turn.blocks.push(Block::Steps(StepRun::default()));
    }
    match turn.blocks.last_mut() {
        Some(Block::Steps(run)) => Some(run),
        _ => None,
    }
}

fn push_thought(turn: &mut FeedTurn, text: &str) {
    let Some(run) = run_of(turn) else {
        return;
    };
    run.thoughts.push(end_of(text, THOUGHT_CHARS));
    let cut = run.thoughts.len().saturating_sub(THOUGHTS_MAX);
    run.thoughts.drain(..cut);
}

fn push_step(turn: &mut FeedTurn, call: Call, at_ms: Option<i64>, at: Option<u64>) {
    let Some(run) = run_of(turn) else {
        return;
    };
    let images = at.map_or_else(Vec::new, |line| {
        call.images
            .into_iter()
            .map(|seen| ImageRef::of(line, seen))
            .collect()
    });
    run.steps.push(Step {
        detail: call.detail.map(|(kind, diff)| Detail {
            kind,
            call_line: at,
            result_line: None,
            diff,
            lines: None,
            exit_code: None,
        }),
        plan: call.plan,
        images,
        line: call.line,
        tool: call.tool,
        call_id: call.call_id,
        input: call.input,
        at_ms,
        result: None,
        at,
    });
    let cut = run.steps.len().saturating_sub(STEPS_MAX);
    run.steps.drain(..cut);
    run.hidden += cut;
}

/// AJ-E3706: what a call shipped, from its command and its result's
/// head (the exit when kept; a failed one ships nothing), redacted; with
/// how many keys or tokens were taken out.
fn shipped_by(
    step: &Step,
    result: &CallResult,
    scrub: Option<&dyn Scrub>,
) -> (Vec<juggler_adapter::shipped::Shipped>, u32) {
    let (Some(command), Some(head)) = (step.input.command.as_deref(), result.head.as_deref())
    else {
        return (Vec::new(), 0);
    };
    let exit = if result.failed {
        Some(1)
    } else {
        result.output.and_then(|output| output.exit_code)
    };
    let mut shipped = crate::common::shipped::parse(command, exit, head);
    let redacted = scrub_shipped(&mut shipped, scrub);
    (shipped, redacted)
}

/// AJ-E3706: redacts what shipped facts say (a branch, a subject, a
/// title) as every turn's words are; how many keys or tokens it took out.
fn scrub_shipped(
    shipped: &mut [juggler_adapter::shipped::Shipped],
    scrub: Option<&dyn Scrub>,
) -> u32 {
    use juggler_adapter::shipped::Shipped;
    let Some(scrub) = scrub else {
        return 0;
    };
    let mut pieces: Vec<String> = Vec::new();
    for item in shipped.iter_mut() {
        match item {
            Shipped::Commit(commit) => {
                pieces.push(std::mem::take(&mut commit.subject));
                pieces.push(commit.branch.take().unwrap_or_default());
            }
            Shipped::PullRequest(pr) => pieces.push(pr.title.take().unwrap_or_default()),
        }
    }
    let redacted = scrub.scrub(&mut pieces);
    let mut pieces = pieces.into_iter();
    for item in shipped.iter_mut() {
        match item {
            Shipped::Commit(commit) => {
                commit.subject = pieces.next().unwrap_or_default();
                commit.branch = pieces.next().filter(|branch| !branch.is_empty());
            }
            Shipped::PullRequest(pr) => pr.title = pieces.next().filter(|title| !title.is_empty()),
        }
    }
    redacted
}

/// AJ-E3705 Part C: a store's turns (a conversation a tool keeps in a
/// database, [`juggler_adapter::stored_turns`]) as the turns a transcript
/// gives, through the same bounds and the same redaction as `log`'s lines
/// (its scrub): each turn keyed by its first message's row, its words one
/// block per run of them, its calls one run of work per run of calls, each
/// with its result. So every reader of turns reads a store's as it reads a
/// transcript's.
#[must_use]
pub fn stored_feed_turns(
    read: &juggler_adapter::stored_turns::StoredTurns,
    log: &TurnLog,
) -> Vec<FeedTurn> {
    use juggler_adapter::stored_turns::{StoredPart, StoredSpeaker};
    read.turns
        .iter()
        .map(|turn| {
            // 0.5.5 J18: a stop is the turn's state, never a part drawn.
            let stored: Vec<&StoredPart> = turn
                .parts
                .iter()
                .filter(|part| !matches!(part, StoredPart::Limit(_)))
                .collect();
            let parts: Vec<Part> = stored
                .iter()
                .filter_map(|part| match part {
                    StoredPart::Words(text) => Some(Part::Text(text.clone())),
                    StoredPart::Call(call) => Some(Part::Call(Call {
                        line: call.line.clone(),
                        tool: call.tool.clone(),
                        call_id: None,
                        input: CallInput {
                            description: call.description.clone(),
                            command: call.command.clone(),
                            file_path: call.file_path.clone(),
                            path: call.path.clone(),
                            pattern: call.pattern.clone(),
                            query: call.query.clone(),
                            subagent_type: call.subagent_type.clone(),
                            tasks: call.tasks,
                            ..CallInput::default()
                        },
                        detail: None,
                        plan: None,
                        images: Vec::new(),
                    })),
                    StoredPart::Limit(_) => None,
                })
                .collect();
            let (parts, redacted) = log.scrubbed(parts);
            let mut out = FeedTurn::starting(
                match turn.speaker {
                    StoredSpeaker::You => Speaker::You,
                    StoredSpeaker::Assistant => Speaker::Assistant,
                },
                turn.key,
                turn.key,
            );
            out.at_ms = turn.at_ms;
            out.model.clone_from(&turn.model);
            out.redacted = redacted;
            let said = Origin {
                message_id: None,
                at_ms: turn.at_ms,
                final_answer: false,
            };
            out.limit = match turn.parts.last() {
                Some(StoredPart::Limit(hit)) => Some(*hit),
                _ => None,
            };
            for (part, stored) in parts.into_iter().zip(stored) {
                match (part, stored) {
                    (Part::Text(text), _) => push_text(&mut out, &text, false, &said),
                    (Part::Call(call), StoredPart::Call(stored)) => {
                        push_step(&mut out, call, stored.at_ms, None);
                        if let Some(Block::Steps(run)) = out.blocks.last_mut()
                            && let Some(step) = run.steps.last_mut()
                        {
                            let mut shipped = stored.shipped.clone();
                            out.redacted = out
                                .redacted
                                .saturating_add(scrub_shipped(&mut shipped, log.scrub.as_deref()));
                            step.result = stored.done.then(|| StepResult {
                                failed: stored.failed,
                                // AJ-E1616: a result that doesn't say
                                // whether it worked.
                                kind: stored.outcome_unknown.then(|| OUTCOME_UNKNOWN.to_owned()),
                                shipped,
                            });
                        }
                    }
                    _ => {}
                }
            }
            let over = out.blocks.len().saturating_sub(BLOCKS_MAX);
            out.blocks.drain(..over);
            out.blocks_hidden = over;
            out.bytes = out.blocks.iter().map(Block::bytes).sum();
            out
        })
        .collect()
}

impl crate::transcript_tail::TailLog for TurnLog {
    const LINE_MAX: usize = LINE_HOLD_MAX;
    const DROP_INLINE_DATA: bool = true;

    fn feed(&mut self, bytes: &[u8]) {
        let at = self.next;
        self.feed_at(bytes, at);
    }

    fn feed_at(&mut self, bytes: &[u8], base: u64) {
        self.start.get_or_insert(base);
        let mut at = base;
        for line in bytes.split(|b| *b == b'\n') {
            let end = at + line.len() as u64 + 1;
            if !line.is_empty() {
                self.line(at, end, line);
            }
            at = end;
        }
        self.next = base + bytes.len() as u64;
    }

    fn feed_line(&mut self, at: u64, end: u64, bytes: &[u8]) {
        self.start.get_or_insert(at);
        let line = bytes.strip_suffix(b"\n").unwrap_or(bytes);
        if !line.is_empty() {
            self.line(at, end, line);
        }
        self.next = end;
    }

    fn skipped_line(&mut self, at: u64) {
        self.start.get_or_insert(at);
        self.skipped += 1;
    }
}

#[cfg(test)]
#[path = "conversation_feed_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "conversation_feed_shipped_tests.rs"]
mod shipped_tests;

#[cfg(test)]
#[path = "conversation_feed_limit_tests.rs"]
mod limit_tests;

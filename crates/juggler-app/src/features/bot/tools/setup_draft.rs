//! AJ-E3871: `draft`'s `what: setup`, a step of setting AI Juggler up
//! with Bot (`bot::setup`). It writes nothing: it returns the setup draft
//! (`ConfirmDraft::Setup`), which the turn applies when it is kept (the
//! walk's state, a user-tier memory) and shows as the topic's card; only
//! the user's click on the card opens the app's flow.
//!
//! The words say `start` (the walk's next topic), name a topic by its id
//! (proposed), `skip <id>` (that topic
//! skipped, the next one proposed), `skip` (the walk skipped) or `later`
//! (paused). The model reads the user's intent; code checks the topic
//! against the table and gives the model what to say: the topic's own
//! lines and the guide's passage it teaches from (the guide's words, so a
//! feature we don't have is never taught).

use crate::features::ai::tools::{ConfirmDraft, StepLine, ToolCx, ToolError, ToolOutput};
use crate::features::bot::setup::{COUNTED, SetupAct, Topic, act_of, number, topic};

/// The most characters of the guide's passage a step is given.
const PASSAGE: usize = 320;

/// The guide's passage `topic` teaches from: its heading's, else its
/// page's opening; cut at a sentence end within [`PASSAGE`].
fn passage(topic: &Topic) -> Option<String> {
    let chunks = super::guide::chunks();
    let chunk = topic
        .heading
        .and_then(|h| {
            chunks
                .iter()
                .find(|c| c.page == topic.page && c.heading == h)
        })
        .or_else(|| chunks.iter().find(|c| c.page == topic.page))?;
    let text = super::guide::plain(chunk);
    let cut = if text.chars().count() <= PASSAGE {
        text
    } else {
        let head: String = text.chars().take(PASSAGE).collect();
        match head.rfind(['.', '!', '?']) {
            Some(end) if end > PASSAGE / 3 => head[..=end].to_owned(),
            _ => format!("{}\u{2026}", head.trim_end()),
        }
    };
    Some(format!(
        "- From the guide, {}: {cut}",
        super::guide::place(chunk)
    ))
}

/// The steps' places in words.
const ORDINALS: [&str; 8] = [
    "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth",
];

/// A topic's place, as the card says it.
fn place(topic: &Topic) -> String {
    match number(topic) {
        0 => "before the steps".to_owned(),
        // Run 5's model read "1 of 8" and "step 1 of 8" as "1 step left".
        n => format!(
            "the {} of {COUNTED} steps",
            usize::try_from(n)
                .ok()
                .and_then(|n| n.checked_sub(1))
                .and_then(|at| ORDINALS.get(at))
                .copied()
                .unwrap_or("next")
        ),
    }
}

/// The lines a proposed topic gives the model.
fn proposed(topic: &Topic, out: &mut Vec<String>) {
    // 0.5.10 (AJ-E3888: Apple's model said the one line back whole, "say
    // in a sentence or two what it is for; the card's button does…"): the
    // card is a fact; what to say is its own line, said in its own words.
    // Run 6's model read "its button does the rest, only when the user
    // clicks it" as "I can't continue the setup": the card is said shown.
    out.push(format!(
        "- Shown now, on the card under your answer: \u{201c}{}\u{201d} ({}); its button does the step when the user clicks it.",
        topic.title,
        place(topic),
    ));
    out.push(format!(
        "- What to say now, in a sentence or two of your own to the user (never these words): {}",
        topic.teach
    ));
    out.extend(passage(topic));
}

/// `draft`'s setup step.
///
/// # Errors
///
/// Words that name no topic, or no act.
pub fn draft(words: &str, cx: &ToolCx<'_>) -> Result<ToolOutput, ToolError> {
    let (walk, name_known) = cx.reads.setup_walk();
    let walk = walk.unwrap_or_default();
    let act = walk.resolved(&act_of(words).map_err(ToolError::Refused)?, name_known);
    let mut facts = Vec::new();
    if let SetupAct::SkipTopic(id) = &act
        && let Some(skipped) = topic(id)
    {
        facts.push(format!("- Skipped \u{201c}{}\u{201d}.", skipped.title));
    }
    let shown = walk.shown(&act, cx.now_ms, name_known);
    match (&act, shown) {
        (SetupAct::Propose(_) | SetupAct::SkipTopic(_) | SetupAct::Next, Some(topic)) => proposed(topic, &mut facts),
        (SetupAct::Propose(_) | SetupAct::SkipTopic(_) | SetupAct::Next, None) => facts.push(
            "- Every setup step is done or skipped: setup is finished. Settings \u{203a} AI models has Set up again."
                .to_owned(),
        ),
        (SetupAct::SkipAll, _) => facts.push(
            "- Setup skipped. You won't offer it again; Continue setup on Bot's start screen picks it up any time.".to_owned(),
        ),
        (SetupAct::Pause, _) => facts.push(
            "- Setup paused where they left it. Continue setup on Bot's start screen picks it up again.".to_owned(),
        ),
    }
    let title = shown.map(|t| t.title.to_owned()).unwrap_or_default();
    Ok(ToolOutput {
        draft: Some(ConfirmDraft::Setup { act }),
        facts,
        line: StepLine {
            key: "drafted_setup",
            args: vec![title],
        },
        ..ToolOutput::default()
    })
}

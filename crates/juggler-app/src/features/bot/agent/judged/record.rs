//! The one record of what a step was given (§3.6): the prompt as sent,
//! line by line, each with its section. What a tool returned this turn
//! is always given (its handle tables too); the step's own wording (the
//! instruction, our notes and the questions to check) is not, nor is a
//! line's "(why: …)". The user's words are their own section, and Bot's
//! own earlier replies another: said back, never a record.

use super::reader;
use crate::features::bot::dto::BotLang;

/// Where a given line comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Section {
    /// Before any part.
    Top,
    /// A part of the prompt (`<user>`, `<screen>`, `<now>`, `<context>`).
    Part(String),
    /// What a tool returned this turn.
    Result(String),
    /// The user's own words this conversation.
    Said,
    /// Bot's own earlier replies.
    BotSaid,
    /// The rest of the conversation's thread.
    Thread,
    /// The user's node: what Bot was told and noticed.
    UserNode,
    /// The user's node: how Bot's memory works, and its counts.
    UserNodeHow,
    /// Given in an earlier turn of this conversation.
    Earlier,
}

impl Section {
    /// Its name in the log.
    #[must_use]
    pub fn name(&self) -> String {
        match self {
            Self::Top => "top".to_owned(),
            Self::Part(p) => p.clone(),
            Self::Result(t) => format!("result:{t}"),
            Self::Said => "said".to_owned(),
            Self::BotSaid => "bot_said".to_owned(),
            Self::Thread => "thread".to_owned(),
            Self::UserNode => "user_node".to_owned(),
            Self::UserNodeHow => "user_node_how".to_owned(),
            Self::Earlier => "earlier".to_owned(),
        }
    }

    /// A record's line: not the user's words, nor Bot's, nor the thread.
    #[must_use]
    pub const fn is_record(&self) -> bool {
        !matches!(self, Self::Said | Self::BotSaid | Self::Thread)
    }
}

/// One given line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// Its section.
    pub section: Section,
    /// Its words, without its "(why: …)".
    pub text: String,
    /// The time frames it inherits from the lines it stands under.
    pub frames: Vec<String>,
    /// The line it stands under, if any.
    pub parent: String,
}

/// The step's own wording: never what it was given.
const DIRECTIVES: [&str; 8] = [
    "Question:",
    "Note from AI Juggler:",
    "Your next step:",
    "Steps so far:",
    "Read by its meaning:",
    "Already in your context:",
    "Check for yourself, never say it:",
    "- Check for yourself, never say it:",
];

/// The user node's line kinds, as the prompt builder writes them.
/// The part the user's node is given in (the world pack's `user` kind):
/// every line of it is the node's, however the prompt words it ("You
/// told Bot …", "The user's name is …").
pub const USER_PART: &str = "user";

/// Whether a line of the user's node says what the user told Bot ("You
/// told Bot: …", "the user hasn't told Bot anything").
#[must_use]
pub fn told_line(text: &str) -> bool {
    text.to_lowercase().contains("told bot")
}

/// Lines of the user's node given outside its part (older wordings).
const USER_NODE: [&str; 6] = [
    "- Bot noticed",
    "- Your own acts",
    "- You told Bot",
    "- How Bot works (memory)",
    "- A fact Bot keeps",
    "- About you",
];

/// A line without its "(why: …)" (our words about why it is there).
#[must_use]
pub fn without_why(line: &str) -> String {
    let mut out = line.to_owned();
    while let Some(i) = out.find("(why: ") {
        let mut depth = 0usize;
        let mut end = None;
        for (k, c) in out[i..].char_indices() {
            match c {
                '(' => depth += 1,
                ')' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        end = Some(i + k + 1);
                        break;
                    }
                }
                _ => {}
            }
        }
        let Some(end) = end else { break };
        let start = out[..i].trim_end().len();
        out.replace_range(start..end, "");
    }
    out
}

/// A `<part>` or `</part>` line: whether it closes, and its name.
fn part_tag(s: &str) -> Option<(bool, String)> {
    let rest = s.strip_prefix('<')?;
    let (closing, rest) = rest.strip_prefix('/').map_or((false, rest), |r| (true, r));
    let name: String = rest
        .chars()
        .take_while(|c| c.is_ascii_lowercase() || *c == '_')
        .collect();
    if name.is_empty() || !rest[name.len()..].contains('>') {
        return None;
    }
    Some((closing, name))
}

/// Whether a line points at another part ("… under Bot's memory in
/// `<context>`").
fn points(text: &str) -> bool {
    let mut from = 0;
    while let Some(i) = text.get(from..).and_then(|t| t.find('<')).map(|i| from + i) {
        let tag: String = text[i + 1..]
            .chars()
            .take_while(|c| c.is_ascii_lowercase() || *c == '_')
            .collect();
        if !tag.is_empty() && text[i + 1 + tag.len()..].starts_with('>') {
            return true;
        }
        from = i + 1;
    }
    false
}

/// The line's lead (before its first ": ", a colon after a non-digit).
fn lead(text: &str) -> Option<&str> {
    let mut from = 0;
    while let Some(i) = text.get(from..).and_then(|t| t.find(':')).map(|i| from + i) {
        let after_ok = text[i + 1..].chars().next().is_none_or(char::is_whitespace);
        let before_ok = text[..i]
            .chars()
            .next_back()
            .is_some_and(|c| !c.is_ascii_digit());
        if i > 0 && after_ok && before_ok {
            return Some(&text[..i]);
        }
        from = i + 1;
    }
    None
}

/// The record lines of `prompt` (never the conversation's) that hold a
/// figure: what a later turn of the conversation may hold one to.
pub fn figure_lines(prompt: &str) -> impl Iterator<Item = Line> {
    record(prompt)
        .into_iter()
        .filter(|l| l.section.is_record())
        .filter(|l| l.text.chars().any(|c| c.is_ascii_digit()))
}

/// What a step was given, line by line.
#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one pass over the prompt's lines, each kind in turn"
)]
pub fn record(prompt: &str) -> Vec<Line> {
    let mut lines = Vec::new();
    let mut section = Section::Top;
    let mut in_quote = false;
    // A prompt that opens with the instructions (`prompt::instructions`'
    // role line, "You are …") has them before its first part: their
    // examples ("stop api", "the api session") are no line it was given.
    let mut in_instructions = prompt.trim_start().starts_with("You are ");
    let mut parents: Vec<(usize, Vec<String>, String)> = Vec::new();
    let said = |text: String| Line {
        section: Section::Said,
        text,
        frames: Vec::new(),
        parent: String::new(),
    };
    for raw in prompt.lines() {
        let s = raw.trim();
        if s == "\"\"\"" {
            in_quote = !in_quote;
            continue;
        }
        if !in_quote {
            if let Some((closing, name)) = part_tag(s) {
                in_instructions = false;
                section = if closing {
                    Section::Top
                } else {
                    Section::Part(name)
                };
                continue;
            }
            if let Some(rest) = s.strip_prefix("Result of ") {
                let tool: String = rest
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                if !tool.is_empty() {
                    section = Section::Result(tool);
                    continue;
                }
            }
        }
        if s.is_empty() || (in_instructions && section == Section::Top) {
            continue;
        }
        if !in_quote {
            if let Some(q) = s
                .strip_prefix("Question: ")
                .filter(|q| q.starts_with('\u{201c}') && q.ends_with('\u{201d}'))
            {
                lines.push(said(q.to_owned()));
                continue;
            }
            if DIRECTIVES.iter().any(|d| s.starts_with(d)) {
                continue;
            }
            if s.starts_with("Earlier in this conversation") {
                section = Section::Thread;
                continue;
            }
        }
        let mut text = without_why(s);
        if let Some(rest) = text.strip_prefix("- The user asked: \u{201c}")
            && let Some(end) = rest.find('\u{201d}')
        {
            lines.push(said(format!("\u{201c}{}\u{201d}", &rest[..end])));
            let after = rest[end + '\u{201d}'.len_utf8()..].trim_start();
            let after = after.strip_prefix('\u{b7}').map_or(after, str::trim_start);
            text = format!("- {after}");
        }
        if text.starts_with("- I said: ") {
            lines.push(Line {
                section: Section::BotSaid,
                text,
                frames: Vec::new(),
                parent: String::new(),
            });
            continue;
        }
        if text.trim() == "-" || (!in_quote && points(&text)) {
            continue;
        }
        let in_user_part = section == Section::Part(USER_PART.to_owned());
        let kind = if section != Section::Thread
            && (in_user_part || USER_NODE.iter().any(|p| text.starts_with(p)))
        {
            if text.starts_with("- How Bot works") {
                Section::UserNodeHow
            } else {
                Section::UserNode
            }
        } else {
            section.clone()
        };
        let indent = raw.len() - raw.trim_start().len();
        while parents.last().is_some_and(|(i, ..)| *i >= indent) {
            parents.pop();
        }
        let inherited: Vec<String> = parents
            .iter()
            .flat_map(|(_, f, _)| f.iter().cloned())
            .collect();
        let own = lead(&text)
            .map(|l| reader::frames(l, BotLang::En))
            .unwrap_or_default();
        lines.push(Line {
            section: kind,
            text: text.clone(),
            frames: inherited,
            parent: parents
                .last()
                .map(|(_, _, p)| p.clone())
                .unwrap_or_default(),
        });
        parents.push((indent, own, text));
    }
    lines
}

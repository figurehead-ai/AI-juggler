//! AJ-E3403: what a message to a session can carry, declared per adapter
//! as data (ADR-0019: no per-tool branch outside the adapters).
//!
//! - [`Attachment`]: a picture with a turn: its bytes (base64), for a
//!   protocol that takes them inline (Claude Code's stream-json image
//!   blocks), or a file AI Juggler wrote for the turn, for one that takes
//!   a path (Codex's `localImage`). Which one a route takes is its
//!   [`ImageCaps::by_file`]; the app writes the file only then.
//! - [`ComposeCaps`]: what one route takes: pictures (how big, which
//!   kinds), whether a message can join the running turn (steer).
//! - [`ReplyRoute`]: the ways AI Juggler can send to a session, best
//!   first; each is a user's gesture only (the runtime guardrails test).
//! - [`SlashCommand`]: a command the tool's `/` takes, as the tool's own
//!   files name it (the adapter reads them, read-only).

use serde::{Deserialize, Serialize};

/// The picture kinds a message can carry: the ones AI Juggler tells by
/// their bytes (never SVG, a document).
pub const PICTURE_TYPES: [&str; 4] = ["image/png", "image/jpeg", "image/gif", "image/webp"];

/// A picture sent with a turn.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Attachment {
    /// Its bytes, base64, of one of [`PICTURE_TYPES`].
    Image {
        /// Its media type.
        media_type: String,
        /// Its bytes, base64.
        data: String,
    },
    /// A file AI Juggler wrote for this turn (owner-only, in its runtime
    /// folder), for a tool that takes pictures by path.
    ImageFile {
        /// Its media type.
        media_type: String,
        /// Where it is.
        path: std::path::PathBuf,
    },
}

/// The pictures a route takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageCaps {
    /// The largest picture, in bytes (decoded).
    pub max_bytes: u64,
    /// The most pictures one message carries.
    pub max_count: usize,
    /// The tool takes a path ([`Attachment::ImageFile`]), not the bytes.
    pub by_file: bool,
}

/// What a message on one route can carry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComposeCaps {
    /// Pictures, when the route takes them.
    pub images: Option<ImageCaps>,
    /// A message sent while it works joins the running turn.
    pub steer: bool,
}

impl ComposeCaps {
    /// Words only.
    #[must_use]
    pub const fn text_only() -> Self {
        Self {
            images: None,
            steer: false,
        }
    }
}

/// A way AI Juggler can send a message to a session (research
/// `reply-and-read.md` §4.2), best first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplyRoute {
    /// Through the protocol of a session AI Juggler drives.
    Driven,
    /// Typed into AI Juggler's own terminal for it, only at the tool's
    /// prompt (its exact state idle or working, no question open).
    OwnTerminal,
    /// Continued here: an idle conversation nothing holds, resumed in AI
    /// Juggler, then sent.
    ResumeHere,
}

impl ReplyRoute {
    /// The wire word.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Driven => "driven",
            Self::OwnTerminal => "terminal",
            Self::ResumeHere => "resume",
        }
    }
}

/// A command the tool's `/` takes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlashCommand {
    /// Its name, without the `/`.
    pub name: String,
    /// What it does, in the tool's own words (its file's description).
    pub description: Option<String>,
    /// Where it comes from: `project`, `user` or `skill`.
    pub source: String,
}

/// The pictures as `(media type, base64)`, for a protocol that takes
/// the bytes inline.
///
/// # Errors
///
/// A picture by file (the route said it takes the bytes).
pub fn inline_pictures(
    attachments: &[Attachment],
) -> Result<Vec<(&str, &str)>, crate::AdapterError> {
    attachments
        .iter()
        .map(|attachment| match attachment {
            Attachment::Image { media_type, data } => Ok((media_type.as_str(), data.as_str())),
            Attachment::ImageFile { .. } => Err(crate::AdapterError::InvalidLaunch(
                "this tool takes pictures inline, not by file".into(),
            )),
        })
        .collect()
}

/// The pictures' files, for a protocol that takes a path.
///
/// # Errors
///
/// A picture as bytes (the route said it takes a file).
pub fn picture_files(
    attachments: &[Attachment],
) -> Result<Vec<&std::path::Path>, crate::AdapterError> {
    attachments
        .iter()
        .map(|attachment| match attachment {
            Attachment::ImageFile { path, .. } => Ok(path.as_path()),
            Attachment::Image { .. } => Err(crate::AdapterError::InvalidLaunch(
                "this tool takes pictures by file, not inline".into(),
            )),
        })
        .collect()
}

/// Every C0 and C1 control character and DEL taken out of `text`, but a
/// newline or a tab: a message typed into a terminal can't press keys of
/// its own (an escape, a Return, a Ctrl-C).
#[must_use]
pub fn without_controls(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control() || *c == '\n' || *c == '\t')
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_typed_message_keeps_no_control_character() {
        let clean = without_controls("one\ntwo\x1b[201~\r\x03\x7f\u{9b}31m\tend");
        assert_eq!(clean, "one\ntwo[201~31m\tend");
    }

    #[test]
    fn routes_have_wire_words_and_attachments_a_tagged_shape() {
        assert_eq!(ReplyRoute::OwnTerminal.as_str(), "terminal");
        let image = Attachment::Image {
            media_type: "image/png".into(),
            data: "iVBORw0KGgo=".into(),
        };
        let json = serde_json::to_value(&image).unwrap();
        assert_eq!(json["kind"], "image");
        assert_eq!(serde_json::from_value::<Attachment>(json).unwrap(), image);
        assert!(ComposeCaps::text_only().images.is_none());
    }
}

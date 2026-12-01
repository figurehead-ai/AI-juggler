//! AJ-E3403: the composer's wire types.

/// How AI Juggler can answer a session here, and what a message takes.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct ReplyCapsInfo {
    /// `driven`, `terminal` or `resume`; `null` when AI Juggler can't
    /// send to it here (a desktop app holds it, another terminal runs it,
    /// it ended with no way to continue it).
    pub route: Option<String>,
    /// Why Send waits now, in words (a question open in its terminal).
    pub waiting: Option<String>,
    /// The pictures a message takes, when it takes any.
    pub images: Option<ReplyImagesInfo>,
    /// Why it takes no pictures, when the route takes none.
    pub images_why: Option<String>,
    /// A message sent now joins the running turn.
    pub steer: bool,
    /// The commands its `/` takes, as the tool's files name them.
    pub commands: Vec<SlashCommandInfo>,
    /// It has a project folder to pick `@` files from.
    pub files: bool,
    /// The line under the box: where a message goes, in words.
    pub voice: String,
}

impl ReplyCapsInfo {
    pub(crate) fn none() -> Self {
        Self {
            route: None,
            waiting: None,
            images: None,
            images_why: None,
            steer: false,
            commands: Vec::new(),
            files: false,
            voice: String::new(),
        }
    }
}

/// The pictures a route takes.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct ReplyImagesInfo {
    /// The largest picture, in bytes.
    pub max_bytes: u32,
    /// The most pictures one message carries.
    pub max_count: u32,
    /// The kinds it takes.
    pub media_types: Vec<String>,
}

/// A command the tool's `/` takes.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct SlashCommandInfo {
    /// Its name, without the `/`.
    pub name: String,
    /// What it does, in the tool's own words.
    pub description: Option<String>,
    /// `project`, `user` or `skill`.
    pub source: String,
}

/// A picture the user pasted, dropped or picked.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct ReplyImageInput {
    /// Its media type, as the page read it (checked against its bytes).
    pub media_type: String,
    /// Its bytes, base64.
    pub data: String,
}

/// What a send did.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct ReplySentInfo {
    /// The session the message went to (a new one when continued here).
    pub session_id: String,
    /// `sent`, `steered`, `typed`, or `continuing` (it goes once the
    /// conversation is up again here).
    pub how: String,
}

/// A file the `@` list offers.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct FileHitInfo {
    /// Its path in the project folder.
    pub path: String,
    /// Changed lately (git's changed and new files): offered first.
    pub suggested: bool,
}

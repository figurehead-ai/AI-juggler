//! AJ-E3401: what a followed conversation's page asks for when the reader
//! looks closer: a picture when it scrolls into view, a call's detail
//! when it is opened (ADR-0024, amended). Both by an offset into the read
//! the page was given (its follow and generation), read again read-only
//! by the adapters (`juggler_adapters::conversation_media`,
//! `conversation_detail`), never from a path the page names.
//!
//! - **Pictures** are checked there (PNG, JPEG, GIF, WebP by their bytes,
//!   at most 20 MB, never a web address, a file only inside the session's
//!   folder) and kept in the registered local cache "Conversation images"
//!   (D-58; the 2026-11-03 ruling: cache freely, manage the size): owner
//!   only, sized and trimmed with the other caches, emptied by Clear
//!   cache, dropped when Last messages are turned off, rebuilt from the
//!   transcript. A picture is shown on the session page only.
//! - **Details** are redacted (D-14) before they leave, and kept nowhere.

use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use base64::Engine as _;
use juggler_adapters::conversation_detail::{self, DetailKind, Missing};
use juggler_adapters::conversation_feed::Scrub as _;
use juggler_adapters::conversation_media::{self, IMAGE_MAX, Image, Refusal};

use super::Feeds;
use crate::features::cache::{self, About, LocalCache, Trim, folder::FolderCache, stamp};
use crate::features::conversations::last_messages;
use crate::state::AppState;

/// The cache's id.
pub const CACHE: &str = "conversation-images";
/// Its folder under AI Juggler's data folder.
pub const DIR: &str = "conversation-images";
/// Its entries' format: another is not read.
const FORMAT: u32 = 1;
/// Its files' extension.
const EXTENSION: &str = "img";
/// The most pictures kept (the least recently shown go first).
const KEEP: usize = 2_000;
/// How much of a line's start identifies it (with its offset) in a
/// cache entry's stamp.
const LINE_PRINT: usize = 256;

/// A picture asked for by a page.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct ConversationImageInfo {
    /// `shown`; or why not: `gone` (not where it was: the follow ended or
    /// the file changed), `too_large` (over 20 MB), `not_a_picture` (not
    /// PNG, JPEG, GIF or WebP), `web` (a web address: never fetched),
    /// `outside` (a file outside the session's folder), `off` (Last
    /// messages are off), `unreadable`.
    pub state: String,
    /// Its media type, told from its bytes (`shown` only).
    pub media_type: Option<String>,
    /// Its bytes as base64 (`shown` only).
    pub data: Option<String>,
}

/// A call's detail asked for by a page.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[ts(export, export_to = "../../../ui/src/types/generated/")]
pub struct CallDetailInfo {
    /// `shown`; or why not: `gone` (not where it was), `none` (nothing
    /// of that kind recorded), `off`, `unreadable`.
    pub state: String,
    /// `output`, `diff`, `plan` or `web`.
    pub kind: String,
    /// Its text, redacted (a unified diff for `diff`), its head and tail
    /// within 256 KB.
    pub text: String,
    /// How many lines the whole of it has.
    pub lines: u32,
    /// Lines left out between its head and its tail.
    pub cut_lines: u32,
    /// The command's exit code, when its tool records it.
    #[ts(type = "number | null")]
    pub exit_code: Option<i64>,
    /// Keys or tokens taken out of it.
    pub redacted: u32,
}

impl CallDetailInfo {
    fn without(state: &str, kind: &str) -> Self {
        Self {
            state: state.to_owned(),
            kind: kind.to_owned(),
            text: String::new(),
            lines: 0,
            cut_lines: 0,
            exit_code: None,
            redacted: 0,
        }
    }
}

impl ConversationImageInfo {
    fn without(state: &str) -> Self {
        Self {
            state: state.to_owned(),
            media_type: None,
            data: None,
        }
    }
}

fn settings_print(messages: bool) -> u64 {
    stamp::settings_print(&[if messages { "messages" } else { "no messages" }])
}

/// The conversation images, for the cache's registry.
#[must_use]
pub fn local_cache(state: &Arc<AppState>) -> Arc<dyn LocalCache> {
    Arc::new(FolderCache::new(
        About {
            id: CACHE,
            name: "Conversation images",
            speeds_up: "Pictures in a session's conversation show at once when you open it again.",
            slower: "Each picture is read from its transcript again the first time it shows.",
            trim: Trim::Partly,
            own_switch: None,
            max_entries: Some(KEEP),
            shaped_by: &[last_messages::SETTING_KEY],
        },
        state.data_dir.join(DIR),
        EXTENSION,
        &[],
        cache::with_state(state, |state| {
            (FORMAT, settings_print(last_messages::enabled(state)))
        }),
    ))
}

/// FNV-1a over `parts`, each ended.
fn print(parts: &[&[u8]]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in parts
        .iter()
        .flat_map(|part| part.iter().copied().chain([0]))
    {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

/// What identifies the picture `nth` of the line at `line` in
/// `transcript`: the file's path, the offset, the picture and the line's
/// first bytes (a file rewritten in place has other bytes there). `None`
/// when the line can't be read.
fn source_of(transcript: &Path, line: u64, nth: u16) -> Option<String> {
    let mut file = std::fs::File::open(transcript).ok()?;
    std::io::Seek::seek(&mut file, std::io::SeekFrom::Start(line)).ok()?;
    let mut head = Vec::with_capacity(LINE_PRINT);
    file.take(LINE_PRINT as u64).read_to_end(&mut head).ok()?;
    let hash = print(&[
        transcript.to_string_lossy().as_bytes(),
        &line.to_le_bytes(),
        &nth.to_le_bytes(),
        &head,
    ]);
    Some(format!("{hash:016x}"))
}

/// Where the picture with `source` is kept (no name a person could read).
fn entry_of(dir: &Path, source: &str) -> PathBuf {
    dir.join(format!("{source}.{EXTENSION}"))
}

fn shown(image: &Image) -> ConversationImageInfo {
    ConversationImageInfo {
        state: "shown".to_owned(),
        media_type: Some(image.format.media_type().to_owned()),
        data: Some(base64::engine::general_purpose::STANDARD.encode(&image.bytes)),
    }
}

fn refusal_name(refusal: Refusal) -> &'static str {
    match refusal {
        Refusal::Gone => "gone",
        Refusal::NotAPicture => "not_a_picture",
        Refusal::TooLarge => "too_large",
        Refusal::Web => "web",
        Refusal::Outside => "outside",
    }
}

/// The picture `nth` of the line at `line` in the read `subscription`
/// was given (its `generation`): from the cache when it holds it, else
/// read from the transcript, checked, and kept.
fn picture(
    state: &Arc<AppState>,
    feeds: &Feeds,
    subscription: u64,
    generation: u32,
    line: u64,
    nth: u16,
) -> Result<Image, &'static str> {
    if !last_messages::enabled(state) {
        return Err("off");
    }
    let Some(transcript) = feeds.source_of(subscription, generation) else {
        return Err("gone");
    };
    let gate = state.cache.gate();
    let dir = state.data_dir.join(DIR);
    let source = source_of(&transcript, line, nth);
    let print = settings_print(true);
    if let Some(source) = &source {
        let stamp = stamp::Stamp {
            cache: CACHE,
            format: FORMAT,
            settings: print,
            source,
        };
        if let Some(bytes) = stamp::read(&gate, &entry_of(&dir, source), &stamp, IMAGE_MAX)
            && let Some(format) = conversation_media::sniff(&bytes)
        {
            return Ok(Image { format, bytes });
        }
    }
    let image = match conversation_media::image_at(&transcript, line, nth) {
        Ok(Ok(image)) => image,
        Ok(Err(refusal)) => return Err(refusal_name(refusal)),
        Err(_) => return Err("unreadable"),
    };
    if let Some(source) = &source {
        let stamp = stamp::Stamp {
            cache: CACHE,
            format: FORMAT,
            settings: print,
            source,
        };
        // A cache that can't be written (off, a full disk) still shows
        // the picture.
        let _ = stamp::write(&gate, &entry_of(&dir, source), &stamp, &image.bytes);
    }
    Ok(image)
}

/// Core of `conversations_image`.
#[must_use]
pub fn image_impl(
    state: &Arc<AppState>,
    feeds: &Feeds,
    subscription: u64,
    generation: u32,
    line: u64,
    nth: u16,
) -> ConversationImageInfo {
    match picture(state, feeds, subscription, generation, line, nth) {
        Ok(image) => shown(&image),
        Err(why) => ConversationImageInfo::without(why),
    }
}

/// The picture to save, and a file name for it.
///
/// # Errors
///
/// Why it can't be given (the words of [`ConversationImageInfo::state`]).
pub fn picture_to_save(
    state: &Arc<AppState>,
    feeds: &Feeds,
    subscription: u64,
    generation: u32,
    line: u64,
    nth: u16,
) -> Result<(Vec<u8>, String), &'static str> {
    let image = picture(state, feeds, subscription, generation, line, nth)?;
    let name = format!("Picture.{}", image.format.extension());
    Ok((image.bytes, name))
}

/// Core of `conversations_call_detail`: the detail of call `call_id`,
/// read again by its lines' offsets in the read `subscription` was given,
/// redacted.
#[must_use]
#[allow(
    clippy::too_many_arguments,
    reason = "the reference, as the page holds it"
)]
pub fn detail_impl(
    state: &Arc<AppState>,
    feeds: &Feeds,
    subscription: u64,
    generation: u32,
    kind: &str,
    call_line: Option<u64>,
    result_line: Option<u64>,
    call_id: &str,
) -> CallDetailInfo {
    let Some(parsed) = DetailKind::parse(kind) else {
        return CallDetailInfo::without("none", kind);
    };
    if !last_messages::enabled(state) {
        return CallDetailInfo::without("off", kind);
    }
    let Some(transcript) = feeds.source_of(subscription, generation) else {
        return CallDetailInfo::without("gone", kind);
    };
    match conversation_detail::call_detail(&transcript, parsed, call_line, result_line, call_id) {
        Ok(Ok(detail)) => {
            let mut pieces = [detail.text];
            let redacted = super::Redactor.scrub(&mut pieces);
            let [text] = pieces;
            CallDetailInfo {
                state: "shown".to_owned(),
                kind: kind.to_owned(),
                text,
                lines: detail.lines,
                cut_lines: detail.cut_lines,
                exit_code: detail.exit_code,
                redacted,
            }
        }
        Ok(Err(Missing::Gone)) => CallDetailInfo::without("gone", kind),
        Ok(Err(Missing::Nothing)) => CallDetailInfo::without("none", kind),
        Err(_) => CallDetailInfo::without("unreadable", kind),
    }
}

#[cfg(test)]
#[path = "media_tests.rs"]
mod tests;

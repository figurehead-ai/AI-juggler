//! AJ-E3401: the pictures in a conversation's lines, and one line read
//! again by where it starts (ADR-0024, amended).
//!
//! A picture is never held by the feed: a turn carries a reference (the
//! line it is in, which picture of that line, its kind and size read from
//! its header) and the page asks for the bytes when the picture scrolls
//! into view. Then [`image_at`] reads that one line again, read-only, takes
//! the picture out and checks it:
//!
//! - **Formats:** PNG, JPEG, GIF and WebP, told by their first bytes, never
//!   by what the line claims. SVG is a document, not a picture: refused.
//! - **Size:** at most [`IMAGE_MAX`] decoded; a bigger one is refused before
//!   it is decoded.
//! - **Never the network:** a picture given by its web address is a link
//!   ([`Refusal::Web`]); nothing here fetches it.
//! - **A file by its path** (Codex's `view_image`) is read only when it
//!   lies inside the session's own folder, as the transcript records it,
//!   and is a plain file within the size.
//!
//! The lines are each tool's own (Claude Code's message parts and tool
//! results, Codex's `input_image` parts and `view_image` calls), read by
//! one walk ([`images_in`]) so a reference's `nth` means the same picture
//! when the feed reads the line and when the bytes are taken out.

use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::Path;

use serde_json::Value;

use crate::inline_data::{Held, InlineData};
use crate::transcript::{TranscriptFormat, line_format};

/// The largest picture shown, decoded.
pub const IMAGE_MAX: u64 = 20 * 1024 * 1024;

/// The longest line read to take a picture out of: [`IMAGE_MAX`] as
/// base64, and room for the words around it.
pub const IMAGE_LINE_MAX: usize = 32 * 1024 * 1024;

/// How much of a picture's first bytes the feed reads for its kind and
/// size (its header).
const HEADER_MAX: usize = 4096;

/// A picture format AI Juggler opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageFormat {
    /// PNG.
    Png,
    /// JPEG.
    Jpeg,
    /// GIF.
    Gif,
    /// WebP.
    Webp,
}

impl ImageFormat {
    /// Its media type.
    #[must_use]
    pub fn media_type(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Gif => "image/gif",
            Self::Webp => "image/webp",
        }
    }

    /// A file name's extension for it.
    #[must_use]
    pub fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::Gif => "gif",
            Self::Webp => "webp",
        }
    }
}

/// The format `bytes` start as, when it's one AI Juggler opens.
#[must_use]
pub fn sniff(bytes: &[u8]) -> Option<ImageFormat> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some(ImageFormat::Png)
    } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        Some(ImageFormat::Jpeg)
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some(ImageFormat::Gif)
    } else if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some(ImageFormat::Webp)
    } else {
        None
    }
}

/// A picture's width and height from its header (`bytes`, its first
/// bytes), when they are in them.
#[must_use]
pub fn dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    let be16 = |at: usize| -> Option<u32> {
        Some(u32::from(u16::from_be_bytes(
            bytes.get(at..at + 2)?.try_into().ok()?,
        )))
    };
    let le16 = |at: usize| -> Option<u32> {
        Some(u32::from(u16::from_le_bytes(
            bytes.get(at..at + 2)?.try_into().ok()?,
        )))
    };
    let be32 = |at: usize| -> Option<u32> {
        Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
    };
    let le24 = |at: usize| -> Option<u32> {
        let b = bytes.get(at..at + 3)?;
        Some(u32::from(b[0]) | (u32::from(b[1]) << 8) | (u32::from(b[2]) << 16))
    };
    let size = match sniff(bytes)? {
        // IHDR is the first chunk.
        ImageFormat::Png => (be32(16)?, be32(20)?),
        ImageFormat::Gif => (le16(6)?, le16(8)?),
        ImageFormat::Webp => match bytes.get(12..16)? {
            b"VP8X" => (le24(24)? + 1, le24(27)? + 1),
            b"VP8L" => {
                let b = bytes.get(21..25)?;
                let bits = u32::from_le_bytes(b.try_into().ok()?);
                ((bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1)
            }
            b"VP8 " => (le16(26)? & 0x3fff, le16(28)? & 0x3fff),
            _ => return None,
        },
        ImageFormat::Jpeg => {
            // The first start-of-frame marker, segment by segment.
            let mut at = 2;
            loop {
                if *bytes.get(at)? != 0xff {
                    return None;
                }
                let marker = *bytes.get(at + 1)?;
                if marker == 0xff {
                    at += 1;
                    continue;
                }
                let is_frame =
                    matches!(marker, 0xc0..=0xcf) && !matches!(marker, 0xc4 | 0xc8 | 0xcc);
                if is_frame {
                    break (be16(at + 7)?, be16(at + 5)?);
                }
                at += 2 + usize::try_from(be16(at + 2)?).ok()?;
            }
        }
    };
    (size.0 > 0 && size.1 > 0).then_some(size)
}

/// Standard or URL-safe base64, line breaks and spaces passed over,
/// padding optional; at most `max` bytes out (`None` past it, or when it
/// isn't base64). A trailing partial group is dropped, so a picture's
/// first bytes decode from any prefix.
#[must_use]
pub(crate) fn decode_base64(text: &str, max: usize) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity((text.len() / 4 * 3).min(max));
    let mut buffer = 0u32;
    let mut bits = 0;
    for byte in text.bytes() {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' => break,
            b'\n' | b'\r' | b' ' | b'\t' => continue,
            _ => return None,
        };
        buffer = (buffer << 6) | u32::from(value);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            if out.len() >= max {
                return None;
            }
            out.push(u8::try_from((buffer >> bits) & 0xff).ok()?);
        }
    }
    Some(out)
}

/// Where a picture's bytes are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Source<'a> {
    /// In the line, as base64 (all of it, or the header the feed's
    /// reader kept), with the type the line gives.
    Base64 {
        data: &'a str,
        media_type: Option<&'a str>,
    },
    /// A file on this Mac, by its path.
    File(&'a str),
    /// A web address: a link, never fetched.
    Web(&'a str),
}

/// A picture found in a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Found<'a> {
    /// The call whose result it is (a screenshot), or that shows it.
    pub call_id: Option<&'a str>,
    /// Where its bytes are.
    pub source: Source<'a>,
}

fn str_of<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

/// A Claude Code `image` part's source.
fn claude_source(item: &Value) -> Option<Source<'_>> {
    let source = item.get("source")?;
    match str_of(source, "type") {
        Some("base64") => Some(Source::Base64 {
            data: str_of(source, "data")?,
            media_type: str_of(source, "media_type"),
        }),
        Some("url") => Some(Source::Web(str_of(source, "url")?)),
        _ => None,
    }
}

/// A Codex `image_url`: a `data:` URL, a web address, or a path.
fn codex_source(url: &str) -> Option<Source<'_>> {
    if let Some(rest) = url.strip_prefix("data:") {
        let (head, data) = rest.split_once(',')?;
        let media_type = head.strip_suffix(";base64")?;
        return Some(Source::Base64 {
            data,
            media_type: Some(media_type),
        });
    }
    if url.starts_with("http://") || url.starts_with("https://") {
        return Some(Source::Web(url));
    }
    url.starts_with('/').then_some(Source::File(url))
}

/// Every picture in one parsed line, in reading order: the `nth` a
/// reference names. A line of either tool's (its format told from the
/// line).
pub(crate) fn images_in(value: &Value) -> Vec<Found<'_>> {
    let mut found = Vec::new();
    match line_format(value) {
        TranscriptFormat::ClaudeCode => {
            let items = value
                .get("message")
                .and_then(|message| message.get("content"))
                .and_then(Value::as_array);
            for item in items.into_iter().flatten() {
                match str_of(item, "type") {
                    Some("image") => {
                        if let Some(source) = claude_source(item) {
                            found.push(Found {
                                call_id: None,
                                source,
                            });
                        }
                    }
                    Some("tool_result") => {
                        let call_id = str_of(item, "tool_use_id");
                        let parts = item.get("content").and_then(Value::as_array);
                        for part in parts.into_iter().flatten() {
                            if str_of(part, "type") == Some("image")
                                && let Some(source) = claude_source(part)
                            {
                                found.push(Found { call_id, source });
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        TranscriptFormat::CodexRollout => {
            let payload = value.get("payload").unwrap_or(&Value::Null);
            match str_of(payload, "type") {
                Some("message") => {
                    let items = payload.get("content").and_then(Value::as_array);
                    for item in items.into_iter().flatten() {
                        if str_of(item, "type") == Some("input_image")
                            && let Some(source) = str_of(item, "image_url").and_then(codex_source)
                        {
                            found.push(Found {
                                call_id: None,
                                source,
                            });
                        }
                    }
                }
                Some("function_call") if str_of(payload, "name") == Some("view_image") => {
                    // Its arguments are a JSON string: read for the path
                    // only, the line's own borrow kept by the caller.
                    if let Some(path) = view_image_path(payload) {
                        found.push(Found {
                            call_id: str_of(payload, "call_id"),
                            source: Source::File(path),
                        });
                    }
                }
                _ => {}
            }
        }
    }
    found
}

/// A Codex `view_image` call's path, from its arguments (a JSON string
/// holding `{"path": …}`), borrowed from the line.
fn view_image_path(payload: &Value) -> Option<&str> {
    let arguments = str_of(payload, "arguments")?;
    // `"path":"…"` with no escapes in the path: anything else isn't read.
    let key = arguments.find("\"path\"")?;
    let rest = arguments[key + 6..].trim_start().strip_prefix(':')?;
    let rest = rest.trim_start().strip_prefix('"')?;
    let end = rest.find('"')?;
    let path = &rest[..end];
    (!path.contains('\\') && path.starts_with('/')).then_some(path)
}

/// What the feed reads of a picture: its kind and size from its header,
/// and what it is (never its bytes).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Seen {
    /// Which picture of its line.
    pub nth: u16,
    /// The call whose result it is.
    pub call_id: Option<String>,
    /// Its media type: told from its header when the line holds it, else
    /// the one the line gives.
    pub media_type: Option<String>,
    /// Its width and height, when its header says.
    pub size: Option<(u32, u32)>,
    /// Where it is.
    pub kind: SeenKind,
}

/// Where a seen picture is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SeenKind {
    /// In the transcript.
    Inline,
    /// A file on this Mac.
    File,
    /// On the web: its address (a link, never fetched).
    Web(String),
}

/// The pictures in `value` as the feed keeps them.
pub(crate) fn seen_in(value: &Value) -> Vec<Seen> {
    images_in(value)
        .into_iter()
        .enumerate()
        .map(|(nth, found)| {
            let nth = u16::try_from(nth).unwrap_or(u16::MAX);
            let call_id = found.call_id.map(str::to_owned);
            match found.source {
                Source::Base64 { data, media_type } => {
                    let head = data.get(..data.len().min(HEADER_MAX * 4 / 3)).unwrap_or("");
                    let header = decode_base64(head, HEADER_MAX).unwrap_or_default();
                    let format = sniff(&header);
                    Seen {
                        nth,
                        call_id,
                        media_type: format
                            .map(|f| f.media_type().to_owned())
                            .or_else(|| media_type.map(str::to_owned)),
                        size: dimensions(&header),
                        kind: SeenKind::Inline,
                    }
                }
                Source::File(_) => Seen {
                    nth,
                    call_id,
                    media_type: None,
                    size: None,
                    kind: SeenKind::File,
                },
                Source::Web(url) => Seen {
                    nth,
                    call_id,
                    media_type: None,
                    size: None,
                    kind: SeenKind::Web(url.chars().take(2_048).collect()),
                },
            }
        })
        .collect()
}

/// One line read again by where it starts.
#[derive(Debug, PartialEq, Eq)]
pub enum LineAt {
    /// Its bytes (without its `\n`).
    Line(Vec<u8>),
    /// Longer than the reader holds.
    TooLong,
    /// No line starts there (the file was rewritten, or is shorter).
    NotALine,
}

/// Reads the line that starts at `at` in `path`, read-only: at most `cap`
/// bytes held, inline picture data left out when `drop_inline` (as the
/// feed holds lines). A line starts at 0 or right after a `\n`; any other
/// offset is [`LineAt::NotALine`].
///
/// # Errors
///
/// The file can't be opened or read.
pub fn read_line_at(
    path: &Path,
    at: u64,
    cap: usize,
    drop_inline: bool,
) -> std::io::Result<LineAt> {
    let mut file = std::fs::File::open(path)?;
    let len = file.metadata()?.len();
    if at >= len {
        return Ok(LineAt::NotALine);
    }
    if at > 0 {
        file.seek(SeekFrom::Start(at - 1))?;
        let mut before = [0u8; 1];
        file.read_exact(&mut before)?;
        if before[0] != b'\n' {
            return Ok(LineAt::NotALine);
        }
    }
    let mut out = Vec::new();
    let mut filter = InlineData::default();
    let mut buffer = vec![0u8; 256 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        let chunk = &buffer[..read];
        let (piece, ends) = match chunk.iter().position(|b| *b == b'\n') {
            Some(end) => (&chunk[..end], true),
            None => (chunk, false),
        };
        if drop_inline {
            if filter.pass(piece, &mut out, cap) == Held::TooLong {
                return Ok(LineAt::TooLong);
            }
        } else {
            if out.len() + piece.len() > cap {
                return Ok(LineAt::TooLong);
            }
            out.extend_from_slice(piece);
        }
        if ends {
            break;
        }
    }
    Ok(LineAt::Line(out))
}

/// Why a picture isn't shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// It is no longer where the reference says (the file changed).
    Gone,
    /// Not a picture format AI Juggler opens (SVG among them).
    NotAPicture,
    /// Bigger than [`IMAGE_MAX`].
    TooLarge,
    /// On the web: a link, never fetched.
    Web,
    /// A file outside the session's folder, or not a plain file.
    Outside,
}

/// A picture taken out of a transcript, checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    /// Its format, from its bytes.
    pub format: ImageFormat,
    /// Its bytes.
    pub bytes: Vec<u8>,
}

/// The `nth` picture of the line at `line` in the transcript `path`,
/// read-only and checked (see the module docs).
///
/// # Errors
///
/// The transcript can't be read.
pub fn image_at(path: &Path, line: u64, nth: u16) -> std::io::Result<Result<Image, Refusal>> {
    let bytes = match read_line_at(path, line, IMAGE_LINE_MAX, false)? {
        LineAt::Line(bytes) => bytes,
        LineAt::TooLong => return Ok(Err(Refusal::TooLarge)),
        LineAt::NotALine => return Ok(Err(Refusal::Gone)),
    };
    let Ok(value) = serde_json::from_slice::<Value>(&bytes) else {
        return Ok(Err(Refusal::Gone));
    };
    let Some(found) = images_in(&value).into_iter().nth(usize::from(nth)) else {
        return Ok(Err(Refusal::Gone));
    };
    Ok(match found.source {
        Source::Web(_) => Err(Refusal::Web),
        Source::Base64 { data, .. } => from_base64(data),
        Source::File(file) => {
            let folder = session_folder(path, &value);
            from_file(Path::new(file), folder.as_deref())
        }
    })
}

fn checked(bytes: Vec<u8>) -> Result<Image, Refusal> {
    match sniff(&bytes) {
        Some(format) => Ok(Image { format, bytes }),
        None => Err(Refusal::NotAPicture),
    }
}

fn from_base64(data: &str) -> Result<Image, Refusal> {
    let max = usize::try_from(IMAGE_MAX).unwrap_or(usize::MAX);
    if data.len() / 4 * 3 > max + 3 {
        return Err(Refusal::TooLarge);
    }
    match decode_base64(data, max) {
        Some(bytes) => checked(bytes),
        None => Err(Refusal::NotAPicture),
    }
}

/// The folder the session works in, as its transcript records it: on
/// the line (Claude Code's `cwd`), else in the rollout's first line
/// (Codex's `session_meta`).
fn session_folder(path: &Path, value: &Value) -> Option<String> {
    if let Some(cwd) = str_of(value, "cwd") {
        return Some(cwd.to_owned());
    }
    let LineAt::Line(first) = read_line_at(path, 0, 1024 * 1024, true).ok()? else {
        return None;
    };
    let first: Value = serde_json::from_slice(&first).ok()?;
    first
        .get("payload")
        .and_then(|payload| str_of(payload, "cwd"))
        .or_else(|| str_of(&first, "cwd"))
        .map(str::to_owned)
}

/// A picture file: only inside `folder`, a plain file, within the size.
fn from_file(file: &Path, folder: Option<&str>) -> Result<Image, Refusal> {
    let Some(folder) = folder.filter(|folder| folder.starts_with('/')) else {
        return Err(Refusal::Outside);
    };
    let (Ok(file), Ok(folder)) = (file.canonicalize(), Path::new(folder).canonicalize()) else {
        return Err(Refusal::Gone);
    };
    if !file.starts_with(&folder) {
        return Err(Refusal::Outside);
    }
    let Ok(meta) = std::fs::metadata(&file) else {
        return Err(Refusal::Gone);
    };
    if !meta.is_file() {
        return Err(Refusal::Outside);
    }
    if meta.len() > IMAGE_MAX {
        return Err(Refusal::TooLarge);
    }
    let mut bytes = Vec::new();
    match std::fs::File::open(&file).and_then(|f| f.take(IMAGE_MAX + 1).read_to_end(&mut bytes)) {
        Ok(_) => checked(bytes),
        Err(_) => Err(Refusal::Gone),
    }
}

#[cfg(test)]
#[path = "conversation_media_tests.rs"]
pub(crate) mod tests;

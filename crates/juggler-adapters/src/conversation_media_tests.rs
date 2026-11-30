//! AJ-E3401 R2, R6: pictures in a transcript, by reference, read again
//! by offset, checked; fixtures only.

use super::*;
use crate::conversation_feed::{Block, ImageKind, LINE_HOLD_MAX, TurnLog};
use crate::transcript_tail::TranscriptTail;

const AT: &str = "2026-11-30T10:00:00Z";

/// Standard base64 with padding.
pub(crate) fn encode(bytes: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        for k in 0..4 {
            if k <= chunk.len() {
                out.push(char::from(ALPHABET[((n >> (18 - 6 * k)) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// A PNG's first bytes (signature and IHDR), then `filler` bytes.
pub(crate) fn png(width: u32, height: u32, filler: usize) -> Vec<u8> {
    let mut out = b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR".to_vec();
    out.extend_from_slice(&width.to_be_bytes());
    out.extend_from_slice(&height.to_be_bytes());
    out.extend_from_slice(&[8, 6, 0, 0, 0, 0x12, 0x34, 0x56, 0x78]);
    out.extend((0..filler).map(|n| u8::try_from(n % 251).unwrap()));
    out
}

fn gif(width: u16, height: u16) -> Vec<u8> {
    let mut out = b"GIF89a".to_vec();
    out.extend_from_slice(&width.to_le_bytes());
    out.extend_from_slice(&height.to_le_bytes());
    out.extend_from_slice(&[0; 8]);
    out
}

fn webp(width: u32, height: u32) -> Vec<u8> {
    let mut out = b"RIFF\x00\x00\x00\x00WEBPVP8X\x0a\x00\x00\x00\x00\x00\x00\x00".to_vec();
    out.extend_from_slice(&(width - 1).to_le_bytes()[..3]);
    out.extend_from_slice(&(height - 1).to_le_bytes()[..3]);
    out
}

fn jpeg(width: u16, height: u16) -> Vec<u8> {
    let mut out = vec![0xff, 0xd8];
    // An APP0 segment first, as JFIF files have.
    out.extend_from_slice(&[0xff, 0xe0, 0x00, 0x10]);
    out.extend_from_slice(b"JFIF\0\x01\x01\x00\x00\x01\x00\x01\x00\x00");
    out.extend_from_slice(&[0xff, 0xc0, 0x00, 0x11, 0x08]);
    out.extend_from_slice(&height.to_be_bytes());
    out.extend_from_slice(&width.to_be_bytes());
    out.extend_from_slice(&[3, 1, 0x22, 0, 2, 0x11, 1, 3, 0x11, 1]);
    out
}

/// A message of yours with `words` and a picture of `bytes`.
fn yours_with(words: &str, bytes: &[u8], media_type: &str) -> String {
    serde_json::json!({
        "type": "user", "timestamp": AT, "cwd": "/w",
        "message": {"role": "user", "content": [
            {"type": "text", "text": words},
            {"type": "image", "source": {"type": "base64", "media_type": media_type, "data": encode(bytes)}},
        ]},
    })
    .to_string()
}

fn text(role: &str, words: &str) -> String {
    serde_json::json!({"type": role, "timestamp": AT, "message": {"role": role, "content": words}})
        .to_string()
}

fn write(dir: &Path, lines: &[String]) -> (std::path::PathBuf, Vec<u64>) {
    let path = dir.join("s.jsonl");
    std::fs::write(&path, lines.join("\n") + "\n").unwrap();
    let mut at = vec![0];
    for line in lines {
        at.push(at.last().unwrap() + line.len() as u64 + 1);
    }
    (path, at)
}

#[test]
fn each_format_is_told_by_its_bytes_and_its_size_read_from_its_header() {
    assert_eq!(sniff(&png(3, 2, 0)), Some(ImageFormat::Png));
    assert_eq!(dimensions(&png(1280, 800, 0)), Some((1280, 800)));
    assert_eq!(dimensions(&gif(64, 48)), Some((64, 48)));
    assert_eq!(sniff(&gif(1, 1)), Some(ImageFormat::Gif));
    assert_eq!(dimensions(&webp(1920, 1080)), Some((1920, 1080)));
    assert_eq!(sniff(&webp(2, 2)), Some(ImageFormat::Webp));
    assert_eq!(dimensions(&jpeg(640, 480)), Some((640, 480)));
    assert_eq!(sniff(&jpeg(1, 1)), Some(ImageFormat::Jpeg));
    // SVG is a document, never a picture; nor is text called one.
    assert_eq!(sniff(b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>"), None);
    assert_eq!(sniff(b"<?xml version=\"1.0\"?><svg/>"), None);
    assert_eq!(dimensions(b"plain words"), None);
    // A header cut short says no size, never a wrong one.
    assert_eq!(dimensions(&png(10, 10, 0)[..18]), None);
}

#[test]
fn the_feed_keeps_a_picture_by_reference_with_no_pixels() {
    let dir = tempfile::tempdir().unwrap();
    // 1 MiB of picture: its base64 left out as the feed holds the line,
    // its header kept.
    let picture = png(1440, 900, 1024 * 1024);
    let lines = vec![
        text("user", "q"),
        text("assistant", "a"),
        yours_with("look at this", &picture, "image/png"),
    ];
    let (path, at) = write(dir.path(), &lines);
    let mut tail = TranscriptTail::<TurnLog>::default();
    tail.read_all(&path).unwrap();
    let turn = &tail.log().turns()[2];
    assert_eq!(turn.text(), "look at this");
    let Block::Image(image) = &turn.blocks[1] else {
        unreachable!("a picture after the words: {:?}", turn.blocks)
    };
    assert_eq!(image.line, at[2]);
    assert_eq!(image.nth, 0);
    assert_eq!(image.media_type.as_deref(), Some("image/png"));
    assert_eq!(image.size, Some((1440, 900)));
    assert_eq!(image.kind, ImageKind::Inline);
    // No pixels in what the feed holds: the whole log is far smaller
    // than the picture.
    assert!(format!("{:?}", tail.log().turns()).len() < 4 * 1024);
}

#[test]
fn a_picture_is_read_again_by_its_offset_and_checked() {
    let dir = tempfile::tempdir().unwrap();
    let picture = png(4, 3, 300_000);
    let lines = vec![
        text("user", "q"),
        yours_with("a png", &picture, "image/png"),
        yours_with(
            "an svg",
            b"<svg xmlns='http://www.w3.org/2000/svg'/>",
            "image/svg+xml",
        ),
        serde_json::json!({"type": "user", "message": {"role": "user", "content": [
            {"type": "image", "source": {"type": "url", "url": "https://example.com/cat.png"}}]}})
        .to_string(),
        // A picture that claims to be a PNG and isn't.
        yours_with("a liar", b"GIF? no, just words", "image/png"),
    ];
    let (path, at) = write(dir.path(), &lines);
    // Read-only: the reader works on a file no one may write.
    let mut perms = std::fs::metadata(&path).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut perms, 0o444);
    std::fs::set_permissions(&path, perms).unwrap();
    let before = std::fs::metadata(&path).unwrap();

    let image = image_at(&path, at[1], 0).unwrap().unwrap();
    assert_eq!(image.format, ImageFormat::Png);
    assert_eq!(image.bytes, picture);
    assert_eq!(
        image_at(&path, at[2], 0).unwrap(),
        Err(Refusal::NotAPicture)
    );
    assert_eq!(
        image_at(&path, at[3], 0).unwrap(),
        Err(Refusal::Web),
        "never fetched"
    );
    assert_eq!(
        image_at(&path, at[4], 0).unwrap(),
        Err(Refusal::NotAPicture)
    );
    // Not a line's start, past the end, another picture than there is.
    assert_eq!(image_at(&path, at[1] + 5, 0).unwrap(), Err(Refusal::Gone));
    assert_eq!(image_at(&path, at[5] + 10, 0).unwrap(), Err(Refusal::Gone));
    assert_eq!(image_at(&path, at[1], 1).unwrap(), Err(Refusal::Gone));

    let after = std::fs::metadata(&path).unwrap();
    assert_eq!(
        (before.len(), before.modified().unwrap()),
        (after.len(), after.modified().unwrap())
    );
}

#[test]
fn a_picture_past_the_size_cap_is_refused_before_it_is_decoded() {
    let dir = tempfile::tempdir().unwrap();
    let size = usize::try_from(IMAGE_MAX).unwrap() + 64 * 1024;
    let picture = png(8000, 8000, size);
    let lines = vec![yours_with("huge", &picture, "image/png")];
    let (path, at) = write(dir.path(), &lines);
    assert_eq!(image_at(&path, at[0], 0).unwrap(), Err(Refusal::TooLarge));
}

#[test]
fn a_tool_result_screenshot_rides_on_its_step() {
    let dir = tempfile::tempdir().unwrap();
    let shot = png(800, 600, 200_000);
    let lines = vec![
        text("user", "take a screenshot"),
        serde_json::json!({"type": "assistant", "timestamp": AT, "message": {"role": "assistant", "content": [
            {"type": "tool_use", "id": "t1", "name": "mcp__browser__screenshot", "input": {}}]}})
        .to_string(),
        serde_json::json!({"type": "user", "timestamp": AT, "message": {"role": "user", "content": [
            {"type": "tool_result", "tool_use_id": "t1", "content": [
                {"type": "text", "text": "done"},
                {"type": "image", "source": {"type": "base64", "media_type": "image/png", "data": encode(&shot)}}]}]}})
        .to_string(),
        text("assistant", "Here it is."),
    ];
    let (path, at) = write(dir.path(), &lines);
    let mut tail = TranscriptTail::<TurnLog>::default();
    tail.read_all(&path).unwrap();
    let reply = &tail.log().turns()[1];
    let Block::Steps(run) = &reply.blocks[0] else {
        unreachable!("a run")
    };
    let step = &run.steps[0];
    assert_eq!(step.images.len(), 1);
    assert_eq!((step.images[0].line, step.images[0].nth), (at[2], 0));
    assert_eq!(step.images[0].size, Some((800, 600)));
    assert_eq!(image_at(&path, at[2], 0).unwrap().unwrap().bytes, shot);
}

#[test]
fn a_codex_picture_file_is_read_only_inside_the_session_folder() {
    let dir = tempfile::tempdir().unwrap();
    let work = dir.path().join("work");
    std::fs::create_dir(&work).unwrap();
    let inside = work.join("shot.png");
    std::fs::write(&inside, png(10, 20, 100)).unwrap();
    let outside = dir.path().join("secret.png");
    std::fs::write(&outside, png(1, 1, 100)).unwrap();
    // A link inside the folder to a file outside it is outside.
    std::os::unix::fs::symlink(&outside, work.join("link.png")).unwrap();
    let call = |id: &str, path: &Path| {
        serde_json::json!({"timestamp": AT, "type": "response_item", "payload": {
            "type": "function_call", "name": "view_image", "call_id": id,
            "arguments": serde_json::json!({"path": path}).to_string()}})
        .to_string()
    };
    let lines = vec![
        serde_json::json!({"timestamp": AT, "type": "session_meta", "payload": {"id": "s", "cwd": work}}).to_string(),
        call("c1", &inside),
        call("c2", &outside),
        call("c3", &work.join("link.png")),
        serde_json::json!({"timestamp": AT, "type": "response_item", "payload": {"type": "message", "role": "user", "content": [
            {"type": "input_text", "text": "and this"},
            {"type": "input_image", "image_url": format!("data:image/gif;base64,{}", encode(&gif(5, 6)))}]}})
        .to_string(),
    ];
    let (path, at) = write(dir.path(), &lines);
    let image = image_at(&path, at[1], 0).unwrap().unwrap();
    assert_eq!(dimensions(&image.bytes), Some((10, 20)));
    assert_eq!(image_at(&path, at[2], 0).unwrap(), Err(Refusal::Outside));
    assert_eq!(image_at(&path, at[3], 0).unwrap(), Err(Refusal::Outside));
    let gif_read = image_at(&path, at[4], 0).unwrap().unwrap();
    assert_eq!(gif_read.format, ImageFormat::Gif);
    // The feed: the call carries its picture, your message its own.
    let mut tail = TranscriptTail::<TurnLog>::default();
    tail.read_all(&path).unwrap();
    let turns = tail.log().turns();
    let Block::Steps(run) = &turns[0].blocks[0] else {
        unreachable!("a run")
    };
    assert_eq!(run.steps[0].images[0].kind, ImageKind::File);
    assert_eq!(run.steps[0].images[0].line, at[1]);
    let Block::Image(yours) = turns[1].blocks.last().unwrap() else {
        unreachable!("your picture")
    };
    assert_eq!((yours.line, yours.size), (at[4], Some((5, 6))));
}

#[test]
fn r6_a_message_long_only_because_of_its_picture_shows_and_its_picture_draws() {
    // AJ-E3401 R6: a line past the longest the feed holds, only because
    // of the picture's base64: the message shows with its words and its
    // picture, and the picture is read again whole by its offset.
    let dir = tempfile::tempdir().unwrap();
    let picture = png(2560, 1600, LINE_HOLD_MAX); // > 8 MiB once base64
    let lines = vec![
        text("user", "before"),
        text("assistant", "ok"),
        yours_with("the whole screen", &picture, "image/png"),
        text("assistant", "after"),
    ];
    let (path, at) = write(dir.path(), &lines);
    assert!(lines[2].len() > LINE_HOLD_MAX);
    let mut tail = TranscriptTail::<TurnLog>::default();
    tail.read_all(&path).unwrap();
    let log = tail.log();
    assert_eq!(log.skipped(), 0);
    let yours = &log.turns()[2];
    assert_eq!(yours.text(), "the whole screen");
    let Block::Image(image) = &yours.blocks[1] else {
        unreachable!("its picture")
    };
    assert_eq!(image.size, Some((2560, 1600)));
    let read = image_at(&path, image.line, image.nth).unwrap().unwrap();
    assert_eq!(read.bytes, picture);
    assert_eq!(image.line, at[2]);
}

#[test]
fn a_line_is_read_again_only_from_its_own_start() {
    let dir = tempfile::tempdir().unwrap();
    let lines = vec!["{\"a\":1}".to_owned(), "{\"b\":2}".to_owned()];
    let (path, at) = write(dir.path(), &lines);
    assert_eq!(
        read_line_at(&path, at[1], 1024, true).unwrap(),
        LineAt::Line(b"{\"b\":2}".to_vec())
    );
    assert_eq!(
        read_line_at(&path, at[0], 1024, false).unwrap(),
        LineAt::Line(b"{\"a\":1}".to_vec())
    );
    assert_eq!(
        read_line_at(&path, 3, 1024, false).unwrap(),
        LineAt::NotALine
    );
    assert_eq!(
        read_line_at(&path, at[2], 1024, false).unwrap(),
        LineAt::NotALine
    );
    assert_eq!(
        read_line_at(&path, at[0], 3, false).unwrap(),
        LineAt::TooLong
    );
}

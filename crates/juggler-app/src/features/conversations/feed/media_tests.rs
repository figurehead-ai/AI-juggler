//! AJ-E3401 R1, R2: a followed conversation's pictures and details by
//! offset: the registered, clearable cache; refusals; redaction; the
//! follow's own read only. Synthetic transcripts only.

use std::sync::Mutex;

use super::*;
use crate::features::conversations::feed::dto::ConversationDeltaInfo;
use crate::features::conversations::feed::{DeltaSink, FeedKey};

#[derive(Default)]
struct Quiet(Mutex<Vec<ConversationDeltaInfo>>);

impl DeltaSink for Quiet {
    fn send(&self, delta: ConversationDeltaInfo) -> bool {
        self.0.lock().unwrap().push(delta);
        true
    }
}

const AT: &str = "2026-11-30T10:00:00Z";

/// A PNG's signature and IHDR, then filler.
fn png(width: u32, height: u32, filler: usize) -> Vec<u8> {
    let mut out = b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR".to_vec();
    out.extend_from_slice(&width.to_be_bytes());
    out.extend_from_slice(&height.to_be_bytes());
    out.extend_from_slice(&[8, 6, 0, 0, 0, 1, 2, 3, 4]);
    out.extend((0..filler).map(|n| u8::try_from(n % 199).unwrap()));
    out
}

fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

struct Fixture {
    _dir: tempfile::TempDir,
    data: PathBuf,
    state: Arc<AppState>,
    feeds: Feeds,
    subscription: u64,
    generation: u32,
    at: Vec<u64>,
    picture: Vec<u8>,
}

fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let state = crate::test_support::bare_state(data.clone());
    crate::features::cache::register_defaults(&state);
    state.cache.read_disk_with(|_| {
        Some(juggler_platform::room::DiskSpace {
            free: 500 << 30,
            total: 1000 << 30,
        })
    });
    let picture = png(1024, 768, 400_000);
    let lines = vec![
        serde_json::json!({"type": "user", "timestamp": AT, "message": {"role": "user", "content": [
            {"type": "text", "text": "look"},
            {"type": "image", "source": {"type": "base64", "media_type": "image/png", "data": b64(&picture)}}]}})
        .to_string(),
        serde_json::json!({"type": "assistant", "timestamp": AT, "message": {"role": "assistant", "content": [
            {"type": "tool_use", "id": "t1", "name": "Bash", "input": {"command": "env"}}]}})
        .to_string(),
        serde_json::json!({"type": "user", "timestamp": AT, "message": {"role": "user", "content": [
            {"type": "tool_result", "tool_use_id": "t1", "content": "HOME=/h\nKEY=sk-ant-api03-abcdefghijklmnopqrstu\n"}]}})
        .to_string(),
        serde_json::json!({"type": "user", "timestamp": AT, "message": {"role": "user", "content": [
            {"type": "image", "source": {"type": "url", "url": "https://example.com/a.png"}}]}})
        .to_string(),
    ];
    let path = dir.path().join("s.jsonl");
    std::fs::write(&path, lines.join("\n") + "\n").unwrap();
    let mut at = vec![0];
    for line in &lines {
        at.push(at.last().unwrap() + line.len() as u64 + 1);
    }
    let feeds = Feeds::default();
    let key = FeedKey {
        account: "acc".to_owned(),
        conversation: "c1".to_owned(),
        subagent: None,
    };
    let snapshot = feeds.follow(
        key,
        &path,
        30,
        Arc::new(Quiet::default()),
        8,
        std::time::Instant::now(),
    );
    Fixture {
        _dir: dir,
        data,
        state,
        feeds,
        subscription: snapshot.subscription.unwrap(),
        generation: snapshot.generation,
        at,
        picture,
    }
}

fn cached(f: &Fixture) -> Vec<PathBuf> {
    std::fs::read_dir(f.data.join(DIR))
        .map(|entries| entries.flatten().map(|entry| entry.path()).collect())
        .unwrap_or_default()
}

#[test]
fn a_picture_is_shown_by_its_offset_and_kept_in_the_registered_cache() {
    let f = fixture();
    let shown = image_impl(&f.state, &f.feeds, f.subscription, f.generation, f.at[0], 0);
    assert_eq!(shown.state, "shown");
    assert_eq!(shown.media_type.as_deref(), Some("image/png"));
    assert_eq!(shown.data.as_deref(), Some(b64(&f.picture).as_str()));
    // Kept: one owner-only entry in its own folder, listed in Settings.
    let entries = cached(&f);
    assert_eq!(entries.len(), 1);
    let mode = std::os::unix::fs::PermissionsExt::mode(
        &std::fs::metadata(&entries[0]).unwrap().permissions(),
    );
    assert_eq!(mode & 0o077, 0, "owner only");
    let info = crate::features::cache::status_impl(&f.state).unwrap();
    let row = info
        .caches
        .iter()
        .find(|row| row.name == "Conversation images")
        .unwrap();
    assert_eq!(row.entries, 1);
    assert!(row.bytes as usize > f.picture.len());
    // Shown again from the cache, the same picture.
    let again = image_impl(&f.state, &f.feeds, f.subscription, f.generation, f.at[0], 0);
    assert_eq!(again, shown);
    // Clear cache empties it; the picture is read again next time.
    crate::features::cache::clear_impl(&f.state).unwrap();
    assert!(cached(&f).is_empty());
    assert_eq!(
        image_impl(&f.state, &f.feeds, f.subscription, f.generation, f.at[0], 0).state,
        "shown"
    );
    // Last messages off: nothing shown, and what was kept is dropped.
    crate::settings_policy::app_setting_set_impl(&f.state, last_messages::SETTING_KEY, "0")
        .unwrap();
    assert!(
        cached(&f).is_empty(),
        "turning last messages off drops the pictures"
    );
    assert_eq!(
        image_impl(&f.state, &f.feeds, f.subscription, f.generation, f.at[0], 0).state,
        "off"
    );
}

#[test]
fn a_picture_is_asked_for_only_in_the_follows_own_read() {
    let f = fixture();
    // Another generation (the file read again since) or a follow that
    // ended: gone, never another file's bytes.
    assert_eq!(
        image_impl(
            &f.state,
            &f.feeds,
            f.subscription,
            f.generation ^ 1,
            f.at[0],
            0
        )
        .state,
        "gone"
    );
    assert_eq!(
        image_impl(
            &f.state,
            &f.feeds,
            f.subscription + 99,
            f.generation,
            f.at[0],
            0
        )
        .state,
        "gone"
    );
    // A web picture is a link, never fetched.
    assert_eq!(
        image_impl(&f.state, &f.feeds, f.subscription, f.generation, f.at[3], 0).state,
        "web"
    );
    // Not a line's start.
    assert_eq!(
        image_impl(
            &f.state,
            &f.feeds,
            f.subscription,
            f.generation,
            f.at[0] + 1,
            0
        )
        .state,
        "gone"
    );
    assert!(cached(&f).is_empty(), "a refusal keeps nothing");
}

#[test]
fn a_detail_arrives_redacted_and_counted() {
    let f = fixture();
    let detail = detail_impl(
        &f.state,
        &f.feeds,
        f.subscription,
        f.generation,
        "output",
        Some(f.at[1]),
        Some(f.at[2]),
        "t1",
    );
    assert_eq!(detail.state, "shown");
    assert!(
        !detail.text.contains("abcdefghijklmnop"),
        "a test key leaked"
    );
    assert!(detail.text.contains("HOME=/h"));
    assert!(detail.redacted >= 1);
    assert_eq!(detail.lines, 2);
    // Nothing of a detail is kept.
    assert!(cached(&f).is_empty());
    assert_eq!(
        detail_impl(
            &f.state,
            &f.feeds,
            f.subscription,
            f.generation,
            "diff",
            Some(f.at[1]),
            Some(f.at[2]),
            "t1"
        )
        .state,
        "none"
    );
    assert_eq!(
        detail_impl(
            &f.state,
            &f.feeds,
            f.subscription,
            f.generation,
            "bogus",
            None,
            None,
            "t1"
        )
        .state,
        "none"
    );
}

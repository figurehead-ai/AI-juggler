//! AJ-E3403: the composer's routes and checks: no route, no send; a
//! terminal session's typed route only at its prompt (a question or a
//! permission open refuses it, checked again at Send); an ended session
//! with a conversation offers Continue here; pictures checked by their
//! bytes and taken as the route says (inline, or a file only the owner
//! reads); the project's commands for `/`. Synthetic data only.

use std::sync::Arc;

use juggler_agentbridge::wire::HookReport;
use juggler_core::model::{ConversationId, SessionId, SessionStatus};

use super::*;
use crate::test_support::{account, instance, launch_settings, state_with};

/// A conversation id in Claude Code's form (it resumes by one only).
const CONVERSATION: &str = "0b6f1e1a-3c1d-4f6e-9a7b-2d3c4e5f6a7b";

/// A 1×1 PNG.
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR\x00\x00\x00\x01\x00\x00\x00\x01\x08\x06\x00\x00\x00\x1f\x15\xc4\x89";

fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// Claude Code's adapter, one Account and its launch settings, and the
/// sessions `ids` with `status` in `dir/w`.
fn state(dir: &Path, status: SessionStatus, conversation: Option<&str>) -> Arc<AppState> {
    let state = state_with(
        dir.join("data"),
        vec![Arc::new(juggler_adapters::ClaudeCodeAdapter::with_bin(
            "/bin/true",
        ))],
    );
    {
        let storage = state.storage.lock().unwrap();
        storage
            .accounts()
            .insert(&account("acc", "claude-code", "Lab", dir.join("config")))
            .unwrap();
        storage
            .profiles()
            .insert(&launch_settings("rec", "Main", "acc"))
            .unwrap();
        let mut record = instance("s1", "rec", status, dir.join("w"));
        record.conversation = conversation.map(ConversationId::new);
        storage.sessions().insert(&record).unwrap();
    }
    std::fs::create_dir_all(dir.join("w")).unwrap();
    state
}

fn hook(event: &str) -> HookReport {
    HookReport {
        event: event.to_owned(),
        ..HookReport::default()
    }
}

#[test]
fn no_route_no_composer_and_no_send() {
    let dir = tempfile::tempdir().unwrap();
    let state = state(dir.path(), SessionStatus::Running, Some(CONVERSATION));
    // Running, but neither driven nor in AI Juggler's own terminal here.
    let caps = caps_impl(&state, "s1").unwrap();
    assert_eq!(caps, ReplyCapsInfo::none());
    assert!(caps_impl(&state, "missing").unwrap().route.is_none());
    let refused = send_impl(&state, "s1", "hello", &[]).unwrap_err();
    assert!(matches!(refused, AppError::Refused(_)), "{refused:?}");
    let empty = send_impl(&state, "s1", "   ", &[]).unwrap_err();
    assert!(matches!(empty, AppError::Validation { .. }));
    let long = "x".repeat(MESSAGE_MAX + 1);
    assert!(matches!(
        send_impl(&state, "s1", &long, &[]),
        Err(AppError::Validation { .. })
    ));
}

/// The quality gate: a terminal UI with a dialog open refuses the typed
/// route; idle or working takes it; before its first report it waits.
#[test]
fn the_typed_route_waits_while_a_question_or_permission_is_open() {
    let dir = tempfile::tempdir().unwrap();
    let state = state(dir.path(), SessionStatus::Running, None);
    let session = SessionId::new("s1");
    assert_eq!(terminal_ready(&state, &session), Err(STARTING_WORDS));
    state
        .runtime
        .observe(&state, &session, &hook("SessionStart"));
    assert_eq!(terminal_ready(&state, &session), Ok(()));
    state
        .runtime
        .observe(&state, &session, &hook("UserPromptSubmit"));
    assert_eq!(
        terminal_ready(&state, &session),
        Ok(()),
        "working: the tool queues it"
    );
    state
        .runtime
        .observe(&state, &session, &hook("PermissionRequest"));
    assert_eq!(terminal_ready(&state, &session), Err(ASKS_WORDS));
    let question = HookReport {
        kind: Some("elicitation_dialog".to_owned()),
        ..hook("Notification")
    };
    state.runtime.observe(&state, &session, &question);
    assert!(
        terminal_ready(&state, &session).is_err(),
        "a question keeps it waiting"
    );
    state.runtime.observe(&state, &session, &hook("Stop"));
    assert_eq!(terminal_ready(&state, &session), Ok(()));
}

#[test]
fn an_ended_session_with_a_conversation_continues_here() {
    let dir = tempfile::tempdir().unwrap();
    let state = state(dir.path(), SessionStatus::Finished, Some(CONVERSATION));
    std::fs::create_dir_all(dir.path().join("w/.claude/commands")).unwrap();
    std::fs::write(
        dir.path().join("w/.claude/commands/review.md"),
        "---\ndescription: Review the diff\n---\n",
    )
    .unwrap();
    let caps = caps_impl(&state, "s1").unwrap();
    assert_eq!(caps.route.as_deref(), Some("resume"));
    assert_eq!(caps.voice, "Continues it here, then sends");
    assert!(
        caps.images.is_none() && caps.images_why.is_some(),
        "words first, pictures once it's up"
    );
    assert!(caps.files, "its folder is there for @");
    assert_eq!(
        caps.commands,
        [SlashCommandInfo {
            name: "review".into(),
            description: Some("Review the diff".into()),
            source: "project".into(),
        }]
    );
    let refused = send_impl(
        &state,
        "s1",
        "go on",
        &[ReplyImageInput {
            media_type: "image/png".into(),
            data: b64(PNG),
        }],
    )
    .unwrap_err();
    assert!(matches!(refused, AppError::Refused(_)));
    // Without a conversation there is nothing to continue.
    let fresh = tempfile::tempdir().unwrap();
    let none = state_with_no_conversation(fresh.path());
    assert!(caps_impl(&none, "s1").unwrap().route.is_none());
}

fn state_with_no_conversation(dir: &Path) -> Arc<AppState> {
    state(dir, SessionStatus::Finished, None)
}

#[test]
fn pictures_are_checked_by_their_bytes_and_taken_as_the_route_says() {
    let dir = tempfile::tempdir().unwrap();
    let state = state(dir.path(), SessionStatus::Running, None);
    let session = SessionId::new("s1");
    let png = ReplyImageInput {
        media_type: "image/jpeg".into(),
        data: b64(PNG),
    };
    let inline = ImageCaps {
        max_bytes: 1_000,
        max_count: 2,
        by_file: false,
    };
    let taken = attachments(&state, &session, std::slice::from_ref(&png), Some(inline)).unwrap();
    assert_eq!(
        taken,
        [Attachment::Image {
            media_type: "image/png".into(),
            data: b64(PNG),
        }],
        "its kind is read from its bytes, not the page's word"
    );
    // By file: written owner-only in AI Juggler's own folder.
    let by_file = ImageCaps {
        by_file: true,
        ..inline
    };
    let taken = attachments(&state, &session, std::slice::from_ref(&png), Some(by_file)).unwrap();
    let Attachment::ImageFile { path, media_type } = &taken[0] else {
        unreachable!("a file");
    };
    assert_eq!(media_type, "image/png");
    assert!(path.starts_with(state.data_dir.join("reply-pictures")));
    assert_eq!(std::fs::read(path).unwrap(), PNG);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(path), 0o600);
        assert_eq!(mode(&state.data_dir.join("reply-pictures")), 0o700);
    }
    // Refusals: not a picture, too big, too many, a route with none.
    let svg = ReplyImageInput {
        media_type: "image/svg+xml".into(),
        data: b64(b"<svg xmlns='http://www.w3.org/2000/svg'/>"),
    };
    assert!(matches!(
        attachments(&state, &session, &[svg], Some(inline)),
        Err(AppError::Validation { .. })
    ));
    let big = ReplyImageInput {
        media_type: "image/png".into(),
        data: b64(&[PNG, &[0u8; 2_000]].concat()),
    };
    assert!(matches!(
        attachments(&state, &session, &[big], Some(inline)),
        Err(AppError::Validation { .. })
    ));
    let three = vec![png.clone(), png.clone(), png.clone()];
    assert!(matches!(
        attachments(&state, &session, &three, Some(inline)),
        Err(AppError::Validation { .. })
    ));
    assert!(matches!(
        attachments(&state, &session, &[png], None),
        Err(AppError::Refused(_))
    ));
    assert!(attachments(&state, &session, &[], None).unwrap().is_empty());
}

#[test]
fn old_pictures_are_swept_new_ones_kept() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("reply-pictures");
    std::fs::create_dir_all(&folder).unwrap();
    let old = folder.join("old.png");
    let new = folder.join("new.png");
    std::fs::write(&old, PNG).unwrap();
    std::fs::write(&new, PNG).unwrap();
    let long_ago = SystemTime::now() - PICTURE_KEEP - Duration::from_secs(60);
    std::fs::File::options()
        .write(true)
        .open(&old)
        .unwrap()
        .set_modified(long_ago)
        .unwrap();
    sweep_pictures(&folder);
    assert!(!old.exists());
    assert!(new.exists());
}

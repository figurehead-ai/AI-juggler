//! AJ-E3403: one composer for the sessions AI Juggler can answer.
//!
//! **Routes** (research `reply-and-read.md` §4.2), decided from what the
//! session is now and what its adapter declares, never by tool:
//! - `driven`: a session AI Juggler drives: its protocol takes the
//!   message (a new turn, or into the running one where the tool steers),
//!   with pictures as its adapter's [`ComposeCaps`] say (inline bytes, or
//!   a file AI Juggler writes for the turn and deletes after);
//! - `terminal`: a session AI Juggler runs in its own terminal, whose
//!   tool says how a prompt is typed (D-29): typed only while its exact
//!   state is idle or working, never while a question or a permission is
//!   open (checked again just before the keys go), control characters
//!   taken out; words only;
//! - `resume`: an AI Juggler session that ended with a conversation to
//!   continue and nothing running it: Continue here (its own resume),
//!   then the message once it is up.
//!
//! Any other session has no route here (a desktop app holds it, another
//! terminal runs it): AJ-E3404's choice fills that spot.
//!
//! **Only a user's gesture sends** (D-28): [`send_impl`] is reached only
//! from the `reply_send` command (the runtime guardrails test holds it).

pub mod commands;
pub mod dto;
pub mod files;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

use base64::Engine as _;
use juggler_adapter::runtime::compose::{
    Attachment, ComposeCaps, ImageCaps, PICTURE_TYPES, ReplyRoute, without_controls,
};
use juggler_adapter::runtime::{TurnInput, TurnOrigin};
use juggler_core::model::{SessionId, SessionStatus};

use crate::error::{AppError, AppResult};
use crate::features::runtime::typed;
use crate::state::AppState;
use dto::{ReplyCapsInfo, ReplyImageInput, ReplyImagesInfo, ReplySentInfo, SlashCommandInfo};

/// The longest message, in bytes.
pub const MESSAGE_MAX: usize = 64 * 1024;

/// Pictures written for a tool that takes them by path live this long at
/// most (the turn took them in long before).
const PICTURE_KEEP: Duration = Duration::from_mins(10);

/// How long a message waits for a conversation continued here to be up.
const CONTINUE_WAIT: Duration = Duration::from_secs(90);

/// Why a terminal session's Send waits, in words.
const ASKS_WORDS: &str = "It's asking something: answer it in its terminal first";
const STARTING_WORDS: &str = "It's starting: Send works once it's ready";
const DRIVEN_ASKS_WORDS: &str = "It's asking something: answer it above first";
const NO_PICTURES_TERMINAL: &str = "Pictures can't be sent into a terminal session";

/// One session's route now.
struct Route {
    kind: ReplyRoute,
    caps: ComposeCaps,
    waiting: Option<&'static str>,
    working: bool,
    cwd: PathBuf,
    config: PathBuf,
    harness: juggler_core::model::HarnessId,
}

/// Whether a terminal session takes a typed reply now: its exact state
/// idle or working as its hooks said, no question or permission open,
/// its first report in; else why not.
fn terminal_ready(state: &AppState, session: &SessionId) -> Result<(), &'static str> {
    let Some(seen) = state.runtime.observed(session.as_str()) else {
        return Err(STARTING_WORDS);
    };
    if seen.ask.is_some() {
        return Err(if seen.is_first_report_overdue() {
            STARTING_WORDS
        } else {
            ASKS_WORDS
        });
    }
    match seen.state {
        "idle" | "working" => Ok(()),
        "asks_you" => Err(ASKS_WORDS),
        _ => Err(STARTING_WORDS),
    }
}

fn route_of(state: &Arc<AppState>, session: &SessionId) -> AppResult<Option<Route>> {
    let storage = crate::commands::lock_storage_arc(state)?;
    let Ok(record) = storage.sessions().get(session) else {
        return Ok(None);
    };
    let profile = storage.profiles().get(&record.profile)?;
    let account = storage.accounts().get(&profile.account)?;
    let Some(adapter) = state.registry.get(&account.harness) else {
        return Ok(None);
    };
    let base = |kind, caps, waiting, working| Route {
        kind,
        caps,
        waiting,
        working,
        cwd: record.cwd.clone(),
        config: account.state_dir.clone(),
        harness: account.harness.clone(),
    };
    if let Some(driver) = state.runtime.driver(session.as_str())
        && !driver.ended()
    {
        let info = driver.info();
        let mut caps = adapter.driven().map_or_else(
            ComposeCaps::text_only,
            <dyn juggler_adapter::runtime::DrivenRuntime>::compose_caps,
        );
        caps.steer &= info.can_steer;
        let asks = info.state.as_deref() == Some("asks_you");
        let working = info.state.as_deref() == Some("working");
        return Ok(Some(base(
            ReplyRoute::Driven,
            caps,
            asks.then_some(DRIVEN_ASKS_WORDS),
            working,
        )));
    }
    if typed::typable(state, &storage, session) {
        let ready = terminal_ready(state, session);
        let working = state
            .runtime
            .observed(session.as_str())
            .is_some_and(|seen| seen.state == "working");
        return Ok(Some(base(
            ReplyRoute::OwnTerminal,
            ComposeCaps::text_only(),
            ready.err(),
            working,
        )));
    }
    let ended = matches!(
        record.status,
        SessionStatus::Finished | SessionStatus::Stopped | SessionStatus::Failed
    );
    let running = state.supervisor.is_supervised(session) && !state.supervisor.is_finished(session);
    let resumable = record.conversation.as_ref().is_some_and(|id| {
        adapter.resume_args(id.as_str()).is_some() && adapter.resume_refusal(id.as_str()).is_none()
    });
    if ended && !running && resumable {
        return Ok(Some(base(
            ReplyRoute::ResumeHere,
            ComposeCaps::text_only(),
            None,
            false,
        )));
    }
    Ok(None)
}

/// The line under the box.
fn voice(route: &Route) -> &'static str {
    match route.kind {
        ReplyRoute::Driven if route.working && route.caps.steer => "Adds to what it's doing",
        ReplyRoute::Driven => "Sends as your message",
        ReplyRoute::OwnTerminal if route.working => {
            "Typed into its terminal as your message; it goes after this turn"
        }
        ReplyRoute::OwnTerminal => "Typed into its terminal as your message",
        ReplyRoute::ResumeHere => "Continues it here, then sends",
    }
}

/// Core of `reply_caps`: how `session` can be answered here now.
///
/// # Errors
///
/// Storage errors.
pub fn caps_impl(state: &Arc<AppState>, session: &str) -> AppResult<ReplyCapsInfo> {
    let session = SessionId::new(session);
    let Some(route) = route_of(state, &session)? else {
        return Ok(ReplyCapsInfo::none());
    };
    let commands = state
        .registry
        .get(&route.harness)
        .map(|adapter| adapter.slash_commands(&route.config, Some(&route.cwd)))
        .unwrap_or_default()
        .into_iter()
        .map(|command| SlashCommandInfo {
            name: command.name,
            description: command.description,
            source: command.source,
        })
        .collect();
    let images = route.caps.images.map(|caps| ReplyImagesInfo {
        max_bytes: u32::try_from(caps.max_bytes).unwrap_or(u32::MAX),
        max_count: u32::try_from(caps.max_count).unwrap_or(u32::MAX),
        media_types: PICTURE_TYPES
            .iter()
            .map(|kind| (*kind).to_owned())
            .collect(),
    });
    let images_why = images.is_none().then(|| match route.kind {
        ReplyRoute::OwnTerminal => NO_PICTURES_TERMINAL.to_owned(),
        ReplyRoute::ResumeHere => "Pictures can go once it's continued here".to_owned(),
        ReplyRoute::Driven => "Its tool takes no pictures from AI Juggler".to_owned(),
    });
    Ok(ReplyCapsInfo {
        route: Some(route.kind.as_str().to_owned()),
        waiting: route.waiting.map(str::to_owned),
        images,
        images_why,
        steer: route.caps.steer && route.working,
        commands,
        files: route.cwd.is_dir(),
        voice: voice(&route).to_owned(),
    })
}

/// The pictures as the route takes them: checked by their bytes (one of
/// [`PICTURE_TYPES`], within its size), inline or as files written for
/// the turn.
fn attachments(
    state: &AppState,
    session: &SessionId,
    images: &[ReplyImageInput],
    caps: Option<ImageCaps>,
) -> AppResult<Vec<Attachment>> {
    if images.is_empty() {
        return Ok(Vec::new());
    }
    let caps =
        caps.ok_or_else(|| AppError::Refused("Its tool takes no pictures from AI Juggler".into()))?;
    if images.len() > caps.max_count {
        return Err(AppError::Validation {
            subject: "pictures",
            message: format!("at most {} pictures at a time", caps.max_count),
        });
    }
    let too_big = || AppError::Validation {
        subject: "picture",
        message: format!("a picture is at most {} MB", caps.max_bytes / 1_000_000),
    };
    let mut out = Vec::new();
    for (n, image) in images.iter().enumerate() {
        let limit = usize::try_from(caps.max_bytes).unwrap_or(usize::MAX);
        if image.data.len() > limit.saturating_mul(4) / 3 + 4 {
            return Err(too_big());
        }
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(image.data.as_bytes())
            .map_err(|_| AppError::Validation {
                subject: "picture",
                message: "a picture couldn't be read".into(),
            })?;
        if bytes.len() > limit {
            return Err(too_big());
        }
        let kind = juggler_adapters::conversation_media::sniff(&bytes).ok_or_else(|| {
            AppError::Validation {
                subject: "picture",
                message: "pictures are PNG, JPEG, GIF or WebP".into(),
            }
        })?;
        let media_type = kind.media_type().to_owned();
        if caps.by_file {
            let path = write_picture(state, session, n, kind.extension(), &bytes)?;
            out.push(Attachment::ImageFile { media_type, path });
        } else {
            out.push(Attachment::Image {
                media_type,
                data: image.data.clone(),
            });
        }
    }
    Ok(out)
}

/// Where pictures for tools that take a path are written (owner-only).
fn pictures_dir(state: &AppState) -> PathBuf {
    state.data_dir.join("reply-pictures")
}

/// Pictures written longer ago than [`PICTURE_KEEP`] removed.
fn sweep_pictures(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let now = SystemTime::now();
    for entry in entries.flatten() {
        let old = entry
            .metadata()
            .and_then(|meta| meta.modified())
            .is_ok_and(|at| now.duration_since(at).unwrap_or_default() > PICTURE_KEEP);
        if old {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

fn write_picture(
    state: &AppState,
    session: &SessionId,
    n: usize,
    extension: &str,
    bytes: &[u8],
) -> AppResult<PathBuf> {
    let dir = pictures_dir(state);
    let io = |error: std::io::Error| AppError::Io {
        context: "keep a picture for its turn",
        message: error.to_string(),
    };
    // Made closed (0700) when missing; refused if it is anyone else's or
    // open to others.
    std::fs::create_dir_all(&state.data_dir).map_err(io)?;
    juggler_platform::private_fs::ensure_own_private_dir(&dir).map_err(io)?;
    sweep_pictures(&dir);
    let safe: String = session
        .as_str()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .take(64)
        .collect();
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let path = dir.join(format!("{safe}-{stamp}-{n}.{extension}"));
    juggler_platform::private_fs::create_new_private(&path, bytes).map_err(io)?;
    Ok(path)
}

/// Core of `reply_send`: the user's message (and pictures) to `session`
/// on its route now. Only the `reply_send` command calls it.
///
/// # Errors
///
/// [`AppError::Refused`] in words when it can't go now (no route, a
/// question open, pictures the route doesn't take);
/// [`AppError::Validation`] for an empty or too-long message or a
/// picture that isn't one.
pub fn send_impl(
    state: &Arc<AppState>,
    session: &str,
    text: &str,
    images: &[ReplyImageInput],
) -> AppResult<ReplySentInfo> {
    let text = text.trim();
    if (text.is_empty() && images.is_empty()) || text.len() > MESSAGE_MAX {
        return Err(AppError::Validation {
            subject: "message",
            message: "a message is 1 to 64 KB of text".into(),
        });
    }
    let id = SessionId::new(session);
    let route = route_of(state, &id)?
        .ok_or_else(|| AppError::Refused("AI Juggler can't send to this session here".into()))?;
    if let Some(why) = route.waiting {
        return Err(AppError::Refused(why.into()));
    }
    // D-140: the person's message starts the count of agent messages again.
    state.messages.chains.person(session);
    match route.kind {
        ReplyRoute::Driven => {
            let driver = state
                .runtime
                .driver(session)
                .ok_or_else(|| AppError::Refused("it isn't run from AI Juggler now".into()))?;
            let input = TurnInput {
                text: text.to_owned(),
                origin: TurnOrigin::User,
                attachments: attachments(state, &id, images, route.caps.images)?,
            };
            let steered = driver.info().can_steer;
            if steered {
                driver.steer(input)
            } else {
                driver.turn(input)
            }
            .map_err(AppError::Refused)?;
            Ok(ReplySentInfo {
                session_id: session.to_owned(),
                how: if steered { "steered" } else { "sent" }.to_owned(),
            })
        }
        ReplyRoute::OwnTerminal => {
            if !images.is_empty() {
                return Err(AppError::Refused(NO_PICTURES_TERMINAL.into()));
            }
            // Checked again just before the keys go: a question that
            // opened meanwhile holds it back.
            terminal_ready(state, &id).map_err(|why| AppError::Refused(why.into()))?;
            typed::type_turn(state, &id, &without_controls(text)).map_err(AppError::Refused)?;
            Ok(ReplySentInfo {
                session_id: session.to_owned(),
                how: "typed".to_owned(),
            })
        }
        ReplyRoute::ResumeHere => {
            if !images.is_empty() {
                return Err(AppError::Refused(
                    "Pictures can go once it's continued here".into(),
                ));
            }
            let resumed = crate::features::switch::resume::session_resume_impl(state, session)?;
            let next = SessionId::new(resumed.session_id.clone());
            let message = text.to_owned();
            let state = Arc::clone(state);
            let _ = std::thread::Builder::new()
                .name("reply-continue".to_owned())
                .spawn(move || send_once_up(&state, &next, &message));
            Ok(ReplySentInfo {
                session_id: resumed.session_id,
                how: "continuing".to_owned(),
            })
        }
    }
}

/// How a progress note (D-196) can be asked of `session` now: its route's
/// word (`driven`, `typed`) when it has one and is idle with nothing
/// asked of the user; `Err` with why not in plain words (`busy`, `asks`);
/// `Ok(None)` when it has no route here (a desktop app holds it, or a
/// terminal AI Juggler can't type into, or it ended).
///
/// # Errors
///
/// `"busy"` while a turn runs, `"asks"` while it asks the user.
pub(crate) fn note_route(
    state: &Arc<AppState>,
    session: &SessionId,
) -> Result<Option<&'static str>, &'static str> {
    let Ok(Some(route)) = route_of(state, session) else {
        return Ok(None);
    };
    match route.kind {
        ReplyRoute::ResumeHere => Ok(None),
        _ if route.working => Err("busy"),
        _ if route.waiting == Some(STARTING_WORDS) => Err("busy"),
        _ if route.waiting.is_some() => Err("asks"),
        ReplyRoute::Driven => Ok(Some("driven")),
        ReplyRoute::OwnTerminal => Ok(Some("typed")),
    }
}

/// D-196: the one automatic send. Bot's fixed progress-note question
/// ([`note_turns::question`](crate::features::reports::note_turns::question),
/// its time `since` filled), never other words, into an idle `session`
/// on its own route: a driven session's next turn, or typed at its
/// terminal's idle prompt (checked again just before the keys go, control
/// characters taken out). Only `reports::notes` calls it, behind the
/// user's "Ask each agent for a progress note" setting; the runtime
/// guardrails test holds both.
///
/// # Errors
///
/// In words, when it can't go now (no route, busy, asking the user).
pub(crate) fn send_note(
    state: &Arc<AppState>,
    session: &str,
    since: &str,
) -> Result<&'static str, String> {
    let question = crate::features::reports::note_turns::question(since);
    let text = question.as_str();
    let id = SessionId::new(session);
    let route = route_of(state, &id)
        .ok()
        .flatten()
        .ok_or_else(|| "no route".to_owned())?;
    if route.working || route.waiting.is_some() {
        return Err("busy".to_owned());
    }
    match route.kind {
        ReplyRoute::Driven => {
            let driver = state
                .runtime
                .driver(session)
                .ok_or_else(|| "no route".to_owned())?;
            driver.turn(TurnInput {
                text: text.to_owned(),
                origin: TurnOrigin::Delivered {
                    sender: "Bot".to_owned(),
                },
                attachments: Vec::new(),
            })?;
            Ok("driven")
        }
        ReplyRoute::OwnTerminal => {
            terminal_ready(state, &id).map_err(str::to_owned)?;
            typed::type_turn(state, &id, &without_controls(text))?;
            Ok("typed")
        }
        ReplyRoute::ResumeHere => Err("no route".to_owned()),
    }
}

/// The message to a conversation just continued here, once it takes one
/// (driven: idle; in a terminal: at its prompt), within [`CONTINUE_WAIT`].
fn send_once_up(state: &Arc<AppState>, session: &SessionId, text: &str) {
    let until = Instant::now() + CONTINUE_WAIT;
    while Instant::now() < until {
        if let Some(driver) = state.runtime.driver(session.as_str()) {
            if driver.ended() {
                return;
            }
            if driver.info().state.as_deref() == Some("idle") {
                let _ = driver.turn(TurnInput::from_user(text));
                return;
            }
        } else if terminal_ready(state, session).is_ok()
            && state
                .storage
                .lock()
                .is_ok_and(|storage| typed::typable(state, &storage, session))
        {
            let _ = typed::type_turn(state, session, &without_controls(text));
            return;
        }
        // poll: a conversation continued here coming up (driven: idle; in
        // a terminal: at its prompt), a quarter second apart, bounded by
        // CONTINUE_WAIT (90 s), once per Send.
        std::thread::sleep(Duration::from_millis(250));
    }
}

#[cfg(test)]
mod tests;

//! Continue and resume a conversation started outside AI Juggler: the
//! copyable resume line, the account's first launch settings, and
//! Continue's target and launch (moved from `conversations/mod.rs`, its
//! size budget).

use super::{AppError, AppResult, AppState, Arc, PathBuf, find, lock_storage_arc};

/// The copyable line that resumes a conversation started outside AI
/// Juggler: its tool's adapter builds it, on its account's folder, from
/// its own folder.
///
/// # Errors
///
/// [`AppError::Refused`] when it's gone or its tool can't resume from a
/// terminal; storage errors.
pub fn resume_command_impl(state: &Arc<AppState>, account_id: &str, id: &str) -> AppResult<String> {
    let conversation = find(state, account_id, id)?;
    let account = crate::commands::find_account_arc(state, account_id)?;
    let cwd = conversation.summary.cwd.clone().unwrap_or_default();
    // rc21: no command handed out that its tool won't open.
    crate::features::launch::resume_gate::resume_command(state, &account, id, &cwd)
}

/// Where "Continue in AI Juggler" would continue a conversation: its own
/// folder, its account, that account's first launch settings, and the
/// project the folder belongs to (made if it's new).
pub struct ContinueTarget {
    /// The account the conversation is on.
    pub account: juggler_core::model::Account,
    /// The launch settings it continues with.
    pub profile: juggler_core::model::Profile,
    /// Its project.
    pub project: juggler_core::model::ProjectRecord,
    /// Its folder.
    pub cwd: PathBuf,
}

/// `account`'s first launch settings, the ones a conversation continues
/// with (here and as a switch's source).
///
/// # Errors
///
/// [`AppError::Refused`] in words when it has none; storage errors.
pub(crate) fn first_launch_settings(
    storage: &juggler_core::storage::Storage,
    account: &juggler_core::model::Account,
) -> AppResult<juggler_core::model::Profile> {
    storage
        .profiles()
        .list_by_account(&account.id)?
        .into_iter()
        .next()
        .ok_or_else(|| {
            AppError::Refused(format!(
                "{} has no launch settings yet: add them first",
                account.label
            ))
        })
}

/// [`continue_impl`]'s checks and choices, without the launch: the one
/// place they're made (the L2 harness records sessions from it too).
///
/// # Errors
///
/// As [`continue_impl`]: live elsewhere, its folder gone, no launch
/// settings; storage errors.
pub fn continue_target(
    state: &Arc<AppState>,
    account_id: &str,
    id: &str,
) -> AppResult<ContinueTarget> {
    let conversation = find(state, account_id, id)?;
    if state
        .conversations
        .is_live(account_id, &conversation.tool, id)
    {
        return Err(AppError::Refused(
            "it's open in another session now: close it there first, then continue here".to_owned(),
        ));
    }
    let cwd = conversation
        .folder
        .clone()
        .filter(|folder| folder.is_dir())
        .ok_or_else(|| AppError::Refused("its folder isn't there any more".to_owned()))?;
    let account = crate::commands::find_account_arc(state, account_id)?;
    let storage = lock_storage_arc(state)?;
    let profile = first_launch_settings(&storage, &account)?;
    let homes = storage.projects().worktree_homes()?;
    let project = storage.projects().touch(
        &juggler_core::storage::project_root_with(&cwd, &homes),
        None,
    )?;
    drop(storage);
    Ok(ContinueTarget {
        account,
        profile,
        project,
        cwd,
    })
}

/// [`continue_target`] and the launch that resumes the conversation there:
/// its App's own folder, the tool's own id for it, in its folder. Refused
/// in words when the tool wouldn't open that conversation by its id.
///
/// # Errors
///
/// As [`continue_target`]; the adapter's refusal (rc19: Claude Code shows
/// its Resume picker for an id it doesn't resume by); launch errors.
pub fn continue_launch(
    state: &Arc<AppState>,
    account_id: &str,
    id: &str,
) -> AppResult<(ContinueTarget, juggler_adapter::LaunchSpec)> {
    let target = continue_target(state, account_id, id)?;
    // rc21: the one check every resume asks, in the gate's launch.
    let spec = crate::features::launch::resume_gate::resume_spec(
        state,
        &target.account,
        &target.profile,
        &target.cwd,
        id,
    )?;
    Ok((target, spec))
}

/// "Continue in AI Juggler": resumes a conversation started outside AI
/// Juggler as a session of its own, on the same account, in the same
/// folder, with that account's first launch settings. Only on the user's
/// click, and refused while a session is on it elsewhere (two writers on
/// one conversation would tangle it).
///
/// # Errors
///
/// [`AppError::Refused`] in words: live elsewhere, its folder gone, no
/// launch settings, an id the tool doesn't resume by; launch and storage
/// errors.
pub fn continue_impl(
    state: &Arc<AppState>,
    account_id: &str,
    id: &str,
) -> AppResult<crate::features::launch::dto::LaunchResult> {
    use juggler_core::model::{ConversationId, SessionId};
    let ContinueTarget {
        account,
        profile,
        project,
        cwd,
    } = continue_target(state, account_id, id)?;
    // rc21: the one check every resume asks, in the gate's launch; a tool
    // with no terminal UI resumes driven (AJ-E1605 R3).
    let spec = crate::features::sessions::spawn::planned_terminal(
        crate::features::launch::resume_gate::adapter_of(state, &account)?.as_ref(),
        &cwd,
        crate::features::launch::resume_gate::resume_spec(state, &account, &profile, &cwd, id),
    )?;
    let session = SessionId::new(format!("sess-{}", crate::ids::unique_suffix()));
    // F-rc3g-3: AI Juggler ran it before (a run since ended): its name and
    // pin go on with it.
    let before = lock_storage_arc(state)?
        .sessions()
        .conversation_links()?
        .into_iter()
        .rfind(|link| link.account == account.id.as_str() && link.conversation == id)
        .map(|link| SessionId::new(link.session));
    // The one path: the row first (ADR-0010 §1), then the bridge (AJ-E1704,
    // D-30: continued in AI Juggler, it gets the agent tools) and the
    // account's key in the launch, under the supervisor.
    let started = crate::features::sessions::spawn::start_session(
        state,
        &crate::features::sessions::spawn::NewSession {
            id: &session,
            account: &account,
            profile: &profile.id,
            project: Some(project.id.clone()),
            cwd,
            conversation: Some(ConversationId::new(id)),
            transcript_ref: None,
            origin: "resume",
            continues: before
                .as_ref()
                .map(crate::features::sessions::spawn::GoesOn::From),
        },
        match spec {
            Ok(spec) => crate::features::sessions::spawn::Runs::Terminal(spec),
            // AJ-E1605 R3: a tool with no terminal UI continues it driven.
            Err(none) => crate::features::sessions::spawn::Runs::Planned {
                profile: &profile,
                resume: Some(id.to_owned()),
                fresh_id: None,
                requested: Some(juggler_adapter::Runtime::Driven),
                terminal: Err(none),
                history: None,
            },
        },
    )?;
    Ok(crate::features::launch::dto::LaunchResult {
        session_id: session.to_string(),
        pid: started.spawned.pid,
    })
}

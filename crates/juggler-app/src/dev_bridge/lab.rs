//! The lab-only write mode (ADR-0027): the bridge also serves a short
//! allowlist of write commands, so a walk can make pools, start, switch
//! and stop sessions in a browser — only on a throwaway lab.
//!
//! Its conditions, each held here or by a test:
//!
//! 1. Built only with the `lab-bridge` feature, on top of `dev-bridge`:
//!    debug builds only, in no release workflow
//!    (`scripts/dev_bridge_check.sh`).
//! 2. It refuses to start, loudly, unless `$HOME` is a throwaway lab:
//!    spelled as it resolves (no symlink in it), a folder directly under
//!    `/tmp` named `aij-lab…`, this user's and closed to everyone else
//!    (0700), outside the home the user record names (and so outside the
//!    real AI Juggler data), with the app's data folder inside it
//!    ([`checked_home`]); and with no tool's folder override inherited
//!    ([`check_this`]; the lab's own stand-in programs and its `HOME`,
//!    inside it, may stay: [`inherited`]). Then nothing of the bridge starts.
//! 3. Each write is one of the app's own commands, the function the
//!    window calls, with its typed arguments (`deny_unknown_fields`):
//!    no logic of its own. Same token, same loopback, same Origin.
//! 4. Real accounts stay out: before each write, every folder it would
//!    touch — the session's, its launch settings' Account folder, a
//!    launch's working folder, a desktop App's config and instance
//!    folders (the connector's Add and Remove) — must resolve inside the
//!    lab, and an Account on a tool's own default folder is refused (its
//!    sign-in can live outside the folder, in the login Keychain)
//!    ([`guard`]). A launch with no folder starts in the lab's; a switch
//!    never goes to a desktop app, which runs outside the lab.
//! 5. (ADR-0027 condition 7.) One exception, named when the lab starts
//!    (2026-11-05, the Codex live steps): `AIJ_LAB_ADOPT=<tool>` lets the
//!    lab use that tool's own default folder in the real home where it
//!    is, so its real sign-in runs small tasks in the lab's folders. Only
//!    a tool that can use a folder in place (ADR-0018: checked, never
//!    written by AI Juggler); only that one folder, resolved from the user
//!    record, a real folder of this user's; only for an Account of that
//!    tool used in place ([`adopted_folder`]). Said loudly at start;
//!    refused if anything doesn't hold.

use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use tauri::Manager as _;

use super::routes::{ReadRoute, Reply};
use crate::state::AppState;

/// The app's own handle, given once at start: the commands that open
/// windows or start processes take it.
static APP: OnceLock<tauri::AppHandle<tauri::Wry>> = OnceLock::new();

/// Gives the bridge the running app's handle (lib.rs, at setup).
pub fn arm(app: &tauri::AppHandle<tauri::Wry>) {
    let _ = APP.set(app.clone());
}

/// Whether `home` is a throwaway lab this mode may write in, and its
/// resolved path. `record_home` is the user's real home (from the user
/// record, not `$HOME`), `data_dir` the app's data folder, `me` this
/// user's id.
///
/// # Errors
///
/// What makes it not a lab, in words.
pub fn checked_home(
    home: &Path,
    record_home: Option<&Path>,
    data_dir: &Path,
    me: u32,
) -> Result<PathBuf, String> {
    let resolved = juggler_core::lab::throwaway_lab(home)?;
    // A real folder, this user's, and closed to everyone else (0700).
    if !juggler_platform::file_trust::dir_is_ours(
        &resolved,
        juggler_platform::user::UserId::from_uid(me),
    ) {
        return Err(format!(
            "HOME {} isn't a folder only this user can open (it must be theirs, 0700)",
            resolved.display()
        ));
    }
    let real = record_home
        .ok_or("the real home can't be read from the user record")?
        .canonicalize()
        .map_err(|e| format!("the real home: {e}"))?;
    if resolved.starts_with(&real) || real.starts_with(&resolved) {
        return Err(format!(
            "HOME {} overlaps the real home",
            resolved.display()
        ));
    }
    let data = std::fs::canonicalize(data_dir)
        .map_err(|e| format!("the data folder {}: {e}", data_dir.display()))?;
    if !data.starts_with(&resolved) {
        return Err(format!(
            "the data folder {} isn't inside the lab",
            data.display()
        ));
    }
    Ok(resolved)
}

/// The lab, once the check passed: every write's folders must be in it.
static LAB_HOME: OnceLock<PathBuf> = OnceLock::new();

/// The variable naming the one tool whose real default folder the lab may
/// use where it is (ADR-0027 condition 7).
pub const ENV_ADOPT: &str = "AIJ_LAB_ADOPT";

/// Condition 7's tool and its real default folder, once checked.
static ADOPTED: OnceLock<(String, PathBuf)> = OnceLock::new();

/// The real home's counterpart of a tool's default folder in the lab:
/// `lab_default` (the adapter's default folder, under the lab's HOME)
/// moved from `lab` to `record_home`. It must exist as a folder of this
/// user's, inside the real home.
///
/// # Errors
///
/// What makes it not that tool's real default folder, in words.
pub fn adopted_folder(
    lab_default: &Path,
    lab: &Path,
    lab_spelled: &Path,
    record_home: &Path,
    me: u32,
) -> Result<PathBuf, String> {
    let inside_lab = lab_default
        .strip_prefix(lab_spelled)
        .or_else(|_| lab_default.strip_prefix(lab))
        .map_err(|_| format!("{} isn't under the lab's HOME", lab_default.display()))?;
    if inside_lab
        .components()
        .any(|part| !matches!(part, std::path::Component::Normal(_)))
    {
        return Err(format!(
            "{} isn't a plain folder name",
            inside_lab.display()
        ));
    }
    let real_home = record_home
        .canonicalize()
        .map_err(|e| format!("the real home: {e}"))?;
    let real = real_home
        .join(inside_lab)
        .canonicalize()
        .map_err(|e| format!("the real {}: {e}", inside_lab.display()))?;
    if !real.starts_with(&real_home) || real == real_home {
        return Err(format!("{} isn't inside the real home", real.display()));
    }
    if !real.is_dir()
        || juggler_platform::file_trust::owner_of(&real)
            != Some(juggler_platform::user::UserId::from_uid(me))
    {
        return Err(format!("{} isn't a folder of this user's", real.display()));
    }
    Ok(real)
}

/// Whether `account` is condition 7's: of the adopted tool, used in place,
/// on its real default folder.
fn adopted(account: &juggler_core::model::Account) -> bool {
    ADOPTED.get().is_some_and(|(tool, real)| {
        account.harness.as_str() == tool
            && account.in_place
            && resolved(&account.state_dir).as_ref() == Some(real)
    })
}

/// Whether isolation variable `key`, set to `value` in this process, may
/// stay with the lab at `lab` (pure: tested). A tool's folder override
/// never may (a shell inside a tool's session carries one, pointing at a
/// real folder). Two of the lab's own may:
///
/// - AI Juggler's own stand-in program variables (`AI_JUGGLER_<TOOL>_BIN`,
///   and `AI_JUGGLER_ZCODE_ENGINE`, the engine file a `--standins` lab
///   points `ZCode` at), when they name a program inside the lab: the 0.5.0
///   final walk (F11) found the write mode refused in every lab because
///   the lab's own stand-in was set.
/// - `HOME`, which an adapter whose tool keeps its files under the home
///   lists as its isolation key (Muse), when it is a folder inside the lab
///   (`scripts/qa/lab_env.sh` starts the lab with `HOME` the lab itself):
///   the 0.5.0 re-walk (R12) found every plain lab refused for it.
///
/// # Errors
///
/// Why it may not, in words.
pub fn inherited(key: &str, value: &Path, lab: &Path) -> Result<(), String> {
    let stand_in =
        key.starts_with("AI_JUGGLER_") && (key.ends_with("_BIN") || key.ends_with("_ENGINE"));
    let inside_lab = |is_kind: fn(&Path) -> bool| {
        resolved(value).is_some_and(|found| found.starts_with(lab) && is_kind(&found))
    };
    if (stand_in && inside_lab(Path::is_file)) || (key == "HOME" && inside_lab(Path::is_dir)) {
        return Ok(());
    }
    Err(if stand_in {
        format!("{key} names a program outside the lab (the lab's stand-ins live inside it)")
    } else if key == "HOME" {
        format!("HOME {} isn't a folder inside the lab", value.display())
    } else {
        format!("{key} is set in this process (start the lab through scripts/qa/lab_env.sh)")
    })
}

/// The lab check for this process: `$HOME`, the user record, the app's
/// data folder, and no tool's folder override inherited (a shell inside
/// a tool's session carries one, pointing at a real folder).
///
/// # Errors
///
/// As [`checked_home`], or an isolation variable is set.
pub fn check_this(state: &AppState) -> Result<PathBuf, String> {
    let home = juggler_platform::user::home().ok_or("HOME isn't set")?;
    let me = juggler_platform::user::current()
        .map_err(|e| e.to_string())?
        .uid();
    let lab = checked_home(
        &home,
        juggler_platform::user::record_home().as_deref(),
        &state.data_dir,
        me,
    )?;
    for id in state.registry.ids() {
        if let Some(adapter) = state.registry.get(&id) {
            for key in adapter.isolation_env_keys() {
                if let Some(value) = std::env::var_os(key) {
                    inherited(key, Path::new(&value), &lab)?;
                }
            }
        }
    }
    let _ = LAB_HOME.set(lab.clone());
    crate::lab_scope::set(&lab);
    if let Some(tool) = std::env::var_os(ENV_ADOPT) {
        let tool = tool.to_string_lossy().into_owned();
        let adapter = state
            .registry
            .get(&juggler_core::model::HarnessId::new(tool.as_str()))
            .ok_or_else(|| format!("{ENV_ADOPT}={tool}: no such tool"))?;
        // Only a tool whose default folder holds its own sign-in (Codex's
        // auth.json, not Claude Code's login Keychain), used where it is
        // and never written (its review: any in-place tool was accepted).
        if !adapter.can_use_in_place() || !adapter.default_folder_holds_sign_in() {
            return Err(format!(
                "{ENV_ADOPT}={tool}: only a tool whose own folder holds its sign-in, used where it is, may be named"
            ));
        }
        let default = adapter
            .vendor_default_dir()
            .ok_or_else(|| format!("{ENV_ADOPT}={tool}: it has no default folder"))?;
        let real = adopted_folder(
            &default,
            &lab,
            &home,
            juggler_platform::user::record_home()
                .as_deref()
                .ok_or("the real home can't be read from the user record")?,
            me,
        )
        .map_err(|why| format!("{ENV_ADOPT}={tool}: {why}"))?;
        crate::early_note(&format!(
            "LAB WRITE MODE also uses the real {tool} folder {} where it is ({ENV_ADOPT}): its sign-in runs in the lab's folders",
            real.display()
        ));
        crate::lab_scope::adopt(&real);
        // Anything indexed from it before the scope held is read again.
        state.conversations.forget_under(&real);
        let _ = ADOPTED.set((tool, real));
    }
    // The app's own background work (the limits probe, the watchers) runs
    // every Account it holds: in a lab, each must be the lab's own.
    let accounts = state
        .storage
        .lock()
        .map_err(|_| "the store is busy".to_owned())?
        .accounts()
        .list()
        .map_err(|error| error.to_string())?;
    for account in &accounts {
        account_in_lab(state, &account.id, true)
            .map_err(|why| format!("the lab holds an Account it can't own: {why}"))?;
        // The index keys files by the folder as stored: read again too.
        if adopted(account) {
            state.conversations.forget_under(&account.state_dir);
        }
    }
    Ok(lab)
}

/// `path` resolved as far as it exists (the rest appended); `None` with a
/// `..` in it, when it isn't absolute, or when nothing of it resolves.
fn resolved(path: &Path) -> Option<PathBuf> {
    if !path.is_absolute()
        || path
            .components()
            .any(|part| matches!(part, std::path::Component::ParentDir))
    {
        return None;
    }
    let mut existing = path;
    let mut rest = Vec::new();
    loop {
        if let Ok(found) = std::fs::canonicalize(existing) {
            let mut out = found;
            out.extend(rest.iter().rev());
            return Some(out);
        }
        rest.push(existing.file_name()?);
        existing = existing.parent()?;
    }
}

/// Whether `path` lies inside the checked lab.
fn inside(path: &Path) -> bool {
    LAB_HOME
        .get()
        .is_some_and(|lab| resolved(path).is_some_and(|path| path.starts_with(lab)))
}

/// An Account a lab write may use: its folder (and where it came from)
/// inside the lab, and not its tool's own default folder.
/// `may_adopt`: condition 7's Account is admitted too (a launch, a stop, a
/// message; never a switch, which would write into its folder).
fn account_in_lab(
    state: &AppState,
    id: &juggler_core::model::AccountId,
    may_adopt: bool,
) -> Result<(), String> {
    let account = state
        .storage
        .lock()
        .map_err(|_| "the store is busy".to_owned())?
        .accounts()
        .get(id)
        .map_err(|_| "no such Account".to_owned())?;
    if adopted(&account) {
        return if may_adopt {
            Ok(())
        } else {
            Err(format!(
                "{} is the real folder the lab uses where it is: nothing is written there",
                account.label
            ))
        };
    }
    if !inside(&account.state_dir) {
        return Err(format!("{}'s folder is outside the lab", account.label));
    }
    if let Some(source) = &account.import_source_path
        && !inside(Path::new(source))
    {
        return Err(format!("{} came from outside the lab", account.label));
    }
    // A tool's own default folder signs in outside the folder (Claude
    // Code's login Keychain item, which a lab HOME doesn't move).
    let default = state
        .registry
        .get(&account.harness)
        .and_then(|adapter| adapter.vendor_default_dir())
        .and_then(|dir| resolved(&dir));
    if default.is_some() && default == resolved(&account.state_dir) {
        return Err(format!(
            "{} is its tool's default folder, whose sign-in isn't the lab's",
            account.label
        ));
    }
    Ok(())
}

/// Launch settings a lab write may use: their Account, and their own
/// folder if they name one.
fn profile_in_lab(state: &AppState, id: &str, may_adopt: bool) -> Result<(), String> {
    let profile = state
        .storage
        .lock()
        .map_err(|_| "the store is busy".to_owned())?
        .profiles()
        .get(&juggler_core::model::ProfileId::new(id))
        .map_err(|_| "no such launch settings".to_owned())?;
    if let Some(cwd) = &profile.default_cwd
        && !inside(cwd)
    {
        return Err("their folder is outside the lab".to_owned());
    }
    account_in_lab(state, &profile.account, may_adopt)
}

/// A session a lab write may act on: its folder and its launch settings.
fn session_in_lab(state: &AppState, id: &str, may_adopt: bool) -> Result<(), String> {
    let record = state
        .storage
        .lock()
        .map_err(|_| "the store is busy".to_owned())?
        .sessions()
        .get(&juggler_core::model::SessionId::new(id))
        .map_err(|_| "no such session".to_owned())?;
    if !inside(&record.cwd) {
        return Err("its folder is outside the lab".to_owned());
    }
    profile_in_lab(state, record.profile.as_str(), may_adopt)
}

/// AJ-E3013: a desktop App the connector may be added to or taken out of
/// from a lab: its config folder (the folder Add writes and Remove takes
/// from: `CLAUDE_CONFIG_DIR`, the Codex home) an Account folder of the
/// lab's (never condition 7's, never a tool's default), and its instance
/// folder (given, or the host app's default under the home) inside the
/// lab, each resolved, so a link inside the lab that leads out is out.
fn desktop_app_in_lab(state: &AppState, app_id: &str) -> Result<(), String> {
    let app = state
        .storage
        .lock()
        .map_err(|_| "the store is busy".to_owned())?
        .apps()
        .get(app_id)
        .ok()
        .flatten()
        .ok_or("no such App")?;
    let folder = app
        .folder_id
        .as_deref()
        .ok_or("the App has no config folder yet")?;
    account_in_lab(state, &juggler_core::model::AccountId::new(folder), false)
        .map_err(|why| format!("its config folder: {why}"))?;
    let instance = if let Some(dir) = app.instance_dir.as_deref() {
        PathBuf::from(dir)
    } else {
        let default = app
            .host_app_id
            .as_deref()
            .and_then(|host| {
                state
                    .registry
                    .get(&juggler_core::model::HarnessId::new(app.tool.as_str()))?
                    .host_apps()
                    .into_iter()
                    .find(|one| one.id == host)?
                    .default_instance
            })
            .ok_or("its instance folder isn't known")?;
        juggler_platform::user::home()
            .ok_or("its instance folder isn't known")?
            .join(default)
    };
    if inside(&instance) {
        Ok(())
    } else {
        Err("its instance folder is outside the lab".to_owned())
    }
}

/// Checks a write's arguments against the lab before it's made, and
/// starts a launch with no folder in the lab's. The other writes touch
/// only the store (pools, messages, a test notice); the ones naming a
/// session are held to the lab's sessions all the same.
///
/// # Errors
///
/// What the write would reach outside the lab.
/// An offered profile's folder, from its id (`app:<host>:<folder>`).
fn offer_folder(id: &str) -> Option<&str> {
    id.strip_prefix("app:")
        .and_then(|rest| rest.split_once(':'))
        .map(|(_, folder)| folder)
        .filter(|folder| !folder.is_empty())
}

fn guard(state: &AppState, ipc: &str, args: &mut serde_json::Value) -> Result<(), String> {
    let text = |args: &serde_json::Value, key: &str| -> Result<String, String> {
        args.get(key)
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| format!("{key} is missing"))
    };
    match ipc {
        "identity_check" => profile_in_lab(state, &text(args, "recipeId")?, true),
        // Walk A7: the start's worktree offer looks at the folder it starts in.
        "isolation_offer" => {
            if inside(Path::new(&text(args, "cwd")?)) {
                Ok(())
            } else {
                Err("the folder is outside the lab".to_owned())
            }
        }
        "launch_session" => {
            profile_in_lab(state, &text(args, "profileId")?, true)?;
            match args.get("cwd") {
                None | Some(serde_json::Value::Null) => {
                    let lab = LAB_HOME.get().ok_or("the lab isn't checked")?;
                    if let Some(object) = args.as_object_mut() {
                        object.insert(
                            "cwd".into(),
                            serde_json::Value::String(lab.to_string_lossy().into_owned()),
                        );
                    }
                }
                Some(serde_json::Value::String(cwd)) if inside(Path::new(cwd)) => {}
                Some(_) => return Err("the folder is outside the lab".to_owned()),
            }
            Ok(())
        }
        // The person's message into the pool or to one member: a member
        // named on its own must be the lab's.
        "messages_send" => match args
            .pointer("/input/to")
            .and_then(serde_json::Value::as_str)
        {
            // A message to the whole pool is delivered member by member
            // (Deliver), each held to the lab's sessions (the review: a
            // pool could hold others).
            Some("pool")
                if args.pointer("/input/deliver") == Some(&serde_json::Value::Bool(true)) =>
            {
                Err("a message to the whole pool is delivered member by member here".to_owned())
            }
            Some("pool") => Ok(()),
            Some(to) => session_in_lab(state, to, true),
            None => Err("input.to is missing".to_owned()),
        },
        "messages_deliver" => session_in_lab(state, &text(args, "recipient")?, true),
        // A task's session (AJ-E1907's live check): lab launch settings, and
        // the folder the task starts in inside the lab.
        "tasks_start" => {
            profile_in_lab(state, &text(args, "profileId")?, true)?;
            let folder = {
                let storage = state.storage.lock().map_err(|_| "storage is poisoned")?;
                crate::features::tasks::launch::task_folder(&storage, &text(args, "taskId")?)
            };
            match folder {
                Some(folder) if inside(Path::new(&folder)) => Ok(()),
                Some(_) => Err("the task's folder is outside the lab".to_owned()),
                None => Err("the task isn't there, or has no folder to start in".to_owned()),
            }
        }
        "stop_session" | "session_resume" | "pools_move" | "pools_set_role" | "runtime_send"
        | "runtime_answer" | "runtime_handover" | "runtime_resume" | "runtime_end" => {
            session_in_lab(state, &text(args, "sessionId")?, true)
        }
        // The folder-trust sheet: a lab launch setting, for a lab folder
        // (none: the lab's own, where a launch with no folder starts).
        "runtime_trust_choose" => {
            match args.get("cwd") {
                None | Some(serde_json::Value::Null) => {}
                Some(serde_json::Value::String(cwd)) if inside(Path::new(cwd)) => {}
                Some(_) => return Err("the folder is outside the lab".to_owned()),
            }
            profile_in_lab(state, &text(args, "profileId")?, true)
        }
        // D-84 (walk A6): an offered profile is added only from inside the
        // lab: its id is `app:<host>:<its folder>`.
        "places_offer_answer" => {
            let id = text(args, "id")?;
            let folder = offer_folder(&id).ok_or("not an offered profile")?;
            if inside(Path::new(folder)) {
                Ok(())
            } else {
                Err("the profile is outside the lab".to_owned())
            }
        }
        // AJ-E3013 (the done-gate walk of the Claude-app persona): Add and
        // Remove write and take out only the App's config folder; that
        // folder and its instance folder must be the lab's.
        "connector_add" | "connector_remove" | "connector_remove_anyway" => {
            desktop_app_in_lab(state, &text(args, "appId")?)
        }
        "switch_execute" => {
            // Neither side may be condition 7's folder: a switch writes the
            // carried conversation into the target's folder (the review).
            session_in_lab(state, &text(args, "sessionId")?, false)?;
            profile_in_lab(state, &text(args, "targetProfileId")?, false)?;
            if args.get("destination").and_then(serde_json::Value::as_str) == Some("desktop") {
                return Err("a desktop app runs outside the lab".to_owned());
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// A write the lab refuses: 403, saying what it would have reached.
fn outside(why: &str) -> Reply {
    let body = serde_json::json!({
        "code": "outside_the_lab",
        "retryable": false,
        "user_message": format!("Not in this lab: {why}."),
    });
    Reply {
        status: hyper::StatusCode::FORBIDDEN,
        body: body.to_string().into_bytes(),
    }
}

macro_rules! lab_arg {
    (app, $app:ident) => {
        $app.clone()
    };
    (state, $app:ident) => {
        $app.state::<Arc<AppState>>()
    };
}

macro_rules! lab_routes {
    ($(
        $ipc:literal => $($seg:ident)::+ ($($pre:ident),+ $(; $($arg:ident : $ty:ty),+)?);
    )*) => {
        /// The write commands a lab serves (the allowlist): each the
        /// window's own command, classed `Write` in the registry.
        pub const LAB_ROUTES: &[ReadRoute] = &[
            $(ReadRoute { ipc: $ipc, path: stringify!($($seg)::+) },)*
        ];

        /// Calls lab route `ipc`; `None` for any other name, or before
        /// the app gave its handle.
        pub(super) async fn dispatch(ipc: &str, mut args: serde_json::Value) -> Option<Reply> {
            let app = APP.get()?;
            find(ipc)?;
            if let Err(why) = guard(&app.state::<Arc<AppState>>(), ipc, &mut args) {
                return Some(outside(&why));
            }
            Some(match ipc {
                $($ipc => {
                    #[derive(serde::Deserialize)]
                    #[serde(rename_all = "camelCase", deny_unknown_fields)]
                    struct Args {
                        $($($arg: $ty),+)?
                    }
                    match serde_json::from_value::<Args>(args) {
                        Err(error) => Reply::bad_arguments(&error),
                        Ok(Args { $($($arg),+)? }) => match $($seg)::+($(lab_arg!($pre, app)),+ $(, $($arg),+)?).await {
                            Ok(value) => Reply::value(&value),
                            Err(error) => Reply::failed(&error),
                        },
                    }
                })*
                _ => return None,
            })
        }
    };
}

/// The lab route for an IPC name.
pub(super) fn find(ipc: &str) -> Option<&'static ReadRoute> {
    LAB_ROUTES.iter().find(|route| route.ipc == ipc)
}

use crate::{features, identity, worktree};

lab_routes! {
    "pools_create" => features::pools::commands::pools_create(state; name: String, project_id: Option<String>);
    "pools_rename" => features::pools::commands::pools_rename(state; pool_id: String, name: String);
    "pools_delete" => features::pools::commands::pools_delete(state; pool_id: String);
    "pools_move" => features::pools::commands::pools_move(state; session_id: String, pool_id: String);
    "pools_set_role" => features::pools::commands::pools_set_role(state; session_id: String, role: String, pool_id: Option<String>);
    "pools_set_access" => features::pools::commands::pools_set_access(state; pool_id: String, level: String, actions: Vec<String>);
    "pools_set_delivery" => features::pools::commands::pools_set_delivery(state; pool_id: String, hop_limit: u32, stopped: bool);
    "pools_revoke_rule" => features::pools::commands::pools_revoke_rule(state; rule_id: i64);
    "pools_join" => features::pools::commands::pools_join(state; pool_id: String, member: String, role: String, level: Option<String>, actions: Option<Vec<String>>);
    "pools_leave" => features::pools::commands::pools_leave(state; pool_id: String, member: String);
    "pools_set_scope" => features::pools::commands::pools_set_scope(state; pool_id: String, every: bool, projects: Vec<Option<String>>);
    "pools_set_sealed" => features::pools::commands::pools_set_sealed(state; pool_id: String, sealed: bool);
    "pools_set_skip_held" => features::pools::commands::pools_set_skip_held(state; pool_id: String, skip: bool);
    "pools_set_talk" => features::pools::commands::pools_set_talk(state; pool_id: String, from: String, to: String, rule: Option<String>);
    "pools_set_lead_next" => features::pools::commands::pools_set_lead_next(state; pool_id: String, app: Option<String>);
    "pools_canvas_place" => features::pools::commands::pools_canvas_place(state; pool_id: String, nodes: Vec<crate::features::pools::NodePositionInfo>);
    "pools_canvas_tidy" => features::pools::commands::pools_canvas_tidy(state; pool_id: String);
    // Walk A7: New session's Start checks the folder's sign-in just
    // before it launches. A read the read-only bridge leaves out (no
    // launches there), served where launches are.
    "identity_check" => identity::identity_check(state; recipe_id: String);
    "isolation_offer" => worktree::isolation_offer(state; cwd: String);
    // Walk A8: an Account's own name and its plan, renewal and fee; they
    // write only the lab's own data folder.
    "subscriptions_rename" => features::subscriptions::commands::subscriptions_rename(state; id: String, name: Option<String>);
    "subscriptions_set_term" => features::subscriptions::commands::subscriptions_set_term(state; id: String, term: String, value: Option<String>);
    "launch_session" => features::launch::commands::launch_session(app, state; profile_id: String, cwd: Option<String>, runtime: Option<String>);
    "stop_session" => features::sessions::commands::stop_session(app, state; session_id: String);
    "session_resume" => features::switch::commands::session_resume(state; session_id: String);
    "switch_execute" => features::switch::commands::switch_execute(state; session_id: String, target_profile_id: String, freeze_choice: String, redaction_choice: Option<String>, redaction_unredact: Option<Vec<u32>>, trigger: Option<String>, approved: Option<Vec<String>>, destination: Option<String>, target_place_id: Option<String>, cut: Option<crate::features::switch_cut::SwitchCutArgs>);
    "notifications_send_test" => features::notifications::commands::notifications_send_test(state);
    // Opening a thread marks it read: the window's own click (the P9 walk
    // couldn't open a moved 0.3 thread on the read-only bridge).
    "messages_thread" => features::messages::commands::messages_thread(state; thread_id: String, page: Option<crate::paging::PageRequest>);
    // The pool page's own question, "Let agents … work together?": a
    // lab setting in its store (the live steps: without it no agent gets
    // its tools).
    "agent_bridge_answer" => features::agent_bridge::commands::agent_bridge_answer(state; on: bool);
    "messages_answer" => features::messages::commands::messages_answer(state; ask_id: String, answer: String);
    // The person's own message into the pool (the live steps start an
    // agent's turn with it, delivered at their click).
    "messages_send" => features::messages::commands::messages_send(state; input: crate::features::messages::dto::ComposeInput);
    "messages_deliver" => features::messages::commands::messages_deliver(state; message_id: String, recipient: String);
    // D-84 (walk A6): Find them reads the names of the profile folders
    // under the lab's HOME and keeps the choice in the lab's data; an
    // offer is answered only for a folder inside the lab (guard).
    "places_profiles_set" => features::places::commands::places_profiles_set(state; on: bool);
    "places_offer_answer" => features::places::commands::places_offer_answer(state; id: String, add: bool);
    // E23's in-app checks (docs/qa/runtime-lab.md 1–4; the maintainer's
    // approval, 2026-11-07): a turn sent to a driven lab session, an ask
    // answered, the hand-over to a terminal and back, the folder-trust
    // sheet's choice and the Beta switch: each the window's own command,
    // held to the lab's sessions and folders (Codex through condition 7).
    "runtime_send" => features::runtime::commands::runtime_send(state; session_id: String, text: String);
    "runtime_answer" => features::runtime::commands::runtime_answer(state; session_id: String, ask_id: String, answer: crate::features::runtime::dto::AnswerInput);
    "runtime_handover" => features::runtime::commands::runtime_handover(app, state; session_id: String, toward: String);
    "runtime_trust_choose" => features::runtime::trust::runtime_trust_choose(state; profile_id: String, cwd: Option<String>, trusted: bool);
    "runtime_beta" => features::runtime::commands::runtime_beta(state; on: bool);
    // A turn cut off when AI Juggler stopped (AJ-E2310): Resume or End it.
    "runtime_resume" => features::runtime::pickup::runtime_resume(state; session_id: String);
    "runtime_end" => features::runtime::pickup::runtime_end(state; session_id: String);
    // AJ-E1907: a task's session, its brief never on the command line.
    "tasks_start" => features::tasks::commands::tasks_start(app, state; task_id: String, profile_id: String, need_id: Option<String>);
    // AJ-E3013: AI Juggler's connector added to and taken out of a lab's
    // desktop App (the guard: its config and instance folders the lab's).
    "connector_add" => features::connector::commands::connector_add(state; app_id: String);
    "connector_remove" => features::connector::commands::connector_remove(state; app_id: String);
    "connector_remove_anyway" => features::connector::commands::connector_remove_anyway(state; app_id: String);
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    fn me() -> u32 {
        juggler_platform::user::current().unwrap().uid()
    }

    /// A fresh store for the guard (no lab is checked in a unit test, so
    /// every folder counts as outside it).
    fn guard_state() -> (tempfile::TempDir, AppState) {
        let dir = tempfile::tempdir().unwrap();
        let state = AppState::init(dir.path().join("data")).unwrap();
        (dir, state)
    }

    /// Launch settings `p-any` on an Account whose folder isn't the lab's.
    fn seed_outside_launch_settings(state: &AppState) {
        let storage = state.storage.lock().unwrap();
        storage
            .accounts()
            .insert(&crate::test_support::account(
                "acc-outside",
                "codex",
                "Outside",
                std::env::temp_dir().join("aij-not-a-lab-account"),
            ))
            .unwrap();
        storage
            .profiles()
            .insert(&crate::test_support::launch_settings(
                "p-any",
                "fixture",
                "acc-outside",
            ))
            .unwrap();
    }

    /// AJ-E1907 (the maintainer's approval, 2026-11-07): a task's start
    /// is held to lab launch settings and a task whose folder is the lab's.
    #[test]
    fn a_task_start_off_the_lab_is_refused() {
        let (_dir, state) = guard_state();
        let mut args = serde_json::json!({ "taskId": "aj-1", "profileId": "p-unknown" });
        assert_eq!(
            guard(&state, "tasks_start", &mut args),
            Err("no such launch settings".to_owned())
        );
        seed_outside_launch_settings(&state);
        let mut args = serde_json::json!({ "taskId": "aj-1", "profileId": "p-any" });
        assert_eq!(
            guard(&state, "tasks_start", &mut args),
            Err("Outside's folder is outside the lab".to_owned())
        );
        let mut args = serde_json::json!({ "taskId": "aj-1" });
        assert!(
            guard(&state, "tasks_start", &mut args).is_err(),
            "no launch settings named"
        );
    }

    #[test]
    fn a_runtime_write_on_a_session_not_the_labs_is_refused() {
        let (_dir, state) = guard_state();
        for ipc in [
            "runtime_send",
            "runtime_answer",
            "runtime_handover",
            "runtime_resume",
            "runtime_end",
        ] {
            // No such session: refused, never passed through.
            let mut args = serde_json::json!({ "sessionId": "nobody", "text": "hi", "askId": "a", "toward": "terminal" });
            assert_eq!(
                guard(&state, ipc, &mut args),
                Err("no such session".to_owned()),
                "{ipc}"
            );
            // No session named at all: refused.
            let mut args = serde_json::json!({ "text": "hi" });
            assert!(
                guard(&state, ipc, &mut args).is_err(),
                "{ipc} without a session"
            );
        }
    }

    #[test]
    fn a_runtime_write_on_a_session_outside_the_lab_is_refused() {
        use juggler_core::model::{
            InstanceKind, InstanceRecord, MachineId, ProfileId, SessionId, SessionStatus,
            Timestamp, UsageSnapshot,
        };
        let (_dir, state) = guard_state();
        // A session the store holds (its Account and launch settings first),
        // working in a folder outside the lab.
        seed_outside_launch_settings(&state);
        let record = InstanceRecord {
            id: SessionId::new("s-outside"),
            conversation: None,
            profile: ProfileId::new("p-any"),
            machine: MachineId::new("this-mac"),
            kind: InstanceKind::Terminal,
            project: None,
            cwd: std::env::temp_dir().join("not-a-lab"),
            status: SessionStatus::Running,
            started_at: Timestamp::from_millis(1_700_000_000_000),
            last_activity: None,
            usage: UsageSnapshot::default(),
            attention: None,
            running: None,
            window: None,
            transcript_ref: None,
        };
        state
            .storage
            .lock()
            .unwrap()
            .sessions()
            .insert(&record)
            .unwrap();
        for ipc in [
            "runtime_send",
            "runtime_answer",
            "runtime_handover",
            "runtime_resume",
            "runtime_end",
        ] {
            let mut args = serde_json::json!({ "sessionId": "s-outside" });
            assert_eq!(
                guard(&state, ipc, &mut args),
                Err("its folder is outside the lab".to_owned()),
                "{ipc}"
            );
        }
    }

    #[test]
    fn a_trust_choice_outside_the_lab_or_for_unknown_launch_settings_is_refused() {
        let (_dir, state) = guard_state();
        let mut args = serde_json::json!({ "profileId": "p-any", "cwd": "/Users/someone/real-project", "trusted": true });
        assert_eq!(
            guard(&state, "runtime_trust_choose", &mut args),
            Err("the folder is outside the lab".to_owned())
        );
        let mut args = serde_json::json!({ "profileId": "p-any", "cwd": serde_json::Value::Null, "trusted": false });
        assert_eq!(
            guard(&state, "runtime_trust_choose", &mut args),
            Err("no such launch settings".to_owned())
        );
        let mut args = serde_json::json!({ "trusted": true });
        assert!(
            guard(&state, "runtime_trust_choose", &mut args).is_err(),
            "no launch settings named"
        );
    }

    #[test]
    fn the_runtime_writes_are_on_the_list_and_nothing_more() {
        for ipc in [
            "runtime_send",
            "runtime_answer",
            "runtime_handover",
            "runtime_trust_choose",
            "runtime_beta",
            "runtime_resume",
            "runtime_end",
            "tasks_start",
        ] {
            assert!(find(ipc).is_some(), "{ipc} is a lab route");
        }
        // Their reads stay the read-only bridge's; the rest stay refused.
        for ipc in ["runtime_choose", "runtime_interrupt"] {
            assert!(find(ipc).is_none(), "{ipc} is not a lab route");
        }
    }

    /// AJ-E3013 (the done-gate walk): Add and Remove of the connector on a
    /// lab's desktop App go through; an App whose config folder is outside
    /// the lab, reached through a link inside it, or whose instance folder
    /// is outside, is refused with the reason. (A unit test checks one lab
    /// here: the process's lab is this test's folder.)
    #[test]
    fn the_connector_is_added_and_removed_only_on_a_labs_desktop_app() {
        let dir = tempfile::tempdir().unwrap();
        let state = Arc::new(AppState::init(dir.path().join("data")).unwrap());
        state
            .agent_bridge
            .set_program(Some(PathBuf::from("/bin/echo")));
        let lab = LAB_HOME
            .get_or_init(|| {
                let dir = std::env::temp_dir().join(format!("aij-lab-conn-{}", std::process::id()));
                std::fs::create_dir_all(&dir).unwrap();
                std::fs::canonicalize(&dir).unwrap()
            })
            .clone();
        let away = tempfile::tempdir().unwrap();
        let app_on = |id: &str, config: &Path, instance: &Path| -> String {
            std::fs::create_dir_all(config).unwrap();
            let storage = state.storage.lock().unwrap();
            crate::test_support::desktop_app(&storage, id, id, config.to_path_buf(), instance)
        };
        let check = |ipc: &str, app: &str| {
            let mut args = serde_json::json!({ "appId": app });
            guard(&state, ipc, &mut args)
        };
        // Inside the lab: the guard lets both through, and they work.
        let ours = app_on("acc-lab", &lab.join("claude-config"), &lab.join("instance"));
        assert_eq!(check("connector_add", &ours), Ok(()));
        crate::features::connector::add_impl(&state, &ours)
            .map(|_| ())
            .unwrap_or_else(|error| unreachable!("{error:?}"));
        assert!(
            lab.join("claude-config/skills/ai-juggler").is_dir(),
            "written in the lab"
        );
        assert_eq!(check("connector_remove", &ours), Ok(()));
        crate::features::connector::remove_impl(&state, &ours)
            .map(|_| ())
            .unwrap_or_else(|error| unreachable!("{error:?}"));
        assert!(
            !lab.join("claude-config/skills/ai-juggler").exists(),
            "taken out"
        );
        // A config folder outside the lab.
        let outside = app_on(
            "acc-away",
            &away.path().join("claude"),
            &lab.join("instance-2"),
        );
        let refused = check("connector_add", &outside).unwrap_err();
        assert!(refused.contains("outside the lab"), "{refused}");
        assert!(check("connector_remove", &outside).is_err());
        // A link inside the lab that leads out of it.
        std::fs::create_dir_all(away.path().join("real")).unwrap();
        std::os::unix::fs::symlink(away.path().join("real"), lab.join("linked")).unwrap();
        let linked = app_on("acc-linked", &lab.join("linked"), &lab.join("instance-3"));
        let refused = check("connector_add", &linked).unwrap_err();
        assert!(refused.contains("outside the lab"), "{refused}");
        // Its instance folder outside the lab.
        let instance_away = app_on("acc-inst", &lab.join("config-4"), &away.path().join("inst"));
        assert_eq!(
            check("connector_add", &instance_away),
            Err("its instance folder is outside the lab".to_owned())
        );
        assert_eq!(
            check("connector_add", "app:nope:"),
            Err("no such App".to_owned())
        );
        assert!(find("connector_add").is_some() && find("connector_remove").is_some());
        let _ = std::fs::remove_dir_all(&lab);
    }

    #[test]
    fn an_offer_is_known_by_its_folder() {
        assert_eq!(
            offer_folder(
                "app:claude-app:/tmp/aij-lab-a6/Library/Application Support/ClaudeProfiles/Work Pro"
            ),
            Some("/tmp/aij-lab-a6/Library/Application Support/ClaudeProfiles/Work Pro")
        );
        assert_eq!(offer_folder("app:claude-app:"), None);
        assert_eq!(offer_folder("cli:folder"), None);
    }

    /// A fresh lab folder under /tmp, with a data folder inside, removed after.
    struct Lab(PathBuf);
    impl Lab {
        fn new(tag: &str) -> Self {
            let path = PathBuf::from(format!("/tmp/aij-lab-test-{tag}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir_all(path.join("data")).unwrap();
            use std::os::unix::fs::PermissionsExt as _;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700)).unwrap();
            Self(path)
        }
    }
    impl Drop for Lab {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// Condition 7 names only the tools a ruling allowed: the adapters that
    /// say their folder holds their sign-in are exactly these (a new one
    /// is a reviewed change, not a silent opt-in).
    #[test]
    fn only_the_ruled_tools_can_be_adopted() {
        let registry = crate::state::default_registry();
        let mut adoptable: Vec<String> = registry
            .ids()
            .into_iter()
            .filter(|id| {
                registry
                    .get(id)
                    .is_some_and(|adapter| adapter.default_folder_holds_sign_in())
            })
            .map(|id| id.to_string())
            .collect();
        adoptable.sort();
        assert_eq!(adoptable, ["codex"]);
    }

    /// Condition 7: a lab, and a stand-in for the real home with the
    /// tool's folder in it (both under /tmp, removed after).
    fn adopt_case(tag: &str) -> (Lab, Lab) {
        let lab = Lab::new(&format!("adopt-{tag}"));
        let real = Lab::new(&format!("realhome-{tag}"));
        std::fs::create_dir_all(real.0.join(".tool")).unwrap();
        (lab, real)
    }

    #[test]
    fn the_adopted_folder_is_the_tools_own_in_the_real_home_and_nothing_else() {
        let (lab, real) = adopt_case("ok");
        let resolved = lab.0.canonicalize().unwrap();
        let found = adopted_folder(&lab.0.join(".tool"), &resolved, &lab.0, &real.0, me()).unwrap();
        assert_eq!(found, real.0.join(".tool").canonicalize().unwrap());
        // Not there in the real home: refused, nothing made.
        let missing = adopted_folder(&lab.0.join(".other"), &resolved, &lab.0, &real.0, me());
        assert!(missing.unwrap_err().contains("the real .other"));
        assert!(!real.0.join(".other").exists());
    }

    #[test]
    fn an_adopted_folder_that_leaves_the_real_home_or_is_it_is_refused() {
        let (lab, real) = adopt_case("out");
        let resolved = lab.0.canonicalize().unwrap();
        // A link in the real home that points elsewhere.
        std::os::unix::fs::symlink("/tmp", real.0.join(".linked")).unwrap();
        let away = adopted_folder(&lab.0.join(".linked"), &resolved, &lab.0, &real.0, me());
        assert!(away.unwrap_err().contains("isn't inside the real home"));
        // The lab's HOME itself (no folder name): the real home, refused.
        let home = adopted_folder(&lab.0, &resolved, &lab.0, &real.0, me());
        assert!(home.unwrap_err().contains("isn't inside the real home"));
        // A default folder that isn't under the lab, or climbs out of it.
        let elsewhere = adopted_folder(Path::new("/etc"), &resolved, &lab.0, &real.0, me());
        assert!(
            elsewhere
                .unwrap_err()
                .contains("isn't under the lab's HOME")
        );
        let climbs = adopted_folder(&lab.0.join("../x"), &resolved, &lab.0, &real.0, me());
        assert!(climbs.unwrap_err().contains("isn't a plain folder name"));
    }

    #[test]
    fn an_adopted_folder_of_another_owner_is_refused() {
        let (lab, real) = adopt_case("owner");
        let resolved = lab.0.canonicalize().unwrap();
        let error = adopted_folder(&lab.0.join(".tool"), &resolved, &lab.0, &real.0, me() + 1);
        assert!(error.unwrap_err().contains("isn't a folder of this user's"));
    }

    #[test]
    fn a_fresh_lab_folder_under_tmp_is_a_lab() {
        let lab = Lab::new("ok");
        let real = juggler_platform::user::record_home().unwrap();
        let resolved = checked_home(&lab.0, Some(&real), &lab.0.join("data"), me()).unwrap();
        assert!(resolved.ends_with(lab.0.file_name().unwrap()));
    }

    #[test]
    fn the_real_home_is_refused() {
        let real = juggler_platform::user::record_home().unwrap();
        let error = checked_home(&real, Some(&real), &real, me()).unwrap_err();
        assert!(error.contains("isn't a lab folder"), "{error}");
    }

    #[test]
    fn a_symlinked_tmp_folder_is_refused_even_to_a_lab() {
        let lab = Lab::new("target");
        let link = PathBuf::from(format!("/tmp/aij-lab-test-link-{}", std::process::id()));
        let _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink(&lab.0, &link).unwrap();
        let real = juggler_platform::user::record_home().unwrap();
        let error = checked_home(&link, Some(&real), &lab.0.join("data"), me());
        let _ = std::fs::remove_file(&link);
        assert!(error.unwrap_err().contains("is a symlink"));
        // Nor through a spelling that resolves the link itself.
        let real = juggler_platform::user::record_home().unwrap();
        let dotted = PathBuf::from(format!("{}/.", lab.0.display()));
        assert!(
            checked_home(&dotted, Some(&real), &lab.0.join("data"), me())
                .unwrap_err()
                .contains("isn't spelled as it resolves")
        );
    }

    #[test]
    fn a_lab_others_can_write_in_is_refused() {
        use std::os::unix::fs::PermissionsExt as _;
        let lab = Lab::new("open");
        std::fs::set_permissions(&lab.0, std::fs::Permissions::from_mode(0o777)).unwrap();
        let real = juggler_platform::user::record_home().unwrap();
        let error = checked_home(&lab.0, Some(&real), &lab.0.join("data"), me()).unwrap_err();
        assert!(error.contains("only this user can open"), "{error}");
    }

    #[test]
    fn a_path_with_dot_dot_or_relative_never_resolves() {
        assert_eq!(resolved(Path::new("/tmp/aij-lab-x/../etc")), None);
        assert_eq!(resolved(Path::new("relative/folder")), None);
        assert_eq!(
            resolved(Path::new("/tmp/aij-lab-no-such-folder/a/b"))
                .map(|p| p.ends_with("aij-lab-no-such-folder/a/b")),
            Some(true)
        );
    }

    #[test]
    fn a_lab_pointing_into_the_real_home_or_a_data_folder_outside_it_is_refused() {
        let lab = Lab::new("data");
        let real = juggler_platform::user::record_home().unwrap();
        // The real home named as the lab's own: it overlaps.
        assert!(
            checked_home(&lab.0, Some(&lab.0), &lab.0.join("data"), me())
                .unwrap_err()
                .contains("overlaps the real home")
        );
        // A data folder outside the lab (the real one, say).
        assert!(
            checked_home(&lab.0, Some(&real), &real, me())
                .unwrap_err()
                .contains("isn't inside the lab")
        );
        // Another user's folder.
        assert!(
            checked_home(&lab.0, Some(&real), &lab.0.join("data"), me() + 1)
                .unwrap_err()
                .contains("only this user can open")
        );
        // No real home to compare with: refused, never assumed.
        assert!(checked_home(&lab.0, None, &lab.0.join("data"), me()).is_err());
    }

    #[test]
    fn every_lab_route_calls_a_command_the_registry_classes_write() {
        for route in LAB_ROUTES {
            let class = crate::COMMANDS
                .iter()
                .find(|(path, _)| *path == route.path)
                .map(|(_, access)| *access);
            // A write, or a read the read-only bridge leaves out because
            // only a lab does what it goes with (its reason says so).
            let lab_read = class == Some(crate::CommandAccess::Read)
                && super::super::routes::NOT_SERVED.iter().any(|(path, why)| {
                    *path == route.path.replace(' ', "").trim_start_matches("crate::")
                        && why.contains("a lab")
                });
            assert!(
                class == Some(crate::CommandAccess::Write) || lab_read,
                "{}: {class:?}",
                route.ipc
            );
            assert!(
                super::super::routes::find(route.ipc).is_none(),
                "{} is also a read route",
                route.ipc
            );
        }
    }
}

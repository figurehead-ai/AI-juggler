//! AJ-E3013 (D-116, ADR-0020's D-116 addendum): whether a keyless caller
//! is one of a Claude app profile's Code-tab sessions.
//!
//! The caller's chain comes from the kernel (the app lists it). For the
//! caller's parent, then its grandparent (a hook runs under `sh`):
//!
//! 1. Claude Code's registry entry `<config>/sessions/<pid>.json` (a
//!    regular file of the folder's owner, never a link, at most 16 KiB,
//!    its `pid` equal to its name). Only `pid`, `sessionId`,
//!    `hostSessionId`, `entrypoint` and `procStart` are read; the
//!    `<pid>.<hash>.key` files beside it are never opened.
//! 2. It must say `entrypoint: "claude-desktop"`, and its `procStart` must
//!    be that process's real start time (a second at most apart): a stale
//!    file of a reused pid fails, and names its conversation as stale.
//! 3. Its `hostSessionId` (`local_<id>`) must name the app's own record
//!    `<instance>/claude-code-sessions/<account>/<org>/<id>.json` (a
//!    regular file, never a link), whose `cliSessionId` is the registry's
//!    `sessionId`.
//!
//! Anything short of that is refused with the reason. Nothing here
//! trusts the caller's environment or words.

use std::path::{Path, PathBuf};

use juggler_adapter::live::ctime_utc_secs;
use juggler_adapter::peer::{
    AppPeer, AppPlace, AttestedSession, HostCheck, MAX_HOPS, PeerVerdict, ProcStep,
    same_start_strict,
};
use juggler_adapter::safe_fs::{Expect, read_in};

/// The largest registry entry read (they're under 1 KiB).
pub(crate) const ENTRY_MAX: u64 = 16 * 1024;
/// The largest app record read (they're tens of KiB).
const RECORD_MAX: u64 = 2 * 1024 * 1024;
/// The entrypoint the Claude app's Code tab records.
pub const DESKTOP_ENTRYPOINT: &str = "claude-desktop";
/// The longest id taken from a record.
const ID_MAX: usize = 128;
/// M1: Anthropic's Apple developer team, which signs the Claude app and
/// the Claude Code it ships (`codesign -dv`, 2026-11-15: the CLI
/// `Identifier=com.anthropic.claude-code`, the app
/// `Identifier=com.anthropic.claudefordesktop`, its helpers, all
/// `TeamIdentifier=Q6L2SF6YDW`).
pub const ANTHROPIC_TEAM: &str = "Q6L2SF6YDW";
/// M1: the Claude app's bundle identifier, read once from the installed
/// app's `Info.plist` (`CFBundleIdentifier`, 2026-11-15) and pinned.
pub const HOST_BUNDLE_ID: &str = "com.anthropic.claudefordesktop";
/// M1: what the running Claude Code must be.
pub const TOOL_REQUIREMENT: &str = "identifier \"com.anthropic.claude-code\" and anchor apple generic and certificate leaf[subject.OU] = \"Q6L2SF6YDW\"";
/// M1: what the Claude app's own running main process must be.
pub const HOST_REQUIREMENT: &str = "identifier \"com.anthropic.claudefordesktop\" and anchor apple generic and certificate leaf[subject.OU] = \"Q6L2SF6YDW\"";
/// M1 (round 3, Low 2): what the one helper between the Claude app and its
/// Claude Code must be: its `disclaimer` launcher (`codesign -dv`,
/// 2026-11-15: `Identifier=disclaimer`, Anthropic's team), pinned by its
/// identifier, so no other Anthropic-signed program (Claude Code itself,
/// `app-cu-helper`) stands between them.
pub const HELPER_REQUIREMENT: &str = "identifier \"disclaimer\" and anchor apple generic and certificate leaf[subject.OU] = \"Q6L2SF6YDW\"";
/// M1: where a Claude app profile keeps its Claude Code, under its own
/// folder: `claude-code/<version>/<build>/…/Contents/MacOS/claude`.
const SHIPPED: &str = "claude-code";

/// A registry entry: the fields attestation reads, nothing else kept.
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Entry {
    pub(crate) pid: Option<u64>,
    pub(crate) session_id: Option<String>,
    host_session_id: Option<String>,
    pub(crate) entrypoint: Option<String>,
    pub(crate) proc_start: Option<String>,
    /// The session's working folder (a CLI App's session has no app
    /// record to name it).
    pub(crate) cwd: Option<String>,
}

/// `cwd` when it's a plain absolute folder: never `..`, never relative.
pub(crate) fn plain_folder(cwd: Option<String>) -> Option<PathBuf> {
    cwd.map(PathBuf::from).filter(|cwd| {
        cwd.is_absolute()
            && !cwd
                .components()
                .any(|part| matches!(part, std::path::Component::ParentDir))
    })
}

/// Whether the registry entry for `pid` in `config_dir` still names
/// `conversation` for that process, started at `start` (H3).
pub(crate) fn entry_still_names(
    config_dir: &Path,
    pid: u32,
    conversation: &str,
    start: i64,
) -> bool {
    let rel = PathBuf::from("sessions").join(format!("{pid}.json"));
    let Ok(Some(bytes)) = record(config_dir, &rel, ENTRY_MAX) else {
        return false;
    };
    serde_json::from_slice::<Entry>(&bytes).is_ok_and(|entry| {
        entry.pid == Some(u64::from(pid))
            && entry.session_id.as_deref() == Some(conversation)
            && same_start_strict(entry.proc_start.as_deref().and_then(ctime_utc_secs), start)
    })
}

/// The app's record: its conversation id and whether the app archived
/// it, nothing else kept.
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Record {
    cli_session_id: Option<String>,
    is_archived: Option<bool>,
    /// The session's working folder (the aij-test proof, run 2: its
    /// project, from the first call on).
    cwd: Option<String>,
    /// Its title.
    title: Option<String>,
}

/// The longest title taken from a record.
const TITLE_MAX: usize = 200;

/// What the app's record says of the session: its conversation, and
/// (when it names them) its working folder and title.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Told {
    conversation: String,
    cwd: Option<PathBuf>,
    title: Option<String>,
}

impl Told {
    fn of(record: Record) -> Option<Self> {
        Some(Self {
            conversation: record.cli_session_id?,
            cwd: plain_folder(record.cwd),
            title: record
                .title
                .map(|title| {
                    title
                        .chars()
                        .map(|c| if c.is_control() { ' ' } else { c })
                        .take(TITLE_MAX)
                        .collect::<String>()
                        .trim()
                        .to_owned()
                })
                .filter(|title| !title.is_empty()),
        })
    }
}

/// The Claude app's half of the attestation.
pub struct ClaudeAppPeer;

impl AppPeer for ClaudeAppPeer {
    fn attest(&self, place: &AppPlace<'_>, chain: &[ProcStep]) -> PeerVerdict {
        attest(place, chain)
    }

    fn can_wake(&self) -> bool {
        // D-119: a Code-tab session has its own inbox socket.
        true
    }

    fn still_current(&self, place: &AppPlace<'_>, session: &AttestedSession) -> bool {
        still_current(place, session)
    }

    fn tool_binary(&self, place: &AppPlace<'_>, exe: &Path) -> bool {
        tool_binary(place, exe)
    }

    fn tool_requirement(&self) -> Option<&'static str> {
        Some(TOOL_REQUIREMENT)
    }

    fn host(&self) -> Option<HostCheck> {
        Some(HostCheck {
            host: HOST_REQUIREMENT,
            helper: HELPER_REQUIREMENT,
        })
    }
}

/// An id as the registry and the app write them: letters, digits, `-`
/// and `_`, not empty, not long. Nothing else is ever joined to a path.
pub(crate) fn plain_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= ID_MAX
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// A record attestation may read (L5: the shared walk): `rel` under
/// `root`, never through a link, a regular file of `root`'s owner no one
/// else can write, at most `max` bytes, all checked on the opened file.
/// `Ok(None)`: not there.
pub(crate) fn record(root: &Path, rel: &Path, max: u64) -> Result<Option<Vec<u8>>, ()> {
    read_in(root, rel, Expect::owned(max)).map_err(|_| ())
}

/// What the shared registry walk found: the first Claude Code entry above
/// the caller in a folder, checked for its pid, a plain session id and its
/// process's real start; `conversation` is the session it names.
pub(crate) struct Found {
    pub(crate) entry: Entry,
    pub(crate) conversation: String,
    pub(crate) step: ProcStep,
}

/// The registry walk both App kinds share: for the caller's parent, then
/// its grandparent (a hook runs under `sh`), Claude Code's entry
/// `<config_dir>/sessions/<pid>.json` through the no-link walk, checked
/// ([`Found`]). `whose` names the folder in the refusal ("this profile's");
/// `none` is the refusal when no step has an entry.
///
/// # Errors
///
/// The verdict that ends the walk: no caller, a record that isn't a plain
/// file, can't be read or names another process, or no session id; a stale
/// entry names its conversation (`Unattested { stale }`).
pub(crate) fn registry_entry(
    config_dir: &Path,
    chain: &[ProcStep],
    whose: &str,
    none: &str,
) -> Result<Found, PeerVerdict> {
    if chain.is_empty() {
        return Err(PeerVerdict::no("the caller's process isn't known"));
    }
    for step in chain.iter().skip(1).take(MAX_HOPS) {
        let rel = PathBuf::from("sessions").join(format!("{}.json", step.pid));
        match record(config_dir, &rel, ENTRY_MAX) {
            Ok(None) => {} // not a Claude Code process of this folder
            Ok(Some(bytes)) => return checked(&bytes, *step),
            Err(()) => {
                return Err(PeerVerdict::no(format!(
                    "Claude Code's session record isn't a plain file of {whose}"
                )));
            }
        }
    }
    Err(PeerVerdict::no(none))
}

/// The entry `bytes` for the process `step`, checked ([`Found`]).
fn checked(bytes: &[u8], step: ProcStep) -> Result<Found, PeerVerdict> {
    let Ok(entry) = serde_json::from_slice::<Entry>(bytes) else {
        return Err(PeerVerdict::no(
            "Claude Code's session record couldn't be read",
        ));
    };
    if entry.pid != Some(u64::from(step.pid)) {
        return Err(PeerVerdict::no(
            "Claude Code's session record names another process",
        ));
    }
    let Some(conversation) = entry.session_id.clone().filter(|id| plain_id(id)) else {
        return Err(PeerVerdict::no(
            "Claude Code's session record has no session id",
        ));
    };
    let started = entry.proc_start.as_deref().and_then(ctime_utc_secs);
    if !same_start_strict(started, step.start_secs) {
        // A pid reused since, or a record of another shape: never trusted.
        return Err(PeerVerdict::Unattested {
            reason: "Claude Code's session record doesn't match its process (it ended, or the pid was reused)".to_owned(),
            stale: Some(conversation),
        });
    }
    Ok(Found {
        entry,
        conversation,
        step,
    })
}

/// The verdict for `chain` (the caller first) in the App at `place`.
#[must_use]
pub fn attest(place: &AppPlace<'_>, chain: &[ProcStep]) -> PeerVerdict {
    if chain.is_empty() {
        return PeerVerdict::no("the caller's process isn't known");
    }
    let Some(instance_dir) = place.instance_dir else {
        return PeerVerdict::no("this Claude app profile's own folder isn't known");
    };
    match registry_entry(
        place.config_dir,
        chain,
        "this profile's",
        "the caller wasn't started by a Code-tab session of this Claude app profile",
    ) {
        Ok(found) => from_entry(instance_dir, found),
        Err(verdict) => verdict,
    }
}

/// The verdict from a checked registry entry.
fn from_entry(instance_dir: &Path, found: Found) -> PeerVerdict {
    let Found {
        entry,
        conversation,
        step,
    } = found;
    if entry.entrypoint.as_deref() != Some(DESKTOP_ENTRYPOINT) {
        return PeerVerdict::no("the session isn't one of the Claude app's Code tab");
    }
    let Some(host) = entry
        .host_session_id
        .filter(|id| id.starts_with("local_") && plain_id(id))
    else {
        return PeerVerdict::no("Claude Code's session record names no app session");
    };
    match app_record(instance_dir, &host) {
        AppRecord::Archived => {
            // M1: an archived conversation isn't a live member.
            PeerVerdict::no("the Claude app archived this session")
        }
        AppRecord::Of(told) if told.conversation == conversation => {
            PeerVerdict::Attested(AttestedSession {
                conversation,
                host_session: Some(host),
                tool_pid: step.pid,
                tool_start: step.start_secs,
                cwd: told.cwd,
                title: told.title,
            })
        }
        AppRecord::Of(_) | AppRecord::Unreadable => PeerVerdict::no(
            "the Claude app's record of the session names another conversation, or can't be read",
        ),
        AppRecord::Missing => {
            PeerVerdict::no("this Claude app profile has no record of the session")
        }
    }
}

/// M1: whether `exe` is the Claude Code this profile ships: under the
/// profile's own folder, in `claude-code/<version>/…`, the bundle's
/// `Contents/MacOS/claude` (the folder's real path: no link on the way).
#[must_use]
pub fn tool_binary(place: &AppPlace<'_>, exe: &Path) -> bool {
    let Some(Ok(root)) = place
        .instance_dir
        .map(|dir| std::fs::canonicalize(dir.join(SHIPPED)))
    else {
        return false;
    };
    exe.strip_prefix(&root)
        .is_ok_and(|rest| rest.components().count() >= 5)
        && exe.ends_with("Contents/MacOS/claude")
}

/// H3: whether the registry still names `session` for its tool process
/// (the entry there, for its pid and conversation, with its start time),
/// and the app's record still names its conversation, not archived (H3,
/// round 2: archiving a conversation drops its kept facts at once).
#[must_use]
pub fn still_current(place: &AppPlace<'_>, session: &AttestedSession) -> bool {
    let (Some(instance_dir), Some(host)) = (place.instance_dir, session.host_session.as_deref())
    else {
        return false;
    };
    entry_still_names(
        place.config_dir,
        session.tool_pid,
        &session.conversation,
        session.tool_start,
    ) && plain_id(host)
        && matches!(
            app_record(instance_dir, host),
            AppRecord::Of(told) if told.conversation == session.conversation
        )
}

/// What the app keeps for one of its sessions.
enum AppRecord {
    /// Its conversation (and folder and title).
    Of(Told),
    /// Archived by the app.
    Archived,
    /// A record that isn't a plain file, or doesn't read.
    Unreadable,
    /// None.
    Missing,
}

/// The app's record of `host`, searched in its two levels of folders
/// only.
fn app_record(instance_dir: &Path, host: &str) -> AppRecord {
    let root = crate::claude_live::app_root(instance_dir);
    for account in crate::claude_live::folders_in(&root) {
        for org in crate::claude_live::folders_in(&account) {
            let Ok(rel) = org
                .join(format!("{host}.json"))
                .strip_prefix(instance_dir)
                .map(Path::to_path_buf)
            else {
                continue;
            };
            return match record(instance_dir, &rel, RECORD_MAX) {
                Ok(None) => continue,
                Err(()) => AppRecord::Unreadable,
                Ok(Some(bytes)) => match serde_json::from_slice::<Record>(&bytes) {
                    Ok(Record {
                        is_archived: Some(true),
                        ..
                    }) => AppRecord::Archived,
                    Ok(record) => Told::of(record).map_or(AppRecord::Unreadable, AppRecord::Of),
                    Err(_) => AppRecord::Unreadable,
                },
            };
        }
    }
    AppRecord::Missing
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) const START_TEXT: &str = "Mon Oct 26 07:33:20 2026";
    pub(crate) const START: i64 = 1_793_000_000; // START_TEXT, checked below

    /// A profile's folders in a temporary root (the CLI peer's tests use
    /// its config folder alone).
    pub(crate) struct Lab {
        _root: tempfile::TempDir,
        pub(crate) config: PathBuf,
        instance: PathBuf,
    }

    pub(crate) fn lab() -> Lab {
        let root = tempfile::tempdir().unwrap();
        let config = root.path().join("config");
        let instance = root.path().join("instance");
        std::fs::create_dir_all(config.join("sessions")).unwrap();
        std::fs::create_dir_all(instance.join("claude-code-sessions/acct/org")).unwrap();
        Lab {
            _root: root,
            config,
            instance,
        }
    }

    pub(crate) fn entry(lab: &Lab, pid: u32, body: &str) {
        std::fs::write(lab.config.join(format!("sessions/{pid}.json")), body).unwrap();
    }

    fn desktop_entry(lab: &Lab, pid: u32, start: &str) {
        entry(
            lab,
            pid,
            &format!(
                r#"{{"pid":{pid},"sessionId":"conv-1","cwd":"/w","status":"idle","procStart":"{start}","hostSessionId":"local_abc-1","entrypoint":"claude-desktop","kind":"interactive","messagingSocketPath":"/tmp/x"}}"#
            ),
        );
    }

    fn record(lab: &Lab, conversation: &str) {
        std::fs::write(
            lab.instance
                .join("claude-code-sessions/acct/org/local_abc-1.json"),
            format!(r#"{{"sessionId":"local_abc-1","cliSessionId":"{conversation}","title":"t"}}"#),
        )
        .unwrap();
    }

    fn place(lab: &Lab) -> AppPlace<'_> {
        AppPlace {
            config_dir: &lab.config,
            instance_dir: Some(&lab.instance),
        }
    }

    pub(crate) fn step(pid: u32, start_secs: i64) -> ProcStep {
        ProcStep { pid, start_secs }
    }

    /// The verdict on the usual chain: the MCP server (5000) under the
    /// session's Claude Code (4242, started at [`START`]).
    fn verdict_of(lab: &Lab) -> PeerVerdict {
        attest(&place(lab), &[step(5000, START + 5), step(4242, START)])
    }

    /// `conv-1`'s Code-tab session, entered, recorded and attested.
    fn attested(lab: &Lab) -> AttestedSession {
        desktop_entry(lab, 4242, START_TEXT);
        record(lab, "conv-1");
        let PeerVerdict::Attested(session) = verdict_of(lab) else {
            unreachable!("attested");
        };
        session
    }

    #[test]
    fn the_start_text_is_the_start() {
        assert_eq!(ctime_utc_secs(START_TEXT), Some(START));
    }

    #[test]
    fn the_mcp_server_of_a_code_tab_session_is_attested() {
        let lab = lab();
        desktop_entry(&lab, 4242, START_TEXT);
        record(&lab, "conv-1");
        let verdict = verdict_of(&lab);
        assert_eq!(
            verdict,
            PeerVerdict::Attested(AttestedSession {
                conversation: "conv-1".into(),
                host_session: Some("local_abc-1".into()),
                tool_pid: 4242,
                tool_start: START,
                cwd: None,
                title: Some("t".into()),
            })
        );
    }

    #[test]
    fn a_hook_under_sh_is_attested_and_three_steps_up_is_not() {
        let lab = lab();
        desktop_entry(&lab, 4242, START_TEXT);
        record(&lab, "conv-1");
        let hook = [
            step(5001, START + 9),
            step(5000, START + 8),
            step(4242, START),
        ];
        assert!(matches!(
            attest(&place(&lab), &hook),
            PeerVerdict::Attested(_)
        ));
        let far = [
            step(5002, START + 9),
            step(5001, START + 9),
            step(5000, START + 8),
            step(4242, START),
        ];
        assert!(matches!(
            attest(&place(&lab), &far),
            PeerVerdict::Unattested { .. }
        ));
    }

    #[test]
    fn a_process_outside_the_session_is_refused() {
        let lab = lab();
        desktop_entry(&lab, 4242, START_TEXT);
        record(&lab, "conv-1");
        // Its parent is the user's shell, not the session.
        let outsider = [step(7000, START + 60), step(6000, START - 600), step(1, 0)];
        assert!(matches!(
            attest(&place(&lab), &outsider),
            PeerVerdict::Unattested { .. }
        ));
        // The session's own pid as the caller itself isn't a descendant.
        assert!(matches!(
            attest(&place(&lab), &[step(4242, START)]),
            PeerVerdict::Unattested { .. }
        ));
    }

    #[test]
    fn a_reused_pid_is_refused_and_named_stale() {
        let lab = lab();
        desktop_entry(&lab, 4242, START_TEXT);
        record(&lab, "conv-1");
        // Pid 4242 now runs something that started an hour later.
        let verdict = attest(
            &place(&lab),
            &[step(5000, START + 3700), step(4242, START + 3600)],
        );
        assert_eq!(
            verdict,
            PeerVerdict::Unattested {
                reason: "Claude Code's session record doesn't match its process (it ended, or the pid was reused)".into(),
                stale: Some("conv-1".into()),
            }
        );
        // No procStart at all is never a match.
        entry(
            &lab,
            4242,
            r#"{"pid":4242,"sessionId":"conv-1","hostSessionId":"local_abc-1","entrypoint":"claude-desktop"}"#,
        );
        assert!(matches!(verdict_of(&lab), PeerVerdict::Unattested { .. }));
    }

    #[test]
    fn the_registry_and_the_app_record_must_agree() {
        let lab = lab();
        desktop_entry(&lab, 4242, START_TEXT);
        assert!(
            matches!(verdict_of(&lab), PeerVerdict::Unattested { .. }),
            "no app record"
        );
        record(&lab, "conv-other");
        assert!(
            matches!(verdict_of(&lab), PeerVerdict::Unattested { .. }),
            "a record of another conversation (after /clear the registry is read again)"
        );
        record(&lab, "conv-1");
        assert!(matches!(verdict_of(&lab), PeerVerdict::Attested(_)));
        // A terminal session of the same profile isn't the app's.
        entry(
            &lab,
            4242,
            &format!(
                r#"{{"pid":4242,"sessionId":"conv-1","procStart":"{START_TEXT}","hostSessionId":"local_abc-1","entrypoint":"cli"}}"#
            ),
        );
        assert!(matches!(verdict_of(&lab), PeerVerdict::Unattested { .. }));
    }

    #[test]
    fn ids_that_could_name_another_path_are_refused() {
        let lab = lab();
        entry(
            &lab,
            4242,
            &format!(
                r#"{{"pid":4242,"sessionId":"conv-1","procStart":"{START_TEXT}","hostSessionId":"local_../../x","entrypoint":"claude-desktop"}}"#
            ),
        );
        assert!(matches!(verdict_of(&lab), PeerVerdict::Unattested { .. }));
        entry(
            &lab,
            4242,
            r#"{"pid":4243,"sessionId":"conv-1","procStart":"x","hostSessionId":"local_abc-1","entrypoint":"claude-desktop"}"#,
        );
        assert!(
            matches!(verdict_of(&lab), PeerVerdict::Unattested { .. }),
            "a record naming another pid"
        );
    }

    #[cfg(unix)]
    #[test]
    fn links_are_never_followed() {
        let lab = lab();
        let elsewhere = lab.config.join("elsewhere.json");
        std::fs::write(
            &elsewhere,
            format!(
                r#"{{"pid":4242,"sessionId":"conv-1","procStart":"{START_TEXT}","hostSessionId":"local_abc-1","entrypoint":"claude-desktop"}}"#
            ),
        )
        .unwrap();
        std::os::unix::fs::symlink(&elsewhere, lab.config.join("sessions/4242.json")).unwrap();
        record(&lab, "conv-1");
        assert!(matches!(verdict_of(&lab), PeerVerdict::Unattested { .. }));
    }

    #[test]
    fn the_key_files_are_never_read() {
        let lab = lab();
        desktop_entry(&lab, 4242, START_TEXT);
        record(&lab, "conv-1");
        // A key file beside the entry that isn't readable at all: had it
        // been opened, the read would fail; the verdict doesn't change.
        let key = lab.config.join("sessions/4242.abcdef.key");
        std::fs::write(&key, "secret").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&key, std::fs::Permissions::from_mode(0o000)).unwrap();
        }
        assert!(matches!(verdict_of(&lab), PeerVerdict::Attested(_)));
        let source = include_str!("claude_peer.rs");
        let code = source.split("#[cfg(test)]").next().unwrap();
        assert!(
            !code.contains(".key\""),
            "the attestation names no key file"
        );
    }

    #[test]
    fn a_kept_session_stays_current_only_while_its_registry_entry_does() {
        let lab = lab();
        let session = attested(&lab);
        assert!(still_current(&place(&lab), &session));
        // procStart changed: the pid now runs something else.
        desktop_entry(&lab, 4242, "Mon Oct 26 08:33:20 2026");
        assert!(!still_current(&place(&lab), &session));
        // The registry entry gone: the session ended.
        std::fs::remove_file(lab.config.join("sessions/4242.json")).unwrap();
        assert!(!still_current(&place(&lab), &session));
    }

    /// H3 (round 2): a kept session stops being current the moment the app
    /// archives its conversation, or its record names another one or goes.
    #[test]
    fn an_archived_conversation_isnt_current_any_more() {
        let lab = lab();
        let session = attested(&lab);
        assert!(still_current(&place(&lab), &session));
        let file = lab
            .instance
            .join("claude-code-sessions/acct/org/local_abc-1.json");
        std::fs::write(
            &file,
            r#"{"sessionId":"local_abc-1","cliSessionId":"conv-1","isArchived":true}"#,
        )
        .unwrap();
        assert!(!still_current(&place(&lab), &session), "archived");
        record(&lab, "conv-2");
        assert!(
            !still_current(&place(&lab), &session),
            "another conversation"
        );
        std::fs::remove_file(&file).unwrap();
        assert!(!still_current(&place(&lab), &session), "no record");
        record(&lab, "conv-1");
        assert!(still_current(&place(&lab), &session));
    }

    #[test]
    fn only_the_profiles_own_shipped_claude_code_is_its_tool() {
        let lab = lab();
        let shipped = lab
            .instance
            .join("claude-code/2.1.325/485fdac4332e/claude.bundle/Contents/MacOS");
        std::fs::create_dir_all(&shipped).unwrap();
        let root = std::fs::canonicalize(&lab.instance).unwrap();
        let exe = root.join("claude-code/2.1.325/485fdac4332e/claude.bundle/Contents/MacOS/claude");
        assert!(tool_binary(&place(&lab), &exe));
        for not_it in [
            PathBuf::from("/usr/local/bin/claude"),
            root.join("claude-code/claude"),
            root.join("claude-code/2.1.325/485fdac4332e/claude.bundle/Contents/MacOS/sh"),
            lab.config
                .join("claude-code/2.1.325/x/y/Contents/MacOS/claude"),
        ] {
            assert!(!tool_binary(&place(&lab), &not_it), "{}", not_it.display());
        }
        assert_eq!(ClaudeAppPeer.tool_requirement(), Some(TOOL_REQUIREMENT));
    }

    #[test]
    fn an_archived_session_isnt_attested() {
        let lab = lab();
        desktop_entry(&lab, 4242, START_TEXT);
        std::fs::write(
            lab.instance
                .join("claude-code-sessions/acct/org/local_abc-1.json"),
            r#"{"sessionId":"local_abc-1","cliSessionId":"conv-1","isArchived":true}"#,
        )
        .unwrap();
        assert!(matches!(verdict_of(&lab), PeerVerdict::Unattested { .. }));
    }

    /// M1: the requirements pin the CLI's identifier, the app's own bundle
    /// identifier (the one its host record names) and Anthropic's team; on
    /// a Mac with the Claude app installed, its Info.plist says the same.
    #[test]
    fn the_requirements_pin_the_identifiers_and_the_team() {
        assert!(TOOL_REQUIREMENT.contains("identifier \"com.anthropic.claude-code\""));
        let host = format!("identifier \"{HOST_BUNDLE_ID}\"");
        assert!(HOST_REQUIREMENT.contains(&host));
        assert!(
            HELPER_REQUIREMENT.starts_with("identifier \"disclaimer\" and "),
            "Low 2: the helper by its identifier, not any of the team's programs"
        );
        for requirement in [TOOL_REQUIREMENT, HOST_REQUIREMENT, HELPER_REQUIREMENT] {
            assert!(requirement.contains("anchor apple generic"));
            assert!(requirement.ends_with(&format!("leaf[subject.OU] = \"{ANTHROPIC_TEAM}\"")));
        }
        assert_eq!(
            crate::claude_live::host_apps()[0].bundle_id.as_deref(),
            Some(HOST_BUNDLE_ID)
        );
        let plist = Path::new("/Applications/Claude.app/Contents/Info.plist");
        if plist.is_file() {
            let read = std::process::Command::new("/usr/libexec/PlistBuddy")
                .args(["-c", "Print :CFBundleIdentifier"])
                .arg(plist)
                .output()
                .unwrap();
            assert_eq!(String::from_utf8_lossy(&read.stdout).trim(), HOST_BUNDLE_ID);
        }
    }

    /// M1 round 2 (the ADR's 4b, "What it rests on"): the installed Claude
    /// app's Electron fuses keep it from running anyone else's code:
    /// `RunAsNode`, `NODE_OPTIONS` and `--inspect` off, asar integrity and
    /// only-from-asar on. Read from its fuse wire (the sentinel, a version,
    /// a count, then one byte a fuse: `0` off, `1` on) on every Mac that
    /// has the app; nothing to read elsewhere. If this fails after a Claude
    /// app update, the host check no longer holds: stop offering the
    /// connector (`not_offered`) until it's rethought.
    #[test]
    fn the_installed_claude_apps_fuses_stay_off() {
        const SENTINEL: &[u8] = b"dL7pKGdnNz796PbbjQWNKmHXBZaB9tsX";
        let framework = Path::new(
            "/Applications/Claude.app/Contents/Frameworks/Electron Framework.framework/Electron Framework",
        );
        let Ok(bytes) = std::fs::read(framework) else {
            return;
        };
        let at = bytes
            .windows(SENTINEL.len())
            .position(|window| window == SENTINEL)
            .expect("the fuse wire");
        let wire = &bytes[at + SENTINEL.len()..];
        assert_eq!(wire[0], 1, "the fuse wire's version");
        let fuses = &wire[2..2 + usize::from(wire[1])];
        let [
            run_as_node,
            _,
            node_options,
            inspect,
            asar_integrity,
            only_asar,
            ..,
        ] = fuses
        else {
            unreachable!("fewer fuses than this check reads: {fuses:?}");
        };
        assert_eq!(
            [*run_as_node, *node_options, *inspect],
            *b"000",
            "RunAsNode, NODE_OPTIONS, --inspect"
        );
        assert_eq!(
            [*asar_integrity, *only_asar],
            *b"11",
            "asar integrity, only from asar"
        );
    }

    /// The aij-test proof, run 2: the app's own record names the session's
    /// working folder and title from its first call, before any index has
    /// read its transcript; a folder that isn't plain and absolute isn't
    /// taken, and a title is one bounded line.
    #[test]
    fn the_apps_record_gives_the_sessions_folder_and_title() {
        let lab = lab();
        desktop_entry(&lab, 4242, START_TEXT);
        let file = lab
            .instance
            .join("claude-code-sessions/acct/org/local_abc-1.json");
        let session = |text: &str| {
            std::fs::write(&file, text).unwrap();
            match verdict_of(&lab) {
                PeerVerdict::Attested(session) => session,
                other => unreachable!("{other:?}"),
            }
        };
        let told = session(
            r#"{"sessionId":"local_abc-1","cliSessionId":"conv-1","cwd":"/Users/you/lab/web","title":"Fix the\nlogin"}"#,
        );
        assert_eq!(told.cwd.as_deref(), Some(Path::new("/Users/you/lab/web")));
        assert_eq!(told.title.as_deref(), Some("Fix the login"));
        for cwd in ["lab/web", "/Users/you/../root"] {
            let told = session(&format!(
                r#"{{"sessionId":"local_abc-1","cliSessionId":"conv-1","cwd":"{cwd}"}}"#
            ));
            assert_eq!(told.cwd, None, "{cwd}");
        }
    }
}

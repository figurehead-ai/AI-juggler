//! AJ-E3015 (D-198, ADR-0020's CLI addendum): whether a keyless caller is
//! one of a Claude Code CLI App's sessions, however that session was
//! opened (a plain terminal, another terminal app, or AI Juggler).
//!
//! The same route as a Claude app profile's Code tab ([`crate::claude_peer`]),
//! for the CLI App kind. The caller's chain comes from the kernel (the app
//! lists it). For the caller's parent, then its grandparent (a hook runs
//! under `sh`):
//!
//! 1. Claude Code's registry entry `<config>/sessions/<pid>.json` in the CLI
//!    App's own config folder: a regular file of the folder's owner, never
//!    a link, at most 16 KiB, its `pid` equal to its name. Only `pid`,
//!    `sessionId`, `entrypoint`, `procStart` and `cwd` are read; the
//!    `<pid>.<hash>.key` files beside it are never opened.
//! 2. Its `entrypoint` must be a terminal one ([`CLI_ENTRYPOINTS`]): a Code
//!    tab's (`claude-desktop`) is its desktop App's, never this one's. Its
//!    `procStart` must be that process's real start time (a second at most
//!    apart): a stale file of a reused pid fails, and names its
//!    conversation as stale.
//!
//! A CLI session has no app record, so the second witness (D-198) is the
//! tool's own **running** code, which the app checks
//! ([`AppPeer::tool_requirement`]: Anthropic's signed Claude Code); no app
//! runs above it ([`AppPeer::host`] is `None`). Anything short of that is
//! refused with the reason. Nothing here trusts the caller's environment
//! or words.

use std::path::Path;

use juggler_adapter::peer::{AppPeer, AppPlace, AttestedSession, PeerVerdict, ProcStep};

use crate::claude_peer::{
    Found, TOOL_REQUIREMENT, entry_still_names, plain_folder, registry_entry,
};

/// The entrypoints a terminal Claude Code records: an interactive session
/// (`cli`) and a one-shot `claude -p` (`sdk-cli`). Never the Claude app's
/// Code tab (`claude-desktop`), an IDE's or a program's own SDK.
pub const CLI_ENTRYPOINTS: [&str; 2] = ["cli", "sdk-cli"];

/// A Claude Code CLI App's half of the attestation.
pub struct ClaudeCliPeer;

impl AppPeer for ClaudeCliPeer {
    fn attest(&self, place: &AppPlace<'_>, chain: &[ProcStep]) -> PeerVerdict {
        attest(place, chain)
    }

    /// Not yet: whether a terminal Claude Code binds the inbox a Code-tab
    /// session has isn't proven live (D-198). A CLI App's member reads its
    /// messages on its next turn, and the window says so.
    fn can_wake(&self) -> bool {
        false
    }

    fn still_current(&self, place: &AppPlace<'_>, session: &AttestedSession) -> bool {
        session.host_session.is_none()
            && entry_still_names(
                place.config_dir,
                session.tool_pid,
                &session.conversation,
                session.tool_start,
            )
    }

    fn tool_binary(&self, _place: &AppPlace<'_>, exe: &Path) -> bool {
        tool_binary(exe)
    }

    fn tool_requirement(&self) -> Option<&'static str> {
        Some(TOOL_REQUIREMENT)
    }
}

/// A filter only (the running code's signature is the proof): `exe` is
/// absolute and a folder or file on its path is Claude Code's own
/// (`~/.local/share/claude/versions/<v>`, a Homebrew `claude-code`, a
/// `claude` program).
#[must_use]
pub fn tool_binary(exe: &Path) -> bool {
    exe.is_absolute()
        && exe.components().any(|part| {
            part.as_os_str()
                .to_str()
                .is_some_and(|name| name == "claude" || name.starts_with("claude-code"))
        })
}

/// The verdict for `chain` (the caller first) in the CLI App at `place`.
#[must_use]
pub fn attest(place: &AppPlace<'_>, chain: &[ProcStep]) -> PeerVerdict {
    let Found {
        entry,
        conversation,
        step,
    } = match registry_entry(
        place.config_dir,
        chain,
        "this app's folder",
        "the caller wasn't started by a Claude Code session of this CLI app",
    ) {
        Ok(found) => found,
        Err(verdict) => return verdict,
    };
    if !entry
        .entrypoint
        .as_deref()
        .is_some_and(|entrypoint| CLI_ENTRYPOINTS.contains(&entrypoint))
    {
        return PeerVerdict::no("the session isn't a terminal session of this CLI app");
    }
    PeerVerdict::Attested(AttestedSession {
        conversation,
        host_session: None,
        tool_pid: step.pid,
        tool_start: step.start_secs,
        cwd: plain_folder(entry.cwd),
        title: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::claude_peer::tests::{Lab, START, START_TEXT, entry, lab, step};
    use std::path::PathBuf;

    // The registry walk (a hook under `sh`, never three steps up, a reused
    // pid named stale, a process outside the session, links) is
    // `claude_peer::registry_entry`, shared with the Claude app profile's
    // route and tested there; these are the CLI kind's own checks.

    fn cli_entry(lab: &Lab, pid: u32, start: &str, entrypoint: &str) {
        entry(
            lab,
            pid,
            &format!(
                r#"{{"pid":{pid},"sessionId":"conv-1","cwd":"/Users/you/lab/web","status":"busy","procStart":"{start}","entrypoint":"{entrypoint}","kind":"interactive"}}"#
            ),
        );
    }

    fn place(lab: &Lab) -> AppPlace<'_> {
        AppPlace {
            config_dir: &lab.config,
            instance_dir: None,
        }
    }

    fn verdict_of(lab: &Lab) -> PeerVerdict {
        attest(&place(lab), &[step(5000, START + 5), step(4242, START)])
    }

    #[test]
    fn a_terminal_sessions_mcp_server_is_attested_with_its_folder() {
        let lab = lab();
        for entrypoint in CLI_ENTRYPOINTS {
            cli_entry(&lab, 4242, START_TEXT, entrypoint);
            assert_eq!(
                verdict_of(&lab),
                PeerVerdict::Attested(AttestedSession {
                    conversation: "conv-1".into(),
                    host_session: None,
                    tool_pid: 4242,
                    tool_start: START,
                    cwd: Some(PathBuf::from("/Users/you/lab/web")),
                    title: None,
                }),
                "{entrypoint}"
            );
        }
    }

    #[test]
    fn a_code_tab_or_sdk_session_isnt_a_cli_apps() {
        let lab = lab();
        for entrypoint in ["claude-desktop", "sdk-ts", "sdk-py", "claude-vscode", ""] {
            cli_entry(&lab, 4242, START_TEXT, entrypoint);
            assert!(
                matches!(verdict_of(&lab), PeerVerdict::Unattested { .. }),
                "{entrypoint}"
            );
        }
        entry(
            &lab,
            4242,
            &format!(r#"{{"pid":4242,"sessionId":"conv-1","procStart":"{START_TEXT}"}}"#),
        );
        assert!(matches!(verdict_of(&lab), PeerVerdict::Unattested { .. }));
    }

    #[test]
    fn a_stale_entry_or_a_forged_shape_is_refused() {
        let lab = lab();
        cli_entry(&lab, 4242, START_TEXT, "cli");
        assert!(matches!(
            attest(
                &place(&lab),
                &[step(5000, START + 3700), step(4242, START + 3600)]
            ),
            PeerVerdict::Unattested { stale: Some(_), .. }
        ));
        for forged in [
            format!(
                r#"{{"pid":4243,"sessionId":"conv-1","procStart":"{START_TEXT}","entrypoint":"cli"}}"#
            ),
            format!(
                r#"{{"pid":4242,"sessionId":"../x","procStart":"{START_TEXT}","entrypoint":"cli"}}"#
            ),
            r#"{"pid":4242,"sessionId":"conv-1","entrypoint":"cli"}"#.to_owned(),
        ] {
            entry(&lab, 4242, &forged);
            assert!(
                matches!(verdict_of(&lab), PeerVerdict::Unattested { .. }),
                "{forged}"
            );
        }
    }

    #[test]
    fn a_kept_session_stays_current_only_while_its_registry_entry_does() {
        let lab = lab();
        cli_entry(&lab, 4242, START_TEXT, "cli");
        let PeerVerdict::Attested(session) = verdict_of(&lab) else {
            unreachable!("attested");
        };
        assert!(ClaudeCliPeer.still_current(&place(&lab), &session));
        cli_entry(&lab, 4242, "Mon Oct 26 08:33:20 2026", "cli");
        assert!(!ClaudeCliPeer.still_current(&place(&lab), &session));
        std::fs::remove_file(lab.config.join("sessions/4242.json")).unwrap();
        assert!(!ClaudeCliPeer.still_current(&place(&lab), &session));
        // A Code tab's session is never a CLI App's, kept or not.
        let desktop = AttestedSession {
            host_session: Some("local_abc-1".into()),
            ..session
        };
        cli_entry(&lab, 4242, START_TEXT, "cli");
        assert!(!ClaudeCliPeer.still_current(&place(&lab), &desktop));
    }

    #[test]
    fn its_second_witness_is_the_running_code_with_no_app_above() {
        assert_eq!(ClaudeCliPeer.tool_requirement(), Some(TOOL_REQUIREMENT));
        assert_eq!(ClaudeCliPeer.host(), None);
        assert!(!ClaudeCliPeer.can_wake());
        assert!(ClaudeCliPeer.attests());
        assert_eq!(ClaudeCliPeer.not_offered(), None);
        for it in [
            "/Users/you/.local/share/claude/versions/2.1.341",
            "/opt/homebrew/Caskroom/claude-code/2.1.341/claude",
            "/usr/local/bin/claude",
        ] {
            assert!(tool_binary(Path::new(it)), "{it}");
        }
        for not_it in [
            "/bin/sh",
            "/opt/homebrew/bin/node",
            "claude",
            "/tmp/x/claudex",
        ] {
            assert!(!tool_binary(Path::new(not_it)), "{not_it}");
        }
    }

    #[test]
    fn the_key_files_are_never_named() {
        let source = include_str!("claude_cli_peer.rs");
        let code = source.split("#[cfg(test)]").next().unwrap();
        assert!(
            !code.contains(".key\""),
            "the attestation names no key file"
        );
    }
}

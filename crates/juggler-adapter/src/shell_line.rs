//! The copyable shell line for a tool's terminal entry point (moved out of
//! `adapter.rs` whole for its size budget; re-exported there).

use std::path::Path;

use crate::adapter::HarnessAdapter;

/// Single-quotes `value` for a POSIX shell (`'` becomes `'\''`), so a
/// copied snippet survives spaces and quotes in managed paths.
#[must_use]
pub fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', r"'\''"))
}

/// Builds the copyable shell line for `adapter` against `state_dir`
/// plus any extra environment (Launch-settings overrides), every pinned
/// isolation key first. `None` when the Provider has no terminal entry point.
#[must_use]
pub fn shell_snippet(
    adapter: &dyn HarnessAdapter,
    state_dir: &Path,
    extra_env: &std::collections::BTreeMap<String, String>,
) -> Option<String> {
    let command = adapter.shell_command()?;
    // What AI Juggler's own launches remove, the line removes too: the
    // default folder's key (run as the vendor runs it) and any inherited
    // credentials. Every pinned key points at the folder otherwise.
    let mut unset: Vec<String> = Vec::new();
    let mut parts: Vec<String> = Vec::new();
    for (key, value) in adapter.pinned_env(state_dir) {
        match value {
            Some(dir) => parts.push(format!("{key}={}", shell_quote(&dir))),
            None => unset.push(key.to_owned()),
        }
    }
    for (key, value) in adapter.launch_fixed_env() {
        parts.push(format!("{key}={}", shell_quote(value)));
    }
    unset.extend(
        adapter
            .launch_unset_keys()
            .iter()
            .map(|key| (*key).to_owned()),
    );
    // Overrides apply as at launch: never over an isolation variable,
    // and never bringing back a credential the launch removes (`env -u
    // KEY KEY=value` would set it again).
    for (key, value) in extra_env {
        let key = key.as_str();
        if !adapter.isolation_env_keys().contains(&key)
            && !adapter.launch_unset_keys().contains(&key)
        {
            parts.push(format!("{key}={}", shell_quote(value)));
        }
    }
    parts.push(snippet_program(
        command,
        crate::user_path::login_shell_path(),
        || adapter.resolved_binary(),
    ));
    if unset.is_empty() {
        return Some(parts.join(" "));
    }
    let flags: Vec<String> = unset.iter().map(|key| format!("-u {key}")).collect();
    Some(format!("env {} {}", flags.join(" "), parts.join(" ")))
}

/// The copyable line that resumes `conversation_id` on the account at
/// `state_dir`, run from `cwd` (the session's folder): the sign-in line's
/// environment and program ([`shell_snippet`]), then the adapter's resume
/// arguments, every word quoted. `None` when the tool can't resume from a
/// terminal.
#[must_use]
pub fn shell_resume_snippet(
    adapter: &dyn HarnessAdapter,
    state_dir: &Path,
    conversation_id: &str,
    cwd: &Path,
) -> Option<String> {
    let args = adapter.resume_args(conversation_id)?;
    let line = shell_snippet(adapter, state_dir, &std::collections::BTreeMap::new())?;
    let args: Vec<String> = args.iter().map(|arg| shell_quote(arg)).collect();
    Some(format!(
        "cd {} && {line} {}",
        shell_quote(&cwd.to_string_lossy()),
        args.join(" ")
    ))
}

/// The program word of the copyable line: `command`, as the user types
/// it, unless their terminal's `PATH` (`shell_path`, when known) doesn't
/// find it — then the binary AI Juggler found, by its full path.
#[must_use]
pub fn snippet_program(
    command: &str,
    shell_path: Option<&std::ffi::OsStr>,
    resolved: impl FnOnce() -> Option<std::path::PathBuf>,
) -> String {
    let typed = shell_path.is_none_or(|path| crate::user_path::find_in(command, path).is_some());
    if typed {
        return command.to_owned();
    }
    resolved().map_or_else(
        || command.to_owned(),
        |bin| shell_quote(&bin.to_string_lossy()),
    )
}

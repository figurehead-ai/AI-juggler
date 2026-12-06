//! The system tools AI Juggler runs, by absolute path (SECURITY-GUIDELINES
//! C2, AJ-E2010). A tool run by name goes through `PATH`, and since the
//! app runs with the user's `PATH` in front (the 0.0.11 fix), a stand-in
//! earlier on it would run instead. Every system tool is named here, once;
//! `tests/no_bare_tools.rs` in juggler-app fails on a bare name anywhere
//! else.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// macOS's "open with the default app".
pub const OPEN: &str = "/usr/bin/open";
/// macOS's per-process memory report (the Floor's measurement harness
/// reads AI Juggler's own footprint with it).
pub const FOOTPRINT: &str = "/usr/bin/footprint";
/// macOS's sandbox tool: runs a program under a sandbox profile (the
/// local-model helper's, D-131, ADR-0033 §4.2).
pub const SANDBOX_EXEC: &str = "/usr/bin/sandbox-exec";
/// The program that does nothing and succeeds (the local-model helper's
/// sandbox check runs it under the profile, which doesn't let it run).
pub const TRUE: &str = "/usr/bin/true";
/// macOS's task policy tool: runs a program at a quality of service and
/// under a memory limit (the local-model helper's).
pub const TASKPOLICY: &str = "/usr/sbin/taskpolicy";
/// The freedesktop "open with the default app".
pub const XDG_OPEN: &str = "/usr/bin/xdg-open";
/// The folders whose programs are the operating system's own: never
/// stopped, never counted as anyone's (0.5.6 finding 6).
#[cfg(target_os = "macos")]
pub const SYSTEM_PROGRAM_DIRS: &[&str] = &[
    "/System/",
    "/usr/libexec/",
    "/usr/sbin/",
    "/usr/bin/",
    "/sbin/",
    "/bin/",
    "/Library/Apple/",
];
/// The folders whose programs are the operating system's own.
#[cfg(all(unix, not(target_os = "macos")))]
pub const SYSTEM_PROGRAM_DIRS: &[&str] = &[
    "/usr/libexec/",
    "/usr/sbin/",
    "/usr/bin/",
    "/sbin/",
    "/bin/",
];
/// The folders whose programs are the operating system's own.
#[cfg(windows)]
pub const SYSTEM_PROGRAM_DIRS: &[&str] = &["C:\\Windows\\"];

/// Where git may be, in order: Homebrew's (Apple silicon, then Intel),
/// `MacPorts`', then the system's (Apple's command-line tools shim on macOS,
/// the distribution's on Linux). Fixed places only, never a `PATH` search:
/// a git from nix, asdf or similar isn't used, the system's is.
pub const GIT_PLACES: &[&str] = &[
    "/opt/homebrew/bin/git",
    "/usr/local/bin/git",
    "/opt/local/bin/git",
    "/usr/bin/git",
];

/// git, by its resolved path: the first of [`GIT_PLACES`] that
/// [`juggler_platform::file_trust::trusted_executable`] accepts (it and
/// every folder above it root's or ours, none writable by others), found
/// once and kept. `None` when there is none, or when the system can't say
/// who we are (then nothing is trusted): on macOS `/usr/bin/git` counts
/// only when the developer tools are installed, since without them it
/// opens Apple's "install the command line developer tools" dialog on
/// every run.
#[must_use]
pub fn git() -> Option<&'static Path> {
    use juggler_platform::{file_trust, user};
    static GIT: OnceLock<Option<PathBuf>> = OnceLock::new();
    GIT.get_or_init(|| {
        let me = user::current().ok()?;
        GIT_PLACES
            .iter()
            .map(Path::new)
            .filter(|place| *place != Path::new("/usr/bin/git") || developer_tools_installed())
            .find_map(|place| file_trust::trusted_executable(place, me))
    })
    .as_deref()
}

/// What to tell someone whose Mac has no git AI Juggler can use.
pub const GIT_MISSING: &str = "git isn't installed. Install Apple's command line tools (run `xcode-select --install` in Terminal) or git from Homebrew, then try again.";

/// Whether `/usr/bin/git` has a git behind it: Apple's command line tools,
/// or the developer folder `xcode-select` chose. Read from the disk; never
/// by running the shim.
fn developer_tools_installed() -> bool {
    if !cfg!(target_os = "macos") {
        return true;
    }
    Path::new("/Library/Developer/CommandLineTools/usr/bin/git").is_file()
        || std::fs::read_link("/var/db/xcode_select_link")
            .is_ok_and(|developer| developer.join("usr/bin/git").is_file())
}

/// Windows' file browser, in the system folder (`%SystemRoot%`, normally
/// `C:\Windows`).
#[must_use]
pub fn explorer() -> PathBuf {
    std::env::var_os("SystemRoot")
        .map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from)
        .join("explorer.exe")
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_tool_is_named_by_an_absolute_path() {
        for tool in [super::OPEN, super::XDG_OPEN]
            .iter()
            .chain(super::GIT_PLACES)
        {
            assert!(std::path::Path::new(tool).is_absolute(), "{tool}");
        }
        if let Some(git) = super::git() {
            assert!(git.is_absolute());
        }
    }
}

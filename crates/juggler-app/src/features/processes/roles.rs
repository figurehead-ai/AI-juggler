//! AJ-E2401: what a process probably is, in words. The vocabulary is the
//! cleanup's own ([`crate::features::kill::guess_role`], pass2 §5), read from the
//! program and its command line and always shown as a guess ("probably a
//! dev server"), plus three roles that are known, not guessed: the
//! session's own tool, and AI Juggler's hook and tools processes (never a
//! cleanup candidate).

use juggler_agentbridge::wire::PROGRAM as AGENT;

/// A process's role.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    /// The session's own process: the tool itself.
    Tool,
    /// `juggler-agent hook …`: AI Juggler's hook, run by the tool for a
    /// moment on each event.
    Hook,
    /// `juggler-agent --mcp`: AI Juggler's tools for the session.
    Bridge,
    /// An MCP server.
    McpServer,
    /// A database.
    Database,
    /// A dev server.
    DevServer,
    /// A file watcher.
    Watcher,
    /// A build.
    Build,
    /// A shell.
    Shell,
    /// Anything else.
    Helper,
}

impl Role {
    /// The stable key the UI and the filters read.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Tool => "tool",
            Self::Hook => "hook",
            Self::Bridge => "bridge",
            Self::McpServer => "mcp_server",
            Self::Database => "database",
            Self::DevServer => "dev_server",
            Self::Watcher => "watcher",
            Self::Build => "build",
            Self::Shell => "shell",
            Self::Helper => "helper",
        }
    }

    /// The role in words, as a row shows it.
    #[must_use]
    pub const fn words(self) -> &'static str {
        match self {
            Self::Tool => "the session itself",
            Self::Hook => "AI Juggler hook",
            Self::Bridge => "AI Juggler's tools",
            Self::McpServer => "MCP server",
            Self::Database => "database",
            Self::DevServer => "dev server",
            Self::Watcher => "watcher",
            Self::Build => "build",
            Self::Shell => "shell",
            Self::Helper => "helper",
        }
    }

    /// Known for certain (the session's tool, AI Juggler's own), not a
    /// guess from the command line.
    #[must_use]
    pub const fn sure(self) -> bool {
        matches!(self, Self::Tool | Self::Hook | Self::Bridge)
    }

    /// AI Juggler's own processes: never offered for cleanup, never counted
    /// as left behind, hidden unless asked for.
    #[must_use]
    pub const fn ours_internal(self) -> bool {
        matches!(self, Self::Hook | Self::Bridge)
    }

    /// The cleanup vocabulary's name ([`crate::features::kill::guess_role`]),
    /// which the automatic rules decide on.
    #[must_use]
    pub const fn cleanup_word(self) -> &'static str {
        match self {
            Self::Tool => "Harness",
            Self::Hook | Self::Bridge | Self::McpServer => "McpServer",
            Self::Database => "Database",
            Self::DevServer => "DevServer",
            Self::Watcher => "Watcher",
            Self::Build => "BuildTool",
            Self::Shell => "TerminalShell",
            Self::Helper => "Unknown",
        }
    }
}

/// The program's file name (`/usr/local/bin/node` is `node`).
#[must_use]
pub fn program_name(exe_or_name: &str) -> &str {
    exe_or_name.rsplit('/').next().unwrap_or(exe_or_name)
}

/// What a process probably is, from its program (`exe`, or its name) and
/// command line. `session_root`: it is the session's own process.
#[must_use]
pub fn role_of(exe: &str, cmdline: &str, session_root: bool) -> Role {
    if session_root {
        return Role::Tool;
    }
    let program = program_name(exe);
    let first = cmdline.split_whitespace().next().map(program_name);
    if program == AGENT || first == Some(AGENT) {
        let words: Vec<&str> = cmdline.split_whitespace().collect();
        return if words.contains(&"hook") {
            Role::Hook
        } else {
            Role::Bridge
        };
    }
    match crate::features::kill::guess_role(exe, cmdline) {
        "McpServer" => Role::McpServer,
        "Database" => Role::Database,
        "DevServer" => Role::DevServer,
        "Watcher" => Role::Watcher,
        "BuildTool" => Role::Build,
        "TerminalShell" => Role::Shell,
        // The tool's own name on a helper: another copy of a tool.
        _ => Role::Helper,
    }
}

/// Programs and scripts that serve until they are stopped, by name.
const SERVERS: [&str; 25] = [
    "browser-sync",
    "caddy",
    "fswatch",
    "gunicorn",
    "http-server",
    "json-server",
    "live-server",
    "mariadbd",
    "memcached",
    "mongod",
    "mysqld",
    "nginx",
    "ngrok",
    "nodemon",
    "parcel",
    "postgres",
    "puma",
    "redis-server",
    "serve",
    "start-storybook",
    "uvicorn",
    "vite",
    "watchman",
    "webpack-dev-server",
    "wrangler",
];

/// 0.5.16: whether a process runs until it's stopped: a dev server, a
/// database, a file watcher's daemon. By its program, or the script an
/// interpreter runs, and that one's own first word, never by a word
/// anywhere in its command line as the guess in [`role_of`] is: `vitest`
/// holds "vite", and a build of a site served by Vite ends. A `--watch`
/// alone doesn't say it: watching a pull request's checks ends with them.
#[must_use]
pub fn stands(program: &str, args: &[String]) -> bool {
    let name = |word: &str| {
        let name = program_name(word);
        let name = name
            .strip_suffix(".js")
            .or_else(|| name.strip_suffix(".mjs"))
            .or_else(|| name.strip_suffix(".cjs"))
            .or_else(|| name.strip_suffix(".py"))
            .unwrap_or(name);
        name.to_ascii_lowercase()
    };
    let mut words = args.iter().skip(1).map(String::as_str);
    let mut ran = name(program);
    let interpreter = matches!(ran.as_str(), "node" | "bun" | "deno" | "ruby" | "npx")
        || ran.starts_with("python");
    if interpreter {
        // The script, past the interpreter's own options; `-m module` runs
        // a module.
        let Some(script) = words.by_ref().find(|word| !word.starts_with('-')) else {
            return false;
        };
        ran = name(script);
    }
    let first = words
        .find(|word| !word.starts_with('-'))
        .unwrap_or_default();
    match ran.as_str() {
        "http.server" | "next-server" => true,
        "next" | "nuxt" | "astro" | "remix" | "ng" | "expo" | "storybook" => {
            matches!(first, "dev" | "start" | "serve" | "preview")
        }
        "webpack" => first == "serve",
        "manage" => first == "runserver",
        "rails" => matches!(first, "server" | "s"),
        "flask" => first == "run",
        ran => SERVERS.contains(&ran) && !matches!(first, "build" | "optimize" | "deploy"),
    }
}

/// A process's short name for a row: the program, with the script it runs
/// when the program is an interpreter (`node (vite)`). Words of the command
/// line beyond the script are never shown here.
#[must_use]
pub fn short_name(name: &str, cmdline: Option<&str>) -> String {
    const INTERPRETERS: [&str; 8] = [
        "node", "python", "python3", "ruby", "bun", "deno", "java", "npx",
    ];
    let program = program_name(name);
    let Some(line) = cmdline else {
        return program.to_owned();
    };
    if !INTERPRETERS.contains(&program) {
        return program.to_owned();
    }
    let script = line
        .split_whitespace()
        .skip(1)
        .find(|word| !word.starts_with('-'))
        .map(program_name)
        .filter(|word| !word.is_empty());
    match script {
        Some(script) => {
            let script: String = script.chars().take(40).collect();
            format!("{program} ({script})")
        }
        None => program.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 0.5.16: what runs until it's stopped, by the program or script it
    /// is, never by a word somewhere in its command line.
    #[test]
    fn a_server_is_told_by_what_runs_not_by_a_word_in_its_line() {
        let server = |line: &str| {
            let args: Vec<String> = line.split_whitespace().map(str::to_owned).collect();
            stands(program_name(&args[0]), &args)
        };
        for line in [
            "node /w/app/node_modules/.bin/vite",
            "node /w/app/node_modules/vite/bin/vite.js --port 5173",
            "node /w/app/node_modules/.bin/next dev",
            "python3 -m http.server 8000",
            "/opt/homebrew/bin/postgres -D /w/db",
            "/opt/homebrew/bin/python3.12 manage.py runserver",
            "node /w/node_modules/.bin/webpack serve",
        ] {
            assert!(server(line), "{line}");
        }
        for line in [
            "node /w/app/node_modules/.bin/vitest run",
            "node /w/app/node_modules/.bin/vite build",
            "node /w/app/node_modules/.bin/next build",
            "gh pr checks 12 --watch",
            "python3 scripts/watch_release.py",
            "cargo test -p vite-tools",
            "sleep 60",
        ] {
            assert!(!server(line), "{line}");
        }
    }

    #[test]
    fn the_hook_and_the_bridge_are_ai_jugglers_own() {
        assert_eq!(
            role_of(
                "/x/juggler-agent",
                "/x/juggler-agent hook PostToolUse",
                false
            ),
            Role::Hook
        );
        assert_eq!(
            role_of("/x/juggler-agent", "/x/juggler-agent --mcp", false),
            Role::Bridge
        );
        assert!(Role::Hook.ours_internal() && Role::Bridge.ours_internal());
        assert!(!Role::DevServer.ours_internal());
    }

    #[test]
    fn roles_use_the_cleanup_vocabulary() {
        assert_eq!(
            role_of(
                "/usr/local/bin/node",
                "node node_modules/.bin/vite dev",
                false
            ),
            Role::DevServer
        );
        assert_eq!(
            role_of(
                "/usr/local/bin/node",
                "node esbuild --watch src/x.ts",
                false
            ),
            Role::DevServer
        );
        assert_eq!(
            role_of("/usr/bin/nodemon", "nodemon server.js", false),
            Role::Watcher
        );
        assert_eq!(
            role_of("/opt/homebrew/bin/postgres", "postgres -D /x", false),
            Role::Database
        );
        assert_eq!(
            role_of("/bin/zsh", "/bin/zsh -c npm test", false),
            Role::Shell
        );
        assert_eq!(role_of("/x/tool", "tool --flag", true), Role::Tool);
        assert_eq!(Role::DevServer.cleanup_word(), "DevServer");
        assert_eq!(Role::Watcher.words(), "watcher");
    }

    #[test]
    fn a_short_name_shows_the_script_of_an_interpreter_only() {
        assert_eq!(
            short_name(
                "node",
                Some("node /x/node_modules/.bin/vite dev --port 5173")
            ),
            "node (vite)"
        );
        assert_eq!(
            short_name("python3", Some("python3 -m http.server 8000")),
            "python3 (http.server)"
        );
        assert_eq!(
            short_name("/usr/bin/esbuild", Some("esbuild --watch")),
            "esbuild"
        );
        assert_eq!(short_name("node", None), "node");
    }
}

//! SECURITY-GUIDELINES C2 (AJ-E2010): no system tool is run by bare name.
//! The app runs with the user's `PATH` in front, so a tool run by name could
//! be a stand-in earlier on it. Every system tool is named by absolute path
//! in `juggler_adapter::system_tools`. This scans the product source (not
//! tests, not `#[cfg(test)]` modules) and fails on:
//! - `Command::new("<bare name>")`;
//! - in a file that spawns, a known system tool's name on a line with
//!   `Command`, or alone on a line (the `let opener = if … { "open" }` shape);
//! - a known system tool looked up on `PATH` (`user_path::find("git")`).

// Test crates are pragmatic by policy (QUALITY.md §2).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

use std::path::Path;

mod common;
use common::source::{functions, product, sources, without_comments};

/// Names that must never be spawned bare.
const TOOLS: &[&str] = &[
    "security",
    "open",
    "xdg-open",
    "osascript",
    "git",
    "ps",
    "vm_stat",
    "sysctl",
    "lsof",
    "pmset",
    "launchctl",
    "defaults",
    "df",
    "diskutil",
    "ioreg",
    "pgrep",
    "pkill",
    "kill",
    "codesign",
    "ditto",
    "tar",
    "hdiutil",
    "plutil",
    "sh",
    "zsh",
    "bash",
    "env",
    "which",
    "uname",
    "sw_vers",
    "explorer",
];

/// Bare spawns that are allowed, by file and name: test fakes that spawn
/// what their caller names.
const ALLOWED: &[(&str, &str)] = &[];

/// A test module in the middle of a file no longer hides the code after
/// it (#126 review).
#[test]
fn the_scan_reads_past_a_test_module() {
    let text = "fn a() {}\n#[cfg(test)]\nmod tests {\n    fn t() { let s = \"}\"; let c = '}'; let r = r#\"}\"#; }\n    // }\n}\nfn b() { Command::new(\"open\"); }\n";
    let code = product(text);
    assert!(code.contains("fn a()"));
    assert!(!code.contains("fn t()"));
    assert!(code.contains("Command::new(\"open\")"), "{code}");
}

#[test]
fn no_system_tool_is_spawned_by_bare_name() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    for krate in std::fs::read_dir(&crates).unwrap().flatten() {
        let src = krate.path().join("src");
        if src.is_dir() {
            sources(&src, &mut files);
        }
    }
    assert!(files.len() > 50, "the scan found the sources");
    let bare = regex_lite_bare();
    let mut found = Vec::new();
    for file in files {
        let name = file.to_string_lossy().replace('\\', "/");
        if name.ends_with("system_tools.rs") || name.contains("/bin/fake_") {
            continue;
        }
        let text = std::fs::read_to_string(&file).unwrap();
        let code = product(&text);
        let spawns = code.contains("Command::new(");
        for tool in TOOLS {
            if code.contains(&format!("find(\"{tool}\")")) {
                found.push(format!("{name}: {tool} looked up on PATH"));
            }
        }
        for (number, line) in code.lines().enumerate() {
            let at = format!("{name}:{}", number + 1);
            if let Some(program) = bare(line) {
                if !ALLOWED
                    .iter()
                    .any(|(f, p)| name.ends_with(f) && *p == program)
                {
                    found.push(format!("{at}: Command::new(\"{program}\")"));
                }
                continue;
            }
            if !spawns {
                continue;
            }
            let trimmed = line.trim();
            for tool in TOOLS {
                let quoted = format!("\"{tool}\"");
                if (line.contains("Command") && line.contains(&quoted)) || trimmed == quoted {
                    found.push(format!("{at}: {trimmed}"));
                }
            }
        }
    }
    assert!(
        found.is_empty(),
        "run these by absolute path (juggler_adapter::system_tools):\n{}",
        found.join("\n")
    );
}

/// `Command::new("<name>")` with a name that isn't an absolute path.
fn regex_lite_bare() -> impl Fn(&str) -> Option<String> {
    |line: &str| {
        let start = line.find("Command::new(\"")? + "Command::new(\"".len();
        let rest = &line[start..];
        let end = rest.find('"')?;
        let program = &rest[..end];
        (!program.starts_with('/')).then(|| program.to_owned())
    }
}

/// F67: links, files and folders leave AI Juggler for another app (the
/// browser, the editor, Finder, System Settings) only through
/// `juggler_adapter::apps::open`, the launcher that passes on none of
/// AI Juggler's environment (F65). No opener plugin (it ran `open` with
/// all of it), and no `open` run as a helper (that keeps `HOME`).
#[test]
fn every_way_out_goes_through_the_launcher() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    for krate in std::fs::read_dir(&crates).unwrap().flatten() {
        let src = krate.path().join("src");
        if src.is_dir() {
            sources(&src, &mut files);
        }
        let manifest = krate.path().join("Cargo.toml");
        if let Ok(text) = std::fs::read_to_string(&manifest) {
            assert!(
                !text.contains("tauri-plugin-opener"),
                "{}: the opener plugin opens with AI Juggler's environment",
                manifest.display()
            );
        }
    }
    assert!(files.len() > 50, "the scan found the sources");
    let mut found = Vec::new();
    for file in files {
        let name = file.to_string_lossy().replace('\\', "/");
        let code = product(&std::fs::read_to_string(&file).unwrap());
        for (number, line) in code.lines().enumerate() {
            let at = format!("{name}:{}", number + 1);
            if line.contains("tauri_plugin_opener") || line.contains(".opener()") {
                found.push(format!("{at}: {}", line.trim()));
            }
            let open = line.contains("\"/usr/bin/open\"") || line.contains("system_tools::OPEN");
            if open && line.contains("helper(") {
                found.push(format!("{at}: {}", line.trim()));
            }
        }
    }
    assert!(
        found.is_empty(),
        "open these with juggler_adapter::apps::open:\n{}",
        found.join("\n")
    );
}

/// On Linux, sysinfo lists every thread as a process unless told not to
/// (`ProcessRefreshKind::nothing()` keeps tasks): a dev server's serving
/// thread read as a second orphan (#116's CI). Every process refresh in
/// the product leaves threads out.
#[test]
fn every_process_refresh_leaves_out_threads() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    for krate in std::fs::read_dir(&crates).unwrap().flatten() {
        let src = krate.path().join("src");
        if src.is_dir() {
            sources(&src, &mut files);
        }
    }
    let mut found = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        let code: String = product(&text).split_whitespace().collect();
        let mut rest = code.as_str();
        while let Some(at) = rest.find("ProcessRefreshKind::nothing()") {
            let after = &rest[at + "ProcessRefreshKind::nothing()".len()..];
            if !after.starts_with(".without_tasks()") {
                found.push(file.to_string_lossy().into_owned());
            }
            rest = after;
        }
    }
    assert!(
        found.is_empty(),
        "add .without_tasks():\n{}",
        found.join("\n")
    );
}

/// The files a tool keeps its sign-in secrets in (ADR-0003, SECURITY):
/// named only in `juggler-adapters/src/sign_in.rs`.
const SIGN_IN_FILES: &[&str] = &[
    "\".credentials.json\"",
    "\"auth.json\"",
    "\"mcp-auth.json\"",
    "\"kimi-code.json\"",
    "\"mcp_credentials.json\"",
    "\"credentials.json\"",
];

/// The module that owns them, and its name constants.
const SIGN_IN_MODULE: &str = "juggler-adapters/src/sign_in.rs";
const SIGN_IN_CONSTANTS: &[&str] = &[
    "CLAUDE_CREDENTIALS",
    "CODEX_AUTH",
    "OPENCODE_AUTH",
    "OPENCODE_MCP_AUTH",
    "KIMI_CREDENTIALS",
    "GROK_AUTH",
    "GROK_MCP_AUTH",
    "KIMI_MEMBERSHIP",
    "KIMI_MEMBERSHIP_ENV_PREFIX",
    "ZCODE_CREDENTIALS",
    "ZCODE_SIGN_IN_PATH",
    "MUSE_AUTH",
    "MUSE_KEYCHAIN_SERVICE",
    "MUSE_KEYCHAIN_ACCOUNT",
];

/// Its reads: each streams `auth.json` into a presence-only shape (for
/// OpenCode, each entry's kind).
const SIGN_IN_READS: &[&str] = &[
    "codex_auth",
    "codex_account_id",
    "opencode_auth",
    "grok_auth",
];

/// Claude's `settings.json` can hold an API key (`apiKey`, `primaryApiKey`,
/// `env.ANTHROPIC_API_KEY`): read only here, each for a reason.
const SETTINGS_FILES: &[&str] = &["\"settings.json\""];
const SETTINGS_READS: &[(&str, &str)] = &[
    // Presence-only shape: whether an API-key field is filled.
    (
        "juggler-adapters/src/claude_code.rs",
        "settings_name_an_api_key",
    ),
    // Narrow shape: `statusLine.command` only.
    (
        "juggler-adapters/src/quota_ingest.rs",
        "ensure_launch_overlay",
    ),
    // Rewritten whole with only `statusLine` changed (atomic); the other
    // values pass through, never stored or logged.
    // Narrow shape: `enabledPlugins` only (the switch's set-up check,
    // AJ-E1542).
    ("juggler-adapters/src/claude_inventory.rs", "inventory"),
    // Key by key (`jsonc::value_text`): `permissions` and `statusLine`
    // only, a value with a secret written in it never kept (AJ-E1508).
    ("juggler-adapters/src/claude_inventory.rs", "own_settings"),
    // AJ-E1608: Muse Code's `mcp_servers` only, each server read through
    // the shared JSON reader, which keeps no secret.
    ("juggler-adapters/src/muse_inventory.rs", "inventory"),
    ("juggler-adapters/src/quota_ingest.rs", "install_statusline"),
    (
        "juggler-adapters/src/quota_ingest.rs",
        "uninstall_statusline",
    ),
];

/// What opens a file for its contents (a copy, or `cat`, reads it too).
const READS: &[&str] = &[
    "read_to_string(",
    "fs::read(",
    "File::open(",
    "OpenOptions",
    "from_reader(",
    "fs::copy(",
    "io::copy(",
    "tokio::fs",
    "Command::new(",
];

/// The functions a body hands a sign-in file's path to: `let x = ….join(
/// "<secret>")` and then `f(&x` / `f(x`.
fn handed_the_path(body: &str, files: &[&str]) -> Vec<String> {
    let mut callees = Vec::new();
    for line in body.lines() {
        let line = line.trim();
        let Some(binding) = line.strip_prefix("let ") else {
            continue;
        };
        if !files.iter().any(|file| line.contains(file)) {
            continue;
        }
        let name: String = binding
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        for pattern in [
            format!("(&{name}"),
            format!("({name})"),
            format!("({name},"),
        ] {
            let mut rest = body;
            while let Some(at) = rest.find(&pattern) {
                let callee: String = rest[..at]
                    .chars()
                    .rev()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect();
                if !callee.is_empty() {
                    callees.push(callee);
                }
                rest = &rest[at + pattern.len()..];
            }
        }
    }
    callees
}

/// The docs fact-check (fix batch 4) and #130's review: AI Juggler never
/// opens a sign-in file for its contents (Claude's `.credentials.json` was
/// read for an expiry). Structural: the names live in one module that
/// hands out no path, and this fails when
/// - a sign-in file's name appears anywhere else in the product;
/// - a function outside that module uses its name constants (they're for
///   the copy rules' lists);
/// - that module reads other than through its presence-only shapes;
/// - a function names `settings.json`, or is handed its path, and reads
///   it, other than the ones listed with their reasons.
#[test]
fn no_sign_in_file_is_read() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    for krate in std::fs::read_dir(&crates).unwrap().flatten() {
        let src = krate.path().join("src");
        if src.is_dir() {
            sources(&src, &mut files);
        }
    }
    let reads = |body: &str| READS.iter().any(|read| body.contains(read));
    let mut found = Vec::new();
    for file in files {
        let name = file.to_string_lossy().replace('\\', "/");
        let code = without_comments(&product(&std::fs::read_to_string(&file).unwrap()));
        let owner = name.ends_with(SIGN_IN_MODULE);
        // A separate test file (`#[cfg(test)] #[path = "…_tests.rs"] mod`)
        // never ships: a fixture may write an empty sign-in file there so a
        // test sees it present; `product` cuts only inline test modules.
        // Only when its parent declares it under `#[cfg(test)]`: a file
        // merely named like a test is checked like any other.
        let test_file = declared_under_cfg_test(&file) || in_cfg_test_folder(&file);
        if !owner && !test_file && SIGN_IN_FILES.iter().any(|secret| code.contains(secret)) {
            found.push(format!(
                "{name}: names a sign-in file (only {SIGN_IN_MODULE} may)"
            ));
        }
        let all = functions(&code);
        for (function, body) in &all {
            if !owner
                && SIGN_IN_CONSTANTS
                    .iter()
                    .any(|constant| body.contains(constant))
            {
                found.push(format!(
                    "{name}: fn {function} uses a sign-in name constant"
                ));
            }
            if owner && reads(body) && !SIGN_IN_READS.contains(&function.as_str()) {
                found.push(format!("{name}: fn {function} reads in the sign-in module"));
            }
            let settings_allowed = |func: &str| {
                SETTINGS_READS
                    .iter()
                    .any(|(f, allowed)| name.ends_with(f) && *allowed == func)
            };
            if SETTINGS_FILES.iter().any(|file| body.contains(file))
                && reads(body)
                && !settings_allowed(function)
            {
                found.push(format!("{name}: fn {function} reads settings.json"));
            }
            for callee in handed_the_path(body, SETTINGS_FILES) {
                if let Some((_, callee_body)) = all.iter().find(|(f, _)| *f == callee)
                    && reads(callee_body)
                    && !settings_allowed(&callee)
                {
                    found.push(format!(
                        "{name}: fn {callee} reads settings.json (handed it by {function})"
                    ));
                }
            }
        }
    }
    assert!(
        found.is_empty(),
        "sign-in files and settings.json are read only where listed (ADR-0003):\n{}",
        found.join("\n")
    );
}

/// Whether `file` is a module its parent declares only under
/// `#[cfg(test)]`, so it never ships: `#[cfg(test)] mod x_tests;` in the
/// folder's `mod.rs`/`lib.rs`/`main.rs`, `#[cfg(test)] mod tests;` in
/// `foo.rs` for `foo/tests.rs`, or `#[cfg(test)] #[path = "x_tests.rs"]
/// mod …;` in a file beside it. Its name alone proves nothing.
fn declared_under_cfg_test(file: &Path) -> bool {
    let (Some(dir), Some(stem), Some(file_name)) = (
        file.parent(),
        file.file_stem().and_then(|s| s.to_str()),
        file.file_name().and_then(|s| s.to_str()),
    ) else {
        return false;
    };
    if !(file_name.ends_with("_tests.rs") || file_name == "tests.rs") {
        return false;
    }
    let path_attr = format!("#[path = \"{file_name}\"]");
    let by_name = format!("mod {stem};");
    let mut parents: Vec<(std::path::PathBuf, bool)> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path == file || path.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            let owns_folder = matches!(
                path.file_name().and_then(|n| n.to_str()),
                Some("mod.rs" | "lib.rs" | "main.rs")
            );
            parents.push((path, owns_folder));
        }
    }
    // `foo/tests.rs` belongs to `foo.rs`.
    parents.push((dir.with_extension("rs"), true));
    parents.iter().any(|(parent, owns_folder)| {
        let Ok(text) = std::fs::read_to_string(parent) else {
            return false;
        };
        let lines: Vec<&str> = text.lines().collect();
        lines.iter().enumerate().any(|(at, line)| {
            let line = line.trim();
            let Some(declared) = line.find("mod ").map(|i| &line[i..]) else {
                return false;
            };
            if !declared.ends_with(';') {
                return false;
            }
            // The declaration and the attribute lines right above it.
            let mut block = vec![line];
            for above in lines[..at].iter().rev() {
                let above = above.trim();
                if !above.starts_with("#[") {
                    break;
                }
                block.push(above);
            }
            let block = block.join(" ");
            let names_it = block.contains(&path_attr) || (*owns_folder && declared == by_name);
            names_it && block.contains("#[cfg(test)]")
        })
    })
}

/// 0.5.7: a file in a folder whose module is declared under `#[cfg(test)]`
/// (the persona bank's `bot/personas/`, any file in it) never ships
/// either. Each folder up to `src` is checked: its module declared by its
/// parent (`mod.rs`, `lib.rs`, `main.rs`, or the folder's `.rs` beside it)
/// with `#[cfg(test)]` among the attributes right above.
fn in_cfg_test_folder(file: &Path) -> bool {
    let mut dir = file.parent();
    while let Some(folder) = dir {
        let Some(name) = folder.file_name().and_then(|n| n.to_str()) else {
            return false;
        };
        if name == "src" {
            return false;
        }
        let Some(up) = folder.parent() else {
            return false;
        };
        let mut parents: Vec<std::path::PathBuf> = ["mod.rs", "lib.rs", "main.rs"]
            .iter()
            .map(|f| up.join(f))
            .collect();
        parents.push(up.with_extension("rs"));
        let declared = format!("mod {name};");
        let under_test = parents.iter().any(|parent| {
            let Ok(text) = std::fs::read_to_string(parent) else {
                return false;
            };
            let lines: Vec<&str> = text.lines().collect();
            lines.iter().enumerate().any(|(at, line)| {
                let line = line.trim();
                if !line.ends_with(&declared) {
                    return false;
                }
                lines[..at]
                    .iter()
                    .rev()
                    .map(|above| above.trim())
                    .take_while(|above| above.starts_with("#["))
                    .any(|above| above == "#[cfg(test)]")
            })
        });
        if under_test {
            return true;
        }
        dir = folder.parent();
    }
    false
}

/// A file in a folder declared under `#[cfg(test)]` is skipped; the same
/// folder declared without it is checked.
#[test]
fn a_file_in_a_test_only_folder_is_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("src");
    std::fs::create_dir_all(src.join("fixtures")).unwrap();
    std::fs::create_dir_all(src.join("shipped")).unwrap();
    std::fs::write(
        src.join("lib.rs"),
        "#[cfg(test)]\nmod fixtures;\nmod shipped;\n",
    )
    .unwrap();
    std::fs::write(src.join("fixtures/mod.rs"), "mod seed;\n").unwrap();
    std::fs::write(src.join("fixtures/seed.rs"), "").unwrap();
    std::fs::write(src.join("shipped/mod.rs"), "mod seed;\n").unwrap();
    std::fs::write(src.join("shipped/seed.rs"), "").unwrap();
    assert!(in_cfg_test_folder(&src.join("fixtures/seed.rs")));
    assert!(!in_cfg_test_folder(&src.join("shipped/seed.rs")));
}

/// The skip above holds only for a file its parent declares under
/// `#[cfg(test)]`: one declared without it, or not declared at all, is
/// checked for sign-in names like any product file.
#[test]
fn a_test_named_file_is_skipped_only_under_cfg_test() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let write = |path: &str, text: &str| {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    write("a/mod.rs", "#[cfg(test)]\nmod x_tests;\n");
    write("a/x_tests.rs", "");
    write("b/mod.rs", "mod x_tests;\n");
    write("b/x_tests.rs", "");
    write(
        "c/thing.rs",
        "#[cfg(test)]\n#[path = \"thing_tests.rs\"]\nmod tests;\n",
    );
    write("c/thing_tests.rs", "");
    write("d/thing.rs", "#[path = \"thing_tests.rs\"]\nmod tests;\n");
    write("d/thing_tests.rs", "");
    write("e/foo.rs", "#[cfg(test)] mod tests;\n");
    write("e/foo/tests.rs", "");
    write("f/orphan_tests.rs", "");
    write("g/other.rs", "#[cfg(test)]\nmod x_tests;\n");
    write("g/x_tests.rs", "");
    let skipped = |path: &str| declared_under_cfg_test(&root.join(path));
    assert!(
        skipped("a/x_tests.rs"),
        "mod.rs declares it under cfg(test)"
    );
    assert!(
        !skipped("b/x_tests.rs"),
        "declared without cfg(test): it ships"
    );
    assert!(
        skipped("c/thing_tests.rs"),
        "a #[path] module under cfg(test)"
    );
    assert!(
        !skipped("d/thing_tests.rs"),
        "a #[path] module without cfg(test)"
    );
    assert!(
        skipped("e/foo/tests.rs"),
        "foo.rs declares tests under cfg(test)"
    );
    assert!(
        !skipped("f/orphan_tests.rs"),
        "declared nowhere: only its name"
    );
    assert!(
        !skipped("g/x_tests.rs"),
        "other.rs's `mod x_tests` is other/x_tests.rs"
    );
}

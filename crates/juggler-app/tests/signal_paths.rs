//! The signal guardrail (D-01 zero false kills, AJ-E507 every signal
//! behind a same-tick verify): lists every Tauri command, and every
//! other entry point, that can send a signal, and asserts each goes
//! through a verified path.
//!
//! It reads the source, not a running app: the command registry in
//! `lib.rs`, then a call graph of the app crate's functions (a call
//! resolves by its module path, so `here::clean_here(` is the one in
//! `link/here.rs`). Three kinds of signal exist, and only these:
//!
//! - **verified ladder** — `terminate_group`, the TERM → grace → KILL
//!   ladder over pids. Called ONLY from `features/kill::kill_execute_as`,
//!   after the same-tick identity check (`verify_kill_target`: pid +
//!   start time + exe + boot, ledger-owned, this Mac) and after the
//!   audit intent is written; and from `features/processes/stop::execute_as`
//!   (D-41b, the stop of a leftover of a session in the user's own Desktop
//!   or CLI app): the same ladder, this pid only, after the identity check
//!   against its sighting (pid + start time + program + boot, its session's
//!   own process ended, never an app, a bundle's process, a ledger process
//!   or AI Juggler's) at the time of the stop and again as the ladder
//!   starts, and after its audit intent. Two callers only: the user's
//!   click (`stop::execute`, `user:observed`) and Tier 1
//!   (`cleanup/observed::tidy`, `auto:tier-1`, opted in, closed between
//!   turns, after the notice's Undo window).
//! - **session stop** — `Supervisor::stop`, a session's own process
//!   group. It signals a pid only while it still names our process
//!   (`stop_targets`: an unreaped child, or an adopted root whose start
//!   time verifies).
//! - **own child** — `.kill()` on a `std::process::Child` this app
//!   spawned and has not waited on yet (its pid cannot be reused).
//!
//! Anything else — `libc::kill`, `nix::sys::signal`, a `kill` command,
//! the retired E410 `stop_pid_ladder` — fails the test. So does a new
//! command or call site that can signal: add it here only after
//! routing it through one of the paths above.

// Test crates are pragmatic by policy (QUALITY.md §2).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic
)]

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

const VERIFIED: &str = "verified ladder";
const SESSION: &str = "session stop";
const CHILD: &str = "own child";

/// What each kind of signal looks like in source (whitespace removed).
const SINKS: &[(&str, &str)] = &[
    (VERIFIED, "terminate_group("),
    (SESSION, "supervisor.stop("),
    (CHILD, ".kill()"),
];

/// Raw signal primitives the app crate never uses: every signal goes
/// through the supervisor's verified seams.
const FORBIDDEN_IN_APP: &[&str] = &[
    "libc::kill",
    "nix::sys::signal",
    "signal::kill",
    "killpg",
    "Command::new(\"kill\")",
    "Command::new(\"/bin/kill\")",
    "Command::new(\"pkill\")",
    "signal_pid(",
    "send_signal(",
    "stop_pid_ladder",
    "orphan_stop",
];

/// Every function in the app crate that signals directly, and how.
/// A new one fails the test until it is routed through a verified path.
const SINK_SITES: &[(&str, &str)] = &[
    ("features/kill::kill_execute_as", VERIFIED),
    // D-41b: a leftover of a session in the user's own app, the user's
    // click or Tier 1 (see above).
    ("features/processes/stop::execute_as", VERIFIED),
    ("features/sessions/commands::stop_impl", SESSION),
    ("features/switch/execute::stop_for_switch", SESSION),
    ("features/switch/undo::stop_continuation", SESSION),
    ("features/switch/back::stop_away_instance", SESSION),
    ("crossmachine::build_bundle", SESSION),
    ("crossmachine/switch_back::conclude_back", SESSION),
    ("link::execute", SESSION),
    ("quit::app_quit", SESSION),
    ("terminal::terminal_kill_impl", SESSION),
    ("features/app/crash::end_watchdog", CHILD),
    // 0.4.1: the first open's updating window, a launch of this app it
    // started itself, ended a second after the work is done if it hasn't
    // gone by then; never anything else.
    ("startup::end_window", CHILD),
    // AJ-E3876: a usage reading's own `claude -p /usage` child, stopped
    // past its time limit (`run` hands each reading to `run_reading`).
    ("features/quota/probe::run_reading", CHILD),
    // AJ-E3706: one bounded wait for a child the caller started itself
    // (`lsof` for the open files, the `gh` look-up of E19, git counting a
    // session's commits at its end), stopped past its time limit; never
    // anything else.
    ("worktree::output_within", CHILD),
    // AJ-E3802 (ADR-0033 §4): an AI helper process an engine started
    // itself (`Child::kill`), ended when it fails to answer its hello in
    // time (`launch_checked`, which `launch` goes through since AJ-E3823)
    // and when the engine drops it (`drop`): Apple's
    // helper, and since D-131 the local-model helper `juggler-local-ai`
    // (dropped on a crash, a broken answer, a load or a generation that
    // didn't stop within its grace, idle past its own exit, and release);
    // never anything else.
    // AJ-E3403: the composer's `@` list asks the system's git for the
    // project's files (`ls-files`, `status`), a child it started itself,
    // stopped past its time limit; never anything else.
    ("features/reply/files::git_paths", CHILD),
    ("features/ai/engines/helper::launch_checked", CHILD),
    ("features/ai/engines/helper::drop", CHILD),
    // ADR-0032 (a test): the stand-in Claude.app the launch-and-quit bound
    // test started itself, stopped when it has seen it; never anything else.
    (
        "features/presence/tests::a_launch_and_a_quit_show_within_the_bound",
        CHILD,
    ),
    // AJ-E805 (0.4.5, a test): the `sleep` the process table's
    // started-since test started itself, ended once it has read it; never
    // anything else.
    (
        "features/conversations/procs::a_process_started_since_is_read_with_its_arguments",
        CHILD,
    ),
    // Tier 1 for every session (a test): the `sleep`s the collateral suite
    // started itself, the session's own one ended to close it, and all of
    // them reaped when the test ends; never anything else.
    ("features/cleanup/observed_tests::end", CHILD),
    ("features/cleanup/observed_tests::drop", CHILD),
    // E23 (ADR-0022): a driven session's own process, through the
    // supervisor: the one it just started when its protocol didn't answer
    // (the start falls back to the terminal), one handed over to the
    // tool's terminal, one released for a switch.
    ("features/runtime/launch::try_driven", SESSION),
    ("features/runtime/commands::handover_impl", SESSION),
    ("features/runtime::release_for_switch", SESSION),
    // AJ-E1553: a sign-in's own process (a login terminal the supervisor
    // started, `terminal::spawn_login_terminal_impl`), through the
    // supervisor: ended once its tool reads signed in (`watch::run`), or
    // when the user dismisses a running one (`dismiss`); never anything
    // else.
    ("features/sign_ins/watch::run", SESSION),
    ("features/sign_ins::dismiss", SESSION),
];

/// The Tauri commands that can send a signal, and the paths they take.
const SIGNALLING_COMMANDS: &[(&str, &[&str])] = &[
    ("kill_execute", &[VERIFIED]),
    ("processes_observed_stop", &[VERIFIED]),
    // AJ-E3706: an ending counts the folder's commits once, off its
    // thread, through the bounded wait for its own git (`output_within`).
    ("stop_session", &[CHILD, SESSION]),
    ("terminal_kill", &[SESSION]),
    ("app_quit", &[SESSION]),
    ("session_handover", &[SESSION]),
    ("switch_execute", &[SESSION]),
    ("switch_undo", &[SESSION]),
    ("switch_back_execute", &[SESSION]),
    ("fleet_switch_execute", &[SESSION]),
    ("fleet_switch_back_execute", &[SESSION]),
    ("app_relaunch", &[CHILD]),
    ("update_restart", &[CHILD]),
    ("session_prefs_set", &[CHILD]),
    ("quota_probe_turn_on", &[CHILD]),
    ("quota_probe_run", &[CHILD]),
    // AJ-E3876: Bot refreshes usage before an answer through the same
    // reading (its own child, bounded), never anything else.
    ("bot_ask", &[CHILD]),
    // E19: an issue's title through the user's own `gh` (its own child).
    ("tasks_look_up", &[CHILD]),
    // AJ-E3706: a feed pull request's state, the same `gh` on a click.
    ("feed_pr_look_up", &[CHILD]),
    // E23: every start goes through the one spawn path, whose driven try
    // stops the process it just started when its protocol doesn't answer
    // (`try_driven`, through `Supervisor::stop`); a hand-over and a resume
    // stop the driven session's own process the same way.
    ("launch_session", &[SESSION]),
    ("epoch_resume", &[SESSION]),
    ("parked_resume", &[SESSION]),
    // AJ-E2908: Resume on an ended session's page, through the same
    // resume path as parked_resume and epoch_resume.
    ("session_resume", &[SESSION]),
    // A conversation's Continue resumes it through the same spawn path
    // (`conversations::continue_impl`; listed once `super::` calls
    // resolved, 0.5.1).
    ("conversations_continue", &[SESSION]),
    ("packs_open_start", &[SESSION]),
    // E19: "Start a session for it…" goes through the one spawn path.
    ("tasks_start", &[SESSION]),
    ("runtime_handover", &[SESSION]),
    ("runtime_resume", &[CHILD, SESSION]),
    // AJ-E3706: as stop_session's ending (the folder's commits).
    ("runtime_end", &[CHILD]),
    // AJ-E1553: a sign-in's terminal starts its watch, which ends the
    // sign-in's own process through the supervisor once it reads signed
    // in; Dismiss ends a running one the same way.
    ("terminal_spawn_login", &[SESSION]),
    ("sign_ins_dismiss", &[SESSION]),
    // AJ-E3403: the `@` list's bounded git (`reply/files::git_paths`, its
    // own child); Send on an ended session continues it here through the
    // same resume path as session_resume.
    ("reply_files", &[CHILD]),
    ("reply_send", &[SESSION]),
];

fn crate_src(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(name)
        .join("src")
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// The source with `//` comments removed (doc comments name the
/// primitives they forbid) and string literals blanked, so neither
/// counts as code.
fn code_of(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0;
    let mut in_str = false;
    while i < chars.len() {
        let c = chars[i];
        if in_str {
            if c == '\\' {
                out.push(' ');
                i += 1;
                if i < chars.len() {
                    out.push(if chars[i] == '\n' { '\n' } else { ' ' });
                }
            } else if c == '"' {
                in_str = false;
                out.push('"');
            } else {
                out.push(if c == '\n' { '\n' } else { ' ' });
            }
        } else if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        } else if c == '\'' && chars.get(i + 2) == Some(&'\'') {
            // A char literal like '{' must not count as a brace.
            out.push_str("' '");
            i += 3;
            continue;
        } else if c == '"' {
            in_str = true;
            out.push('"');
        } else {
            out.push(c);
        }
        i += 1;
    }
    out
}

/// The raw text with only `//` comments removed (strings kept): the
/// forbidden-primitive scan must see `Command::new("kill")`.
fn without_comments(src: &str) -> String {
    src.lines()
        .map(|line| {
            let mut in_str = false;
            let bytes = line.as_bytes();
            let mut end = line.len();
            let mut i = 0;
            while i < bytes.len() {
                match bytes[i] {
                    b'\\' if in_str => i += 1,
                    b'"' => in_str = !in_str,
                    b'/' if !in_str && bytes.get(i + 1) == Some(&b'/') => {
                        end = i;
                        break;
                    }
                    _ => {}
                }
                i += 1;
            }
            &line[..end]
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn is_ident(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Every `fn name … { body }` in `code` (nested ones too).
fn functions(code: &str) -> Vec<(String, String)> {
    let bytes = code.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(at) = code[i..].find("fn ") {
        let start = i + at;
        i = start + 3;
        if start > 0 && is_ident(bytes[start - 1] as char) {
            continue;
        }
        let name: String = code[i..]
            .trim_start()
            .chars()
            .take_while(|c| is_ident(*c))
            .collect();
        if name.is_empty() {
            continue;
        }
        let Some(open_rel) = code[i..].find(['{', ';']) else {
            break;
        };
        let open = i + open_rel;
        if bytes[open] == b';' {
            continue;
        }
        let mut depth = 0_i32;
        let mut end = open;
        for (offset, b) in bytes[open..].iter().enumerate() {
            match b {
                b'{' => depth += 1,
                b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        end = open + offset;
                        break;
                    }
                }
                _ => {}
            }
        }
        out.push((name, code[open..=end].to_string()));
    }
    out
}

/// A file's module path from its crate's `src`: `link/here`,
/// `features/quota/probe`, `commands`.
fn module_of(src_root: &Path, file: &Path) -> String {
    let rel = file
        .strip_prefix(src_root)
        .unwrap()
        .with_extension("")
        .to_string_lossy()
        .replace('\\', "/");
    rel.strip_suffix("/mod").map_or(rel.clone(), str::to_string)
}

/// The free-function calls in `body`: `(path segments, name)` — method
/// calls (`.x(`) are left out (a receiver's type is not knowable here;
/// the sinks themselves are matched as text).
fn calls(body: &str) -> Vec<(Vec<String>, String)> {
    let chars: Vec<char> = body.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if !(chars[i].is_ascii_alphabetic() || chars[i] == '_')
            || (i > 0 && (is_ident(chars[i - 1]) || chars[i - 1] == '.' || chars[i - 1] == ':'))
        {
            i += 1;
            continue;
        }
        let mut segments = Vec::new();
        let mut j = i;
        loop {
            let seg_start = j;
            while j < chars.len() && is_ident(chars[j]) {
                j += 1;
            }
            segments.push(chars[seg_start..j].iter().collect::<String>());
            if chars.get(j) == Some(&':')
                && chars.get(j + 1) == Some(&':')
                && chars
                    .get(j + 2)
                    .is_some_and(|c| c.is_ascii_alphabetic() || *c == '_')
            {
                j += 2;
                continue;
            }
            break;
        }
        // An optional turbofish: `name::<T>(`.
        let mut k = j;
        if chars.get(k) == Some(&':')
            && chars.get(k + 1) == Some(&':')
            && chars.get(k + 2) == Some(&'<')
        {
            let mut depth = 0;
            k += 2;
            while k < chars.len() {
                match chars[k] {
                    '<' => depth += 1,
                    '>' => {
                        depth -= 1;
                        if depth == 0 {
                            k += 1;
                            break;
                        }
                    }
                    _ => {}
                }
                k += 1;
            }
        }
        while chars.get(k).is_some_and(|c| *c == ' ' || *c == '\n') {
            k += 1;
        }
        if chars.get(k) == Some(&'(') {
            let name = segments.pop().unwrap();
            out.push((segments, name));
        }
        i = j.max(i + 1);
    }
    out
}

/// Every `use crate::…` in `code` as (the name it binds, the path it
/// names): `use crate::a::{b, c::d as e};` gives `b` → `a::b` and
/// `e` → `a::c::d`. Calls by an imported name resolve through it, so a
/// feature calling another's function by a plain name is still followed
/// (AJ-E2017 split one module into many).
fn imports(code: &str) -> Vec<(String, String)> {
    fn expand(prefix: &str, tree: &str, out: &mut Vec<(String, String)>) {
        let tree = tree.trim();
        if let Some(open) = tree.find('{') {
            let head = tree[..open].trim().trim_end_matches("::");
            let base = [prefix, head]
                .iter()
                .filter(|part| !part.is_empty())
                .copied()
                .collect::<Vec<_>>()
                .join("::");
            let inner = &tree[open + 1..tree.rfind('}').unwrap_or(tree.len())];
            let mut depth = 0;
            let mut start = 0;
            for (i, c) in inner.char_indices() {
                match c {
                    '{' => depth += 1,
                    '}' => depth -= 1,
                    ',' if depth == 0 => {
                        expand(&base, &inner[start..i], out);
                        start = i + 1;
                    }
                    _ => {}
                }
            }
            expand(&base, &inner[start..], out);
            return;
        }
        if tree.is_empty() || tree == "self" || tree.ends_with('*') {
            return;
        }
        let (path, alias) = match tree.split_once(" as ") {
            Some((path, alias)) => (path.trim(), alias.trim()),
            None => (tree, tree.rsplit("::").next().unwrap_or(tree)),
        };
        let full = if prefix.is_empty() {
            path.to_string()
        } else {
            format!("{prefix}::{path}")
        };
        out.push((alias.to_string(), full));
    }
    let mut out = Vec::new();
    let mut rest = code;
    while let Some(at) = rest.find("use crate::") {
        let after = &rest[at + "use crate::".len()..];
        let Some(end) = after.find(';') else { break };
        expand("", &after[..end].replace('\n', " "), &mut out);
        rest = &after[end..];
    }
    out
}

struct Graph {
    /// `module::name` → body (same-named fns of one module are merged).
    bodies: BTreeMap<String, String>,
    /// fn name → the modules defining it.
    by_name: HashMap<String, Vec<String>>,
    /// module → (a name it imports → the path that name stands for).
    imports: HashMap<String, HashMap<String, Vec<String>>>,
}

impl Graph {
    fn of_app() -> Self {
        let root = crate_src("juggler-app");
        let mut files = Vec::new();
        rust_files(&root, &mut files);
        let mut bodies: BTreeMap<String, String> = BTreeMap::new();
        let mut by_name: HashMap<String, Vec<String>> = HashMap::new();
        let mut imported: HashMap<String, HashMap<String, Vec<String>>> = HashMap::new();
        for file in files {
            let module = module_of(&root, &file);
            let code = code_of(&std::fs::read_to_string(&file).unwrap());
            let names = imported.entry(module.clone()).or_default();
            for (name, path) in imports(&code) {
                names.insert(name, path.split("::").map(str::to_string).collect());
            }
            for (name, body) in functions(&code) {
                let key = format!("{module}::{name}");
                if !bodies.contains_key(&key) {
                    by_name.entry(name).or_default().push(module.clone());
                }
                bodies.entry(key).or_default().push_str(&body);
            }
        }
        Self {
            bodies,
            by_name,
            imports: imported,
        }
    }

    /// The functions a call resolves to: unqualified and `Self::` calls
    /// to the caller's module, `a::b::f(` to a module ending in `a/b`
    /// (or, for `module::Type::f(`, in `module`).
    fn resolve(&self, caller: &str, path: &[String], name: &str) -> Vec<String> {
        let Some(modules) = self.by_name.get(name) else {
            return Vec::new();
        };
        // `super::f(` is the module above the caller's file (a command in
        // `x/commands.rs` calling `super::f(` reaches `x::f`); an inline
        // `mod tests`' `super` is its own file, so with no hit above, the
        // rules below still apply.
        let supers = path.iter().take_while(|seg| *seg == "super").count();
        let above: Vec<&str> = caller.split('/').collect();
        if supers > 0 && supers < above.len() {
            let full = above[..above.len() - supers]
                .iter()
                .copied()
                .chain(path[supers..].iter().map(String::as_str))
                .collect::<Vec<_>>()
                .join("/");
            let hits: Vec<String> = modules
                .iter()
                .filter(|module| **module == full)
                .map(|module| format!("{module}::{name}"))
                .collect();
            if !hits.is_empty() {
                return hits;
            }
            // The module above re-exports a child's fn (`pub use
            // continue_to::continue_impl;`, 0.5.3's size-budget split).
            let children = self.within(&full, name);
            if !children.is_empty() {
                return children;
            }
        }
        let segments: Vec<&str> = path
            .iter()
            .map(String::as_str)
            .filter(|seg| !matches!(*seg, "crate" | "super" | "self"))
            .collect();
        let ends = |tail: &str| -> Vec<String> {
            modules
                .iter()
                .filter(|module| *module == tail || module.ends_with(&format!("/{tail}")))
                .map(|module| format!("{module}::{name}"))
                .collect()
        };
        if segments.is_empty() || segments == ["Self"] {
            let own: Vec<String> = modules
                .iter()
                .filter(|module| *module == caller)
                .map(|module| format!("{module}::{name}"))
                .collect();
            if !own.is_empty() || segments == ["Self"] {
                return own;
            }
            // A name the caller's file imports (`use crate::a::b::name;`).
            let caller_file = caller.split("::").next().unwrap_or(caller);
            if let Some(path) = self
                .imports
                .get(caller_file)
                .and_then(|names| names.get(name))
            {
                let (target, rest) = path.split_at(path.len() - 1);
                return self.resolve(caller, target, &rest[0]);
            }
            return own;
        }
        let tail = segments.join("/");
        let hits = ends(&tail);
        if !hits.is_empty() {
            return hits;
        }
        // A module re-exporting its child's fns (`pub use commands::*`).
        let children = self.within(&tail, name);
        if !children.is_empty() || segments.len() < 2 {
            return children;
        }
        ends(&segments[..segments.len() - 1].join("/"))
    }

    /// The fns named `name` in `module` or in a module under it (a
    /// parent that re-exports its children's items).
    fn within(&self, module: &str, name: &str) -> Vec<String> {
        self.by_name
            .get(name)
            .into_iter()
            .flatten()
            .filter(|candidate| {
                *candidate == module
                    || candidate.starts_with(&format!("{module}/"))
                    || candidate.contains(&format!("/{module}/"))
                    || candidate.ends_with(&format!("/{module}"))
            })
            .map(|candidate| format!("{candidate}::{name}"))
            .collect()
    }

    /// For every function: the kinds of signal it can reach.
    fn reach(&self) -> BTreeMap<String, BTreeSet<&'static str>> {
        let mut reach: BTreeMap<String, BTreeSet<&'static str>> = BTreeMap::new();
        let mut edges: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (key, body) in &self.bodies {
            let flat: String = body.chars().filter(|c| !c.is_whitespace()).collect();
            reach.insert(
                key.clone(),
                SINKS
                    .iter()
                    .filter(|(_, pattern)| flat.contains(pattern))
                    .map(|(kind, _)| *kind)
                    .collect(),
            );
            let caller = key.rsplit_once("::").unwrap().0;
            let targets = calls(body)
                .into_iter()
                .flat_map(|(path, name)| self.resolve(caller, &path, &name))
                .filter(|target| target != key)
                .collect();
            edges.insert(key.clone(), targets);
        }
        loop {
            let mut changed = false;
            for (key, targets) in &edges {
                let gained: BTreeSet<&'static str> = targets
                    .iter()
                    .flat_map(|target| reach[target].iter().copied())
                    .filter(|kind| !reach[key].contains(kind))
                    .collect();
                if !gained.is_empty() {
                    reach.get_mut(key).unwrap().extend(gained);
                    changed = true;
                }
            }
            if !changed {
                return reach;
            }
        }
    }
}

/// `(module path, command name)` for every registered Tauri command.
fn registered_commands() -> Vec<(String, String)> {
    let lib = std::fs::read_to_string(crate_src("juggler-app").join("lib.rs")).unwrap();
    lib.lines()
        .filter_map(|line| {
            let rest = line
                .trim()
                .strip_prefix("Read ")
                .or_else(|| line.trim().strip_prefix("Write "))?;
            let path = rest.trim().strip_suffix(',')?;
            let (module, name) = path.rsplit_once("::")?;
            Some((module.replace("::", "/"), name.to_string()))
        })
        .collect()
}

#[test]
fn the_app_never_uses_a_raw_signal() {
    let root = crate_src("juggler-app");
    let mut files = Vec::new();
    rust_files(&root, &mut files);
    let mut found = Vec::new();
    for file in &files {
        let text = without_comments(&std::fs::read_to_string(file).unwrap());
        for pattern in FORBIDDEN_IN_APP {
            if text.contains(pattern) {
                found.push(format!("{}: {pattern}", file.display()));
            }
        }
    }
    assert!(
        found.is_empty(),
        "raw signals outside the verified paths: {found:#?}"
    );
}

#[test]
fn every_signal_site_is_one_of_the_verified_paths() {
    let graph = Graph::of_app();
    let mut direct: BTreeMap<String, BTreeSet<&str>> = BTreeMap::new();
    for (key, body) in &graph.bodies {
        let flat: String = body.chars().filter(|c| !c.is_whitespace()).collect();
        for (kind, pattern) in SINKS {
            if flat.contains(pattern) {
                direct.entry(key.clone()).or_default().insert(kind);
            }
        }
    }
    let expected: BTreeMap<String, BTreeSet<&str>> = SINK_SITES
        .iter()
        .map(|(site, kind)| ((*site).to_string(), BTreeSet::from([*kind])))
        .collect();
    println!("[signal sites]");
    for (site, kinds) in &direct {
        println!("  {site}: {kinds:?}");
    }
    assert_eq!(
        direct, expected,
        "a function signals outside the reviewed list: route it through \
         features/kill::kill_execute_as (pids) or Supervisor::stop (a session)"
    );
}

#[test]
fn the_pid_ladder_runs_only_after_verify_and_audit() {
    let graph = Graph::of_app();
    let body = &graph.bodies["features/kill::kill_execute_as"];
    let at = |needle: &str| {
        body.find(needle)
            .unwrap_or_else(|| panic!("kill_execute_as lost `{needle}`"))
    };
    let machine = at("local_machine_id(");
    let verify = at("verify_kill_target(");
    let refusal = at("if !verified");
    let intent = at(".intent(");
    let ladder = at("terminate_group(");
    assert!(
        machine < verify && verify < refusal && refusal < intent && intent < ladder,
        "the order is: this Mac, identity, refusal, audit intent, then the ladder"
    );
    // The identity rule itself: pid + start time + exe + boot, from
    // the ledger row, this Mac only — never a bare pid.
    let rule = &graph.bodies["features/kill::verify_kill_target"];
    for needle in [
        "local_machine_id(",
        "verify_settling(",
        "verify_start_time(",
        "boot_id",
    ] {
        assert!(rule.contains(needle), "verify_kill_target lost `{needle}`");
    }
    // The tiers, the sheet and a paired Mac's clean all come here.
    let callers: BTreeSet<&String> = graph
        .bodies
        .iter()
        .filter(|(key, body)| {
            *key != "features/kill::kill_execute_as" && body.contains("kill_execute_as(")
        })
        .map(|(key, _)| key)
        .collect();
    let callers: Vec<&str> = callers.iter().map(|key| key.as_str()).collect();
    assert_eq!(
        callers,
        [
            "features/cleanup/sweep::auto_cleanup_sweep",
            "features/kill::kill_execute_audited",
            "link/here::clean_here",
        ],
        "every pid kill enters through the sheet, the opted-in tiers or a paired Mac's clean"
    );
}

/// D-41b and the coordinator's 2026-12-09 ruling: the stop of a leftover
/// of a session in the user's own app has exactly two callers: the user's
/// click (`user:observed`) and Tier 1 (`auto:tier-1`), never Tier 2; and
/// its ladder runs only after the identity check and the audit intent.
#[test]
fn the_observed_stop_runs_only_on_a_click_or_at_tier_1() {
    let graph = Graph::of_app();
    let flat = |body: &str| -> String {
        body.chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
            .replace("kill_execute_as(", "")
    };
    let callers: BTreeSet<&str> = graph
        .bodies
        .iter()
        .filter(|(key, body)| {
            *key != "features/processes/stop::execute_as" && flat(body).contains("execute_as(")
        })
        .map(|(key, _)| key.as_str())
        .collect();
    assert_eq!(
        callers,
        BTreeSet::from([
            "features/cleanup/observed::tidy",
            "features/processes/stop::execute",
        ]),
        "a leftover of a session in the user's own app is stopped only by a click or Tier 1"
    );
    let click = flat(&graph.bodies["features/processes/stop::execute"]);
    assert!(
        click.contains("ACTOR_OBSERVED"),
        "the click is user:observed"
    );
    let tier = flat(&graph.bodies["features/cleanup/observed::tidy"]);
    assert!(tier.contains("ACTOR_AUTO_TIER1"), "the rule is auto:tier-1");
    assert!(!tier.contains("ACTOR_AUTO_TIER2"), "never Tier 2");
    for needle in ["evaluate_tier(", "notice_window(", "stop::check("] {
        assert!(tier.contains(needle), "the rule lost `{needle}`");
    }
    let body = &graph.bodies["features/processes/stop::execute_as"];
    let at = |needle: &str| {
        body.find(needle)
            .unwrap_or_else(|| panic!("execute_as lost `{needle}`"))
    };
    assert!(
        at("check(") < at(".intent(") && at(".intent(") < at("terminate_group("),
        "the order is: identity, audit intent, then the ladder"
    );
}

#[test]
fn the_session_stop_checks_identity_before_any_signal() {
    let src = code_of(
        &std::fs::read_to_string(crate_src("juggler-supervisor").join("supervisor.rs")).unwrap(),
    );
    let fns: BTreeMap<String, String> = functions(&src).into_iter().collect();
    let stop = &fns["stop"];
    let targets = stop
        .find("stop_targets(")
        .expect("stop lost its identity guard");
    let first_signal = stop.find("send_terminate(").expect("stop sends TERM");
    assert!(
        targets < first_signal,
        "identity is read before the first TERM"
    );
    let guard_src = code_of(
        &std::fs::read_to_string(crate_src("juggler-supervisor").join("stop_guard.rs")).unwrap(),
    );
    let guard_fns: BTreeMap<String, String> = functions(&guard_src).into_iter().collect();
    let guard = &guard_fns["stop_targets"];
    assert!(
        guard.contains("verify_start_time("),
        "an adopted root's start time is verified"
    );
    assert!(
        guard.contains("Signal::Probe"),
        "a reaped child's number is checked before its group is signalled"
    );
}

#[test]
fn only_the_supervisor_seams_hold_raw_signals() {
    let root = crate_src("juggler-supervisor");
    let mut files = Vec::new();
    rust_files(&root, &mut files);
    let mut holders = BTreeSet::new();
    for file in &files {
        let text = without_comments(&std::fs::read_to_string(file).unwrap());
        if text.contains("nix::sys::signal") || text.contains("libc::kill") {
            holders.insert(module_of(&root, file));
        }
        assert!(
            !text.contains("stop_pid_ladder"),
            "the retired E410 ladder is back in {}",
            file.display()
        );
    }
    assert_eq!(
        holders,
        BTreeSet::from(["supervisor".to_string(), "tree".to_string()]),
        "raw signals live only in tree::signal_pid and the session stop"
    );
}

#[test]
fn every_signalling_command_is_listed_and_verified() {
    let graph = Graph::of_app();
    let reach = graph.reach();
    let mut signalling: BTreeMap<String, BTreeSet<&str>> = BTreeMap::new();
    for (module, name) in registered_commands() {
        // An inline `mod` lives in its parent's file.
        let mut scope = module.as_str();
        let mut defs = graph.within(scope, &name);
        while defs.is_empty() {
            let Some((parent, _)) = scope.rsplit_once('/') else {
                break;
            };
            scope = parent;
            defs = graph.within(scope, &name);
        }
        assert!(
            !defs.is_empty(),
            "registered command {module}::{name} not found in the source"
        );
        let kinds: BTreeSet<&str> = defs
            .iter()
            .flat_map(|key| reach[key].iter().copied())
            .collect();
        if !kinds.is_empty() {
            signalling.insert(name, kinds);
        }
    }
    println!("[commands that can send a signal]");
    for (command, kinds) in &signalling {
        println!("  {command}: {kinds:?}");
    }
    let expected: BTreeMap<String, BTreeSet<&str>> = SIGNALLING_COMMANDS
        .iter()
        .map(|(command, kinds)| ((*command).to_string(), kinds.iter().copied().collect()))
        .collect();
    assert_eq!(
        signalling, expected,
        "the commands that can signal changed: each must reach a signal only \
         through the verified ladder, the session stop or its own child"
    );
    // No registered command is the retired E410 stop.
    assert!(
        !registered_commands()
            .iter()
            .any(|(_, name)| name.starts_with("orphan_")),
        "the E410 orphan_* commands are retired"
    );
}

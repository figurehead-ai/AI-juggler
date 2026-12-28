//! AJ-E2307 (D-28 as amended by D-40): AI Juggler never answers a tool's
//! prompt by itself. The source holds one path to an answer: the
//! `runtime_answer` command, run by the user's click, through `answer_impl`
//! to the driver. No timer, rule, agent or default reaches it: nothing
//! else builds an answer command or calls the driver's answer, and the
//! agent bridge and the pools never touch the runtime.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// Each source file under `src/`, without its inline test module.
fn shipped() -> Vec<(String, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&root, &mut files);
    files
        .into_iter()
        .map(|path| {
            let text = std::fs::read_to_string(&path).unwrap();
            let text = text
                .split("\n#[cfg(test)]\nmod tests")
                .next()
                .unwrap()
                .to_owned();
            let rel = path
                .strip_prefix(&root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            (rel, text)
        })
        .collect()
}

#[path = "../build_support/dev_identity.rs"]
mod dev_identity;

fn files_with(needle: &str) -> Vec<String> {
    shipped()
        .into_iter()
        .filter(|(_, text)| text.contains(needle))
        .map(|(rel, _)| rel)
        .collect()
}

#[test]
fn only_the_users_click_reaches_an_answer() {
    assert_eq!(
        files_with("Command::Answer("),
        ["features/runtime/driver.rs"],
        "only the driver builds an answer command (from Driver::answer)"
    );
    assert_eq!(
        files_with(".answer(AskId("),
        ["features/runtime/commands.rs"],
        "only answer_impl calls the driver's answer"
    );
    assert!(
        files_with("runtime::commands::answer_impl").is_empty()
            && files_with("runtime::commands::*").is_empty(),
        "the runtime's answer_impl is reached only from its own IPC command"
    );
    let commands = shipped()
        .into_iter()
        .find(|(rel, _)| rel == "features/runtime/commands.rs")
        .unwrap()
        .1;
    let callers = commands.matches("answer_impl(").count();
    assert_eq!(callers, 2, "its definition and runtime_answer's one call");
    assert!(commands.contains("pub async fn runtime_answer("));
}

#[test]
fn agents_and_pools_never_reach_the_runtime() {
    for (rel, text) in shipped() {
        if rel.starts_with("features/agent_bridge/") || rel.starts_with("features/pools/") {
            // A tool hook's report may set its own session's state
            // (`runtime::reports::handle`); nothing else of the runtime.
            let other = text
                .replace("crate::features::runtime::reports::handle(", "")
                .contains("features::runtime");
            assert!(
                !other && !text.contains("state.runtime"),
                "{rel} reaches the runtime"
            );
        }
    }
    // The bridge program itself has no word for an answer.
    let bridge = Path::new(env!("CARGO_MANIFEST_DIR")).join("../juggler-agentbridge/src");
    let mut files = Vec::new();
    sources(&bridge, &mut files);
    for path in files {
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(
            !text.contains("runtime_answer") && !text.contains("AskAnswer"),
            "{} can answer a tool's prompt",
            path.display()
        );
    }
}

#[test]
fn no_launch_bypasses_a_tools_prompts() {
    // A driven or terminal launch never passes a bypass flag: the
    // adapters' specs are checked by the conformance kit; here, nothing in
    // the app adds one.
    for (rel, text) in shipped() {
        for bad in juggler_adapter::runtime::FORBIDDEN_ARGS {
            assert!(
                !text.contains(&format!("\"{bad}\"")),
                "{rel} names the bypass {bad}"
            );
        }
    }
}

/// The rc29 walk, D-28: Codex confirms the Open restricted the user chose
/// in AI Juggler ("Folder access … 1. Open restricted / 2. Quit") on
/// every launch. That screen asks the user at once; AI Juggler never
/// presses a key for them, a kept answer or not. The one path that writes
/// to a session's terminal is the user's own typing in it.
#[test]
fn a_kept_answer_never_sends_a_key_to_a_tools_screen() {
    assert_eq!(
        files_with(".write_input("),
        ["terminal.rs"],
        "only the user's typing (terminal_input) writes to a terminal"
    );
    let terminal = shipped()
        .into_iter()
        .find(|(rel, _)| rel == "terminal.rs")
        .unwrap()
        .1;
    assert_eq!(terminal.matches(".write_input(").count(), 1);
    // D-29 (rc31): the one other writer is a delivered message typed at
    // the tool's idle prompt, through `runtime::typed` alone.
    assert_eq!(
        files_with("terminal::type_prompt("),
        ["features/runtime/typed.rs"]
    );
    let typed = shipped()
        .into_iter()
        .find(|(rel, _)| rel.ends_with("typed.rs"))
        .unwrap()
        .1;
    assert!(typed.contains("at_its_prompt") && typed.contains("typed_prompt(text)"));
    assert!(
        files_with("screen_answer").is_empty() && files_with("users_answer").is_empty(),
        "no answer is built for a tool's screen"
    );
}

/// AJ-E3403 (D-28): only a user's gesture in AI Juggler sends. The
/// composer's one way in is the `reply_send` command, run by their Send
/// (or ⌘↩): nothing else calls the reply feature's `send_impl`, and the
/// reply feature types into a terminal only through `runtime::typed`
/// (never the terminal's writer), after its own check of the tool's
/// exact state (`terminal_ready`), with control characters taken out.
#[test]
fn only_the_users_send_reaches_a_session_from_the_composer() {
    assert_eq!(
        files_with("reply::send_impl").len() + files_with("super::send_impl(").len(),
        1,
        "only the reply_send command calls it"
    );
    let commands = shipped()
        .into_iter()
        .find(|(rel, _)| rel == "features/reply/commands.rs")
        .unwrap()
        .1;
    assert_eq!(commands.matches("send_impl(").count(), 1);
    assert!(commands.contains("pub async fn reply_send("));
    let reply = shipped()
        .into_iter()
        .find(|(rel, _)| rel == "features/reply/mod.rs")
        .unwrap()
        .1;
    for needle in [
        "write_input",
        "terminal::type_prompt",
        ".answer(",
        "Command::Answer",
    ] {
        assert!(!reply.contains(needle), "the composer never uses {needle}");
    }
    // Each typed send is preceded by its state check and its cleaning.
    assert_eq!(
        reply.matches("typed::type_turn(").count(),
        reply.matches("without_controls(text)").count()
    );
    let typed_at = reply.find("typed::type_turn(state, &id").unwrap();
    let checked_at = reply[..typed_at]
        .rfind("terminal_ready(state, &id)")
        .unwrap();
    assert!(
        checked_at < typed_at,
        "the state is checked again just before the keys go"
    );
}

fn file(rel: &str) -> String {
    shipped()
        .into_iter()
        .find(|(path, _)| path == rel)
        .unwrap_or_else(|| panic!("{rel} is shipped"))
        .1
}

fn sorted(mut files: Vec<String>) -> Vec<String> {
    files.sort();
    files.dedup();
    files
}

/// D-196's lab guard: every Dev-identity build (AI Juggler Dev, debug or
/// release-mode: its walks and hand checks on the real HOME) is
/// fail-closed: the one gate, first in the app's route, asks only the
/// lab's Apps, none without a list; the shipped editions' builds (Nightly,
/// Beta and Stable) compile none of it, so they have no seam and no env
/// read.
#[test]
fn a_dev_build_asks_only_the_lab_and_a_shipped_build_has_no_seam() {
    // Which builds are Dev: decided at build time by the same function
    // build.rs uses.
    use dev_identity::dev_identity;
    // Dev: a debug build, and a release-mode Dev build (no edition, or dev).
    assert!(dev_identity("debug", None));
    assert!(
        dev_identity("debug", Some("nightly")),
        "a debug build is always Dev"
    );
    assert!(dev_identity("release", None));
    assert!(dev_identity("release", Some("dev")));
    // Shipped: Main (beta and stable) and Nightly release builds: no seam.
    assert!(!dev_identity("release", Some("main")));
    assert!(!dev_identity("release", Some("nightly")));
    let build = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/build.rs")).unwrap();
    assert!(build.contains("if dev_identity::dev_identity(&profile, edition.as_deref()) {\n        println!(\"cargo::rustc-cfg=aij_dev_identity\");"));
    let notes = file("features/reports/notes.rs");
    assert_eq!(
        sorted(files_with("AIJ_NOTE_LAB_APPS")),
        ["features/reports/notes.rs"]
    );
    let module = notes
        .find("#[cfg(aij_dev_identity)]\npub(crate) mod dev_lab {")
        .expect("the lab list is a Dev-only module");
    let module_end = module + notes[module..].find("\n}\n").expect("the module ends");
    assert_eq!(notes.matches("std::env::var(").count(), 1);
    let read = notes.find("std::env::var(").unwrap();
    assert!(
        module < read && read < module_end,
        "the list is read only in the Dev-only module"
    );
    let route = notes
        .find("impl Asker for Live {\n    fn route(&self, state: &Arc<AppState>, row: &Row) -> Result<Route, Skip> {")
        .expect("the app's route");
    let gate = notes
        .find("#[cfg(aij_dev_identity)]\n        if !dev_lab::allows(row.app_id.as_deref()) {\n            return Err(Skip::Failed);")
        .expect("the gate is Dev-only and refuses");
    let first_code = route + notes[route..].find("if row.desktop").unwrap();
    assert!(
        route < gate && gate < first_code,
        "the gate comes before any route"
    );
    // The same guard on D-197's usage launch: a Dev build opens only the
    // lab's Claude app profiles; a shipped build's stand-in reads nothing.
    assert_eq!(
        sorted(files_with("AIJ_USAGE_LAB_APPS")),
        [
            "features/quota/app_launch.rs",
            "features/quota/app_launch_tests.rs"
        ]
    );
    let launch = file("features/quota/app_launch.rs");
    assert!(launch.contains("#[cfg(aij_dev_identity)]\nfn dev_lab_allows("));
    let shipped_fn = launch
        .find("#[cfg(not(aij_dev_identity))]\nconst fn dev_lab_allows(")
        .expect("a shipped build's stand-in");
    let shipped_end = shipped_fn + launch[shipped_fn..].find("\n}\n").unwrap();
    assert!(
        !launch[shipped_fn..shipped_end].contains("env::"),
        "a shipped build reads no list"
    );
    assert!(
        launch.contains("&& dev_lab_allows(place)"),
        "every profile it opens passes the gate"
    );
    assert_eq!(
        notes.matches("dev_lab::").count(),
        1,
        "the gate is the list's only use outside its module"
    );
}

/// D-196 (briefings §6): the one automatic send. Only a person's gesture
/// sends into a session (the composer's `reply_send`, a Deliver, a
/// runtime turn), and Bot's tools only draft (D-194); the single path
/// that sends by itself is Bot's progress note: `reports::notes` behind
/// its setting calls `reply::send_note`, which sends only the one fixed
/// question; a desktop session gets the same question through its
/// connector's wake. Nothing else reaches a session's input.
#[test]
fn the_progress_note_is_the_only_automatic_send() {
    // Only the report's notes call it, once, and only while the user's
    // setting is on.
    assert_eq!(
        sorted(files_with("send_note(")),
        ["features/reply/mod.rs", "features/reports/notes.rs"]
    );
    let notes = file("features/reports/notes.rs");
    assert_eq!(notes.matches("reply::send_note(").count(), 1);
    let gate = notes.find("if !on {").expect("the setting gates it");
    let asks = notes.find("asker.ask(").expect("it asks");
    assert!(gate < asks, "the setting is read before anything is asked");
    // It sends only the fixed question: it takes no text.
    let reply = file("features/reply/mod.rs");
    let at = reply.find("pub(crate) fn send_note(").unwrap();
    let body = &reply[at..];
    let body = &body[..body[1..].find("\npub").map_or(body.len(), |end| end + 1)];
    let signature: String = body[..body.find('{').unwrap()]
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert_eq!(
        signature,
        "pub(crate) fn send_note( state: &Arc<AppState>, session: &str, since: &str, ) -> Result<&'static str, String>",
        "it takes no text: the words are the fixed question's"
    );
    assert!(body.contains("note_turns::question(since)"));
    assert!(body.contains("sender: \"Bot\""));
    let typed = body.find("typed::type_turn(").unwrap();
    assert!(
        body[..typed].contains("terminal_ready(state, &id)"),
        "its state is checked again just before the keys go"
    );
    // The connector's wake carries it only for a note the report marked.
    let desktop = file("features/agent_bridge/desktop.rs");
    assert_eq!(desktop.matches("note_turns::question(").count(), 1);
    assert!(desktop.contains("state\n        .notes\n        .wake_due("));
    // Nothing else reaches a session's input.
    assert_eq!(
        sorted(
            files_with("driver.turn(")
                .into_iter()
                .chain(files_with(".turn(TurnInput"))
                .collect()
        ),
        [
            "features/messages/delivery.rs",
            "features/reply/mod.rs",
            "features/runtime/commands.rs",
        ],
        "a turn goes in only from a person's send or Deliver, or the note"
    );
    assert_eq!(
        sorted(files_with("type_turn(")),
        [
            "features/messages/delivery.rs",
            "features/reply/mod.rs",
            "features/runtime/typed.rs",
        ],
        "typed only from a person's send or Deliver, or the note"
    );
    // Bot and the AI features only draft: none reaches a send.
    for (rel, text) in shipped() {
        let drafts_only = rel.starts_with("features/bot/")
            || rel.starts_with("features/ai/")
            || (rel.starts_with("features/reports/") && rel != "features/reports/notes.rs");
        if !drafts_only {
            continue;
        }
        for needle in [
            "send_note(",
            "send_impl(",
            "driver.turn(",
            "type_turn(",
            "delivery::deliver",
            "write_input",
        ] {
            assert!(!text.contains(needle), "{rel} reaches a send: {needle}");
        }
    }
}

/// The body of `fn <name>(` in `text`, to its closing brace at column 0.
fn fn_body<'a>(text: &'a str, name: &str) -> &'a str {
    let at = text
        .find(&format!("fn {name}("))
        .unwrap_or_else(|| panic!("fn {name}"));
    let end = at + text[at..].find("\n}\n").expect("its end");
    &text[at..end]
}

/// `remember` and `forget` only draft, each in its own files, and none
/// of them reaches the store.
fn bots_memory_tools_only_draft() {
    // The tools only draft: no tool file writes (bot-tools also holds
    // this, path by path).
    // 0.5.11: forget has files of its own; it drafts the card that asks
    // (`ForgetAsk`) and, on the user's yes to it, the one `Forget`.
    let more = file("features/bot/tools/more.rs");
    let forget = file("features/bot/tools/forget.rs");
    let reply = file("features/bot/tools/forget_reply.rs");
    assert!(more.contains("ConfirmDraft::Remember {"), "remember drafts");
    assert!(
        forget.contains("ConfirmDraft::ForgetAsk {"),
        "forget asks first"
    );
    assert_eq!(
        forget.matches("ConfirmDraft::Forget {").count(),
        1,
        "forget drafts the deletion in one place, the user's yes"
    );
    for (name, tool) in [
        ("more.rs", &more),
        ("forget.rs", &forget),
        ("forget_reply.rs", &reply),
    ] {
        for needle in [".storage", "memory_writers", ".lock(", "memory::forget("] {
            assert!(!tool.contains(needle), "{name} reaches the store: {needle}");
        }
    }
}

/// 0.5.9 (AJ-E3873, the coordinator's ruling): Bot's one write, the way
/// the progress note is its one send. The user asked for memory that
/// lasts, kept at once with Edit and Undo (the guide). `remember` and
/// `forget` only draft (`ConfirmDraft`); after the run the turn applies
/// that draft to Bot's own memory store, and nothing else: no settings,
/// accounts, tasks, sessions or any other feature's state.
#[test]
fn bot_memory_is_bots_one_write_and_only_to_its_own_store() {
    bots_memory_tools_only_draft();
    // The draft is applied in one place, once the turn is kept.
    assert_eq!(
        sorted(files_with("kept_memory(")),
        ["features/bot/run_turn.rs"]
    );
    let turn = file("features/bot/run_turn.rs");
    assert_eq!(
        turn.matches("kept_memory(").count(),
        2,
        "defined and called once"
    );
    let apply = fn_body(&turn, "kept_memory");
    for call in [
        "super::memory::remember_name(",
        "super::memory::remember_lang(",
        // 0.5.11: the model's `remember` call carries its kind of memory
        // and the record it is about, so the turn applies it through
        // `remember_told` (plain `remember` is its no-kind form).
        "super::memory::remember_told(",
        "super::memory::forget(",
    ] {
        assert!(apply.contains(call), "it applies through {call}");
    }
    assert!(!apply.contains(".storage"), "it holds no store of its own");
    // And those write only Bot's memory: its store's records through the
    // memory writer and the store's write gate (the graph link is its own
    // memory's), or forget them (and from staged backups).
    let memory = file("features/bot/memory.rs");
    let gate = fn_body(&memory, "in_store");
    assert!(gate.contains("memory_writers") && gate.contains(".with_memory("));
    // The turn's remember writes through that one gate, and the no-kind
    // form is only that one with no kind.
    assert!(
        fn_body(&memory, "remember_told").contains("in_store("),
        "remember_told writes through in_store"
    );
    assert!(
        fn_body(&memory, "remember").contains("remember_told("),
        "remember is remember_told with no kind"
    );
    // AJ-E3871: a setup step the turn drafted is applied there too, as
    // the walk's one note (`setup:user`) through the same gate.
    assert!(apply.contains("super::setup_commands::apply("));
    let setup = file("features/bot/setup_commands.rs");
    assert!(fn_body(&setup, "keep").contains("super::memory::keep_note("));
    for needle in [
        ".settings(",
        ".accounts(",
        ".tasks(",
        ".pools(",
        "os_prompt",
    ] {
        assert!(!setup.contains(needle), "setup reaches {needle}");
    }
    // The user's name, their reply language and the setup walk each go
    // through that one gate, to their own key's note: the name and the
    // language by way of `told_and_kept`, which also sets their State.
    for keyed in ["told_and_kept", "keep_note"] {
        let body = fn_body(&memory, keyed);
        assert!(
            body.contains("in_store(state,") && body.contains("write_record("),
            "{keyed} writes through the memory gate"
        );
    }
    for told in ["remember_name", "remember_lang"] {
        assert!(
            fn_body(&memory, told).contains("told_and_kept("),
            "{told} writes through the memory gate"
        );
    }
    let write = fn_body(&memory, "write_record");
    assert!(write.contains("let store = storage.memory();"));
    assert!(write.contains("store.remember_linked(") && write.contains("store.remember(writer"));
    let forget = fn_body(&memory, "forget");
    assert!(forget.contains("crate::features::ai::memory::forget(state, key, &Actor::User)"));
    let ai = file("features/ai/memory/mod.rs");
    let erase = fn_body(&ai, "forget");
    assert!(erase.contains(".memory()\n        .forget_with_world("));
    for body in [gate, write, forget, erase] {
        for other in [
            ".settings(",
            "app_settings",
            ".accounts(",
            ".tasks(",
            ".sessions(",
            ".places(",
            ".pools(",
            ".messages(",
            ".chat(",
            "execute(",
            "settings_policy",
            "reply::",
        ] {
            assert!(!body.contains(other), "Bot's memory write reaches {other}");
        }
    }
}

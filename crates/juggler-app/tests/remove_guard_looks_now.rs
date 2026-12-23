//! 0.5.11: removing an Account (its copy's folder to the Trash) and
//! forgetting a project are refused while anything is open there, in
//! whichever App, by a look made as the guard checks, never the live
//! thread's last one: the user's own `claude` in a terminal, a Claude app
//! chat, a chat paused at its usage limit days ago (past the window's 200
//! newest), a Claude app running on the Account with no chat open, a chat
//! the index hasn't read yet; and when the chats haven't been read. A
//! closed chat keeps nothing. The check runs again right before the move
//! to the Trash, and a `claude` started between the two keeps the folder.
//!
//! End to end over the real code (the conversation index, the live
//! scanner, the running apps' look, the guards); only the process table
//! is scripted, and nothing looks at it but the guard. Each test runs as
//! a child on `HOME=<lab>` so nothing of this Mac's own is read.

// Test crates are pragmatic by policy (QUALITY.md §2).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::pedantic,
    clippy::print_stderr,
    reason = "a test"
)]
#![cfg(unix)]

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use juggler_adapter::AdapterRegistry;
use juggler_adapters::{CLAUDE_CODE_ID, ClaudeCodeAdapter};
use juggler_app::features::conversations::procs::{Proc, Table};
use juggler_app::features::conversations::scan::Os;
use juggler_app::manage::{self, CopyFolder, Mac};
use juggler_app::state::AppState;
use juggler_core::model::Timestamp;

const CHILD: &str = "AIJ_TEST_REMOVE_GUARD_CHILD";
const CLAUDE_APP: &str = "/Applications/Claude.app/Contents/MacOS/Claude";
const TERMINAL: &str = "/System/Applications/Utilities/Terminal.app/Contents/MacOS/Terminal";
const SESSION: &str = "0a1b2c3d-0000-4000-8000-0000000rg001";
const TITLE: &str = "Tidy the build script";
/// `Sat Oct 24 08:12:34 2026` UTC, the `claude` process's start (its pid
/// file's `procStart`).
const STARTED: i64 = 1_792_829_554;
const PROC_START: &str = "Sat Oct 24 08:12:34 2026";
/// High pids: never one a real process holds.
const TERMINAL_PID: u32 = 990_510;
const SHELL_PID: u32 = 990_511;
const CLAUDE_PID: u32 = 990_512;
const APP_PID: u32 = 990_520;
const HELPER_PID: u32 = 990_521;
const DAY_MS: i64 = 86_400_000;

/// The process table, as the test sets it between looks.
struct Scripted(RefCell<Table>);

impl Os for Scripted {
    fn table(&self) -> Table {
        self.0.borrow().clone()
    }
    fn some(&self, pids: &[u32]) -> Table {
        let table = self.0.borrow();
        pids.iter()
            .filter_map(|pid| table.get(pid).map(|p| (*pid, p.clone())))
            .collect()
    }
    fn open_files(&self, _pid: u32) -> Option<Vec<PathBuf>> {
        None
    }
}

fn put(table: &mut Table, pid: u32, ppid: u32, exe: &str, args: &[&str], start: i64) {
    table.insert(
        pid,
        Proc {
            pid,
            ppid: Some(ppid),
            exe: Some(PathBuf::from(exe)),
            args: args.iter().map(|a| (*a).to_owned()).collect(),
            start: Some(start),
        },
    );
}

fn write(path: &Path, body: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body).unwrap();
}

/// Runs this test again as a child on `HOME=<a new lab>` (the home is
/// read once per process); in the child, the lab. The child's `timing:`
/// lines are passed on.
fn in_a_lab(test: &str) -> Option<PathBuf> {
    if std::env::var_os(CHILD).is_some() {
        return Some(PathBuf::from(std::env::var_os("HOME").unwrap()));
    }
    let lab = tempfile::Builder::new()
        .prefix("aij-guard-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .unwrap();
    let output = Command::new(std::env::current_exe().unwrap())
        .args([test, "--exact", "--nocapture"])
        .env(CHILD, "1")
        .env("HOME", lab.path())
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    for line in stderr.lines().filter(|line| line.starts_with("timing:")) {
        eprintln!("{line}");
    }
    assert!(
        output.status.success(),
        "{}\n{stderr}",
        String::from_utf8_lossy(&output.stdout),
    );
    None
}

/// The lab: copy Account "Work" (its folder in AI Juggler's own data), a
/// repo, and the process table (launchd alone).
struct Lab {
    home: PathBuf,
    state: Arc<AppState>,
    account: String,
    folder: PathBuf,
    repo: PathBuf,
    os: Scripted,
}

impl Lab {
    fn new(home: PathBuf) -> Self {
        let home = home.canonicalize().unwrap();
        let mut registry = AdapterRegistry::new();
        registry.register(Arc::new(ClaudeCodeAdapter::with_bin(
            home.join("no-claude"),
        )));
        let state =
            Arc::new(AppState::init_with_registry(home.join("app-data"), registry).unwrap());
        let account =
            juggler_app::features::account::create_account(&state, CLAUDE_CODE_ID, "Work", None)
                .unwrap()
                .id;
        let folder = state.accounts_dir().join(CLAUDE_CODE_ID).join(&account);
        let repo = home.join("Dev/shop");
        std::fs::create_dir_all(&repo).unwrap();
        let mut table = Table::new();
        put(&mut table, 1, 0, "/sbin/launchd", &[], 0);
        Self {
            home,
            state,
            account,
            folder,
            repo,
            os: Scripted(RefCell::new(table)),
        }
    }

    /// A chat in the repo, `TITLE` first asked, its last line `ago_ms`
    /// ago, and `last` after it when given.
    fn chat(&self, id: &str, ago_ms: i64, last: Option<String>) {
        let cwd = self.repo.display().to_string();
        let at = chrono_like(Timestamp::now().millis() - ago_ms);
        let first = format!(
            r#"{{"parentUuid":null,"isSidechain":false,"userType":"external","cwd":"{cwd}","sessionId":"{id}","version":"2.1.296","type":"user","message":{{"role":"user","content":"{TITLE}"}},"uuid":"m-1","timestamp":"{at}"}}"#
        );
        let body = last.map_or_else(|| format!("{first}\n"), |last| format!("{first}\n{last}\n"));
        write(
            &self
                .folder
                .join(format!("projects/{}/{id}.jsonl", cwd.replace('/', "-"))),
            &body,
        );
    }

    /// Claude Code's pid file for [`SESSION`]: run by [`CLAUDE_PID`] from
    /// `entrypoint`.
    fn pid_file(&self, entrypoint: &str) {
        let cwd = self.repo.display().to_string();
        write(
            &self.folder.join(format!("sessions/{CLAUDE_PID}.json")),
            &format!(
                r#"{{"pid":{CLAUDE_PID},"sessionId":"{SESSION}","cwd":"{cwd}","status":"idle","procStart":"{PROC_START}","entrypoint":"{entrypoint}","kind":"interactive"}}"#
            ),
        );
    }

    /// `claude` running in a terminal (Terminal, its shell, `claude`).
    fn claude_in_a_terminal(&self) {
        self.in_a_terminal(&["claude"]);
    }

    /// `claude` with `args` running in a terminal.
    fn in_a_terminal(&self, args: &[&str]) {
        let mut table = self.os.0.borrow_mut();
        put(
            &mut table,
            TERMINAL_PID,
            1,
            TERMINAL,
            &[TERMINAL],
            STARTED - 100,
        );
        put(
            &mut table,
            SHELL_PID,
            TERMINAL_PID,
            "/bin/zsh",
            &["-zsh"],
            STARTED - 50,
        );
        let claude = self.home.join(".local/bin/claude");
        put(
            &mut table,
            CLAUDE_PID,
            SHELL_PID,
            claude.to_str().unwrap(),
            args,
            STARTED,
        );
    }

    /// The Claude app's profile folder.
    fn instance(&self) -> PathBuf {
        self.home
            .join("Library/Application Support/ClaudeProfiles/b-work")
    }

    /// The Claude app running on its profile, with `claude` under it when
    /// `with_claude`.
    fn claude_app(&self, with_claude: bool) {
        let instance = self.instance();
        std::fs::create_dir_all(&instance).unwrap();
        let flag = format!("--user-data-dir={}", instance.display());
        let mut table = self.os.0.borrow_mut();
        put(
            &mut table,
            APP_PID,
            1,
            CLAUDE_APP,
            &[CLAUDE_APP, &flag],
            STARTED - 100,
        );
        if !with_claude {
            return;
        }
        put(
            &mut table,
            HELPER_PID,
            APP_PID,
            "/Applications/Claude.app/Contents/Helpers/disclaimer",
            &[],
            STARTED - 50,
        );
        let exe = format!(
            "{}/claude-code/2.1/x/claude.app/Contents/MacOS/claude",
            instance.display()
        );
        put(
            &mut table,
            CLAUDE_PID,
            HELPER_PID,
            &exe,
            &["claude"],
            STARTED,
        );
    }

    /// The Mac the guards look at.
    fn mac(&self) -> Mac<'_> {
        Mac {
            os: &self.os,
            home: &self.home,
        }
    }

    /// Removes the Account with its folder to the Trash, `between` run
    /// between the first check and the second; the moves counted in
    /// `moved`.
    fn remove(&self, moved: &Cell<u32>, between: &dyn Fn()) -> Result<(), String> {
        self.remove_on(&self.mac(), moved, between)
    }

    /// [`Lab::remove`], looking at `mac`.
    fn remove_on(
        &self,
        mac: &Mac<'_>,
        moved: &Cell<u32>,
        between: &dyn Fn(),
    ) -> Result<(), String> {
        let trash = |_: &Path| {
            moved.set(moved.get() + 1);
            Ok(())
        };
        manage::account_remove_on(
            &self.state,
            &self.account,
            CopyFolder::Trash,
            &trash,
            mac,
            between,
        )
        .map(|_| ())
        .map_err(|error| error.wire().user_message)
    }

    /// Removing is refused: nothing moved, nothing removed. The words.
    fn refused(&self) -> String {
        let moved = Cell::new(0);
        let words = self.remove(&moved, &|| {}).unwrap_err();
        assert_eq!(moved.get(), 0, "{words}");
        assert!(!self.removed(), "{words}");
        words
    }

    fn removed(&self) -> bool {
        let id = juggler_core::model::AccountId::new(self.account.clone());
        self.state
            .storage
            .lock()
            .unwrap()
            .accounts()
            .is_removed(&id)
            .unwrap()
    }

    /// Forgets the repo's project.
    fn forget(&self) -> Result<(), String> {
        self.forget_on(&self.mac())
    }

    /// [`Lab::forget`], looking at `mac`.
    fn forget_on(&self, mac: &Mac<'_>) -> Result<(), String> {
        let id = {
            let storage = self.state.storage.lock().unwrap();
            storage.projects().ensure(&self.repo).unwrap().id
        };
        manage::project_forget_on(&self.state, id.as_str(), true, mac)
            .map_err(|error| error.wire().user_message)
    }
}

#[test]
fn the_users_own_terminal_chat_keeps_the_account_and_its_project() {
    let Some(home) = in_a_lab("the_users_own_terminal_chat_keeps_the_account_and_its_project")
    else {
        return;
    };
    let lab = Lab::new(home);
    lab.chat(SESSION, 60_000, None);
    lab.pid_file("cli");
    lab.claude_in_a_terminal();
    let started = std::time::Instant::now();
    let words = lab.refused();
    eprintln!(
        "timing: a refused removal, one check, scripted table {} ms",
        started.elapsed().as_millis()
    );
    assert!(
        words.starts_with(&format!("“Work” is still in use: “{TITLE}” in ")),
        "{words}"
    );
    assert!(
        words.ends_with("Close or finish it first, then remove the account"),
        "{words}"
    );
    let words = lab.forget().unwrap_err();
    assert!(
        words.starts_with(&format!("shop is still in use: “{TITLE}” in ")),
        "{words}"
    );
}

#[test]
fn a_claude_app_chat_keeps_the_account_and_its_project() {
    let Some(home) = in_a_lab("a_claude_app_chat_keeps_the_account_and_its_project") else {
        return;
    };
    let lab = Lab::new(home);
    lab.chat(SESSION, 60_000, None);
    lab.pid_file("claude-desktop");
    lab.claude_app(true);
    let words = lab.refused();
    assert!(words.contains(&format!("“{TITLE}” in Claude")), "{words}");
    let words = lab.forget().unwrap_err();
    assert!(words.contains(&format!("“{TITLE}” in Claude")), "{words}");
}

#[test]
fn a_chat_paused_at_its_limit_days_ago_keeps_them_past_the_200_newest() {
    let Some(home) = in_a_lab("a_chat_paused_at_its_limit_days_ago_keeps_them_past_the_200_newest")
    else {
        return;
    };
    let lab = Lab::new(home);
    // Paused at its weekly limit three days ago (Claude Code's own line for
    // it; every value invented), and 200 closed chats since.
    let at = chrono_like(Timestamp::now().millis() - 3 * DAY_MS);
    let limit = format!(
        r#"{{"isSidechain":false,"type":"assistant","sessionId":"{SESSION}","timestamp":"{at}","message":{{"role":"assistant","model":"<synthetic>","content":[{{"type":"text","text":"You've hit your weekly limit"}}]}},"error":"rate_limit","isApiErrorMessage":true,"quotaLimits":{{"rateLimitType":"seven_day","status":"rejected","resetsAt":1796572800}},"apiErrorParams":{{"rate_limit_info":{{"rateLimitType":"seven_day","status":"rejected","resetsAt":1796572800}}}}}}"#
    );
    lab.chat(SESSION, 3 * DAY_MS, Some(limit));
    for n in 0..200 {
        lab.chat(
            &format!("0a1b2c3d-0000-4000-8000-0000001{n:05}"),
            2 * DAY_MS,
            None,
        );
    }
    let words = lab.refused();
    assert!(words.contains("(paused at its usage limit)"), "{words}");
    let words = lab.forget().unwrap_err();
    assert!(words.contains("(paused at its usage limit)"), "{words}");
}

#[test]
fn a_claude_app_on_the_account_keeps_it_with_no_chat_open_and_no_look_before() {
    let Some(home) =
        in_a_lab("a_claude_app_on_the_account_keeps_it_with_no_chat_open_and_no_look_before")
    else {
        return;
    };
    let lab = Lab::new(home);
    // A Claude app profile on the Account (its sessions ran on it), running
    // now; nothing has looked at what runs before the guard does.
    let instance = lab.instance();
    let id = juggler_app::features::places::book::place_id("claude-app", Some(&instance));
    let place = juggler_app::features::places::book::KnownPlace {
        app_id: "claude-app".into(),
        name: "Claude".into(),
        instance: Some("b-work".into()),
        bundle: PathBuf::from("/Applications/Claude.app"),
        exe: PathBuf::from(CLAUDE_APP),
        given: Some(instance.clone()),
        instance_dir: Some(instance.clone()),
        account_id: Some(lab.account.clone()),
        conversations: Vec::new(),
        seen_ms: 1,
        keep_alive: false,
        paused: None,
        found: false,
        users: true,
        declined: false,
    };
    juggler_app::features::places::with_book(&lab.state, |book| {
        book.places.insert(id, place);
    })
    .unwrap();
    lab.claude_app(false);
    let words = lab.refused();
    assert!(
        words.contains(" is open. Close or finish it first"),
        "{words}"
    );
}

#[test]
fn a_chat_the_index_hasnt_read_keeps_the_account_and_stops_a_forget() {
    let Some(home) = in_a_lab("a_chat_the_index_hasnt_read_keeps_the_account_and_stops_a_forget")
    else {
        return;
    };
    let lab = Lab::new(home);
    // `claude` runs, its pid file written; no line of its transcript yet.
    lab.pid_file("cli");
    lab.claude_in_a_terminal();
    let words = lab.refused();
    assert!(words.contains("“a chat with no title yet” in "), "{words}");
    let words = lab.forget().unwrap_err();
    assert!(
        words.starts_with(
            "Couldn't check whether a chat is open in shop (AI Juggler is still reading your chats)"
        ),
        "{words}"
    );
}

#[test]
fn a_closed_chat_keeps_nothing() {
    let Some(home) = in_a_lab("a_closed_chat_keeps_nothing") else {
        return;
    };
    let lab = Lab::new(home);
    lab.chat(SESSION, 60_000, None);
    // Its pid file is left behind; no process runs it.
    lab.pid_file("cli");
    assert_eq!(lab.forget(), Ok(()));
    let moved = Cell::new(0);
    assert_eq!(lab.remove(&moved, &|| {}), Ok(()));
    assert_eq!(moved.get(), 1);
    assert!(lab.removed());
}

#[test]
fn chats_not_read_yet_keep_the_account_and_the_project() {
    let Some(home) = in_a_lab("chats_not_read_yet_keep_the_account_and_the_project") else {
        return;
    };
    let lab = Lab::new(home);
    lab.chat(SESSION, 60_000, None);
    // The app's background pass reads the chats, and hasn't yet.
    lab.state.conversations.read_in_background();
    assert_eq!(
        lab.refused(),
        "Couldn't check whether anything is open on “Work” (AI Juggler is still reading your chats), \
         so it stays. Try again in a moment"
    );
    let words = lab.forget().unwrap_err();
    assert!(
        words.starts_with("Couldn't check whether a chat is open in shop"),
        "{words}"
    );
}

#[test]
fn a_claude_started_between_the_checks_keeps_the_folder() {
    let Some(home) = in_a_lab("a_claude_started_between_the_checks_keeps_the_folder") else {
        return;
    };
    let lab = Lab::new(home);
    lab.chat(SESSION, 60_000, None);
    lab.pid_file("cli");
    let (moved, started) = (Cell::new(0), Cell::new(false));
    // The first check finds nothing; between it and the move, the user
    // starts `claude` on the chat. Nothing looks between but the guard.
    let words = lab
        .remove(&moved, &|| {
            lab.claude_in_a_terminal();
            started.set(true);
        })
        .unwrap_err();
    assert!(started.get());
    assert!(words.contains(&format!("“{TITLE}” in ")), "{words}");
    assert_eq!(moved.get(), 0);
    assert!(!lab.removed());
}

#[test]
fn a_check_on_this_mac_is_timed() {
    let Some(home) = in_a_lab("a_check_on_this_mac_is_timed") else {
        return;
    };
    // This Mac's own process table (the lab's home: none of its files),
    // nothing open on the Account: the guard's whole cost, both checks.
    let lab = Lab::new(home);
    std::fs::create_dir_all(&lab.folder).unwrap();
    let moved = Cell::new(0);
    let trash = |_: &Path| {
        moved.set(moved.get() + 1);
        Ok(())
    };
    let started = std::time::Instant::now();
    let removed = manage::account_remove_impl(&lab.state, &lab.account, CopyFolder::Trash, &trash);
    eprintln!(
        "timing: a removal on this Mac's process table, both checks {} ms",
        started.elapsed().as_millis()
    );
    assert!(removed.is_ok(), "{removed:?}");
    assert_eq!(moved.get(), 1);
}

/// The real Mac when its listing fails: an empty table, and it knows.
struct ListingFailed;

impl Os for ListingFailed {
    fn table(&self) -> Table {
        Table::new()
    }
    fn some(&self, _pids: &[u32]) -> Table {
        Table::new()
    }
    fn open_files(&self, _pid: u32) -> Option<Vec<PathBuf>> {
        None
    }
    fn blind(&self) -> bool {
        true
    }
}

#[test]
fn an_empty_look_at_this_mac_keeps_the_account_and_the_project() {
    let Some(home) = in_a_lab("an_empty_look_at_this_mac_keeps_the_account_and_the_project") else {
        return;
    };
    let lab = Lab::new(home);
    lab.chat(SESSION, 60_000, None);
    let mac = Mac {
        os: &ListingFailed,
        home: &lab.home,
    };
    let moved = Cell::new(0);
    assert_eq!(
        lab.remove_on(&mac, &moved, &|| {}).unwrap_err(),
        "Couldn't check whether anything is open on “Work” (what is open couldn't be read), \
         so it stays. Try again in a moment"
    );
    assert_eq!(moved.get(), 0);
    assert!(!lab.removed());
    assert_eq!(
        lab.forget_on(&mac).unwrap_err(),
        "Couldn't check whether a chat is open in shop (what is open couldn't be read), \
         so it stays. Try again in a moment"
    );
}

#[test]
fn a_chat_on_no_known_folder_keeps_the_account_and_stops_a_forget() {
    let Some(home) = in_a_lab("a_chat_on_no_known_folder_keeps_the_account_and_stops_a_forget")
    else {
        return;
    };
    let lab = Lab::new(home);
    lab.chat(SESSION, 60_000, None);
    // `claude --resume` runs with no pid file and no files listed: its
    // folder unknown, it could be this Account's.
    lab.in_a_terminal(&["claude", "--resume", SESSION]);
    assert_eq!(
        lab.refused(),
        "Couldn't check whether anything is open on “Work” (what is open couldn't be read), \
         so it stays. Try again in a moment"
    );
    assert_eq!(
        lab.forget().unwrap_err(),
        "Couldn't check whether a chat is open in shop (AI Juggler is still reading your chats), \
         so it stays. Try again in a moment"
    );
}

/// `ms` as a transcript writes its time (`2026-11-21T09:00:00.000Z`).
fn chrono_like(ms: i64) -> String {
    let secs = ms.div_euclid(1000);
    let days = secs.div_euclid(86_400);
    let rest = secs.rem_euclid(86_400);
    // Civil date from days since 1970 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
        rest / 3600,
        (rest % 3600) / 60,
        rest % 60,
        ms.rem_euclid(1000)
    )
}

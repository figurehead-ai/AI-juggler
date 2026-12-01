//! Go to it over a scripted Mac: each outcome, no prompt without the
//! setting, and "forward" only once the app is frontmost.

use std::sync::Mutex;

use juggler_adapter::live::HostApp;

use super::*;

#[derive(Default)]
struct FakeMac {
    gone: bool,
    refused: bool,
    /// 0.3.8: it runs on, but lost the window server (macOS restarted its
    /// display): no app macOS knows, and older than the login session.
    lost: bool,
    restarted: bool,
    /// macOS takes the request, and another app stays in front.
    behind: bool,
    /// AI Juggler wasn't the active app when it asked.
    not_in_front: bool,
    front: Mutex<Option<u32>>,
    windows: Option<(usize, usize)>,
    /// How sending an app its own link goes (`None`: `Failed`).
    link: Option<LinkSent>,
    log: Mutex<Vec<String>>,
    /// 0.5.4 H30: the App each link went to (the host registry's id).
    to_apps: Mutex<Vec<String>>,
}

impl FakeMac {
    fn log(&self) -> Vec<String> {
        self.log.lock().unwrap().clone()
    }
}

impl Front for FakeMac {
    fn request(&self, pid: u32) -> Request {
        self.log.lock().unwrap().push(format!("activate {pid}"));
        if self.lost {
            return Request::Gone;
        }
        if self.refused {
            return Request::Refused;
        }
        if !self.behind {
            *self.front.lock().unwrap() = Some(pid);
        }
        Request::Asked {
            in_front: !self.not_in_front,
        }
    }

    fn frontmost(&self) -> Option<u32> {
        // AI Juggler (pid 1) until the target comes forward.
        Some(self.front.lock().unwrap().unwrap_or(1))
    }

    fn pause(&self, _span: Duration) {}
}

impl Desktop for FakeMac {
    fn start_of(&self, pid: u32) -> Option<i64> {
        (!self.gone).then_some(i64::from(pid) + if self.restarted { 999 } else { 0 })
    }

    fn detached(&self, _pid: u32, _start: Option<i64>) -> bool {
        self.lost
    }

    fn open_link(&self, link: &str) -> bool {
        self.log.lock().unwrap().push(format!("open {link}"));
        true
    }

    fn open_folder(&self, command: &str, folder: &Path) -> bool {
        self.log
            .lock()
            .unwrap()
            .push(format!("run {command} {}", folder.display()));
        true
    }

    fn osascript(&self, source: &str) -> Result<String, String> {
        self.log.lock().unwrap().push("osascript".to_owned());
        if source.contains("System Events") {
            let (all, minimised) = self.windows.ok_or("no")?;
            return Ok(format!("{all},{minimised}"));
        }
        Ok("ok".to_owned())
    }

    fn tty(&self, _pid: u32) -> Option<String> {
        Some("/dev/ttys003".to_owned())
    }

    fn send_link_to(&self, app: &str, pid: u32, link: &str, may_ask: bool) -> LinkSent {
        self.to_apps.lock().unwrap().push(app.to_owned());
        self.log.lock().unwrap().push(format!(
            "send {pid} {link}{}",
            if may_ask { " (may ask)" } else { "" }
        ));
        match (self.link, may_ask) {
            (Some(LinkSent::NeedsConsent), true) => LinkSent::Sent,
            (Some(sent), _) => sent,
            (None, _) => LinkSent::Failed,
        }
    }
}

fn hosts() -> HostRegistry {
    let mut apps = juggler_adapters::claude_live::host_apps();
    apps.extend(juggler_adapters::codex_live::host_apps());
    HostRegistry::new(apps)
}

fn target(
    app_id: Option<&str>,
    name: &str,
    kind: Option<HostKind>,
    instance: Option<&str>,
) -> Target {
    Target {
        session_id: "019a1b2c-3d4e-7f80-9a1b-2c3d4e5f6a7b".to_owned(),
        cwd: Some(PathBuf::from("/Users/you/Dev/my app")),
        place: Place {
            pid: 12,
            start: Some(1),
            host: Some(Host {
                app_id: app_id.map(str::to_owned),
                name: name.to_owned(),
                shown: name.to_owned(),
                kind,
                pid: 10,
                start: Some(10),
                instance_dir: None,
                instance: instance.map(str::to_owned),
            }),
            profile: None,
            app_session: None,
        },
    }
}

fn claude() -> Target {
    target(
        Some("claude-app"),
        "Claude",
        Some(HostKind::Desktop),
        Some("Work"),
    )
}

#[test]
fn a_claude_instance_comes_forward_by_its_process_and_says_where_to_look() {
    let mac = FakeMac::default();
    let done = go(&claude(), &hosts(), &mac, Gates::default());
    assert_eq!(
        done.outcome,
        "Brought Claude · Work forward; pick the session in its sidebar"
    );
    assert_eq!(done.reached, "app");
    assert_eq!(
        mac.log(),
        ["activate 10"],
        "by pid, and nothing else: no prompt"
    );
}

#[test]
fn window_counts_and_minimised_need_window_focus_turned_on() {
    let gates = Gates {
        windows: true,
        tabs: false,
        links_may_ask: false,
    };
    let three = FakeMac {
        windows: Some((3, 1)),
        ..FakeMac::default()
    };
    assert_eq!(
        go(&claude(), &hosts(), &three, gates).outcome,
        "Brought Claude · Work forward (3 windows); pick the session in its sidebar"
    );
    let minimised = FakeMac {
        windows: Some((1, 1)),
        ..FakeMac::default()
    };
    assert_eq!(
        go(&claude(), &hosts(), &minimised, gates).outcome,
        "Claude · Work is minimised — click it in the Dock"
    );
    // Off: System Events is never asked.
    let off = FakeMac {
        windows: Some((3, 1)),
        ..FakeMac::default()
    };
    let _ = go(&claude(), &hosts(), &off, Gates::default());
    assert!(!off.log().iter().any(|line| line == "osascript"));
}

#[test]
fn a_codex_thread_opens_by_its_link() {
    let mac = FakeMac::default();
    let done = go(
        &target(Some("codex-app"), "ChatGPT", Some(HostKind::Desktop), None),
        &hosts(),
        &mac,
        Gates::default(),
    );
    assert_eq!(done.outcome, "Opened the thread in ChatGPT");
    assert_eq!(done.reached, "thread");
    assert_eq!(
        mac.log(),
        [
            "activate 10",
            "open codex://threads/019a1b2c-3d4e-7f80-9a1b-2c3d4e5f6a7b"
        ]
    );
}

#[test]
fn an_editor_opens_the_folder_and_never_an_extension_link() {
    let mac = FakeMac::default();
    let done = go(
        &target(Some("cursor"), "Cursor", Some(HostKind::Editor), None),
        &hosts(),
        &mac,
        Gates::default(),
    );
    assert_eq!(done.outcome, "Opened my app in Cursor");
    assert_eq!(
        mac.log(),
        ["activate 10", "open cursor://file//Users/you/Dev/my%20app"]
    );
    let code = FakeMac::default();
    let _ = go(
        &target(
            Some("vscode"),
            "Visual Studio Code",
            Some(HostKind::Editor),
            None,
        ),
        &hosts(),
        &code,
        Gates::default(),
    );
    assert_eq!(
        code.log(),
        ["activate 10", "run code /Users/you/Dev/my app"]
    );
    assert!(!code.log().iter().any(|line| line.contains("vscode://")));
}

#[test]
fn a_terminal_tab_is_selected_only_when_tabs_are_on() {
    let off = FakeMac::default();
    let done = go(
        &target(Some("terminal"), "Terminal", Some(HostKind::Terminal), None),
        &hosts(),
        &off,
        Gates::default(),
    );
    assert_eq!(
        done.outcome,
        "Brought Terminal forward; the session is in one of its tabs"
    );
    assert_eq!(
        off.log(),
        ["activate 10"],
        "no AppleScript without the setting"
    );
    let on = FakeMac::default();
    let done = go(
        &target(Some("terminal"), "Terminal", Some(HostKind::Terminal), None),
        &hosts(),
        &on,
        Gates {
            windows: false,
            tabs: true,
            links_may_ask: false,
        },
    );
    assert_eq!(
        done.outcome,
        "Brought Terminal forward and selected its tab"
    );
    assert_eq!(done.reached, "tab");
}

#[test]
fn a_gone_reused_or_refused_app_says_so() {
    let gone = FakeMac {
        gone: true,
        ..FakeMac::default()
    };
    assert_eq!(
        go(&claude(), &hosts(), &gone, Gates::default()).outcome,
        "Claude · Work isn't open now"
    );
    assert!(gone.log().is_empty());
    let reused = FakeMac {
        restarted: true,
        ..FakeMac::default()
    };
    assert_eq!(
        go(&claude(), &hosts(), &reused, Gates::default()).outcome,
        "Claude · Work isn't open now",
        "a reused pid is never brought forward"
    );
    assert!(reused.log().is_empty());
    let refused = FakeMac {
        refused: true,
        ..FakeMac::default()
    };
    assert_eq!(
        go(&claude(), &hosts(), &refused, Gates::default()).reached,
        "none"
    );
    let mut nowhere = claude();
    nowhere.place.host = None;
    assert_eq!(
        go(&nowhere, &hosts(), &FakeMac::default(), Gates::default()).reached,
        "none"
    );
}

/// 0.3.8: a Claude profile that outlived a restart of macOS's display
/// runs on with no window: Go to it and Open say so and name the place to
/// restart; an app that's merely gone, or isn't a desktop app, never
/// offers a restart.
#[test]
fn an_app_that_lost_its_window_offers_a_restart_of_that_place() {
    let lost = FakeMac {
        lost: true,
        ..FakeMac::default()
    };
    let mut profile = claude();
    if let Some(host) = profile.place.host.as_mut() {
        host.instance_dir = Some(PathBuf::from("/Users/you/Profiles/b-work"));
    }
    let said = go(&profile, &hosts(), &lost, Gates::default());
    assert_eq!(
        said.outcome,
        "Claude · Work lost its window when the system restarted the display. Restart it?"
    );
    assert_eq!(said.reached, "lost");
    assert_eq!(
        said.place_id,
        // The place's id as the book keys it (0.4: `app:<app>:<folder>`).
        Some(crate::features::places::book::place_id(
            "claude-app",
            Some(std::path::Path::new("/Users/you/Profiles/b-work"))
        ))
    );
    assert_eq!(lost.log(), ["activate 10"], "nothing else is tried");
    let host = profile.place.host.clone().unwrap();
    assert_eq!(bring_forward(&host, &lost).reached, "lost");
    // A terminal isn't an app AI Juggler restarts.
    let terminal = target(Some("terminal"), "Terminal", Some(HostKind::Terminal), None);
    let said = go(&terminal, &hosts(), &lost, Gates::default());
    assert_eq!(said.reached, "none");
    assert_eq!(said.place_id, None);
}

#[test]
fn a_slow_step_answers_within_the_limit() {
    let answer = within(Duration::from_millis(50), || {
        // poll: a slow step stood in for, bounded at 400 ms.
        std::thread::sleep(Duration::from_millis(400));
        1
    });
    assert_eq!(answer, None);
    assert_eq!(within(LIMIT, || 2), Some(2));
}

/// 0.4.6 (the rc3c walk): "Open in Claude app" on a closed profile said
/// "Starting … the session opens once it's up" and nothing after, even
/// once the app had quit: what it did came after the limit and was lost.
/// Now that answer reaches the window under the pending answer's ticket.
#[test]
fn an_answer_after_the_limit_reaches_the_window_under_the_pending_ones_ticket() {
    let told: Arc<Mutex<Vec<GoToOutcomeInfo>>> = Arc::default();
    let heard = Arc::clone(&told);
    let late: Late = Arc::new(move |answer| heard.lock().unwrap().push(answer));
    let pending = || {
        outcome(
            "Starting Claude app · Work… the session opens once it's up".to_owned(),
            "pending",
        )
    };
    let said = answer_within(
        Duration::from_millis(50),
        pending(),
        Some(Arc::clone(&late)),
        || {
            // poll: a start stood in for, bounded at 300 ms.
            std::thread::sleep(Duration::from_millis(300));
            outcome(
                "Opened the session in Claude app · Work".to_owned(),
                "thread",
            )
        },
    );
    assert_eq!(said.reached, "pending");
    let ticket = said
        .ticket
        .clone()
        .expect("a pending answer the window can wait on");
    // poll: the start's end, bounded at 3 s.
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    while told.lock().unwrap().is_empty() && std::time::Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    let told = told.lock().unwrap();
    assert_eq!(told.len(), 1, "told once");
    assert_eq!(told[0].reached, "thread");
    assert_eq!(told[0].ticket.as_deref(), Some(ticket.as_str()));
    // In time: the answer itself, no ticket, nothing told later.
    let quick = answer_within(LIMIT, pending(), Some(late), || {
        outcome("Focused window".to_owned(), "app")
    });
    assert_eq!((quick.reached.as_str(), quick.ticket), ("app", None));
    // Nowhere to tell it: as `within`, the pending answer, no ticket.
    let alone = answer_within(Duration::from_millis(20), pending(), None, || {
        std::thread::sleep(Duration::from_millis(100));
        outcome("Opened".to_owned(), "thread")
    });
    assert_eq!((alone.reached.as_str(), alone.ticket), ("pending", None));
    // Two pending answers never share a ticket.
    let other = answer_within(Duration::ZERO, pending(), Some(Arc::new(|_| {})), || {
        std::thread::sleep(Duration::from_millis(50));
        outcome("Opened".to_owned(), "thread")
    });
    assert_ne!(other.ticket.as_deref(), Some(ticket.as_str()));
}

#[test]
fn a_places_open_brings_its_running_app_forward_and_never_a_reused_pid() {
    let place = target(
        Some("claude-app"),
        "Claude",
        Some(HostKind::Desktop),
        Some("b-work"),
    )
    .place;
    let host = place.host.unwrap();
    let mac = FakeMac::default();
    let said = bring_forward(&host, &mac);
    assert_eq!(said.reached, "app");
    assert_eq!(said.outcome, "Brought Claude · b-work forward");
    assert_eq!(mac.log(), vec!["activate 10".to_owned()]);
    // The app quit and its pid went to another process: nothing is touched.
    let reused = FakeMac {
        restarted: true,
        ..FakeMac::default()
    };
    let said = bring_forward(&host, &reused);
    assert_eq!(said.reached, "none");
    assert!(reused.log().is_empty(), "never activates another process");
    let refused = FakeMac {
        refused: true,
        ..FakeMac::default()
    };
    assert!(
        bring_forward(&host, &refused)
            .outcome
            .contains("Click it in the Dock")
    );
    // Asked, and another app stayed in front: never "Brought … forward".
    let behind = FakeMac {
        behind: true,
        ..FakeMac::default()
    };
    let said = bring_forward(&host, &behind);
    assert_eq!(
        said.outcome,
        "macOS didn't bring Claude · b-work forward. Click it in the Dock"
    );
    assert_eq!(said.reached, "none");
}

#[test]
fn an_app_that_stays_behind_is_never_said_to_be_forward() {
    let behind = FakeMac {
        behind: true,
        ..FakeMac::default()
    };
    let said = go(&claude(), &hosts(), &behind, Gates::default());
    assert_eq!(
        said.outcome,
        "macOS didn't bring Claude · Work forward. Click it in the Dock"
    );
    assert_eq!(said.reached, "none");
    // The reason, when it's known: AI Juggler had nothing to hand over.
    let not_in_front = FakeMac {
        behind: true,
        not_in_front: true,
        ..FakeMac::default()
    };
    assert_eq!(
        go(&claude(), &hosts(), &not_in_front, Gates::default()).outcome,
        "macOS didn't bring Claude · Work forward: AI Juggler wasn't in front. Click it in the Dock"
    );
    // A request that came forward anyway is forward, with or without it.
    let lucky = FakeMac {
        not_in_front: true,
        ..FakeMac::default()
    };
    assert_eq!(
        go(&claude(), &hosts(), &lucky, Gates::default()).outcome,
        "Brought Claude · Work forward; pick the session in its sidebar"
    );
}

#[test]
fn a_codex_thread_that_opened_behind_says_both() {
    let behind = FakeMac {
        behind: true,
        ..FakeMac::default()
    };
    let said = go(
        &target(Some("codex-app"), "ChatGPT", Some(HostKind::Desktop), None),
        &hosts(),
        &behind,
        Gates::default(),
    );
    assert_eq!(
        said.outcome,
        "Opened the thread in ChatGPT, but macOS didn't bring it forward. Click it in the Dock"
    );
    assert_eq!(said.reached, "thread");
    // A terminal's tab: selected, and the terminal still behind.
    let tab = go(
        &target(Some("terminal"), "Terminal", Some(HostKind::Terminal), None),
        &hosts(),
        &FakeMac {
            behind: true,
            ..FakeMac::default()
        },
        Gates {
            windows: false,
            tabs: true,
            links_may_ask: false,
        },
    );
    assert_eq!(
        tab.outcome,
        "Selected its tab in Terminal, but macOS didn't bring it forward. Click it in the Dock"
    );
}

#[test]
fn the_registry_has_no_extension_session_link() {
    let registry = hosts();
    let vscode: &HostApp = registry.by_id("vscode").unwrap();
    assert!(vscode.thread_link.is_none());
    assert!(vscode.folder_link.is_none());
}

/// A Claude app session the app recorded, in the Work profile.
fn claude_session() -> Target {
    let mut target = claude();
    target.place.app_session = Some("local_9f1c2a3b-4d5e-6f70-8192-a3b4c5d6e7f8".to_owned());
    target
}

#[test]
fn a_claude_app_session_opens_itself_by_its_own_link_sent_to_its_profile_alone() {
    let mac = FakeMac {
        link: Some(LinkSent::Sent),
        ..FakeMac::default()
    };
    let done = go(&claude_session(), &hosts(), &mac, Gates::default());
    assert_eq!(done.outcome, "Opened the session in Claude · Work");
    assert_eq!(done.reached, "thread");
    assert_eq!(
        mac.log(),
        [
            "activate 10",
            "send 10 claude://claude.ai/epitaxy/local_9f1c2a3b-4d5e-6f70-8192-a3b4c5d6e7f8"
        ],
        "forward first, then the link to that profile's own process (pid 10), never `open`"
    );
}

#[test]
fn going_to_it_never_lets_macos_ask_and_says_one_click_more_will() {
    let mac = FakeMac {
        link: Some(LinkSent::NeedsConsent),
        ..FakeMac::default()
    };
    let done = go(&claude_session(), &hosts(), &mac, Gates::default());
    assert_eq!(done.reached, "consent");
    assert!(
        done.outcome
            .starts_with("Brought Claude · Work forward. To open the session itself"),
        "{}",
        done.outcome
    );
    assert!(!mac.log().iter().any(|line| line.contains("may ask")));
    // The user's own "Open the session itself": macOS may ask, once.
    let again = FakeMac {
        link: Some(LinkSent::NeedsConsent),
        ..FakeMac::default()
    };
    let gates = Gates {
        links_may_ask: true,
        ..Gates::default()
    };
    let done = go(&claude_session(), &hosts(), &again, gates);
    assert_eq!(done.reached, "thread");
    assert!(again.log().iter().any(|line| line.ends_with("(may ask)")));
}

/// 0.5.4 H30: Go to it's link carries the App it goes to, so the sheet
/// before it ("Open the session itself", the click that may ask) names
/// that app, never "the app".
#[test]
fn go_to_it_s_link_names_the_app_it_goes_to() {
    let mac = FakeMac {
        link: Some(LinkSent::NeedsConsent),
        ..FakeMac::default()
    };
    let gates = Gates {
        links_may_ask: true,
        ..Gates::default()
    };
    assert_eq!(
        go(&claude_session(), &hosts(), &mac, gates).reached,
        "thread"
    );
    let apps = mac.to_apps.lock().unwrap().clone();
    assert_eq!(apps, ["claude-app"]);
    let kind = crate::os_prompts::app_link_prompt(&apps[0]).kind;
    assert!(
        matches!(kind, juggler_platform::os_prompt::Kind::Automation(target) if target.name == "Claude"),
        "{kind:?}"
    );
}

#[test]
fn a_refused_link_says_where_to_allow_it_and_an_unrecorded_session_keeps_the_sidebar_words() {
    let denied = FakeMac {
        link: Some(LinkSent::Denied),
        ..FakeMac::default()
    };
    let done = go(&claude_session(), &hosts(), &denied, Gates::default());
    assert_eq!(done.reached, "app");
    assert!(
        done.outcome.contains("Privacy & Security › Automation"),
        "{}",
        done.outcome
    );
    // No record of it in the app (its own id unknown): no link at all.
    let mac = FakeMac {
        link: Some(LinkSent::Sent),
        ..FakeMac::default()
    };
    let done = go(&claude(), &hosts(), &mac, Gates::default());
    assert_eq!(done.reached, "app");
    assert_eq!(mac.log(), ["activate 10"]);
}

#[test]
fn an_app_id_that_isnt_plain_is_never_put_in_a_link() {
    let mut target = claude_session();
    target.place.app_session = Some("local_x&other=1".to_owned());
    let mac = FakeMac {
        link: Some(LinkSent::Sent),
        ..FakeMac::default()
    };
    let done = go(&target, &hosts(), &mac, Gates::default());
    assert_eq!(done.reached, "app");
    assert!(!mac.log().iter().any(|line| line.starts_with("send")));
}

#[test]
fn each_script_waits_on_its_own_apps_prompt() {
    // AJ-E1548 (AJ-E1547's last routes): the tab scripts ask about
    // Terminal or iTerm, every other script about System Events.
    use crate::os_prompts::registry::{ITERM, SYSTEM_EVENTS, TERMINAL};
    let hosts = include_str!("../hosts.json");
    assert!(hosts.contains("tell application \\\"Terminal\\\""));
    assert!(hosts.contains("tell application \\\"iTerm2\\\""));
    assert_eq!(
        script_prompt("tell application \"Terminal\"\nend tell").id,
        TERMINAL.id
    );
    assert_eq!(
        script_prompt("tell application \"iTerm2\"\nend tell").id,
        ITERM.id
    );
    assert_eq!(
        script_prompt("tell application \"System Events\" to count windows").id,
        SYSTEM_EVENTS.id
    );
}

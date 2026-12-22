//! Desktop hand-offs over a real app state and a scripted system.

use std::sync::Mutex;

use super::*;
use crate::features::places::book;

const SESSION: &str = "a71cc8f5-72e1-4195-8797-e07e3801b771";

/// A profile of the Claude app under `root`, remembered on `account`.
fn state_with_profile(root: &Path, account: Option<&str>) -> (Arc<AppState>, String, PathBuf) {
    let state = crate::features::places::fakes::on_made_up_mac(
        AppState::init(root.join("data")).unwrap(),
        root,
    );
    let (id, _, profile) =
        crate::features::places::remember_test_profile(&state, root, "b-lab", account);
    (state, id, profile)
}

/// The system: a profile that runs from the start or once started, and
/// that records a session it was sent when `records` is set.
#[derive(Default)]
struct Scripted {
    pid: Mutex<Option<u32>>,
    /// 0.3.8: the running one lost its window.
    lost: bool,
    started: Mutex<u32>,
    sent: Mutex<Vec<(u32, String)>>,
    /// 0.5.4 H30: the App each link went to (the host registry's id).
    to_apps: Mutex<Vec<String>>,
    records: Option<PathBuf>,
    /// 0.4.1: the app misses this many links first (it wasn't ready).
    misses: u32,
}

impl System for Scripted {
    fn running(&self, _: &Arc<AppState>, _: &str) -> Option<Running> {
        self.pid.lock().unwrap().map(|pid| Running {
            pid,
            lost: self.lost,
        })
    }
    fn start(&self, _: &Arc<AppState>, _: &KnownPlace) -> Result<(), String> {
        *self.started.lock().unwrap() += 1;
        *self.pid.lock().unwrap() = Some(77);
        Ok(())
    }
    fn send(&self, app: &str, pid: u32, link: &str) -> Result<(), String> {
        self.to_apps.lock().unwrap().push(app.to_owned());
        let mut sent = self.sent.lock().unwrap();
        sent.push((pid, link.to_owned()));
        let missed = u32::try_from(sent.len()).unwrap() <= self.misses;
        if let Some(records) = self.records.as_ref().filter(|_| !missed) {
            let below = records.join("account").join("org");
            std::fs::create_dir_all(&below).unwrap();
            std::fs::write(below.join(format!("local_{SESSION}.json")), "{}").unwrap();
        }
        Ok(())
    }
}

/// Short waits, for the tests whose wait runs out.
fn quick() -> Waits {
    Waits {
        start: Duration::from_millis(200),
        arrive: Duration::from_millis(200),
        resend: Duration::from_millis(40),
        every: Duration::from_millis(10),
    }
}

/// For the tests whose profile does take the session: each link is given
/// 40 ms, as in [`quick`], but the whole wait is the app's own. How many
/// links go out depends only on when the scripted profile records the
/// session (it records it as a link arrives), never on the clock; a
/// 200 ms whole wait ran out on CI's loaded runner (0.5.11: three links,
/// 80 ms of waits, failed the hand-off once a stall outlasted it).
fn until_taken() -> Waits {
    Waits {
        arrive: Waits::default().arrive,
        ..quick()
    }
}

/// A profile that isn't running, whose records hold the session once it
/// was sent `misses` links that went unrecorded.
fn starting(root: &Path, misses: u32) -> (Arc<AppState>, String, Scripted) {
    let (state, id, profile) = state_with_profile(root, None);
    let system = Scripted {
        records: Some(profile.join("claude-code-sessions")),
        misses,
        ..Scripted::default()
    };
    (state, id, system)
}

/// A profile running at pid 42 that records nothing.
fn running(root: &Path) -> (Arc<AppState>, String, Scripted) {
    let (state, id, _) = state_with_profile(root, None);
    let system = Scripted {
        pid: Mutex::new(Some(42)),
        ..Scripted::default()
    };
    (state, id, system)
}

#[test]
fn a_running_profile_gets_the_session_at_its_own_process_and_is_never_started_again() {
    let root = tempfile::tempdir().unwrap();
    let (state, id, profile) = state_with_profile(root.path(), None);
    let system = Scripted {
        pid: Mutex::new(Some(42)),
        records: Some(profile.join("claude-code-sessions")),
        ..Scripted::default()
    };
    assert_eq!(
        hand_off(&state, &id, SESSION, &system, until_taken()),
        Ok(42)
    );
    assert_eq!(
        *system.started.lock().unwrap(),
        0,
        "never a second process on one profile"
    );
    assert_eq!(
        *system.sent.lock().unwrap(),
        [(42, format!("claude://resume?session={SESSION}"))]
    );
}

/// The app a link to the App `app` names on its sheet (0.5.4 H30).
fn sheet_names(app: &str) -> &'static str {
    match crate::os_prompts::app_link_prompt(app).kind {
        juggler_platform::os_prompt::Kind::Automation(target) => target.name,
        _ => "",
    }
}

/// 0.5.4 H30: a hand-off's link carries the profile's App, every time it
/// is sent, so the sheet before it names that app ("Claude"), never "the
/// app".
#[test]
fn a_hand_off_s_link_names_the_profile_s_app() {
    let root = tempfile::tempdir().unwrap();
    let (state, id, system) = starting(root.path(), 1);
    assert_eq!(
        hand_off(&state, &id, SESSION, &system, until_taken()),
        Ok(77)
    );
    let apps = system.to_apps.lock().unwrap().clone();
    assert_eq!(
        apps,
        ["claude-app", "claude-app"],
        "each send, sent again too"
    );
    assert_eq!(sheet_names(&apps[0]), "Claude");
    assert_eq!(
        sheet_names("no-such-app"),
        "the app",
        "unknown: the row's own"
    );
}

/// 0.4.1 (the rc12 walk: S-F5 after 25 s on a profile started under
/// load): a just-started app that misses the first links is sent the same
/// link again until it records the session, then no more.
#[test]
fn a_profile_that_isnt_running_is_started_first_then_handed_the_session() {
    for misses in [0, 2] {
        let root = tempfile::tempdir().unwrap();
        let (state, id, system) = starting(root.path(), misses);
        assert_eq!(
            hand_off(&state, &id, SESSION, &system, until_taken()),
            Ok(77)
        );
        assert_eq!(*system.started.lock().unwrap(), 1);
        let sent = system.sent.lock().unwrap();
        assert_eq!(sent.len(), misses as usize + 1, "until taken: {sent:?}");
        assert!(
            sent.iter()
                .all(|(pid, link)| *pid == 77 && link.ends_with(SESSION))
        );
    }
}

#[test]
fn it_isnt_switched_until_the_profile_records_the_session() {
    let root = tempfile::tempdir().unwrap();
    let (state, id, system) = running(root.path());
    let error = hand_off(&state, &id, SESSION, &system, quick()).unwrap_err();
    assert!(error.contains("hasn't opened it yet"), "{error}");
    // 0.4.1: sent a few times in the wait, then given up on.
    let sent = system.sent.lock().unwrap().len();
    assert!((2..=6).contains(&sent), "a few times in the wait: {sent}");
}

/// 0.3.8: a profile that runs on with no window after macOS restarted its
/// display takes no link, and nothing is started beside it: the switch
/// says what happened and where the restart is.
#[test]
fn a_profile_that_lost_its_window_is_never_sent_the_session_or_started_beside() {
    let root = tempfile::tempdir().unwrap();
    let (state, id, profile) = state_with_profile(root.path(), None);
    let system = Scripted {
        pid: Mutex::new(Some(42)),
        lost: true,
        records: Some(profile.join("claude-code-sessions")),
        ..Scripted::default()
    };
    let error = hand_off(&state, &id, SESSION, &system, quick()).unwrap_err();
    assert_eq!(
        error,
        "Claude app · b-lab lost its window when the system restarted the display. Restart it from Home or Settings › Desktop apps, then switch again"
    );
    assert_eq!(*system.started.lock().unwrap(), 0, "never a second process");
    assert!(system.sent.lock().unwrap().is_empty(), "no link to it");
}

#[test]
fn an_id_that_isnt_plain_is_never_sent() {
    let root = tempfile::tempdir().unwrap();
    let (state, id, system) = running(root.path());
    assert!(hand_off(&state, &id, "x&evil=1", &system, quick()).is_err());
    assert!(system.sent.lock().unwrap().is_empty());
}

/// 0.4: a Claude app profile used in its Code tab: no terminal sign-in,
/// so Desktop leads and CLI says why it can't be picked.
#[test]
fn an_app_profile_not_signed_in_at_the_terminal_continues_in_the_app() {
    let root = tempfile::tempdir().unwrap();
    let (state, _, _) = state_with_profile(root.path(), Some("acct-work"));
    assert!(signs_in_through_app(&state, "acct-work"));
    assert!(!signs_in_through_app(&state, "acct-other"));
    let folders = folders_signed_in_through_apps(&state);
    assert!(folders.contains("acct-work") && !folders.contains("acct-other"));
    let offered = destinations(&state, "acct-work", "Work Max", false, false, None);
    assert!(offered.desktop.is_some(), "Desktop is there to pick");
    assert_eq!(offered.suggested, "cli", "still where the original ran");
    let why = offered.cli_why_not.expect("CLI says why not");
    assert!(why.starts_with("Work Max signs in through"), "{why}");
    // Signed in at the terminal too: both are open.
    assert!(
        destinations(&state, "acct-work", "Work Max", false, true, None)
            .cli_why_not
            .is_none()
    );
    // No app profile: nothing to continue in, nothing said here (the
    // target list holds it back for its sign-in).
    let none = destinations(&state, "acct-other", "Personal", false, false, None);
    assert!(none.cli_why_not.is_none());
    assert_eq!(none.suggested, "cli");
}

#[test]
fn desktop_is_offered_for_an_account_with_a_profile_and_said_why_not_otherwise() {
    let root = tempfile::tempdir().unwrap();
    let (state, id, _) = state_with_profile(root.path(), Some("acct-work"));
    let with = destinations(&state, "acct-work", "Work Max", true, true, None);
    let desktop = with.desktop.expect("the profile on that account");
    assert_eq!(desktop.place_id, id);
    assert_eq!(desktop.app_id, "claude-app");
    assert_eq!(
        with.suggested, "desktop",
        "a session from the app stays in the app"
    );
    assert_eq!(
        destinations(&state, "acct-work", "Work Max", false, true, None).suggested,
        "cli"
    );
    let without = destinations(&state, "acct-other", "Personal", true, true, None);
    assert!(without.desktop.is_none());
    assert_eq!(without.suggested, "cli");
    assert!(
        without
            .desktop_why_not
            .unwrap()
            .contains("No desktop app profile on Personal")
    );
}

/// AJ-E2317 follow-up: two profiles on one account: the Copy hand-off's
/// Desktop is the App picked, by its place id, and each one is pickable;
/// never the account's running or last-seen one.
#[test]
fn two_profiles_on_one_account_each_is_the_desktop_when_picked() {
    let root = tempfile::tempdir().unwrap();
    let (state, first, _) = state_with_profile(root.path(), Some("acct-work"));
    let (second, _, _) = crate::features::places::remember_test_profile(
        &state,
        root.path(),
        "b-team",
        Some("acct-work"),
    );
    // The second is seen last: a pick by account takes it whatever the
    // user picked.
    with_book(&state, |book| {
        book.places.get_mut(&second).unwrap().seen_ms = 20;
    })
    .unwrap();
    for picked in [&first, &second] {
        let offered = destinations(&state, "acct-work", "Work Max", true, true, Some(picked));
        assert_eq!(
            offered.desktop.map(|desktop| desktop.place_id).as_ref(),
            Some(picked),
            "the App picked"
        );
    }
    // No pick with two: neither is chosen for the user.
    let none = destinations(&state, "acct-work", "Work Max", true, true, None);
    assert!(none.desktop.is_none());
    let why = none.desktop_why_not.unwrap();
    assert!(why.contains("pick the one"), "{why}");
    // A pick that isn't on the target account is never taken.
    let elsewhere = destinations(&state, "acct-other", "Personal", true, true, Some(&first));
    assert!(elsewhere.desktop.is_none());
}

#[test]
fn a_record_is_found_by_its_name_alone_and_the_walk_is_bounded() {
    let root = tempfile::tempdir().unwrap();
    let records = root.path().join("claude-code-sessions");
    assert!(!taken(&records, SESSION), "no folder yet");
    let deep = records.join("a/b/c/d/e/f");
    std::fs::create_dir_all(&deep).unwrap();
    std::fs::write(deep.join(format!("local_{SESSION}.json")), "{}").unwrap();
    assert!(
        !taken(&records, SESSION),
        "deeper than a profile keeps them"
    );
    let near = records.join("account/org");
    std::fs::create_dir_all(&near).unwrap();
    std::fs::write(near.join(format!("local_{SESSION}.json")), "{}").unwrap();
    assert!(taken(&records, SESSION));
}

#[test]
fn an_app_that_cant_take_a_session_is_named_as_the_reason() {
    let root = tempfile::tempdir().unwrap();
    let (state, _, _) = state_with_profile(root.path(), None);
    with_book(&state, |book| {
        book.places.insert(
            book::place_id("codex-app", None),
            KnownPlace {
                app_id: "codex-app".into(),
                name: "ChatGPT".into(),
                instance: None,
                bundle: root.path().join("ChatGPT.app"),
                exe: root.path().join("ChatGPT.app/Contents/MacOS/ChatGPT"),
                given: None,
                instance_dir: None,
                account_id: Some("acct-codex".into()),
                conversations: Vec::new(),
                seen_ms: 1,
                keep_alive: false,
                paused: None,
                found: false,
                users: true,
                declined: false,
            },
        );
    })
    .unwrap();
    let codex = destinations(&state, "acct-codex", "Codex work", true, true, None);
    assert!(codex.desktop.is_none());
    assert_eq!(codex.suggested, "cli");
    let why = codex.desktop_why_not.unwrap();
    assert!(
        why.ends_with("can't pick up a switched session yet."),
        "{why}"
    );
}

/// 0.4.1: Go to it for a Claude app session that isn't open now.
mod open_session_tests {
    use super::*;
    use crate::features::conversations::goto::{Desktop, LinkSent};
    use crate::features::places::open_session;

    /// Go to it for `SESSION` on Account `acct-work`, its link allowed to
    /// ask the user when `may_ask`.
    fn open_work(
        state: &Arc<AppState>,
        system: &Scripted,
        mac: &Mac,
        may_ask: bool,
    ) -> crate::features::conversations::dto::GoToOutcomeInfo {
        open_session::open(state, "acct-work", SESSION, system, mac, may_ask, quick()).unwrap()
    }

    /// The profile's record of `SESSION`, as the Claude app keeps it.
    fn recorded(profile: &Path) -> PathBuf {
        let file = profile.join("claude-code-sessions/a/o/local_9f1c2a3b.json");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(
            &file,
            format!(r#"{{"cliSessionId":"{SESSION}","title":"AWS migration planning","lastFocusedAt":1}}"#),
        )
        .unwrap();
        file
    }

    /// Work's profile running at pid 42, its records holding the session.
    fn work_running(root: &Path) -> (Arc<AppState>, Scripted) {
        let (state, _, profile) = state_with_profile(root, Some("acct-work"));
        recorded(&profile);
        let system = Scripted {
            pid: Mutex::new(Some(42)),
            ..Scripted::default()
        };
        (state, system)
    }

    /// The Mac: what was asked to come forward and what was sent where.
    /// The app brings the session in front (its record says so) once it
    /// has missed `misses` links (`front`: the record; none: it never does).
    #[derive(Default)]
    struct Mac {
        consent: bool,
        log: Mutex<Vec<String>>,
        /// 0.5.4 H30: the App each link went to (the host registry's id).
        to_apps: Mutex<Vec<String>>,
        front: Option<PathBuf>,
        misses: u32,
    }

    impl crate::activation::Front for Mac {
        fn request(&self, pid: u32) -> crate::activation::Request {
            self.log.lock().unwrap().push(format!("forward {pid}"));
            crate::activation::Request::Asked { in_front: true }
        }
        fn frontmost(&self) -> Option<u32> {
            None
        }
        fn pause(&self, _: Duration) {}
    }

    impl Desktop for Mac {
        fn start_of(&self, _: u32) -> Option<i64> {
            None
        }
        fn detached(&self, _: u32, _: Option<i64>) -> bool {
            false
        }
        fn open_link(&self, link: &str) -> bool {
            self.log.lock().unwrap().push(format!("open {link}"));
            true
        }
        fn open_folder(&self, _: &str, _: &Path) -> bool {
            false
        }
        fn osascript(&self, _: &str) -> Result<String, String> {
            Err("no".into())
        }
        fn tty(&self, _: u32) -> Option<String> {
            None
        }
        fn send_link_to(&self, app: &str, pid: u32, link: &str, may_ask: bool) -> LinkSent {
            self.to_apps.lock().unwrap().push(app.to_owned());
            let mut log = self.log.lock().unwrap();
            log.push(format!("send {pid} {link}"));
            if self.consent && !may_ask {
                return LinkSent::NeedsConsent;
            }
            let sends = log.iter().filter(|line| line.starts_with("send")).count();
            if let Some(record) = &self.front
                && u32::try_from(sends).unwrap() > self.misses
            {
                std::fs::write(
                    record,
                    format!(
                        r#"{{"cliSessionId":"{SESSION}","lastFocusedAt":{}}}"#,
                        crate::commands::now_millis()
                    ),
                )
                .unwrap();
            }
            LinkSent::Sent
        }
    }

    #[test]
    fn a_closed_profile_is_started_then_the_session_itself_opens_in_it_alone() {
        let root = tempfile::tempdir().unwrap();
        let (state, _, profile) = state_with_profile(root.path(), Some("acct-work"));
        let system = Scripted::default();
        let mac = Mac {
            front: Some(recorded(&profile)),
            ..Mac::default()
        };
        let done = open_work(&state, &system, &mac, false);
        assert_eq!(*system.started.lock().unwrap(), 1);
        assert_eq!(done.reached, "started");
        assert!(
            done.outcome.ends_with("and opened the session"),
            "{}",
            done.outcome
        );
        assert_eq!(
            *mac.log.lock().unwrap(),
            [
                "forward 77",
                "send 77 claude://claude.ai/epitaxy/local_9f1c2a3b"
            ],
            "the started profile's own process, never `open`"
        );
    }

    /// 0.5.4 H30: Open (the session itself, in the profile that keeps
    /// it) sends its link with the profile's App, so the sheet the click
    /// may show names that app.
    #[test]
    fn open_s_link_names_the_profile_s_app() {
        let root = tempfile::tempdir().unwrap();
        let (state, system) = work_running(root.path());
        let mac = Mac::default();
        assert_eq!(open_work(&state, &system, &mac, true).reached, "thread");
        let apps = mac.to_apps.lock().unwrap().clone();
        assert_eq!(apps, ["claude-app"]);
        assert_eq!(super::sheet_names(&apps[0]), "Claude");
    }

    #[test]
    fn a_running_profile_isnt_started_again_and_a_link_that_needs_asking_waits_for_the_users_click()
    {
        let root = tempfile::tempdir().unwrap();
        let (state, system) = work_running(root.path());
        let mac = Mac {
            consent: true,
            ..Mac::default()
        };
        let done = open_work(&state, &system, &mac, false);
        assert_eq!(*system.started.lock().unwrap(), 0);
        assert_eq!(done.reached, "consent");
        let done = open_work(&state, &system, &mac, true);
        assert_eq!(done.reached, "thread");
        assert_eq!(
            done.outcome,
            format!(
                "Opened the session in {}",
                super::super::named(
                    &state,
                    &with_book(&state, |b| b.places.values().next().cloned())
                        .unwrap()
                        .unwrap()
                )
            )
        );
    }

    #[test]
    fn another_accounts_profile_or_one_that_doesnt_keep_it_is_never_used() {
        let root = tempfile::tempdir().unwrap();
        let (state, _, profile) = state_with_profile(root.path(), Some("acct-other"));
        recorded(&profile);
        assert!(open_session::keeping(&state, "acct-work", SESSION).is_none());
        let root = tempfile::tempdir().unwrap();
        let (state, _, _) = state_with_profile(root.path(), Some("acct-work"));
        assert!(
            open_session::keeping(&state, "acct-work", SESSION).is_none(),
            "no record of it there"
        );
    }

    /// 0.4.6 (the rc2 walk): a profile just started missed the link and
    /// restored the session it last had open (another "Echo lab"), while Go
    /// to it said it opened this one. The link goes again until the app's
    /// own record of this session says it's in front.
    #[test]
    fn a_profile_just_started_gets_the_link_again_until_its_record_says_the_session_is_in_front() {
        let root = tempfile::tempdir().unwrap();
        let (state, _, profile) = state_with_profile(root.path(), Some("acct-work"));
        let mac = Mac {
            front: Some(recorded(&profile)),
            misses: 1,
            ..Mac::default()
        };
        let done = open_work(&state, &Scripted::default(), &mac, false);
        assert_eq!(done.reached, "started");
        assert!(
            done.outcome.ends_with("and opened the session"),
            "{}",
            done.outcome
        );
        let link = "send 77 claude://claude.ai/epitaxy/local_9f1c2a3b";
        assert_eq!(
            *mac.log.lock().unwrap(),
            ["forward 77", link, link],
            "sent again, to it alone"
        );
    }

    /// One that never brings it in front: Go to it never says it opened.
    #[test]
    fn a_profile_just_started_that_never_brings_the_session_in_front_never_reads_as_opened() {
        let root = tempfile::tempdir().unwrap();
        let (state, _, profile) = state_with_profile(root.path(), Some("acct-work"));
        recorded(&profile);
        let mac = Mac::default();
        let done = open_work(&state, &Scripted::default(), &mac, false);
        assert_eq!(done.reached, "app");
        assert!(
            done.outcome.contains("pick this one in its sidebar"),
            "{}",
            done.outcome
        );
        assert!(
            mac.log.lock().unwrap().len() > 2,
            "sent again while it waited"
        );
    }

    #[test]
    fn a_profile_that_lost_its_window_offers_its_restart_and_is_never_started_beside_itself() {
        let root = tempfile::tempdir().unwrap();
        let (state, id, profile) = state_with_profile(root.path(), Some("acct-work"));
        recorded(&profile);
        let system = Scripted {
            pid: Mutex::new(Some(42)),
            lost: true,
            ..Scripted::default()
        };
        let done = open_work(&state, &system, &Mac::default(), false);
        assert_eq!(done.reached, "lost");
        assert_eq!(done.place_id.as_deref(), Some(id.as_str()));
        assert_eq!(*system.started.lock().unwrap(), 0);
    }
}

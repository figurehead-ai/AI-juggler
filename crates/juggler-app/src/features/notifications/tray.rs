//! AJ-E2501 (§4.17) — the menu-bar item: the same count as the bell and
//! the badge beside its icon, and a menu of what needs the user and what
//! is open now, with Open AI Juggler and New session…, and Quit last
//! (D-112: closing the window keeps AI Juggler running here; Quit asks
//! as ⌘Q does). A line opens its notice in AI Juggler; nothing here acts
//! on a session by itself.
//!
//! AJ-E3615 (D-117, calm): the icon wears an alert mark only for what
//! broke (level 3), and for what waits (level 2) only when the user
//! turned that kind's notifications on; never for a note or a muted
//! need. What broke is listed first, each need with the rail's mark
//! ([`super::tray_marks`]), and the hover and the screen reader name what broke
//! in the rail's words.
//!
//! [`build`] is plain data (tested); [`apply`] draws it with Tauri's
//! tray API, the same on every desktop system (Windows and Linux show the
//! count in the tooltip where a title can't be drawn).

use std::sync::Mutex;

use super::centre::{self, NoticeInfo};
use super::tray_marks;
use super::views::OpenNowInput;

/// Lines of Needs you the menu lists before "and N more…".
pub const NEEDS_LISTED: usize = 5;
/// Open needs read for the menu: the counted ones it lists, and the notes
/// it counts on their own line ("To review · 3").
pub const NEEDS_READ: usize = 200;
/// The menu-bar item's id.
pub const TRAY_ID: &str = "aij-tray";
/// Menu ids: open AI Juggler, start a new session, open the centre.
pub const OPEN_ID: &str = "tray:open";
/// See [`OPEN_ID`].
pub const NEW_SESSION_ID: &str = "tray:new-session";
/// See [`OPEN_ID`].
pub const CENTRE_ID: &str = "tray:centre";
/// A notice's line: `tray:notice:<id>`.
pub const NOTICE_PREFIX: &str = "tray:notice:";
/// Quit, the menu's last line (D-112).
pub const QUIT_ID: &str = "tray:quit";

/// One line of the menu.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum TrayLine {
    /// A section's name (not clickable).
    Heading {
        /// Its words.
        text: String,
    },
    /// AJ-E3615: a need's line, which opens its notice, with its level's
    /// mark (the rail's: an amber dot, a ring when inferred, a red ✕).
    Need {
        /// `tray:notice:<id>`.
        id: String,
        /// Its words (what broke said in them, [`broken_word`]).
        text: String,
        /// Its attention level: 2 waits on the user, 3 broke.
        level: u8,
        /// AI Juggler only infers it ("probably asks you").
        probably: bool,
    },
    /// A line that opens something in AI Juggler.
    Item {
        /// The menu id ([`OPEN_ID`], [`CENTRE_ID`]…).
        id: String,
        /// Its words.
        text: String,
    },
    /// A line that only says something.
    Note {
        /// Its words.
        text: String,
    },
    /// Between groups.
    Separator,
}

/// AJ-E3615 (D-117): the icon's alert mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TrayAlert {
    /// The icon as it is: nothing broke, and nothing the user asked to be
    /// told about waits.
    None,
    /// Amber: something waits that the user turned notifications on for.
    Needs,
    /// Red: something broke.
    Broken,
}

/// The whole menu-bar item.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct TrayMenu {
    /// Beside the icon: the count, when anything needs the user.
    pub title: Option<String>,
    /// On hover, and the item's screen-reader label: the count and what
    /// broke.
    pub tooltip: String,
    /// The icon's alert mark.
    pub alert: TrayAlert,
    /// The menu.
    pub lines: Vec<TrayLine>,
}

/// Needs with their attention levels.
type Levelled<'a> = Vec<(u8, &'a NoticeInfo)>;

/// How long it has waited, in a few characters ("24 m", "3 h").
fn waited(created_ms: i64, now: i64) -> String {
    let minutes = ((now - created_ms).max(0)) / 60_000;
    if minutes < 1 {
        "now".to_owned()
    } else if minutes < 60 {
        format!("{minutes} m")
    } else {
        format!("{} h", minutes / 60)
    }
}

/// What a broken (level 3) need is, in its row's words: the window's
/// `brokenWord()` (`ui/src/lib/attention.ts`), held to it by a test.
#[must_use]
pub fn broken_word(kind: &str) -> &'static str {
    match kind {
        "failed" => "stopped with an error",
        "limit" => "limit reached",
        "quota" => "out of room",
        "room" => "this computer under critical pressure",
        _ => "broken",
    }
}

fn line_of(notice: &NoticeInfo, level: u8, now: i64) -> String {
    let title: String = notice.title.chars().take(56).collect();
    let mut title = if notice.title.chars().count() > 56 {
        format!("{}…", title.trim_end())
    } else {
        title
    };
    // AJ-E3615: what broke says so in words (the screen reader reads it).
    let broken = broken_word(&notice.kind);
    if level >= 3 && !notice.title.contains(broken) {
        title = format!("{title} · {broken}");
    }
    let meta = match notice.kind.as_str() {
        "quota" => notice.meter.map(|left| format!("{left}%")),
        "asks" | "stuck" | "message" | "task" => Some(waited(notice.created_ms, now)),
        _ => None,
    };
    meta.map_or_else(|| title.clone(), |meta| format!("{title} · {meta}"))
}

/// The broken things by their words, most first: "2 stopped with an
/// error, 1 out of room" (the window's `brokenParts()`).
fn broken_parts(words: &[&'static str]) -> String {
    let mut counts: Vec<(&str, usize)> = Vec::new();
    for word in words {
        match counts.iter_mut().find(|(one, _)| one == word) {
            Some((_, n)) => *n += 1,
            None => counts.push((word, 1)),
        }
    }
    counts.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    counts
        .iter()
        .map(|(word, n)| format!("{n} {word}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The hover's words: the count, then what broke and what waits when
/// something broke (the rail's `levelCountWords()`).
fn tooltip_of(count: u32, broken: &[&'static str]) -> String {
    let head = match count {
        0 => return "AI Juggler · nothing needs you".to_owned(),
        1 => "1 thing needs you".to_owned(),
        n => format!("{n} things need you"),
    };
    if broken.is_empty() {
        return format!("AI Juggler · {head}");
    }
    let waits = usize::try_from(count)
        .unwrap_or(usize::MAX)
        .saturating_sub(broken.len());
    let rest = match waits {
        0 => String::new(),
        1 => ", 1 waits on you".to_owned(),
        n => format!(", {n} wait on you"),
    };
    format!("AI Juggler · {head}: {}{rest}", broken_parts(broken))
}

/// The Open now heading. H12/J37: the count is of sessions, so it says so
/// ("Open now · 10 sessions · 4 working"; "10 open" read as nothing).
fn open_now_heading(open: &OpenNowInput) -> String {
    let noun = if open.total == 1 {
        "session"
    } else {
        "sessions"
    };
    let working = if open.working > 0 {
        format!(" · {} working", open.working)
    } else {
        String::new()
    };
    format!("Open now · {} {noun}{working}", open.total)
}

/// The menu for `count` needs (the open ones in `needs`, the counted ones
/// first listed) and what is open now. 0.5 (D-117): the count and its
/// lines are what waits on the user or broke (attention level 2 or 3);
/// the notes (finished work to review, low room nothing live depends on)
/// are one line under them, to the centre, never counted. AJ-E3615: what
/// broke first; `asked` says whether the user turned notifications on
/// for a need's kind (Settings › Notifications), which alone lets a
/// level 2 mark the icon.
#[must_use]
pub fn build(
    count: u32,
    needs: &[NoticeInfo],
    open: &OpenNowInput,
    now: i64,
    asked: &dyn Fn(&NoticeInfo) -> bool,
) -> TrayMenu {
    let (mut counted, notes): (Levelled<'_>, Levelled<'_>) = needs
        .iter()
        .map(|notice| (centre::notice_level(notice), notice))
        .partition(|(level, _)| *level >= 2);
    // What broke first; otherwise oldest first, as the store reads them.
    counted.sort_by_key(|(level, _)| std::cmp::Reverse(*level));
    let broken: Vec<&'static str> = counted
        .iter()
        .filter(|(level, _)| *level >= 3)
        .map(|(_, notice)| broken_word(&notice.kind))
        .collect();
    let alert = if counted
        .iter()
        .any(|(level, notice)| *level >= 3 && !notice.muted)
    {
        TrayAlert::Broken
    } else if counted
        .iter()
        .any(|(_, notice)| !notice.muted && asked(notice))
    {
        TrayAlert::Needs
    } else {
        TrayAlert::None
    };
    let mut lines = vec![TrayLine::Heading {
        text: format!("Needs you · {count}"),
    }];
    if counted.is_empty() {
        lines.push(TrayLine::Note {
            text: "Nothing needs you".to_owned(),
        });
    }
    for (level, notice) in counted.iter().take(NEEDS_LISTED) {
        lines.push(TrayLine::Need {
            id: format!("{NOTICE_PREFIX}{}", notice.id),
            text: line_of(notice, *level, now),
            level: *level,
            probably: notice.facts.probably.unwrap_or(false),
        });
    }
    let listed = u32::try_from(counted.len().min(NEEDS_LISTED)).unwrap_or(0);
    if count > listed {
        lines.push(TrayLine::Item {
            id: CENTRE_ID.to_owned(),
            text: format!("and {} more…", count - listed),
        });
    }
    if !notes.is_empty() {
        lines.push(TrayLine::Item {
            id: CENTRE_ID.to_owned(),
            text: format!("To review · {}", notes.len()),
        });
    }
    lines.push(TrayLine::Separator);
    lines.push(TrayLine::Heading {
        text: open_now_heading(open),
    });
    let apps: Vec<String> = open
        .apps
        .iter()
        .filter(|app| app.count > 0)
        .map(|app| format!("{} · {}", app.app, app.count))
        .collect();
    lines.push(TrayLine::Note {
        text: if apps.is_empty() {
            "Nothing open".to_owned()
        } else {
            apps.join(" · ")
        },
    });
    lines.push(TrayLine::Separator);
    lines.push(TrayLine::Item {
        id: OPEN_ID.to_owned(),
        text: "Open AI Juggler".to_owned(),
    });
    lines.push(TrayLine::Item {
        id: NEW_SESSION_ID.to_owned(),
        text: "New session…".to_owned(),
    });
    lines.push(TrayLine::Item {
        id: crate::features::floor::window::MENU_ID.to_owned(),
        text: "The Floor".to_owned(),
    });
    lines.push(TrayLine::Separator);
    lines.push(TrayLine::Item {
        id: QUIT_ID.to_owned(),
        text: crate::quit::quit_words(),
    });
    TrayMenu {
        title: (count > 0).then(|| count.to_string()),
        tooltip: tooltip_of(count, &broken),
        alert,
        lines,
    }
}

/// What a click on a menu id asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TrayClick {
    /// Bring AI Juggler forward.
    Open,
    /// Bring it forward on New session.
    NewSession,
    /// Bring it forward on the notification centre.
    Centre,
    /// Bring it forward on this notice's subject.
    Notice(i64),
    /// Open the Floor (ADR-0026).
    Floor,
    /// Quit, asking first while sessions are live, as ⌘Q does (D-112).
    Quit,
}

/// The click a menu id stands for.
#[must_use]
pub fn click_of(id: &str) -> Option<TrayClick> {
    match id {
        OPEN_ID => Some(TrayClick::Open),
        NEW_SESSION_ID => Some(TrayClick::NewSession),
        CENTRE_ID => Some(TrayClick::Centre),
        crate::features::floor::window::MENU_ID => Some(TrayClick::Floor),
        QUIT_ID => Some(TrayClick::Quit),
        _ => id
            .strip_prefix(NOTICE_PREFIX)
            .and_then(|id| id.parse().ok())
            .map(TrayClick::Notice),
    }
}

/// AJ-E3615: the alert mark the icon wears now (set again only when it
/// changes: no work at rest).
static ALERT_DRAWN: Mutex<Option<TrayAlert>> = Mutex::new(None);

/// The icon with `alert`'s mark, from the App's own icon.
fn icon_for<R: tauri::Runtime>(
    app: &tauri::AppHandle<R>,
    alert: TrayAlert,
) -> Option<tauri::image::Image<'static>> {
    let base = app.default_window_icon()?;
    let hue = match alert {
        TrayAlert::None => return Some(base.clone().to_owned()),
        TrayAlert::Needs => tray_marks::AMBER,
        TrayAlert::Broken => tray_marks::RED,
    };
    let rgba = tray_marks::with_alert(base.rgba(), base.width(), base.height(), hue);
    Some(tauri::image::Image::new_owned(
        rgba,
        base.width(),
        base.height(),
    ))
}

/// The screen reader reads the item as its label: the count and what broke in
/// words, not the bare number beside the icon (macOS).
#[cfg(target_os = "macos")]
fn label<R: tauri::Runtime>(tray: &tauri::tray::TrayIcon<R>, words: &str) {
    use objc2_app_kit::NSAccessibility as _;
    let words = words.to_owned();
    let _ = tray.with_inner_tray_icon(move |inner| {
        let Some(mtm) = objc2::MainThreadMarker::new() else {
            return;
        };
        if let Some(button) = inner.ns_status_item().and_then(|item| item.button(mtm)) {
            button.setAccessibilityLabel(Some(&objc2_foundation::NSString::from_str(&words)));
        }
    });
}

#[cfg(not(target_os = "macos"))]
fn label<R: tauri::Runtime>(_tray: &tauri::tray::TrayIcon<R>, _words: &str) {}

/// Draws `menu` on the menu-bar item (made the first time).
///
/// # Errors
///
/// Tauri's error when the menu or the item can't be made.
pub fn apply<R: tauri::Runtime>(app: &tauri::AppHandle<R>, menu: &TrayMenu) -> tauri::Result<()> {
    use tauri::menu::{IconMenuItem, IsMenuItem, MenuBuilder, MenuItem, PredefinedMenuItem};
    // A test's launch puts nothing in the menu bar (src/test_launch.rs).
    if crate::test_launch::headless() {
        return Ok(());
    }
    let mut items: Vec<Box<dyn IsMenuItem<R>>> = Vec::with_capacity(menu.lines.len());
    for (index, line) in menu.lines.iter().enumerate() {
        match line {
            TrayLine::Heading { text } | TrayLine::Note { text } => {
                items.push(Box::new(MenuItem::with_id(
                    app,
                    format!("tray:line:{index}"),
                    text,
                    false,
                    None::<&str>,
                )?));
            }
            TrayLine::Need {
                id,
                text,
                level,
                probably,
            } => {
                let mark = tauri::image::Image::new_owned(
                    tray_marks::mark_rgba(*level, *probably),
                    tray_marks::MARK_PX,
                    tray_marks::MARK_PX,
                );
                items.push(Box::new(IconMenuItem::with_id(
                    app,
                    id,
                    text,
                    true,
                    Some(mark),
                    None::<&str>,
                )?));
            }
            TrayLine::Item { id, text } => {
                items.push(Box::new(MenuItem::with_id(
                    app,
                    id,
                    text,
                    true,
                    None::<&str>,
                )?));
            }
            TrayLine::Separator => items.push(Box::new(PredefinedMenuItem::separator(app)?)),
        }
    }
    let refs: Vec<&dyn IsMenuItem<R>> = items.iter().map(AsRef::as_ref).collect();
    let built = MenuBuilder::new(app).items(&refs).build()?;
    let mut drawn = ALERT_DRAWN
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        tray.set_menu(Some(built))?;
        tray.set_title(menu.title.as_deref())?;
        tray.set_tooltip(Some(&menu.tooltip))?;
        if *drawn != Some(menu.alert) {
            tray.set_icon(icon_for(app, menu.alert))?;
            *drawn = Some(menu.alert);
        }
        label(&tray, &menu.tooltip);
        return Ok(());
    }
    let mut builder = tauri::tray::TrayIconBuilder::with_id(TRAY_ID)
        .menu(&built)
        .tooltip(&menu.tooltip)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| super::views::tray_clicked(app, event.id().as_ref()));
    if let Some(icon) = icon_for(app, menu.alert) {
        builder = builder.icon(icon);
    }
    if let Some(title) = &menu.title {
        builder = builder.title(title);
    }
    let tray = builder.build(app)?;
    *drawn = Some(menu.alert);
    label(&tray, &menu.tooltip);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::notifications::centre::{NoticeFacts, NoticeTarget};
    use crate::features::notifications::views::OpenApp;

    const NOW: i64 = 1_800_000_000_000;

    /// No kind's notifications turned on (the default but watches).
    fn never(_: &NoticeInfo) -> bool {
        false
    }

    /// "A session waits for you" turned on.
    fn asks_on(notice: &NoticeInfo) -> bool {
        notice.kind == "asks"
    }

    fn need(id: i64, kind: &str, title: &str, minutes_ago: i64, meter: Option<i64>) -> NoticeInfo {
        NoticeInfo {
            id,
            kind: kind.to_owned(),
            needs: true,
            title: title.to_owned(),
            detail: String::new(),
            project_id: None,
            project: None,
            target: NoticeTarget::default(),
            facts: NoticeFacts::default(),
            action: None,
            meter,
            created_ms: NOW - minutes_ago * 60_000,
            unread: true,
            subject: String::new(),
            snoozed: false,
            snoozed_until_ms: None,
            muted: false,
            dismissed: false,
        }
    }

    /// The approved design's example: one asks, an Account almost out
    /// with two sessions live on it, and finished work to review.
    fn example() -> Vec<NoticeInfo> {
        let mut quota = need(2, "quota", "Work Max is almost out of room", 3, Some(7));
        quota.facts.sessions = Some(2);
        vec![
            need(1, "asks", "“Docs bot” needs your reply", 24, None),
            quota,
            need(
                3,
                "review",
                "“Site deployment” is done — review it",
                12,
                None,
            ),
        ]
    }

    fn open() -> OpenNowInput {
        OpenNowInput {
            total: 10,
            working: 4,
            apps: vec![
                OpenApp {
                    app: "Claude app".to_owned(),
                    count: 6,
                },
                OpenApp {
                    app: "Codex in ChatGPT".to_owned(),
                    count: 3,
                },
                OpenApp {
                    app: "Terminal".to_owned(),
                    count: 1,
                },
            ],
        }
    }

    /// The gallery's and the review page's menus are this builder's own
    /// output: `AJ_WRITE_FIXTURES=1` writes `file` again.
    ///
    /// Keys are written sorted and compared as JSON, not as text: a
    /// workspace build (CI's) turns on serde_json's `preserve_order`
    /// through juggler-stats' dev-dependency, which keeps struct order,
    /// while a build of this crate alone sorts them, so the same menu read
    /// as two texts (#264's tests 3/6 and 6/6).
    fn kept_as(file: &str, value: &serde_json::Value) {
        fn sorted(value: &serde_json::Value) -> serde_json::Value {
            match value {
                serde_json::Value::Object(map) => {
                    let mut keys: Vec<&String> = map.keys().collect();
                    keys.sort();
                    serde_json::Value::Object(
                        keys.into_iter()
                            .map(|key| (key.clone(), sorted(&map[key])))
                            .collect(),
                    )
                }
                serde_json::Value::Array(items) => {
                    serde_json::Value::Array(items.iter().map(sorted).collect())
                }
                other => other.clone(),
            }
        }
        let value = sorted(value);
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../ui/tests/visual/fixtures")
            .join(file);
        if std::env::var_os("AJ_WRITE_FIXTURES").is_some() {
            let json = serde_json::to_string_pretty(&value).unwrap() + "\n";
            std::fs::write(&path, json).unwrap();
        }
        let kept: Option<serde_json::Value> = std::fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok());
        assert!(
            kept.as_ref() == Some(&value),
            "{file} is stale: run with AJ_WRITE_FIXTURES=1"
        );
    }

    fn texts(menu: &TrayMenu) -> Vec<String> {
        menu.lines
            .iter()
            .map(|line| match line {
                TrayLine::Heading { text } => format!("# {text}"),
                TrayLine::Item { id, text } | TrayLine::Need { id, text, .. } => {
                    format!("[{id}] {text}")
                }
                TrayLine::Note { text } => format!("({text})"),
                TrayLine::Separator => "---".to_owned(),
            })
            .collect()
    }

    #[test]
    fn the_menu_lists_what_needs_you_then_what_is_open() {
        let menu = build(2, &example(), &open(), NOW, &never);
        assert_eq!(menu.title.as_deref(), Some("2"));
        assert_eq!(menu.tooltip, "AI Juggler · 2 things need you");
        // D-117: the review is listed apart, under what counts, uncounted.
        assert_eq!(
            texts(&menu),
            [
                "# Needs you · 2",
                "[tray:notice:1] “Docs bot” needs your reply · 24 m",
                "[tray:notice:2] Work Max is almost out of room · 7%",
                "[tray:centre] To review · 1",
                "---",
                "# Open now · 10 sessions · 4 working",
                "(Claude app · 6 · Codex in ChatGPT · 3 · Terminal · 1)",
                "---",
                "[tray:open] Open AI Juggler",
                "[tray:new-session] New session…",
                "[floor:open] The Floor",
                "---",
                "[tray:quit] Quit AI Juggler",
            ]
        );
    }

    /// The gallery draws the menu from this builder's own output (the
    /// approved design's example): `AJ_WRITE_FIXTURES=1` writes it again.
    #[test]
    fn the_gallerys_menu_is_the_builders() {
        let menu = build(2, &example(), &open(), NOW, &never);
        kept_as("tray-menu.json", &serde_json::to_value(&menu).unwrap());
    }

    /// AJ-E3615: the review page's menus (calm, a typical day, one broken
    /// among six asks, notes only), from this builder's own output:
    /// `AJ_WRITE_FIXTURES=1` writes them again.
    #[test]
    fn the_review_pages_scenes_are_the_builders() {
        let mut flood: Vec<NoticeInfo> = (1..=6)
            .map(|id| {
                need(
                    id,
                    "asks",
                    &format!("“web-{id}” needs your reply"),
                    40 - id,
                    None,
                )
            })
            .collect();
        flood.push(need(7, "failed", "“api” stopped with an error", 2, None));
        flood.push(need(8, "review", "“docs” is done — review it", 5, None));
        let notes = [
            need(1, "review", "“docs” is done — review it", 5, None),
            need(2, "quota", "Personal is low", 9, Some(18)),
        ];
        let scenes = serde_json::json!({
            "calm": build(0, &[], &open(), NOW, &never),
            "typical": build(2, &example(), &open(), NOW, &never),
            "asked": build(2, &example(), &open(), NOW, &asks_on),
            "broken": build(7, &flood, &open(), NOW, &never),
            "notes": build(0, &notes, &open(), NOW, &never),
        });
        kept_as("tray-scenes.json", &scenes);
    }

    #[test]
    fn nothing_needs_you_and_nothing_open_say_so_with_no_count() {
        let menu = build(0, &[], &OpenNowInput::default(), NOW, &never);
        assert_eq!(menu.title, None);
        assert_eq!(menu.tooltip, "AI Juggler · nothing needs you");
        let lines = texts(&menu);
        assert!(lines.contains(&"(Nothing needs you)".to_owned()));
        assert!(lines.contains(&"(Nothing open)".to_owned()));
    }

    #[test]
    fn a_long_list_ends_with_the_rest_in_the_centre() {
        let needs: Vec<NoticeInfo> = (0..8).map(|id| need(id, "asks", "Asks", 1, None)).collect();
        let menu = build(8, &needs, &OpenNowInput::default(), NOW, &never);
        let lines = texts(&menu);
        assert_eq!(
            lines
                .iter()
                .filter(|line| line.starts_with("[tray:notice:"))
                .count(),
            NEEDS_LISTED
        );
        assert!(lines.contains(&"[tray:centre] and 3 more…".to_owned()));
    }

    #[test]
    fn every_id_the_menu_makes_is_a_click_it_knows() {
        let needs = [need(42, "asks", "A", 1, None)];
        let menu = build(9, &needs, &open(), NOW, &never);
        for line in &menu.lines {
            if let TrayLine::Item { id, .. } | TrayLine::Need { id, .. } = line {
                assert!(click_of(id).is_some(), "a menu line without a click");
            }
        }
        assert_eq!(click_of("tray:notice:42"), Some(TrayClick::Notice(42)));
        assert_eq!(click_of(QUIT_ID), Some(TrayClick::Quit));
        assert_eq!(click_of("tray:line:0"), None);
        assert_eq!(click_of("tray:notice:x"), None);
    }

    /// D-117: notes alone (a review, low room nothing live is on) count
    /// nothing; they are one line, to the centre.
    #[test]
    fn notes_alone_count_nothing_and_are_one_line() {
        let needs = [
            need(1, "review", "Done", 1, None),
            need(2, "quota", "Personal is low", 1, Some(18)),
            need(3, "leftovers", "2 processes left running", 1, None),
        ];
        let menu = build(0, &needs, &OpenNowInput::default(), NOW, &never);
        assert_eq!(menu.title, None);
        let lines = texts(&menu);
        assert!(lines.contains(&"(Nothing needs you)".to_owned()));
        assert!(lines.contains(&"[tray:centre] To review · 3".to_owned()));
        assert!(!lines.iter().any(|line| line.starts_with("[tray:notice:")));
    }

    #[test]
    fn a_long_title_is_cut_with_an_ellipsis() {
        let long = "x".repeat(80);
        let menu = build(
            1,
            &[need(1, "signin", &long, 0, None)],
            &OpenNowInput::default(),
            NOW,
            &never,
        );
        let TrayLine::Need { text, .. } = &menu.lines[1] else {
            unreachable!("the first line after the heading is the notice");
        };
        assert_eq!(text.chars().count(), 57);
        assert!(text.ends_with('…'));
    }

    /// The need lines' levels, in order: `(level, probably)`.
    fn levels(menu: &TrayMenu) -> Vec<(u8, bool)> {
        menu.lines
            .iter()
            .filter_map(|line| match line {
                TrayLine::Need {
                    level, probably, ..
                } => Some((*level, *probably)),
                _ => None,
            })
            .collect()
    }

    /// AJ-E3615 R3, the attention budget over the menu's rows: one loud
    /// line (a need's, with its mark) per L2/L3 item listed, none for a
    /// note (L1) or anything calm; the notes are one plain line.
    #[test]
    fn one_loud_line_per_need_and_none_for_notes_or_calm() {
        let mut needs = example();
        needs.push(need(4, "failed", "“api” stopped with an error", 1, None));
        needs.push(need(5, "leftovers", "2 processes left running", 1, None));
        let mut probably = need(6, "stuck", "“web” may be stuck", 9, None);
        probably.facts.probably = Some(true);
        needs.push(probably);
        let menu = build(4, &needs, &open(), NOW, &never);
        assert_eq!(
            levels(&menu),
            [(3, false), (2, false), (2, false), (2, true)]
        );
        let notes: Vec<&TrayLine> = menu
            .lines
            .iter()
            .filter(
                |line| matches!(line, TrayLine::Item { text, .. } if text.starts_with("To review")),
            )
            .collect();
        assert_eq!(notes.len(), 1, "the two notes are one line");
        // Calm lines carry no level: headings, notes, actions.
        let loud = menu
            .lines
            .iter()
            .filter(|line| matches!(line, TrayLine::Need { .. }))
            .count();
        assert_eq!(loud, 4, "exactly the L2/L3 items");
    }

    /// AJ-E3615 (M3): what broke comes first, never cut behind five asks.
    #[test]
    fn what_broke_comes_first_and_is_never_cut_off() {
        let mut needs: Vec<NoticeInfo> = (1..=6)
            .map(|id| need(id, "asks", "Asks", 30, None))
            .collect();
        needs.push(need(7, "failed", "“api” stopped with an error", 1, None));
        let menu = build(7, &needs, &OpenNowInput::default(), NOW, &never);
        let lines = texts(&menu);
        assert_eq!(lines[1], "[tray:notice:7] “api” stopped with an error");
        assert!(lines.contains(&"[tray:centre] and 2 more…".to_owned()));
        assert_eq!(levels(&menu)[0], (3, false));
    }

    /// AJ-E3615 (M4, T3): what broke says so in words, on its line and
    /// on hover (the screen reader's label), as the rail does.
    #[test]
    fn what_broke_is_named_in_words_on_its_line_and_on_hover() {
        let mut out = need(1, "quota", "Work Max has no room left", 2, Some(0));
        out.facts.sessions = Some(1);
        let needs = [
            out,
            need(2, "failed", "“api” stopped with an error", 1, None),
            need(3, "asks", "“web” needs your reply", 5, None),
        ];
        let menu = build(3, &needs, &OpenNowInput::default(), NOW, &never);
        let lines = texts(&menu);
        assert!(
            lines.contains(
                &"[tray:notice:1] Work Max has no room left · out of room · 0%".to_owned()
            )
        );
        assert!(
            lines.contains(&"[tray:notice:2] “api” stopped with an error".to_owned()),
            "said once"
        );
        assert_eq!(
            menu.tooltip,
            "AI Juggler · 3 things need you: 1 out of room, 1 stopped with an error, 1 waits on you"
        );
        let one = build(1, &needs[1..2], &OpenNowInput::default(), NOW, &never);
        assert_eq!(
            one.tooltip,
            "AI Juggler · 1 thing needs you: 1 stopped with an error"
        );
    }

    /// AJ-E3615 (T1, D-117): the icon's alert mark is for what broke, and
    /// for what waits only when the user turned that kind on; never for a
    /// note, nothing, or a muted need.
    #[test]
    fn the_icon_marks_l3_and_asked_l2_only() {
        let open = OpenNowInput::default();
        assert_eq!(build(0, &[], &open, NOW, &never).alert, TrayAlert::None);
        assert_eq!(
            build(2, &example(), &open, NOW, &never).alert,
            TrayAlert::None,
            "L2 not asked for"
        );
        assert_eq!(
            build(2, &example(), &open, NOW, &asks_on).alert,
            TrayAlert::Needs,
            "an ask, asks on"
        );
        let notes = [need(1, "review", "Done", 1, None)];
        assert_eq!(
            build(0, &notes, &open, NOW, &|_| true).alert,
            TrayAlert::None,
            "a note never"
        );
        let mut broken = vec![need(1, "failed", "“api” stopped with an error", 1, None)];
        assert_eq!(
            build(1, &broken, &open, NOW, &never).alert,
            TrayAlert::Broken,
            "L3 whatever is on"
        );
        broken[0].muted = true;
        assert_eq!(
            build(1, &broken, &open, NOW, &never).alert,
            TrayAlert::None,
            "muted: stops interrupting"
        );
        let mut asks = example();
        asks[0].muted = true;
        assert_eq!(
            build(2, &asks, &open, NOW, &asks_on).alert,
            TrayAlert::None,
            "a muted ask"
        );
    }

    /// The broken words are the window's `brokenWord()`, word for word.
    #[test]
    fn the_broken_words_are_the_windows() {
        let ts = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ui/src/lib/attention.ts"),
        )
        .unwrap_or_default();
        for kind in ["failed", "limit", "quota", "room"] {
            let case = format!("case \"{kind}\":\n      return \"{}\";", broken_word(kind));
            assert!(
                ts.contains(&case),
                "attention.ts brokenWord() says {kind} otherwise"
            );
        }
        assert!(ts.contains(&format!("default:\n      return \"{}\";", broken_word("x"))));
    }
}

//! AJ-E2501 — AI Juggler's own sources of notices: an account almost out
//! of room (and its reset), a session that finished, a crash and its
//! restart, an update. Each writes through the model ([`super::centre`]);
//! the views follow ([`super::changed`]). The words are plain: an
//! account's own name, a window as "5-hour" or "weekly", never an id, a
//! code or a confidence badge.
//!
//! The Needs you list comes from the window ([`super::centre::sync_needs`]);
//! nothing here duplicates it.

use std::sync::Arc;

use juggler_core::storage::{NewNotice, Storage};

use super::centre::{self, NoticeFacts, NoticeTarget};
use super::engine::{Kind, Target};
use super::runway::{Crossing, reset_data, runway_notice, runway_phase};
use crate::state::AppState;

/// The alert kinds that say an account is running out of room.
const LOW_KINDS: &[&str] = &["tray-amber", "actionable", "exhausted"];
/// Below this much used, an account that was almost out has room again
/// (its window reset).
const ROOM_AGAIN_USED_PCT: f64 = 50.0;

/// The words for a window, as the user reads it.
fn window_words(slot: &str) -> &'static str {
    if slot == "weekly" { "weekly" } else { "5-hour" }
}

/// What has reset, as the user reads it: "its week", "its 5-hour window".
fn reset_words(window: &str) -> &'static str {
    if window == "weekly" {
        "its week"
    } else {
        "its 5-hour window"
    }
}

/// The fullest window of an account now: `(window, used %, resets at,
/// whether that percentage is an estimate)`. Out of room, the window that
/// keeps it out longest and when it has room again (0.4.4, `room_back`:
/// out on both windows, Needs you and the tiles gave two times). A window
/// whose reset has passed since its reading has no reading now (SK-19):
/// it is never the fullest, so its old reading never says low.
fn fullest(
    display: &crate::features::quota::QuotaDisplayInfo,
) -> Option<(&'static str, Option<f64>, Option<i64>, bool)> {
    use crate::features::quota::RoomWindow;
    let estimate = |window: &crate::features::quota::WindowDisplay| {
        window.percentage.is_some()
            && !matches!(window.badge.as_deref(), Some("measured" | "computed"))
    };
    let slots = [
        ("five_hour", &display.five_hour),
        ("weekly", &display.weekly),
    ];
    if let Some(back) = &display.room_back
        && let Some((slot, Some(window))) = slots.get(match back.window {
            RoomWindow::FiveHour => 0,
            RoomWindow::Weekly => 1,
        })
    {
        return Some((
            window_words(slot),
            window.percentage,
            back.at_ms,
            estimate(window),
        ));
    }
    slots
        .into_iter()
        .filter_map(|(slot, window)| window.as_ref().map(|window| (slot, window)))
        .filter(|(_, window)| window.state != "reset")
        .max_by(|a, b| {
            let used = |w: &crate::features::quota::WindowDisplay| w.percentage.unwrap_or(-1.0);
            used(a.1).total_cmp(&used(b.1))
        })
        .map(|(slot, window)| {
            (
                window_words(slot),
                window.percentage,
                window.resets_at_ms,
                estimate(window),
            )
        })
}

/// The window whose reset has passed since its last reading (SK-19), in
/// words: the week when both have.
fn reset_since(display: &crate::features::quota::QuotaDisplayInfo) -> Option<&'static str> {
    [
        ("weekly", &display.weekly),
        ("five_hour", &display.five_hour),
    ]
    .into_iter()
    .find(|(_, window)| {
        window
            .as_ref()
            .is_some_and(|window| window.state == "reset")
    })
    .map(|(slot, _)| window_words(slot))
}

/// The sessions open on folder `account_id`, however they started (0.5.7,
/// D-TBD): the stored live ones and `others`, the conversation index's
/// open ones by folder (`sessions::seen::outside_open`, read before the
/// storage lock).
fn live_sessions_on(storage: &Storage, others: &IndexedOpen, account_id: &str) -> u32 {
    let live = storage
        .sessions()
        .live()
        .unwrap_or_default()
        .into_iter()
        .filter(|record| {
            storage
                .profiles()
                .get(&record.profile)
                .is_ok_and(|profile| profile.account.as_str() == account_id)
        })
        .count();
    u32::try_from(live)
        .unwrap_or(u32::MAX)
        .saturating_add(others.get(account_id).copied().unwrap_or(0))
}

/// The index's open sessions by folder (`sessions::seen::open_by_folder`).
type IndexedOpen = std::collections::HashMap<String, u32>;

/// Who a quota notice is about (D-62): limits belong to the Account, so
/// the folders signed in to one share one notice, named by the Account
/// ([`crate::features::subscriptions::SubscriptionInfo::display_name`]).
/// A folder no Account lists (not signed in, a sign-in that can't be
/// read) stands for itself, under its own name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuotaSubject {
    /// What the notice is keyed by: the stored Account's id, or the lone
    /// folder's.
    pub id: String,
    /// Its name: the Account's, or the folder's own.
    pub name: String,
    /// The folder its actions use (a hand-over needs a folder to continue
    /// from; a switch back, one to return to): see [`acting_folder`]. The
    /// notice's `target.account_id`.
    pub folder: String,
    /// D-100 (the 0.4.2 review): when its name is a masked address
    /// ("Acme · l…@acme.com"), the acting folder's own name
    /// ("acme-east"), said first; the address goes whole on the
    /// second line (a masked address wrapped across a title read broken).
    pub short: Option<String>,
}

/// The notice for an account running out of room, from its quota now
/// (a measured or computed reading).
#[must_use]
pub fn low_notice(
    subject: &QuotaSubject,
    window: &str,
    used: Option<f64>,
    resets_at_ms: Option<i64>,
    sessions: u32,
    run_out: bool,
) -> NewNotice {
    low_notice_read(
        subject,
        window,
        Used {
            pct: used,
            estimate: false,
        },
        resets_at_ms,
        sessions,
        run_out,
    )
}

/// D-100: a masked address names the Account ("Acme · l…@…"): the
/// acting folder's own name leads instead, when it isn't one too.
fn folder_short(
    storage: &juggler_core::storage::Storage,
    name: &str,
    folder: &str,
) -> Option<String> {
    if !name.contains('@') {
        return None;
    }
    storage
        .accounts()
        .get(&juggler_core::model::AccountId::new(folder.to_owned()))
        .ok()
        .map(|account| account.label)
        .filter(|label| !label.contains('@'))
}

/// A window's percentage used, and whether it is an estimate.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Used {
    /// Percent used, when read.
    pub pct: Option<f64>,
    /// AJ-E2904: an estimate: the words say "about".
    pub estimate: bool,
}

/// [`low_notice`] from a reading that may be an estimate (AJ-E2904: then
/// its words say "about").
#[must_use]
pub fn low_notice_read(
    subject: &QuotaSubject,
    window: &str,
    used: Used,
    resets_at_ms: Option<i64>,
    sessions: u32,
    run_out: bool,
) -> NewNotice {
    let Used {
        pct: used,
        estimate,
    } = used;
    let label = subject.short.as_deref().unwrap_or(&subject.name);
    // Clamped to 0–100 first: the cast can't truncate.
    #[allow(clippy::cast_possible_truncation)]
    let left = used.map(|used| (100.0 - used).clamp(0.0, 100.0).round() as i64);
    let title = if run_out || left == Some(0) {
        format!("{label} has run out of room")
    } else {
        format!("{label} is almost out of room")
    };
    let detail = match left {
        Some(left) if estimate => format!("About {left}% of its {window} window left"),
        Some(left) => format!("{left}% of its {window} window left"),
        None => format!("Its {window} window is running low"),
    };
    let detail = match &subject.short {
        Some(_) => format!("{} · {}", subject.name, lowercase_first(&detail)),
        None => detail,
    };
    NewNotice {
        key: format!("quota:{}", subject.id),
        kind: "quota".to_owned(),
        title,
        detail,
        data: quota_data(subject, window, resets_at_ms, sessions, None),
        action: Some("hand-over".to_owned()),
        meter: left,
        ..NewNotice::default()
    }
}

/// A used-up window that the account's credits carry on past (the
/// maintainer's report, 0.3.2: "has run out of room" while Codex kept
/// working on its credits): the cover when the window is used up (`run_out`
/// or 0% left) and the credits cover; `None` keeps the room notice.
#[must_use]
pub fn credits_carry_on(
    used: Option<f64>,
    run_out: bool,
    credits: Option<&crate::features::quota::CreditsDisplay>,
) -> Option<crate::features::quota::CreditsCover> {
    let used_up = run_out || used.is_some_and(crate::features::quota::used_up);
    if !used_up {
        return None;
    }
    credits.and_then(crate::features::quota::CreditsDisplay::cover)
}

/// The notice for an account whose window is used up while its credits
/// carry its work on. It informs (work isn't blocked): told once per used-up
/// window, under Earlier, never a need; no empty meter. "Continue on
/// another account…" stays its action.
#[must_use]
pub fn credits_notice(
    subject: &QuotaSubject,
    window: &str,
    resets_at_ms: Option<i64>,
    sessions: u32,
    cover: crate::features::quota::CreditsCover,
) -> NewNotice {
    let label = &subject.name;
    let left = cover.left_words();
    let title = if left.is_some() {
        format!("{label} is using its credits")
    } else {
        format!("{label} is probably using its credits")
    };
    let detail = match &left {
        Some(left) => format!("Its {window} window is used up · {left}"),
        None => format!("Its {window} window is used up"),
    };
    NewNotice {
        key: format!(
            "credits:{}:{}",
            subject.id,
            resets_at_ms.map_or(0, |at| at / 60_000)
        ),
        kind: "quota".to_owned(),
        title,
        detail,
        data: quota_data(
            subject,
            window,
            resets_at_ms,
            sessions,
            Some(left.unwrap_or_default()),
        ),
        action: Some("hand-over".to_owned()),
        meter: None,
        ..NewNotice::default()
    }
}

/// A quota notice's data: the folder it is about, its window, reset,
/// sessions and Account name, and the credits words when credits carry on.
fn quota_data(
    subject: &QuotaSubject,
    window: &str,
    resets_at_ms: Option<i64>,
    sessions: u32,
    credits: Option<String>,
) -> String {
    account_window_data(
        subject,
        &NoticeFacts {
            credits,
            ..account_window_facts(subject, window, resets_at_ms, sessions)
        },
    )
}

/// An Account window's facts (its window, reset, live sessions and
/// name), as its room's notices keep them.
pub(super) fn account_window_facts(
    subject: &QuotaSubject,
    window: &str,
    resets_at_ms: Option<i64>,
    sessions: u32,
) -> NoticeFacts {
    NoticeFacts {
        window: Some(window.to_owned()),
        resets_at_ms,
        sessions: Some(sessions),
        account: Some(subject.name.clone()),
        ..NoticeFacts::default()
    }
}

/// A notice's data about `subject`'s room: its folder to open, `facts`.
pub(super) fn account_window_data(subject: &QuotaSubject, facts: &NoticeFacts) -> String {
    centre::data_of(
        &NoticeTarget {
            account_id: Some(subject.folder.clone()),
            ..NoticeTarget::default()
        },
        facts,
    )
}

/// One subject's folders (D-62): an Account's, in the order AI Juggler
/// lists them, or a lone folder.
struct Group<'a> {
    id: String,
    name: String,
    folders: Vec<&'a juggler_core::model::Account>,
}

/// The folders, grouped by the Account each is signed in to (`accounts`,
/// by folder); a folder in none is a group of its own.
fn groups<'a>(
    folders: &'a [juggler_core::model::Account],
    accounts: &std::collections::BTreeMap<String, crate::features::subscriptions::FolderAccount>,
    tool_words: impl Fn(&str) -> String,
) -> Vec<Group<'a>> {
    let mut out: Vec<Group<'a>> = Vec::new();
    for folder in folders {
        let Some(account) = accounts.get(folder.id.as_str()) else {
            out.push(Group {
                id: folder.id.to_string(),
                name: folder.label.clone(),
                folders: vec![folder],
            });
            continue;
        };
        match out.iter_mut().find(|group| group.id == account.id) {
            Some(group) => group.folders.push(folder),
            None => out.push(Group {
                id: account.id.clone(),
                name: account.name.clone(),
                folders: vec![folder],
            }),
        }
    }
    let mut names: Vec<String> = out.iter().map(|group| group.name.clone()).collect();
    let tools: Vec<&str> = out
        .iter()
        .map(|group| group.folders[0].harness.as_str())
        .collect();
    names_apart(&mut names, &tools, tool_words);
    for (group, name) in out.iter_mut().zip(names) {
        group.name = name;
    }
    out
}

/// SK48-8 (the 0.5.0 walk, F3): notices listed together in the bell tell
/// twin Accounts apart as every list does (the UI's `accountNamesApart`):
/// two that share a name carry their tool ("Personal (Codex)"), unless
/// the name says it already.
fn names_apart(names: &mut [String], tools: &[&str], tool_words: impl Fn(&str) -> String) {
    let before = names.to_vec();
    for (name, tool) in names.iter_mut().zip(tools) {
        if before.iter().filter(|other| *other == name).count() < 2 {
            continue;
        }
        let words = tool_words(tool);
        if !words.is_empty() && !name.contains(&words) {
            *name = format!("{name} ({words})");
        }
    }
}

/// True when `display` carries a real reading (a window with its
/// percentage), as the UI's runway reads one.
fn has_reading(display: &crate::features::quota::QuotaDisplayInfo) -> bool {
    display.unavailable_reason.is_none()
        && [&display.five_hour, &display.weekly]
            .into_iter()
            .flatten()
            .any(|window| {
                window.percentage.is_some_and(f64::is_finite)
                    && !matches!(
                        window.state.as_str(),
                        "unknown" | "learning" | "unmeasured" | "reset"
                    )
            })
}

/// Which of an Account's folders' readings is its own now (one runway for
/// all of them, as the UI's `accountDisplay` picks): the newest real
/// reading; with none, the first folder's.
#[must_use]
pub fn newest_reading(displays: &[crate::features::quota::QuotaDisplayInfo]) -> usize {
    let when = |display: &crate::features::quota::QuotaDisplayInfo| {
        [&display.five_hour, &display.weekly]
            .into_iter()
            .flatten()
            .filter_map(|window| window.measured_at_ms)
            .max()
            .unwrap_or(0)
    };
    displays
        .iter()
        .enumerate()
        .filter(|(_, display)| has_reading(display))
        .max_by_key(|(at, display)| (when(display), std::cmp::Reverse(*at)))
        .map_or(0, |(at, _)| at)
}

/// The folder an Account's notice acts on (`live`: sessions open on each
/// folder; `reading`: the folder its reading came from): the one with the
/// most sessions open, since a hand-over continues one of them; the
/// reading's on a tie or with none open.
#[must_use]
pub fn acting_folder(live: &[u32], reading: usize) -> usize {
    let most = live.iter().copied().max().unwrap_or(0);
    if most == 0 || live.get(reading) == Some(&most) {
        return reading;
    }
    live.iter()
        .position(|open| *open == most)
        .unwrap_or(reading)
}

/// One account's turn in the quota pass (0.3.2: split out when the
/// credits watch joined it).
struct AccountPass<'a> {
    storage: &'a Storage,
    emitted: &'a [crate::features::alerts::dto::AlertEventInfo],
    open: &'a [String],
    /// The index's open sessions by folder ([`live_sessions_on`]).
    others: &'a IndexedOpen,
    now: i64,
}

type Told = Vec<(Target, Kind, centre::NoticeInfo)>;

/// A subject with room again, and its window, told once the work that can
/// switch back to it is known.
struct RoomAgain {
    subject: QuotaSubject,
    folders: Vec<String>,
    window: &'static str,
    /// When the window was due to reset, as its need kept it.
    was_due: Option<i64>,
}

/// The keys subject `id`'s room need may be open under: its own; and,
/// before 0.4 (D-62) each folder had a need of its own, each of its
/// folders' (an Account's folders' needs are its own now).
fn need_keys(id: &str, folders: &[&str]) -> Vec<String> {
    std::iter::once(id)
        .chain(folders.iter().copied().filter(|folder| *folder != id))
        .map(|key| format!("quota:{key}"))
        .collect()
}

/// Whether subject `id` carries on with its credits: kept under its id
/// (before 0.4, under a folder's: moved to the Account's now).
fn carrying_on(
    on_credits: &mut std::collections::BTreeSet<String>,
    id: &str,
    folders: &[&str],
) -> bool {
    let mut carrying = on_credits.contains(id);
    for folder in folders.iter().filter(|folder| **folder != id) {
        carrying |= on_credits.remove(*folder);
    }
    if carrying {
        on_credits.insert(id.to_owned());
    }
    carrying
}

impl AccountPass<'_> {
    /// AJ-E3704 G3: each of the Account's folders' alerts this pass (the
    /// first warning, the last, out of room) kept as a runway crossing,
    /// per Account (D-62): two folders on one Account tell one.
    fn crossings(&self, group: &Group<'_>) {
        let folders: Vec<&str> = group.folders.iter().map(|f| f.id.as_str()).collect();
        let mut live: Option<u32> = None;
        for event in self
            .emitted
            .iter()
            .filter(|event| folders.contains(&event.account.as_str()))
        {
            let (Some(phase), Some(quota)) = (runway_phase(&event.kind), event.quota.as_ref())
            else {
                continue;
            };
            let sessions = *live.get_or_insert_with(|| {
                folders
                    .iter()
                    .map(|folder| live_sessions_on(self.storage, self.others, folder))
                    .fold(0_u32, u32::saturating_add)
            });
            let subject = QuotaSubject {
                id: group.id.clone(),
                name: group.name.clone(),
                folder: event.account.clone(),
                short: None,
            };
            let crossing = Crossing {
                phase,
                window: window_words(&quota.window),
                left: quota.left_pct,
                estimate: quota.estimate,
                resets_at_ms: quota.resets_at_ms,
                sessions,
            };
            let _ = centre::record(self.storage, &runway_notice(&subject, &crossing), self.now);
        }
    }

    /// The Account's reading now: its newest folder's display, and which
    /// of its folders that is.
    fn reading(&self, group: &Group<'_>) -> (usize, crate::features::quota::QuotaDisplayInfo) {
        let mut displays: Vec<_> = group
            .folders
            .iter()
            .map(|folder| {
                crate::features::quota::quota_display_inner(self.storage, folder, self.now)
            })
            .collect();
        let reading = newest_reading(&displays);
        (reading, displays.swap_remove(reading))
    }

    fn run(
        &self,
        group: &Group<'_>,
        on_credits: &mut std::collections::BTreeSet<String>,
        told: &mut Told,
        room_again: &mut Vec<RoomAgain>,
    ) {
        let id = group.id.as_str();
        let folders: Vec<&str> = group.folders.iter().map(|f| f.id.as_str()).collect();
        let own_key = format!("quota:{id}");
        let keys = need_keys(id, &folders);
        let low_now = self.emitted.iter().rfind(|event| {
            folders.contains(&event.account.as_str()) && LOW_KINDS.contains(&event.kind.as_str())
        });
        let is_open = keys.iter().any(|key| self.open.contains(key));
        let carrying = carrying_on(on_credits, id, &folders);
        if low_now.is_none() && !is_open && !carrying {
            return;
        }
        let (reading, display) = self.reading(group);
        // SK-19: a window past its reset isn't measured since; with no
        // other reading, it is that window, and no figure.
        let reset = reset_since(&display);
        let Some((window, used, resets_at, estimate)) =
            fullest(&display).or_else(|| reset.map(|window| (window, None, None, false)))
        else {
            return;
        };
        let live: Vec<u32> = folders
            .iter()
            .map(|folder| live_sessions_on(self.storage, self.others, folder))
            .collect();
        let sessions = live
            .iter()
            .fold(0_u32, |sum, open| sum.saturating_add(*open));
        let folder = folders[acting_folder(&live, reading)].to_owned();
        let subject = QuotaSubject {
            id: id.to_owned(),
            short: folder_short(self.storage, &group.name, &folder),
            name: group.name.clone(),
            folder,
        };
        if carrying && !used.is_some_and(crate::features::quota::used_up) {
            // Its window reset: no longer on its credits.
            on_credits.remove(id);
            if low_now.is_none() && !is_open {
                return;
            }
        }
        // Room again: under half used now; or, with no figure now, a
        // window has reset since the reading that made it low (SK-19:
        // that reading stayed "almost out of room… running low").
        let has_room = used.map_or(reset.is_some(), |used| used < ROOM_AGAIN_USED_PCT);
        if is_open && low_now.is_none() && has_room {
            // AJ-E3704 G3: the window's reset time, as the need it ends
            // kept it, so the reset joins that window's crossings' card.
            let was_due = super::runway::was_due(self.storage, &keys);
            let mut ended = false;
            for key in &keys {
                ended |= centre::end_need(self.storage, key, self.now).unwrap_or(false);
            }
            if ended {
                room_again.push(RoomAgain {
                    subject,
                    folders: folders.iter().map(|folder| (*folder).to_owned()).collect(),
                    // The window that reset, when one has.
                    window: reset.unwrap_or(window),
                    was_due,
                });
            }
            return;
        }
        // Carrying on with credits that ran out: the window is used up,
        // so it has run out of room now.
        let credits_gone = on_credits.contains(id);
        let run_out = credits_gone || low_now.is_some_and(|event| event.kind == "exhausted");
        // 0.3.2: used up, but its credits carry the work on — said
        // once, under Earlier; any room need it had ends (work isn't
        // blocked, so nothing needs the user).
        if let Some(cover) = credits_carry_on(used, run_out, display.credits.as_ref()) {
            on_credits.insert(id.to_owned());
            if is_open {
                for key in &keys {
                    let _ = centre::end_need(self.storage, key, self.now);
                }
            }
            let notice = credits_notice(&subject, window, resets_at, sessions, cover);
            if let Ok(Some(info)) = centre::record(self.storage, &notice, self.now) {
                told.push((Target::Account(subject.folder.clone()), Kind::Quota, info));
            }
            return;
        }
        on_credits.remove(id);
        if credits_gone
            && low_now.is_none()
            && !is_open
            && !used.is_some_and(crate::features::quota::used_up)
        {
            return;
        }
        // One need per Account: a folder's own (from before 0.4) gives way.
        for key in keys.iter().filter(|key| **key != own_key) {
            if self.open.contains(key) {
                let _ = centre::end_need(self.storage, key, self.now);
            }
        }
        let notice = low_notice_read(
            &subject,
            window,
            Used {
                pct: used,
                estimate,
            },
            resets_at,
            sessions,
            run_out,
        );
        if let Ok(Some(info)) = centre::open_need(self.storage, &notice, self.now) {
            told.push((Target::Account(subject.folder.clone()), Kind::Quota, info));
        }
    }
}

/// Where the accounts carrying on with their credits are kept.
const ON_CREDITS_KEY: &str = "quota_on_credits";

/// The accounts carrying on with their credits (0.3.2).
fn on_credits_of(storage: &juggler_core::storage::Storage) -> std::collections::BTreeSet<String> {
    storage
        .app_settings()
        .get(ON_CREDITS_KEY)
        .ok()
        .flatten()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

fn save_on_credits(
    storage: &juggler_core::storage::Storage,
    ids: &std::collections::BTreeSet<String>,
) {
    if let Ok(raw) = serde_json::to_string(ids) {
        let _ = storage.app_settings().set(ON_CREDITS_KEY, &raw);
    }
}

/// The work that moved away from an account and can come back to it now
/// (D-05's switch back, AJ-E207's suggestions): the newest such session,
/// by its row's name, and how many there are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwitchBack {
    /// The session the work went on in, on the other account (the one a
    /// switch back starts from).
    pub session_id: String,
    /// Its name, as its row says it.
    pub name: String,
    /// How many sessions can switch back (this one included).
    pub count: u32,
}

/// The notice for an account with room again. With work that moved away
/// from it (`back`), its one action is Switch back (the newest; the rest
/// keep their switch-back card on their own page); else it opens the
/// account.
#[must_use]
pub fn reset_notice(
    subject: &QuotaSubject,
    window: &str,
    at_ms: i64,
    back: Option<&SwitchBack>,
) -> NewNotice {
    let label = &subject.name;
    let detail = match back {
        Some(back) if back.count > 1 => format!(
            "“{}” and {} more can switch back to it",
            back.name,
            back.count - 1
        ),
        Some(back) => format!("“{}” can switch back to it", back.name),
        None => "Sessions on it can carry on".to_owned(),
    };
    NewNotice {
        key: format!("reset:{}:{}", subject.id, at_ms / 60_000),
        kind: "reset".to_owned(),
        title: format!("{label} has room again — {} reset", reset_words(window)),
        detail,
        data: reset_data(subject, window, back, None),
        action: Some(
            if back.is_some() {
                "switch-back"
            } else {
                "open"
            }
            .to_owned(),
        ),
        ..NewNotice::default()
    }
}

/// The work that can switch back to each subject in `subjects` (its id and
/// folders), from the switch-back suggestions (whose folder has room
/// again): the newest session first, by its last activity.
fn switch_backs(
    state: &Arc<AppState>,
    subjects: &[(String, Vec<String>)],
) -> Vec<(String, SwitchBack)> {
    let Ok(suggestions) = crate::features::switch::back::switch_back_suggestions_impl(state) else {
        return Vec::new();
    };
    let last_activity = |id: &str| -> i64 {
        state
            .storage
            .lock()
            .ok()
            .and_then(|storage| {
                storage
                    .sessions()
                    .get(&juggler_core::model::SessionId::new(id))
                    .ok()
            })
            .map_or(0, |record| {
                record.last_activity.unwrap_or(record.started_at).millis()
            })
    };
    let mut out = Vec::new();
    for (subject, folders) in subjects {
        let mut returns: Vec<(i64, &str)> = suggestions
            .iter()
            .filter(|suggestion| folders.contains(&suggestion.original_account_id))
            .map(|suggestion| {
                (
                    last_activity(&suggestion.session_id),
                    suggestion.session_id.as_str(),
                )
            })
            .collect();
        returns.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
        let mut seen = std::collections::HashSet::new();
        returns.retain(|(_, id)| seen.insert(*id));
        let Some((_, newest)) = returns.first() else {
            continue;
        };
        out.push((
            subject.clone(),
            SwitchBack {
                session_id: (*newest).to_owned(),
                name: super::describe(state, newest).name,
                count: u32::try_from(returns.len()).unwrap_or(u32::MAX),
            },
        ));
    }
    out
}

/// A notice's data for the Account `account_id` named `label` (its Open
/// goes there).
fn account_data(account_id: &str, label: &str) -> String {
    centre::data_of(
        &NoticeTarget {
            account_id: Some(account_id.to_owned()),
            ..NoticeTarget::default()
        },
        &NoticeFacts {
            account: Some(label.to_owned()),
            ..NoticeFacts::default()
        },
    )
}

/// A plan renewing soon (the digest's line), as a notice: `account_id`
/// is the folder it was read for (its Open goes there), `label` what it
/// is called (D-62: the renewal is the Account's, so its name; a folder
/// no Account lists, its own).
#[must_use]
pub fn renewal_notice(account_id: &str, label: &str, text: &str) -> NewNotice {
    NewNotice {
        key: format!("renewal:{account_id}:{text}"),
        kind: "renewal".to_owned(),
        title: format!("{label}: {text}"),
        data: account_data(account_id, label),
        action: Some("open".to_owned()),
        ..NewNotice::default()
    }
}

/// D-84: an app or profile seen running that the user hasn't added:
/// offered once, never added. Its Open goes to Settings › Desktop apps,
/// where Add and Not now are.
#[must_use]
pub fn found_notice(id: &str, label: &str) -> NewNotice {
    NewNotice {
        key: format!("found:{id}"),
        kind: "found".to_owned(),
        title: format!("Found on this computer: {label}"),
        detail: "Not in AI Juggler unless you add it: Settings › Desktop apps.".to_owned(),
        data: centre::data_of(
            &NoticeTarget {
                page: Some("desktop_apps".to_owned()),
                ..NoticeTarget::default()
            },
            &NoticeFacts::default(),
        ),
        action: Some("open".to_owned()),
        ..NewNotice::default()
    }
}

/// 0.4.1: the user's own install found no keychain it could use without
/// asking, so its keys (the Figurehead device token, the vault key,
/// service keys, the Fleet identity) are in owner-only files in its data
/// folder. Told once (its key is fixed); labs, tests and Dev builds, which
/// choose files on purpose, never say it.
#[must_use]
pub fn secrets_in_files_notice() -> NewNotice {
    NewNotice {
        key: "secrets-in-files".to_owned(),
        kind: "secrets-in-files".to_owned(),
        title: "AI Juggler keeps its keys in a private file".to_owned(),
        detail: "No keychain could be reached without asking you, so its keys are in files only you can open, in AI Juggler's data folder. Nothing was shown or changed in your keychain.".to_owned(),
        data: centre::data_of(
            &NoticeTarget {
                page: Some("settings".to_owned()),
                ..NoticeTarget::default()
            },
            &NoticeFacts::default(),
        ),
        action: Some("open".to_owned()),
        ..NewNotice::default()
    }
}

/// D-92: the pools whose Lead was an App, Account, tool, Mac or everyone
/// had it moved to Member by the V49 migration; said once, then the count
/// is cleared.
pub fn broad_leads_moved_once(state: &Arc<AppState>) {
    let Ok(storage) = state.storage.lock() else {
        return;
    };
    let Ok(Some(count)) = storage.app_settings().get(BROAD_LEADS_MOVED) else {
        return;
    };
    let moved = count.trim().parse::<u32>().unwrap_or(0);
    if moved > 0 {
        let notice = NewNotice {
            key: "pools:broad-leads-moved".to_owned(),
            kind: "pools".to_owned(),
            title: if moved == 1 {
                "A pool's Lead is now a Member".to_owned()
            } else {
                format!("{moved} pools' Leads are now Members")
            },
            detail: "Lead is one session: an App, Account, tool or everyone brings in many, so it can't lead. Pick one session to lead on the pool's canvas.".to_owned(),
            data: centre::data_of(
                &NoticeTarget {
                    page: Some("pools".to_owned()),
                    ..NoticeTarget::default()
                },
                &NoticeFacts::default(),
            ),
            action: Some("open".to_owned()),
            ..NewNotice::default()
        };
        let _ = centre::record(&storage, &notice, crate::commands::now_millis());
    }
    let _ = storage.app_settings().set(BROAD_LEADS_MOVED, "0");
}

/// The V49 migration's count of Leads moved (D-92).
pub const BROAD_LEADS_MOVED: &str = "pools.broad_leads_moved";

/// Records [`secrets_in_files_notice`] when this run is the user's own
/// install and fell back to files only because no keychain was reachable.
pub fn secrets_in_files_if_fallen_back(state: &Arc<AppState>) {
    if crate::edition::current() == crate::edition::Edition::Dev
        || crate::edition::secrets_kept_in_files() != Some("no keychain could be reached")
    {
        return;
    }
    let now = crate::commands::now_millis();
    if let Ok(storage) = state.storage.lock() {
        let _ = centre::record(&storage, &secrets_in_files_notice(), now);
    }
}

/// AJ-E2006: an import that left links pointing outside its folder, or
/// copied files that look like they hold a secret, says so once (`None`
/// when there is nothing to tell). The detail lists each, masked.
#[must_use]
pub fn import_notice(
    account_id: &str,
    label: &str,
    left_outside: &[String],
    secrets: &[String],
) -> Option<NewNotice> {
    if left_outside.is_empty() && secrets.is_empty() {
        return None;
    }
    let mut lines = Vec::new();
    if !left_outside.is_empty() {
        lines.push(
            "Left out, because they point outside the folder (link them again if you want them):"
                .to_owned(),
        );
        lines.extend(left_outside.iter().map(|line| format!("• {line}")));
    }
    if !secrets.is_empty() {
        lines.push("These copied files hold what looks like a secret. They stay on this computer; remove it if it shouldn't be there:".to_owned());
        lines.extend(secrets.iter().map(|line| format!("• {line}")));
    }
    let things = left_outside.len() + secrets.len();
    Some(NewNotice {
        key: format!("import:{account_id}"),
        kind: "import".to_owned(),
        title: format!(
            "{label}: imported, {things} {} to look at",
            if things == 1 { "thing" } else { "things" }
        ),
        detail: lines.join("\n"),
        data: account_data(account_id, label),
        action: Some("open".to_owned()),
        ..NewNotice::default()
    })
}

/// AJ-E611's alert pass, as notices: an account the pass found running
/// low opens (or refreshes) its need; one that has room again ends it and
/// says so. Called after each pass with what it emitted.
///
/// D-62: the alerts are per folder, the notices per Account (its folders
/// share its limits): one notice for all its folders, named by it, from
/// its newest reading ([`newest_reading`]), acting on the folder with its
/// open sessions ([`acting_folder`]). A renewal is the Account's too,
/// so its line names it. The Accounts are read only when there is
/// something to tell.
pub fn quota_pass(state: &Arc<AppState>, emitted: &[crate::features::alerts::dto::AlertEventInfo]) {
    quota_pass_at(state, emitted, crate::commands::now_millis());
}

/// [`quota_pass`] at `now` (tests step the clock past a reset).
pub fn quota_pass_at(
    state: &Arc<AppState>,
    emitted: &[crate::features::alerts::dto::AlertEventInfo],
    now: i64,
) {
    let mut told = Vec::new();
    let renewals = emitted.iter().any(|event| event.kind == "digest");
    let (accounts, others) = if renewals || quota_work(state, emitted) {
        (
            crate::features::subscriptions::folder_accounts(state),
            crate::features::sessions::seen::open_by_folder(state),
        )
    } else {
        (std::collections::BTreeMap::new(), IndexedOpen::new())
    };
    // Subjects with room again, told once the work that can switch back to
    // each is known (it reads storage itself).
    let mut room_again: Vec<RoomAgain> = Vec::new();
    {
        let Ok(storage) = state.storage.lock() else {
            return;
        };
        let folders = storage.accounts().list().unwrap_or_default();
        let open: Vec<String> = storage
            .notices()
            .open_needs()
            .unwrap_or_default()
            .into_iter()
            .filter(|row| row.kind == "quota")
            .map(|row| row.key)
            .collect();
        // The hourly digest's lines (a plan renewing soon): told once each,
        // under Earlier.
        for event in emitted.iter().filter(|event| event.kind == "digest") {
            let own = folders
                .iter()
                .find(|account| account.id.as_str() == event.account)
                .map_or("An account", |account| account.label.as_str());
            let label = crate::features::subscriptions::folder_name(&accounts, &event.account, own);
            let _ = centre::record(
                &storage,
                &renewal_notice(&event.account, &label, &event.text),
                now,
            );
        }
        // 0.3.2: accounts carrying on with their credits, watched each
        // pass: the alert that said "used up" fires once, so credits that
        // run out mid-window would otherwise go unsaid.
        let mut on_credits = on_credits_of(&storage);
        let before = on_credits.clone();
        let pass = AccountPass {
            storage: &storage,
            emitted,
            open: &open,
            others: &others,
            now,
        };
        for group in groups(&folders, &accounts, |tool| {
            crate::features::subscriptions::tool_words(state, tool)
        }) {
            pass.crossings(&group);
            pass.run(&group, &mut on_credits, &mut told, &mut room_again);
        }
        if on_credits != before {
            save_on_credits(&storage, &on_credits);
        }
    }
    // 0.3: the work that moved away from an account that has room again
    // can switch back (D-05), from the notice itself.
    if !room_again.is_empty() {
        let subjects: Vec<(String, Vec<String>)> = room_again
            .iter()
            .map(|room| (room.subject.id.clone(), room.folders.clone()))
            .collect();
        let backs = switch_backs(state, &subjects);
        for room in &room_again {
            let back = backs
                .iter()
                .find(|(subject, _)| *subject == room.subject.id)
                .map(|(_, back)| back);
            let mut notice = reset_notice(&room.subject, room.window, now, back);
            notice.data = reset_data(&room.subject, room.window, back, room.was_due);
            if let Ok(storage) = state.storage.lock()
                && let Ok(Some(info)) = centre::record(&storage, &notice, now)
            {
                told.push((
                    Target::Account(room.subject.folder.clone()),
                    Kind::Reset,
                    info,
                ));
            }
        }
    }
    for (target, kind, info) in told {
        super::model_event(state, target, kind, &info);
    }
    super::changed(state);
}

/// Whether the quota pass has anything to look at: an alert that an
/// account runs low, a room need open, or an account on its credits.
fn quota_work(
    state: &Arc<AppState>,
    emitted: &[crate::features::alerts::dto::AlertEventInfo],
) -> bool {
    if emitted
        .iter()
        .any(|event| LOW_KINDS.contains(&event.kind.as_str()))
    {
        return true;
    }
    let Ok(storage) = state.storage.lock() else {
        return false;
    };
    !on_credits_of(&storage).is_empty()
        || storage
            .notices()
            .open_needs()
            .unwrap_or_default()
            .iter()
            .any(|row| row.kind == "quota")
}

/// A session finished on its own: told once, under Earlier.
pub fn finished(state: &Arc<AppState>, session_id: &str) {
    let about = super::describe(state, session_id);
    let now = crate::commands::now_millis();
    let notice = NewNotice {
        key: format!("finished:{session_id}"),
        kind: "finished".to_owned(),
        title: format!("“{}” finished", about.name),
        detail: [about.place, about.account]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" · "),
        project_id: about.project_id,
        data: centre::data_of(
            &NoticeTarget {
                session_id: Some(session_id.to_owned()),
                ..NoticeTarget::default()
            },
            &NoticeFacts::default(),
        ),
        action: Some("open".to_owned()),
        ..NewNotice::default()
    };
    record_notice(state, &notice, now);
}

/// 0.3.3: an app or profile kept alive stopped and was started again
/// (`attempt` of the tries keep alive allows): told once per start, under
/// Earlier; its action opens Settings › Desktop apps, where keep alive is
/// turned off. 0.3.8: `lost`, it ran on with no window after macOS
/// restarted its display, and was quit and started again.
pub fn app_started_again(
    state: &Arc<AppState>,
    place_id: &str,
    label: &str,
    attempt: usize,
    lost: bool,
) {
    let now = crate::commands::now_millis();
    let attempt = u32::try_from(attempt).unwrap_or(u32::MAX);
    let tries = u32::try_from(crate::features::sessions::restart::TRIES).unwrap_or(u32::MAX);
    record_notice(
        state,
        &NewNotice {
            key: format!("app-started:{place_id}:{attempt}:{now}"),
            kind: "app-started".to_owned(),
            title: if lost {
                format!("{label} lost its window and was restarted")
            } else {
                format!("{label} stopped and was started again")
            },
            detail: format!("Keep alive · try {attempt} of {tries} in 10 minutes"),
            data: centre::data_of(
                &NoticeTarget {
                    page: Some("desktop_apps".to_owned()),
                    ..NoticeTarget::default()
                },
                &NoticeFacts {
                    attempt: Some(attempt),
                    tries: Some(tries),
                    ..NoticeFacts::default()
                },
            ),
            action: Some("keep-alive".to_owned()),
            ..NewNotice::default()
        },
        now,
    );
}

/// 0.3.3: keep alive stopped starting an app or profile, and why (it
/// stopped too often, it couldn't start, the user stopped it here).
pub fn keep_alive_paused(state: &Arc<AppState>, place_id: &str, label: &str, why: &str) {
    let now = crate::commands::now_millis();
    record_notice(
        state,
        &NewNotice {
            key: format!("keep-alive-paused:{place_id}:{now}"),
            kind: "keep-alive-paused".to_owned(),
            title: format!("Keep alive paused for {label}"),
            detail: format!(
                "Not started again: {why}. Open it to start it and keep it alive again."
            ),
            data: centre::data_of(
                &NoticeTarget {
                    page: Some("desktop_apps".to_owned()),
                    ..NoticeTarget::default()
                },
                &NoticeFacts::default(),
            ),
            action: Some("keep-alive".to_owned()),
            ..NewNotice::default()
        },
        now,
    );
}

/// AJ-E2321: a move a crash left part way that AI Juggler couldn't settle
/// by itself: its Apps stay closed until the person Finishes or Undoes it
/// on the conversation's page (one notice per move).
pub fn move_unfinished(state: &Arc<AppState>, move_id: &str, conversation: &str, finishable: bool) {
    let now = crate::commands::now_millis();
    let what = if finishable { "Finish or Undo" } else { "Undo" };
    record_notice(
        state,
        &NewNotice {
            key: format!("move-unfinished:{move_id}"),
            // A crash's leftover: listed with crashes and restarts.
            kind: "restarted".to_owned(),
            title: "A move didn't finish".to_owned(),
            detail: format!(
                "AI Juggler stopped while moving this conversation. Its Apps stay closed until you {what} the move on its page."
            ),
            data: centre::data_of(
                &NoticeTarget {
                    conversation_id: Some(conversation.to_owned()),
                    ..NoticeTarget::default()
                },
                &NoticeFacts::default(),
            ),
            action: Some("open".to_owned()),
            ..NewNotice::default()
        },
        now,
    );
}

/// 0.5.1 F92: an App a move had quit (AI Juggler stopped part way
/// through it) that startup recovery couldn't start again: what happened
/// and why, with Start (one notice per App and start).
pub fn move_app_not_started(state: &Arc<AppState>, place_id: &str, label: &str, why: &str) {
    let now = crate::commands::now_millis();
    record_notice(
        state,
        &NewNotice {
            key: format!("move-app-not-started:{place_id}:{now}"),
            kind: "app-not-started".to_owned(),
            title: format!("{label} is still closed"),
            detail: format!(
                "AI Juggler stopped during a move that had closed it, and couldn't start it again: {}.",
                why.trim_end_matches('.')
            ),
            data: centre::data_of(
                &NoticeTarget {
                    place_id: Some(place_id.to_owned()),
                    page: Some("desktop_apps".to_owned()),
                    ..NoticeTarget::default()
                },
                &NoticeFacts::default(),
            ),
            action: Some("start-app".to_owned()),
            ..NewNotice::default()
        },
        now,
    );
}

pub(crate) fn record_notice(state: &Arc<AppState>, notice: &NewNotice, now: i64) {
    let recorded = state
        .storage
        .lock()
        .ok()
        .and_then(|storage| centre::record(&storage, notice, now).ok().flatten());
    if recorded.is_some() {
        super::changed(state);
    }
}

/// AJ-E1408, D-87: a told overload alert that is over, kept under Earlier
/// in the notification centre: what it said and how long it lasted. While
/// on, it was in Needs you and the header's This Mac line (never a banner
/// across the page), so the bell never shows it twice.
#[must_use]
pub fn machine_notice(ended: &crate::machine_alerts::EndedAlert) -> NewNotice {
    let alert = &ended.alert;
    let minutes = (ended.ended_ms - alert.since_ms).max(0) / 60_000;
    let lasted = match minutes {
        0 => "under a minute".to_owned(),
        1 => "1 minute".to_owned(),
        n => format!("{n} minutes"),
    };
    NewNotice {
        key: format!("this-mac:{}:{}", alert.key, alert.since_ms),
        kind: "this-mac".to_owned(),
        title: format!("Over now: {}", lowercase_first(&alert.title)),
        detail: format!(
            "It lasted {lasted}. {}.",
            alert.detail.trim_end_matches('.')
        ),
        data: centre::data_of(
            &NoticeTarget {
                page: Some("this_mac".to_owned()),
                ..NoticeTarget::default()
            },
            &NoticeFacts::default(),
        ),
        action: Some("open".to_owned()),
        ..NewNotice::default()
    }
}

fn lowercase_first(words: &str) -> String {
    let mut chars = words.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_lowercase().chain(chars).collect()
    })
}

/// Records the told alerts This Mac found over (see [`machine_notice`]).
pub fn machine_alerts(
    state: &Arc<AppState>,
    ended: &[crate::machine_alerts::EndedAlert],
    now: i64,
) {
    for one in ended {
        record_notice(state, &machine_notice(one), now);
    }
}

/// A session crashed and was started again (`attempt` of `tries`): told
/// once per try, under Earlier; its action opens the new session.
pub fn restarted(
    state: &Arc<AppState>,
    crashed: &str,
    replacement: &str,
    attempt: usize,
    tries: usize,
) {
    let about = super::describe(state, crashed);
    let now = crate::commands::now_millis();
    let attempt = u32::try_from(attempt).unwrap_or(u32::MAX);
    let tries = u32::try_from(tries).unwrap_or(u32::MAX);
    let notice = NewNotice {
        key: format!("restarted:{crashed}:{attempt}"),
        kind: "restarted".to_owned(),
        title: format!(
            "“{}” crashed and was restarted (try {attempt} of {tries})",
            about.name
        ),
        detail: [about.place, about.account]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" · "),
        project_id: about.project_id,
        data: centre::data_of(
            &NoticeTarget {
                session_id: Some(replacement.to_owned()),
                ..NoticeTarget::default()
            },
            &NoticeFacts {
                attempt: Some(attempt),
                tries: Some(tries),
                ..NoticeFacts::default()
            },
        ),
        action: Some("see-why".to_owned()),
        ..NewNotice::default()
    };
    let recorded = state
        .storage
        .lock()
        .ok()
        .and_then(|storage| centre::record(&storage, &notice, now).ok().flatten());
    if let Some(info) = recorded {
        super::model_event(
            state,
            Target::Session(replacement.to_owned()),
            Kind::Crashed,
            &info,
        );
        super::changed(state);
    }
}

/// AJ-E2912: debug mode turned itself off after its days (it was turned
/// on at `since`): told once, under Earlier; it opens Diagnostics, where
/// the log stays until it's cleared.
pub fn debug_mode_stopped(storage: &Storage, since: i64, now: i64) {
    use crate::features::app::diagnostics::debug_log::DAYS_ON;
    let notice = NewNotice {
        key: format!("debug-off:{since}"),
        kind: "debug".to_owned(),
        title: "Debug mode turned itself off".to_owned(),
        detail: format!(
            "It was on for {DAYS_ON} days. Its log stays until you clear it in Settings › Advanced."
        ),
        data: centre::data_of(
            &NoticeTarget {
                page: Some("diagnostics".to_owned()),
                ..NoticeTarget::default()
            },
            &NoticeFacts::default(),
        ),
        action: Some("open".to_owned()),
        ..NewNotice::default()
    };
    let _ = centre::record(storage, &notice, now);
}

/// The notice for an update, when the status is one worth telling: a new
/// version found, or one installed and ready.
#[must_use]
pub fn update_notice(status: &crate::updates::UpdateStatusInfo) -> Option<NewNotice> {
    let version = status.available.as_ref()?.version.clone();
    let (key, title) = match status.state.as_str() {
        "available" => (
            format!("update:{version}:available"),
            format!("AI Juggler {version} is available"),
        ),
        "installed" => (
            format!("update:{version}:installed"),
            format!("AI Juggler {version} is ready"),
        ),
        _ => return None,
    };
    Some(NewNotice {
        key,
        kind: "update".to_owned(),
        title,
        detail: if status.state == "installed" {
            "Restart when you're ready — nothing restarts by itself".to_owned()
        } else {
            "Nothing is installed until you choose".to_owned()
        },
        data: centre::data_of(
            &NoticeTarget {
                page: Some("updates".to_owned()),
                ..NoticeTarget::default()
            },
            &NoticeFacts {
                version: Some(version),
                channel: Some(status.channel.clone()),
                ..NoticeFacts::default()
            },
        ),
        action: Some("whats-new".to_owned()),
        ..NewNotice::default()
    })
}

/// Where updating stands, as told to the window: a version found or
/// ready is told once, under Earlier.
pub fn update(state: &Arc<AppState>, status: &crate::updates::UpdateStatusInfo) {
    let Some(notice) = update_notice(status) else {
        return;
    };
    let now = crate::commands::now_millis();
    record_notice(state, &notice, now);
}

#[cfg(test)]
mod tests {
    /// SK48-8 (the 0.5.0 walk, F3): the bell's notices named two Accounts
    /// "Personal", a Claude Code one and a Codex one, with no tool.
    #[test]
    fn twin_accounts_carry_their_tool_and_others_keep_their_names() {
        let mut names = vec![
            "Personal".to_owned(),
            "Personal".to_owned(),
            "Work".to_owned(),
            "Claude Max".to_owned(),
            "Claude Max".to_owned(),
        ];
        let tools = [
            "claude-code",
            "codex",
            "claude-code",
            "claude-code",
            "codex",
        ];
        let words = |tool: &str| if tool == "codex" { "Codex" } else { "Claude" }.to_owned();
        super::names_apart(&mut names, &tools, words);
        assert_eq!(
            names,
            [
                "Personal (Claude)",
                "Personal (Codex)",
                "Work",
                "Claude Max",
                "Claude Max (Codex)"
            ]
        );
    }

    use super::*;

    /// AJ-E2112 R5: every start keep alive makes, and every pause, is a
    /// notice under Earlier whose action opens the switch (Settings ›
    /// Desktop apps).
    #[test]
    fn each_keep_alive_start_and_pause_is_a_notice_that_opens_the_switch() {
        let dir = tempfile::tempdir().unwrap();
        let state = Arc::new(AppState::init(dir.path().join("data")).unwrap());
        app_started_again(
            &state,
            "app:claude-app:/p/Work",
            "Claude app · Work",
            1,
            false,
        );
        app_started_again(
            &state,
            "app:claude-app:/p/Work",
            "Claude app · Work",
            2,
            true,
        );
        keep_alive_paused(
            &state,
            "app:claude-app:/p/Work",
            "Claude app · Work",
            "it stopped 3 times in 10 minutes",
        );
        let storage = state.storage.lock().unwrap();
        let page = centre::page(
            &storage,
            "earlier",
            &crate::paging::PageRequest::first(20),
            crate::commands::now_millis() + 1,
        )
        .unwrap();
        let mine: Vec<_> = page
            .items
            .iter()
            .filter(|notice| notice.kind == "app-started" || notice.kind == "keep-alive-paused")
            .collect();
        assert_eq!(mine.len(), 3, "{:?}", page.items);
        for notice in &mine {
            assert_eq!(notice.action.as_deref(), Some("keep-alive"), "{notice:?}");
            assert_eq!(
                notice.target.page.as_deref(),
                Some("desktop_apps"),
                "{notice:?}"
            );
        }
        assert!(
            mine.iter()
                .any(|n| n.title == "Claude app · Work lost its window and was restarted")
        );
        assert!(
            mine.iter()
                .any(|n| n.title == "Keep alive paused for Claude app · Work"
                    && n.detail.contains("it stopped 3 times in 10 minutes"))
        );
    }

    /// A folder no Account lists: it stands for itself.
    fn lone(id: &str, name: &str) -> QuotaSubject {
        QuotaSubject {
            id: id.to_owned(),
            name: name.to_owned(),
            folder: id.to_owned(),
            short: None,
        }
    }

    /// D-62: an Account's notice is keyed and named by the Account, and
    /// acts on one of its folders.
    #[test]
    fn an_accounts_notice_is_named_and_keyed_by_it_and_acts_on_a_folder() {
        let subject = QuotaSubject {
            id: "acct:anthropic:1".to_owned(),
            name: "Claude Max 20x".to_owned(),
            folder: "claude-work".to_owned(),
            short: None,
        };
        let low = low_notice(&subject, "5-hour", Some(93.0), Some(5), 3, false);
        assert_eq!(low.title, "Claude Max 20x is almost out of room");
        assert_eq!(low.key, "quota:acct:anthropic:1");
        let data: serde_json::Value = serde_json::from_str(&low.data).unwrap();
        assert_eq!(data["target"]["account_id"], "claude-work");
        assert_eq!(data["facts"]["account"], "Claude Max 20x");
        assert_eq!(data["facts"]["sessions"], 3);
        let reset = reset_notice(&subject, "weekly", 0, None);
        assert_eq!(
            reset.title,
            "Claude Max 20x has room again — its week reset"
        );
        assert!(reset.key.starts_with("reset:acct:anthropic:1:"));
        let credits = credits_notice(
            &subject,
            "weekly",
            None,
            1,
            crate::features::quota::CreditsCover::Probably,
        );
        assert_eq!(
            credits.title,
            "Claude Max 20x is probably using its credits"
        );
        assert!(credits.key.starts_with("credits:acct:anthropic:1:"));
    }

    #[test]
    fn the_acting_folder_is_the_one_with_open_sessions_else_the_readings() {
        assert_eq!(acting_folder(&[0, 0], 1), 1, "none open: the reading's");
        assert_eq!(acting_folder(&[0, 2], 0), 1, "the one with sessions open");
        assert_eq!(acting_folder(&[2, 2, 1], 1), 1, "a tie: the reading's");
        assert_eq!(acting_folder(&[1, 3, 3], 0), 1, "the first with the most");
        assert_eq!(acting_folder(&[], 0), 0);
    }

    #[test]
    fn an_account_running_low_is_said_in_plain_words() {
        let notice = low_notice(
            &lone("acct-1", "Work Max"),
            "5-hour",
            Some(93.0),
            Some(5),
            2,
            false,
        );
        assert_eq!(notice.title, "Work Max is almost out of room");
        assert_eq!(notice.detail, "7% of its 5-hour window left");
        assert_eq!(notice.meter, Some(7));
        assert_eq!(notice.key, "quota:acct-1");
        assert_eq!(notice.action.as_deref(), Some("hand-over"));
        let out = low_notice(
            &lone("acct-1", "Work Max"),
            "weekly",
            Some(100.0),
            None,
            0,
            true,
        );
        assert_eq!(out.title, "Work Max has run out of room");
        assert_eq!(out.detail, "0% of its weekly window left");
        let unknown = low_notice(&lone("acct-1", "Work Max"), "5-hour", None, None, 0, false);
        assert_eq!(unknown.detail, "Its 5-hour window is running low");
        assert_eq!(unknown.meter, None);
        for words in [&notice.title, &notice.detail, &out.detail, &unknown.detail] {
            for internal in ["five_hour", "Measured", "Computed", "estimate", "acct-1"] {
                assert!(
                    !words.contains(internal),
                    "an internal word reached the copy"
                );
            }
        }
    }

    fn credits(
        has_credits: bool,
        unlimited: bool,
        balance: Option<&str>,
    ) -> crate::features::quota::CreditsDisplay {
        crate::features::quota::CreditsDisplay {
            has_credits,
            unlimited,
            balance: balance.map(str::to_owned),
            as_of_ms: 1_793_399_680_137,
            source: "A tool".to_owned(),
            stale: false,
        }
    }

    /// D-100 (the 0.4.2 review): a masked address never leads, and never
    /// wraps across a title: the folder's own name leads, the address goes
    /// whole on the second line.
    #[test]
    fn a_masked_account_is_said_by_its_folders_name() {
        let subject = QuotaSubject {
            short: Some("acme-east".into()),
            ..lone("sub", "Acme · l…@acme.com")
        };
        let out = low_notice(&subject, "weekly", Some(100.0), None, 0, true);
        assert_eq!(out.title, "acme-east has run out of room");
        assert_eq!(
            out.detail,
            "Acme · l…@acme.com · 0% of its weekly window left"
        );
    }

    /// The maintainer's report (0.3.2): "has run out of room · 0% of its
    /// weekly window left" while the session kept working on its credits.
    #[test]
    fn a_used_up_window_on_credits_is_not_out_of_room() {
        use crate::features::quota::CreditsCover;
        // The maintainer's real stored value.
        let real = credits(true, false, Some("14150.1635025000"));
        let cover = credits_carry_on(Some(100.0), true, Some(&real)).unwrap();
        let notice = credits_notice(
            &lone("acct-c", "Codex"),
            "weekly",
            Some(1_793_500_000_000),
            1,
            cover,
        );
        assert_eq!(notice.title, "Codex is using its credits");
        assert_eq!(
            notice.detail,
            "Its weekly window is used up · 14,150 credits left"
        );
        assert_eq!(notice.meter, None, "no empty red meter");
        assert!(!notice.needs, "it informs: work isn't blocked");
        assert_eq!(notice.kind, "quota");
        assert_eq!(notice.action.as_deref(), Some("hand-over"));
        assert!(notice.key.starts_with("credits:acct-c:"));
        let data: serde_json::Value = serde_json::from_str(&notice.data).unwrap();
        assert_eq!(data["facts"]["credits"], "14,150 credits left");
        assert_eq!(data["facts"]["window"], "weekly");
        assert_eq!(data["target"]["account_id"], "acct-c");
        for words in [&notice.title, &notice.detail] {
            assert!(!words.contains("out of room") && !words.contains("acct-c"));
        }
        // 0% left counts as used up even without the exhausted alert.
        assert!(credits_carry_on(Some(100.0), false, Some(&real)).is_some());

        // Credits with no balance reported: probably.
        let probably = credits_carry_on(None, true, Some(&credits(true, false, None))).unwrap();
        assert_eq!(probably, CreditsCover::Probably);
        let notice = credits_notice(&lone("acct-c", "Codex"), "5-hour", None, 0, probably);
        assert_eq!(notice.title, "Codex is probably using its credits");
        assert_eq!(notice.detail, "Its 5-hour window is used up");
        let data: serde_json::Value = serde_json::from_str(&notice.data).unwrap();
        assert_eq!(data["facts"]["credits"], "");

        // Unlimited.
        let unlimited =
            credits_carry_on(Some(100.0), true, Some(&credits(false, true, None))).unwrap();
        assert_eq!(
            credits_notice(&lone("a", "Codex"), "weekly", None, 0, unlimited).detail,
            "Its weekly window is used up · unlimited credits"
        );
    }

    /// Credits that don't cover (none, or a balance of 0) keep today's
    /// words exactly; a window with room left is no credits notice.
    #[test]
    fn credits_that_dont_cover_keep_the_out_of_room_notice() {
        assert_eq!(
            credits_carry_on(Some(100.0), true, Some(&credits(true, false, Some("0")))),
            None,
            "a balance of 0"
        );
        assert_eq!(
            credits_carry_on(Some(100.0), true, Some(&credits(false, false, Some("12")))),
            None,
            "no credits"
        );
        assert_eq!(
            credits_carry_on(Some(100.0), true, None),
            None,
            "none reported"
        );
        assert_eq!(
            credits_carry_on(Some(93.0), false, Some(&credits(true, false, Some("500")))),
            None,
            "room left: the almost-out notice"
        );
        let out = low_notice(
            &lone("acct-1", "Codex"),
            "weekly",
            Some(100.0),
            None,
            0,
            true,
        );
        assert_eq!(out.title, "Codex has run out of room");
        assert_eq!(out.detail, "0% of its weekly window left");
        assert_eq!(out.meter, Some(0));
    }

    #[test]
    fn a_reset_names_the_window_it_was() {
        assert_eq!(
            reset_notice(&lone("a", "Personal Max"), "weekly", 0, None).title,
            "Personal Max has room again — its week reset"
        );
        let plain = reset_notice(&lone("a", "Work Max"), "5-hour", 0, None);
        assert_eq!(
            plain.title,
            "Work Max has room again — its 5-hour window reset"
        );
        assert_eq!(plain.action.as_deref(), Some("open"));
        assert_eq!(plain.detail, "Sessions on it can carry on");
    }

    /// AJ-E2904 R2: the notice for an estimated reading says "about"; a
    /// measured or computed one says the number as it is.
    #[test]
    fn an_estimated_reading_says_about_in_the_notice() {
        let subject = lone("acct-1", "Work Max");
        let measured = low_notice(&subject, "5-hour", Some(93.0), None, 1, false);
        assert_eq!(measured.detail, "7% of its 5-hour window left");
        let estimated = low_notice_read(
            &subject,
            "5-hour",
            Used {
                pct: Some(93.0),
                estimate: true,
            },
            None,
            1,
            false,
        );
        assert_eq!(estimated.detail, "About 7% of its 5-hour window left");
        assert_eq!(estimated.title, measured.title);
        assert_eq!(estimated.meter, Some(7));
    }

    /// wf27: "Claude·Work quota reset — “fix-auth-tests” can switch back."
    #[test]
    fn a_reset_offers_the_work_that_moved_away_its_switch_back() {
        let one = SwitchBack {
            session_id: "s-away".to_owned(),
            name: "fix-auth-tests".to_owned(),
            count: 1,
        };
        let notice = reset_notice(&lone("acct-w", "Work Max"), "5-hour", 0, Some(&one));
        assert_eq!(notice.action.as_deref(), Some("switch-back"));
        assert_eq!(notice.detail, "“fix-auth-tests” can switch back to it");
        let data: serde_json::Value = serde_json::from_str(&notice.data).unwrap();
        assert_eq!(data["target"]["session_id"], "s-away");
        assert_eq!(data["target"]["account_id"], "acct-w");
        assert_eq!(data["facts"]["sessions"], 1);
        let three = SwitchBack { count: 3, ..one };
        assert_eq!(
            reset_notice(&lone("acct-w", "Work Max"), "5-hour", 0, Some(&three)).detail,
            "“fix-auth-tests” and 2 more can switch back to it"
        );
        for words in [&notice.title, &notice.detail] {
            assert!(
                !words.contains("s-away") && !words.contains("acct-w"),
                "an id reached the copy"
            );
        }
    }

    #[test]
    fn an_update_is_told_when_found_and_when_ready_only() {
        let mut status = crate::updates::UpdateStatusInfo {
            current_version: "0.1.8".to_owned(),
            channel: "beta".to_owned(),
            edition: "main".to_owned(),
            app_name: "AI Juggler".to_owned(),
            channels: Vec::new(),
            configured: true,
            check_on_launch: true,
            state: "idle".to_owned(),
            available: None,
            progress: None,
            error: None,
            error_kind: None,
            error_detail: None,
            restart_wait: None,
            backup_path: None,
            checked_at_ms: None,
        };
        assert!(update_notice(&status).is_none());
        status.available = Some(crate::updates::AnnouncedInfo {
            version: "0.1.9".to_owned(),
            notes: String::new(),
            date_ms: None,
            severity: "normal".to_owned(),
        });
        status.state = "available".to_owned();
        let found = update_notice(&status).unwrap();
        assert_eq!(found.title, "AI Juggler 0.1.9 is available");
        status.state = "installed".to_owned();
        let ready = update_notice(&status).unwrap();
        assert_eq!(ready.title, "AI Juggler 0.1.9 is ready");
        assert_ne!(found.key, ready.key);
        status.state = "downloading".to_owned();
        assert!(update_notice(&status).is_none());
    }
}

#[cfg(test)]
#[path = "sources_runway_tests.rs"]
mod runway_tests;

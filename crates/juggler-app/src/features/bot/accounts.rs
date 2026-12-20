//! AJ-E3875 (0.5.9): Bot's Accounts are the Accounts screen's. Bot told
//! the maintainer "You have 13 accounts" while the Accounts screen showed
//! fewer: its rows were the folders (`accounts`), one per app or profile,
//! and two folders signed in to one Account were two of Bot's "accounts".
//!
//! Now each row is one Account as the screen lists it
//! ([`crate::features::subscriptions::list_with_apps_impl`], its own read,
//! kept the same way: one with a folder or an app), its id the Account's
//! (`acct:<vendor>:<hash>`; one with none, such as "Not signed in", by its
//! first folder), its name the one the screen shows, its folders under it.
//! Its room is its freshest folder's reading: the folders of one Account
//! share its limits, and an old reading never stands in for a newer one.
//! A folder the screen's read missed (just added) stands alone, as the
//! screen shows it.

use std::collections::BTreeMap;

use super::dto::{BotRowInfo, BotRowKind, BotWindow};
use super::world::{empty_row, used_note, whole_percent};
use crate::features::quota::{Headline, WindowDisplay};
use crate::features::subscriptions::SubscriptionInfo;
use crate::state::AppState;

/// The Accounts screen's list, as it counts them (one with a folder or an
/// app). Read before the storage lock: the read takes it.
#[must_use]
pub fn listed(state: &std::sync::Arc<AppState>) -> Vec<SubscriptionInfo> {
    crate::features::subscriptions::list_with_apps_impl(state)
        .unwrap_or_default()
        .into_iter()
        .filter(|account| {
            !account.profiles.is_empty()
                || account.apps.as_ref().is_some_and(|apps| !apps.is_empty())
        })
        .collect()
}

/// One folder's reading: every tracked window, the one that limits it,
/// and that window's headline.
struct Reading {
    windows: Vec<BotWindow>,
    window: Option<String>,
    shown: Option<WindowDisplay>,
    head: Option<Headline>,
}

impl Reading {
    /// Newer first: a fresh reading (no age), then the most recent old
    /// one; of two as fresh, the fuller (the room it can count on).
    fn freshness(&self) -> (i64, u32) {
        self.head.as_ref().map_or((i64::MIN, 0), |head| {
            (head.old_at_ms.unwrap_or(i64::MAX), whole_percent(head.used))
        })
    }
}

fn reading(
    state: &AppState,
    storage: &juggler_core::storage::Storage,
    folder: &juggler_core::model::Account,
    now_ms: i64,
) -> Option<Reading> {
    let display = crate::features::quota::shown_all(state, storage, folder, now_ms)
        .into_iter()
        .next()?;
    let tracking =
        |w: &Option<WindowDisplay>| w.as_ref().filter(|w| w.percentage.is_some()).cloned();
    // 0.5.7 (the control run, must 10): the row shows the window that
    // limits it, the one the room line reads, never the five-hour one
    // beside it.
    let used = |w: &WindowDisplay| w.headline(now_ms).map_or(0.0, |h| h.used);
    let (five, week) = (tracking(&display.five_hour), tracking(&display.weekly));
    let (window, shown) =
        match super::world::limiting(five.as_ref().map(used), week.as_ref().map(used)) {
            Some("weekly") => (Some("weekly".to_owned()), week),
            Some(name) => (Some(name.to_owned()), five),
            None => (None, None),
        };
    // AJ-E3829: every tracked window, for the usage reading.
    let windows = [
        ("five_hour", &display.five_hour),
        ("weekly", &display.weekly),
    ]
    .into_iter()
    .filter_map(|(name, w)| {
        let w = w.as_ref()?;
        Some(BotWindow {
            window: name,
            // D-181: an old reading's worse estimate leads.
            used_percent: whole_percent(w.headline(now_ms)?.used),
            resets_at_ms: w.resets_at_ms,
        })
    })
    .collect();
    let head = shown.as_ref().and_then(|w| w.headline(now_ms));
    Some(Reading {
        windows,
        window,
        shown,
        head,
    })
}

/// A row for an Account of `folders` (in the screen's order), named
/// `title`, its room from its freshest folder's reading.
fn row(
    state: &AppState,
    storage: &juggler_core::storage::Storage,
    (id, key, title, tool): (String, Option<String>, String, Option<String>),
    folders: &[&juggler_core::model::Account],
    now_ms: i64,
) -> BotRowInfo {
    let best = folders
        .iter()
        .filter_map(|folder| reading(state, storage, folder, now_ms))
        .max_by_key(Reading::freshness);
    let (windows, window, shown, head) = best.map_or((Vec::new(), None, None, None), |r| {
        (r.windows, r.window, r.shown, r.head)
    });
    BotRowInfo {
        windows,
        // 0.5.7 (class E): the tool it signs in to, so "my claude" or
        // `codex` finds it.
        provider: tool.or_else(|| folders.first().map(|f| f.harness.as_str().to_owned())),
        used_percent: head.as_ref().map(|h| whole_percent(h.used)),
        used_note: head.as_ref().and_then(|h| used_note(h, now_ms)),
        resets_at_ms: shown.and_then(|w| w.resets_at_ms),
        window,
        account_key: key,
        folders: folders.iter().map(|f| f.id.as_str().to_owned()).collect(),
        folder_names: if folders.len() > 1 {
            folders.iter().map(|f| f.label.clone()).collect()
        } else {
            Vec::new()
        },
        ..empty_row(BotRowKind::Account, id, title)
    }
}

/// Every Account the screen lists (`listed`), then each folder it missed.
#[must_use]
pub fn rows(
    state: &AppState,
    storage: &juggler_core::storage::Storage,
    listed: &[SubscriptionInfo],
    now_ms: i64,
) -> Vec<BotRowInfo> {
    let folders: BTreeMap<String, juggler_core::model::Account> = storage
        .accounts()
        .list()
        .unwrap_or_default()
        .into_iter()
        .map(|folder| (folder.id.as_str().to_owned(), folder))
        .collect();
    let mut placed = std::collections::BTreeSet::new();
    let mut out = Vec::new();
    for account in listed {
        let own: Vec<&juggler_core::model::Account> = account
            .profiles
            .iter()
            .filter_map(|profile| folders.get(&profile.id))
            .collect();
        placed.extend(own.iter().map(|f| f.id.as_str().to_owned()));
        // 0.5.11: the screen's own rule (`Profiles.tsx`' `grouped`): an
        // Account is a card while one of its folders is still there or an
        // App names it; one whose folders are all gone is no card.
        if own.is_empty() && account.apps.as_ref().is_none_or(Vec::is_empty) {
            continue;
        }
        let Some(id) = account
            .account_id
            .clone()
            .or_else(|| own.first().map(|f| f.id.as_str().to_owned()))
        else {
            continue;
        };
        // One with no Account of its own ("Not signed in", "Account
        // unknown"): the screen's heading isn't a name; its one folder's
        // is, as the screen shows it under the heading (must 7: "Alder ·
        // Claude (old)", signed out). Several keep the heading, their
        // folders named under it.
        let title = match (&account.account_id, own.as_slice()) {
            (None, [folder]) => folder.label.clone(),
            _ => account.display_name.clone(),
        };
        let mut one = row(
            state,
            storage,
            (
                id,
                account.account_id.clone(),
                title,
                Some(account.tool.clone()),
            ),
            &own,
            now_ms,
        );
        if account.account_id.is_none() && own.len() > 1 {
            one.folder_names = own.iter().map(|f| f.label.clone()).collect();
        }
        out.push(one);
    }
    for folder in folders.values().filter(|f| !placed.contains(f.id.as_str())) {
        out.push(row(
            state,
            storage,
            (
                folder.id.as_str().to_owned(),
                None,
                folder.label.clone(),
                None,
            ),
            &[folder],
            now_ms,
        ));
    }
    out
}

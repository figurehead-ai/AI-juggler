//! AJ-E3874 (the dead Open chip, 0.5.8): "Which account has the most usage
//! left?" offered "Open <account>", and the Accounts page it opened was
//! empty. An Account row's id is its folder's (`accounts.id`, what its
//! usage and watches are kept under); the Accounts page is keyed by the
//! Account (D-62, `acct:<vendor>:<hash>`). Every record a Bot answer can
//! cite comes from the world ([`super::world::gather`]); each row there
//! must open on its own kind's page, by the key that page reads.

use std::collections::BTreeSet;
use std::sync::Arc;

use super::dto::{BotRowInfo, BotRowKind};
use super::personas::{PERSONAS, fixture};
use crate::state::AppState;

/// Where `row` opens, as the UI's `openRow` sends it (`BotHost.tsx`), and
/// whether that page finds it; `None` when nothing offers to open it.
fn opens(state: &Arc<AppState>, row: &BotRowInfo) -> Option<bool> {
    let storage = state.storage.lock().unwrap();
    let pools: BTreeSet<String> = storage
        .pools()
        .list()
        .unwrap()
        .into_iter()
        .map(|p| p.id)
        .collect();
    let accounts: BTreeSet<String> = storage
        .subscriptions()
        .list()
        .unwrap()
        .into_iter()
        .map(|s| s.id)
        .collect();
    let projects: BTreeSet<String> = storage
        .projects()
        .list()
        .unwrap()
        .into_iter()
        .map(|p| p.id.to_string())
        .collect();
    drop(storage);
    match row.kind {
        BotRowKind::Session => Some(
            crate::features::conversations::switch_source::is_source_key(&row.id)
                || super::world::session_one(state, &row.id).is_some(),
        ),
        BotRowKind::Task => row.pool_id.as_ref().map(|pool| pools.contains(pool)),
        BotRowKind::Pool => Some(pools.contains(&row.id)),
        BotRowKind::Account => row.account_key.as_ref().map(|key| accounts.contains(key)),
        BotRowKind::Project => Some(projects.contains(&row.id)),
        BotRowKind::App => Some(
            super::world::app_rows(state)
                .iter()
                .any(|(id, _)| id == &row.id),
        ),
        BotRowKind::Memory | BotRowKind::FeedItem => None,
    }
}

/// Every row of every persona's world opens on its kind's page; an
/// Account opens by its Account's key, never its folder's id.
#[test]
fn every_row_a_bot_answer_can_cite_opens_its_own_page() {
    for persona in PERSONAS {
        let fx = fixture(persona).unwrap();
        let world = super::world::gather(&fx.state).unwrap();
        let rows = world
            .sessions
            .iter()
            .chain(&world.tasks)
            .chain(&world.accounts)
            .chain(&world.pools);
        let mut seen = 0;
        for row in rows {
            seen += 1;
            assert_ne!(
                opens(&fx.state, row),
                Some(false),
                "{persona}: {:?} {} ({}) opens nothing on its page",
                row.kind,
                row.title,
                row.id
            );
        }
        assert!(seen > 0, "{persona}: an empty world");
        for account in world.accounts.iter().filter(|a| a.account_key.is_some()) {
            assert_eq!(
                opens(&fx.state, account),
                Some(true),
                "{persona}: Account {} has no page to open",
                account.title
            );
            // AJ-E3875: an Account row is the Account, by its own key.
            assert_eq!(account.account_key.as_deref(), Some(account.id.as_str()));
            assert!(
                !account.folders.contains(&account.id),
                "never a folder's id"
            );
        }
        for (id, name) in super::world::app_rows(&fx.state) {
            let row = super::world::empty_row(BotRowKind::App, id, name);
            assert_eq!(opens(&fx.state, &row), Some(true));
        }
        for project in &world.projects {
            let row =
                super::world::empty_row(BotRowKind::Project, project.id.clone(), String::new());
            assert_eq!(
                opens(&fx.state, &row),
                Some(true),
                "{persona}: project {}",
                project.name
            );
        }
    }
}

/// An Account the screen lists with no Account key ("Not signed in", a
/// sign-in that can't be read) has nothing to open: no key, so no Open
/// chip (the UI's `opens`), never a dead page; it is named by its first
/// folder.
#[test]
fn a_folder_with_no_account_offers_no_open() {
    let fx = fixture("maya").unwrap();
    let mut screen = super::accounts::listed(&fx.state);
    screen[0].account_id = None;
    let rows = {
        let storage = fx.state.storage.lock().unwrap();
        super::accounts::rows(&fx.state, &storage, &screen, fx.now)
    };
    let row = &rows[0];
    assert_eq!(row.account_key, None);
    assert_eq!(row.id, screen[0].profiles[0].id);
    assert_eq!(opens(&fx.state, row), None);
}

/// AJ-E3875 (the maintainer was told "You have 13 accounts"): Bot's
/// Accounts are the Accounts screen's, on every persona world: as many,
/// by the same names, each by its Account's key.
#[test]
fn bot_counts_the_accounts_the_accounts_screen_shows() {
    for persona in PERSONAS {
        let fx = fixture(persona).unwrap();
        let screen = super::accounts::listed(&fx.state);
        let world = super::world::gather(&fx.state).unwrap();
        let names = |rows: &[BotRowInfo]| rows.iter().map(|r| r.title.clone()).collect::<Vec<_>>();
        // Named as the screen names them; one with no Account of its own
        // by its one folder, as the screen shows it under its heading.
        let shown: Vec<String> = screen
            .iter()
            .map(|a| match (&a.account_id, a.profiles.as_slice()) {
                (None, [folder]) => folder.label.clone(),
                _ => a.display_name.clone(),
            })
            .collect();
        assert_eq!(names(&world.accounts), shown, "{persona}");
        for (row, account) in world.accounts.iter().zip(&screen) {
            assert_eq!(
                row.account_key, account.account_id,
                "{persona}: {}",
                row.title
            );
            assert_eq!(
                row.folders,
                account
                    .profiles
                    .iter()
                    .map(|p| p.id.clone())
                    .collect::<Vec<_>>()
            );
        }
    }
}

/// AJ-E3875: two folders signed in to one Account are one Account, its
/// room its fresher reading, its folders named under it.
#[test]
fn two_folders_of_one_account_are_one_account() {
    let fx = fixture("maya").unwrap();
    let mut screen = super::accounts::listed(&fx.state);
    let apart = {
        let storage = fx.state.storage.lock().unwrap();
        super::accounts::rows(&fx.state, &storage, &screen, fx.now)
    };
    let (a, b) = (0, 1);
    assert_eq!(
        apart[a].provider, apart[b].provider,
        "two of one tool: {apart:?}"
    );
    let moved = screen.remove(b);
    screen[a].profiles.extend(moved.profiles);
    let together = {
        let storage = fx.state.storage.lock().unwrap();
        super::accounts::rows(&fx.state, &storage, &screen, fx.now)
    };
    assert_eq!(together.len(), apart.len() - 1);
    let one = &together[a];
    assert_eq!(one.id, apart[a].id);
    assert_eq!(one.folders.len(), 2);
    assert_eq!(one.folder_names.len(), 2);
    // Both fresh here: the fuller one leads (the room it can count on).
    assert!(apart[a].used_note.is_none() && apart[b].used_note.is_none());
    let fuller = [&apart[a], &apart[b]]
        .into_iter()
        .max_by_key(|r| r.used_percent)
        .unwrap();
    assert_eq!(one.windows, fuller.windows);
    let line = crate::features::ai::world::resolve::row_line_for_tests(one);
    assert!(line.contains("signed in through"), "{line}");
}

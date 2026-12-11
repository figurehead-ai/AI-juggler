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
        for account in &world.accounts {
            assert_eq!(
                opens(&fx.state, account),
                Some(true),
                "{persona}: Account {} has no page to open",
                account.title
            );
            assert_ne!(
                account.account_key.as_deref(),
                Some(account.id.as_str()),
                "the folder's id is not the Account's key"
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

/// A folder signed in to no Account AI Juggler knows has nothing to open:
/// no key, so no Open chip (the UI's `opens`), never a dead page.
#[test]
fn a_folder_with_no_account_offers_no_open() {
    let fx = fixture("maya").unwrap();
    let first = super::world::gather(&fx.state).unwrap().accounts[0].clone();
    fx.state
        .storage
        .lock()
        .unwrap()
        .subscriptions()
        .set_folder(&first.id, None)
        .unwrap();
    let again = super::world::gather(&fx.state).unwrap();
    let row = again.accounts.iter().find(|a| a.id == first.id).unwrap();
    assert_eq!(row.account_key, None);
    assert_eq!(opens(&fx.state, row), None);
}

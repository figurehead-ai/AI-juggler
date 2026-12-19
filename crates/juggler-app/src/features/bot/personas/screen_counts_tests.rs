//! 0.5.11 (the maintainer's ruling: Bot's counts match what the user's
//! screens show). On Devon's fixture Bot said "6 pools" while Pools showed
//! 5: an empty automatic pool the screen hides was in Bot's counts card
//! and listing. Each test here seeds a persona with something its screen
//! filters out, then holds Bot's count (the `count` tool's and the counts
//! card's) to the number the screen's own read gives.

use std::collections::BTreeSet;

use super::Fixture;
use crate::features::ai::tools::reads::Reads;
use crate::features::bot::count::{Ask, Of, Said, count};
use crate::features::bot::dto::{BotLang, BotRowKind};
use crate::features::bot::tools::app_reads::AppReads;
use crate::features::bot::world;

fn persona(name: &str) -> Fixture {
    super::fixture(name).unwrap()
}

/// Bot's count of `of` in `said`, as the `count` tool makes it.
fn bot_count(fx: &Fixture, of: Of, said: Said) -> u32 {
    let mut w = world::gather(&fx.state).unwrap();
    if of.kinds_read().is_none() && !matches!(of, Of::Projects | Of::Pools) {
        w.listed = world::listed(&fx.state, of);
    }
    count(&Ask::any_time(of, said, BotLang::En), &w, None)
        .unwrap()
        .total
}

/// The number the counts card says for `key` ("pools 5 (…)" → 5).
fn card_says(fx: &Fixture, key: &str) -> u32 {
    let reads = AppReads::new(&fx.state, fx.now);
    let kind = crate::features::ai::kinds::KINDS
        .iter()
        .find(|spec| spec.key == key)
        .unwrap()
        .kind;
    let (lines, _) = crate::features::bot::tools::count::card(&reads, BotLang::En, &[kind]);
    let lead = format!("{key} ");
    lines
        .iter()
        .flat_map(|line| line.split(" \u{b7} "))
        .find_map(|part| part.strip_prefix(lead.as_str()))
        .and_then(|rest| rest.split(' ').next())
        .and_then(|n| n.parse().ok())
        .expect("the kind's count on the card")
}

/// The Pools screen's cards: the `pools_list` command's pools it lists.
fn pools_screen(fx: &Fixture) -> (usize, usize) {
    let storage = fx.state.storage.lock().unwrap();
    let info = crate::features::pools::pools_info(&storage).unwrap();
    (
        info.pools.iter().filter(|p| p.listed).count(),
        info.pools.len(),
    )
}

/// The bug as found: Devon's Pools shows 5 (his own and four project
/// pools), Sam's 2; each has one more, empty, that Pools hides. Bot's
/// count, its card and its pool rows are the screen's; the hidden one is
/// found by its name only.
#[test]
fn bots_pools_are_the_pools_screens() {
    for (name, shown) in [("devon", 5), ("sam", 2)] {
        let fx = persona(name);
        let (listed, every) = pools_screen(&fx);
        assert_eq!(listed, shown, "{name}: the Pools screen's cards");
        assert!(
            every > listed,
            "{name}: the fixture holds a pool Pools hides"
        );
        let n = u32::try_from(listed).unwrap();
        assert_eq!(bot_count(&fx, Of::Pools, Said::Any), n, "{name}: count");
        assert_eq!(card_says(&fx, "pools"), n, "{name}: the counts card");
        let w = world::gather(&fx.state).unwrap();
        assert_eq!(w.pools.len(), listed, "{name}: Bot's pool rows");
        // The hidden one: in no row of Bot's, found by its name.
        let reads = AppReads::new(&fx.state, fx.now);
        let hidden: Vec<_> = reads
            .pools()
            .unwrap()
            .into_iter()
            .filter(|p| !p.listed)
            .collect();
        assert!(!hidden.is_empty(), "{name}");
        for pool in &hidden {
            assert!(
                w.find(BotRowKind::Pool, &pool.id).is_none(),
                "{name}: {} is in Bot's rows",
                pool.name
            );
        }
        let c = count(&Ask::any_time(Of::Pools, Said::Any, BotLang::En), &w, None).unwrap();
        for pool in &hidden {
            assert!(!c.sentence.contains(&pool.name), "{name}: {}", c.sentence);
        }
    }
}

/// The Projects screen's list (`projects_list`, its forgotten mark).
fn projects_screen(fx: &Fixture) -> u32 {
    let listed = crate::features::projects::list::projects_list_impl(&fx.state)
        .unwrap()
        .into_iter()
        .filter(|p| p.forgotten != Some(true))
        .count();
    u32::try_from(listed).unwrap()
}

fn project_id(fx: &Fixture, name: &str) -> juggler_core::model::ProjectId {
    let storage = fx.state.storage.lock().unwrap();
    storage
        .projects()
        .list()
        .unwrap()
        .into_iter()
        .find(|p| p.name == name)
        .unwrap()
        .id
}

/// One project forgotten (off the screen) and one forgotten and worked in
/// since (back on it, by `manage::is_forgotten`): Bot counts what the
/// Projects screen lists.
#[test]
fn bots_projects_are_the_projects_screens() {
    let fx = persona("devon");
    let before = projects_screen(&fx);
    let gone = project_id(&fx, "infra");
    let back = project_id(&fx, "web");
    {
        let storage = fx.state.storage.lock().unwrap();
        storage.projects().set_forgotten(&gone, true).unwrap();
        storage.projects().set_forgotten(&back, true).unwrap();
        let history = juggler_core::model::ProjectHistory {
            last_used_ms: Some(crate::commands::now_millis() + 60_000),
            ..Default::default()
        };
        storage.projects().merge_history(&back, &history).unwrap();
    }
    let screen = projects_screen(&fx);
    assert_eq!(screen, before - 1, "one off the screen, one back on it");
    assert_eq!(bot_count(&fx, Of::Projects, Said::Any), screen);
    assert_eq!(card_says(&fx, "projects"), screen);
}

/// An offered desktop App the user never added, and one the user forgot:
/// Bot counts the Apps the Apps screen's read (`apps_list`) gives.
#[test]
fn bots_apps_are_the_apps_screens() {
    let fx = persona("devon");
    {
        let storage = fx.state.storage.lock().unwrap();
        let apps = storage.apps();
        apps.upsert_desktop("claude-code", "claude-app", Some("/tmp/offered"), fx.now)
            .unwrap();
        let cursor = apps
            .list()
            .unwrap()
            .into_iter()
            .find(|a| a.label.as_deref() == Some("Cursor"))
            .unwrap();
        apps.forget(&cursor.id).unwrap();
    }
    let screen = u32::try_from(crate::features::apps::list_impl(&fx.state).unwrap().len()).unwrap();
    assert_eq!(screen, 4, "devon's five Apps less the forgotten one");
    assert_eq!(bot_count(&fx, Of::Apps, Said::Any), screen);
    assert_eq!(card_says(&fx, "apps"), screen);
}

/// The Accounts screen's cards (`Profiles.tsx`): each Account of
/// `subscriptions_list` with one of `accounts_list`'s folders or an App,
/// then each folder no Account placed.
fn accounts_screen(fx: &Fixture) -> u32 {
    let subs = crate::features::subscriptions::list_with_apps_impl(&fx.state).unwrap();
    let folders: BTreeSet<String> = crate::features::account::accounts_info(&fx.state)
        .unwrap()
        .into_iter()
        .map(|a| a.id)
        .collect();
    let cards = subs
        .iter()
        .filter(|s| {
            s.profiles.iter().any(|p| folders.contains(&p.id))
                || s.apps.as_ref().is_some_and(|a| !a.is_empty())
        })
        .count();
    let missed = folders
        .iter()
        .filter(|id| !subs.iter().any(|s| s.profiles.iter().any(|p| &p.id == *id)))
        .count();
    u32::try_from(cards + missed).unwrap()
}

/// A folder the user removed: Bot counts the Accounts screen's cards.
#[test]
fn bots_accounts_are_the_accounts_screens() {
    for name in ["devon", "sam"] {
        let fx = persona(name);
        assert_eq!(
            bot_count(&fx, Of::Accounts, Said::Any),
            accounts_screen(&fx),
            "{name}"
        );
        {
            let storage = fx.state.storage.lock().unwrap();
            let first = storage.accounts().list().unwrap().remove(0).id;
            storage.accounts().mark_removed(&first).unwrap();
        }
        let screen = accounts_screen(&fx);
        assert_eq!(bot_count(&fx, Of::Accounts, Said::Any), screen, "{name}");
        assert_eq!(card_says(&fx, "accounts"), screen, "{name}");
    }
}

/// The rail's sessions (`use-app-data.ts`' `railSessions`: not archived,
/// its project not forgotten) and the conversation index's rows the
/// window lists (`seen::listed`) in an app not turned off in Settings;
/// and how many of them Bot reads as open.
fn sessions_screen(fx: &Fixture) -> (u32, u32) {
    let forgotten: BTreeSet<String> =
        crate::features::projects::list::projects_list_impl(&fx.state)
            .unwrap()
            .into_iter()
            .filter(|p| p.forgotten == Some(true))
            .map(|p| p.id)
            .collect();
    let (stored, hidden_apps) = {
        let storage = fx.state.storage.lock().unwrap();
        (
            crate::features::sessions::read_model::session_infos_snapshot(&storage).unwrap(),
            crate::features::notifications::needs::hidden_apps(&storage),
        )
    };
    let rail: BTreeSet<String> = stored
        .iter()
        .filter(|s| s.lifecycle.as_deref() != Some("archived"))
        .filter(|s| s.project_id.as_ref().is_none_or(|p| !forgotten.contains(p)))
        .map(|s| s.id.clone())
        .collect();
    let outside: BTreeSet<String> =
        crate::features::conversations::commands::list_indexed(&fx.state)
            .unwrap()
            .into_iter()
            .filter(crate::features::sessions::seen::listed)
            .filter(|c| !crate::features::notifications::needs::hidden(c, &hidden_apps))
            .map(|c| crate::features::sessions::seen::key_of(&c))
            .collect();
    let w = world::gather(&fx.state).unwrap();
    let open = w
        .sessions
        .iter()
        .filter(|r| rail.contains(&r.id) || outside.contains(&r.id))
        .filter(|r| {
            r.state
                .is_some_and(|s| crate::features::bot::check::OPEN.contains(&s))
        })
        .count();
    (
        u32::try_from(rail.len() + outside.len()).unwrap(),
        u32::try_from(open).unwrap(),
    )
}

/// An archived session and a forgotten project's sessions (one stuck, so
/// "open"): Bot's sessions count, its "N open" and the card's are the
/// rail's.
#[test]
fn bots_sessions_are_the_rails() {
    let fx = persona("devon");
    let (before, open_before) = sessions_screen(&fx);
    assert_eq!(bot_count(&fx, Of::Sessions, Said::Any), before);
    crate::history::instance_archive_impl(&fx.state, &fx.sessions["dark-mode-tokens"]).unwrap();
    let infra = project_id(&fx, "infra");
    {
        let storage = fx.state.storage.lock().unwrap();
        storage.projects().set_forgotten(&infra, true).unwrap();
    }
    let (screen, open) = sessions_screen(&fx);
    assert!(
        screen < before - 1,
        "the archived one and infra's are off the rail"
    );
    assert_eq!(
        open,
        open_before - 1,
        "tf-cleanup, stuck in infra, is off it"
    );
    assert_eq!(bot_count(&fx, Of::Sessions, Said::Any), screen);
    assert_eq!(bot_count(&fx, Of::Sessions, Said::Open), open);
    assert_eq!(card_says(&fx, "sessions"), screen);
    // The card's "(N open)" beside it.
    let reads = AppReads::new(&fx.state, fx.now);
    let (lines, _) = crate::features::bot::tools::count::card(&reads, BotLang::En, &[]);
    let said = format!("sessions {screen} ({open} open)");
    assert!(
        lines.iter().any(|l| l.contains(&said)),
        "{said} in {lines:?}"
    );
}

/// A conversation open in a desktop app the user turned off in Settings ›
/// Desktop apps: it leaves Bot's sessions count, and its "N open", as it
/// leaves the rail and Home (`needs::hidden`, the rule they share).
#[test]
fn a_session_in_an_app_turned_off_leaves_bots_count() {
    use crate::features::conversations::places::Host;
    use crate::features::conversations::scan::{LiveEntry, LiveModel, Place};
    let fx = persona("sam");
    let live: Vec<_> = crate::features::conversations::commands::list_indexed(&fx.state)
        .unwrap()
        .into_iter()
        .filter(|c| c.live && c.session_id.is_none())
        .collect();
    let open_one = live.first().expect("sam has a conversation open now");
    // Open now in the Claude app (its place names its host app).
    let entries = vec![LiveEntry {
        tool: open_one.tool.clone(),
        account_id: Some(open_one.account_id.clone()),
        session_id: open_one.id.clone(),
        places: vec![Place {
            pid: 990_301,
            start: None,
            host: Some(Host {
                app_id: Some("claude-app".to_owned()),
                name: "Claude".to_owned(),
                shown: "Claude app".to_owned(),
                kind: None,
                pid: 990_300,
                start: None,
                instance_dir: None,
                instance: None,
            }),
            profile: None,
            app_session: None,
        }],
        state: Some(crate::features::conversations::scan::State::AsksYou),
        probably: false,
        viewed_ms: None,
        app_title: None,
        background: false,
    }];
    crate::features::conversations::ConversationIndex::look_for_test(
        &fx.state,
        LiveModel {
            entries,
            ..LiveModel::default()
        },
    )
    .unwrap();
    let (before, open_before) = sessions_screen(&fx);
    assert_eq!(bot_count(&fx, Of::Sessions, Said::Any), before);
    assert_eq!(bot_count(&fx, Of::Sessions, Said::Open), open_before);
    {
        let storage = fx.state.storage.lock().unwrap();
        storage
            .app_settings()
            .set("show_sessions_from.claude-app", "0")
            .unwrap();
    }
    let (screen, open) = sessions_screen(&fx);
    assert_eq!(screen, before - 1, "its conversation is off the rail");
    assert_eq!(open, open_before - 1, "and off what is open");
    assert_eq!(bot_count(&fx, Of::Sessions, Said::Any), screen);
    assert_eq!(bot_count(&fx, Of::Sessions, Said::Open), open);
}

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
    let (lines, _) = crate::features::bot::tools::count::card(&reads, BotLang::En);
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

/// 0.5.11 (the gate, must 18: "the pool “blog · all sessions” has
/// multiple sessions" said from its name): a pool's line in the context
/// says how many sessions its card on Pools counts.
#[test]
fn a_pools_line_says_the_sessions_its_card_counts() {
    for name in ["devon", "sam", "maya"] {
        let fx = persona(name);
        let w = world::gather(&fx.state).unwrap();
        let storage = fx.state.storage.lock().unwrap();
        let listed: Vec<_> = crate::features::pools::pools_on_screen(&storage)
            .unwrap()
            .into_iter()
            .filter(|p| p.listed)
            .collect();
        assert!(!listed.is_empty(), "{name}");
        for pool in &listed {
            let key = format!("pool:{}", pool.pool.id);
            let resolved = crate::features::ai::world::resolve::resolve(&storage, &w, &key, None);
            assert!(resolved.is_some(), "{name}: {key}");
            let line = resolved.unwrap().line;
            let said = match pool.members {
                0 => "holds no sessions".to_owned(),
                1 => "holds 1 session".to_owned(),
                n => format!("holds {n} sessions"),
            };
            assert!(line.contains(&said), "{name}: {line}");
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

/// Project `id` worked in a minute from now (after any forgetting), as
/// its history records work.
fn worked_in_now(storage: &juggler_core::storage::Storage, id: &juggler_core::model::ProjectId) {
    let history = juggler_core::model::ProjectHistory {
        last_used_ms: Some(crate::commands::now_millis() + 60_000),
        ..Default::default()
    };
    storage.projects().merge_history(id, &history).unwrap();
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
        worked_in_now(&storage, &back);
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

/// The rows the window gets (0.5.11: each with the backend's `unlisted`
/// and `open`, `sessions::shown`): the stored sessions as `instances_list`
/// serves them, and the conversation-index sessions as `conversations_list`
/// serves them that the window lists as rows of their own
/// (`seen::listed`), for every session the Mac holds, as Bot reads them.
fn served(
    fx: &Fixture,
) -> (
    Vec<crate::features::sessions::dto::InstanceInfo>,
    Vec<crate::features::conversations::dto::ConversationInfo>,
) {
    let records = fx
        .state
        .storage
        .lock()
        .unwrap()
        .sessions()
        .list(None)
        .unwrap();
    let stored = crate::features::sessions::list::instances_of(&fx.state, records).unwrap();
    let outside = crate::features::conversations::commands::list_indexed(&fx.state)
        .unwrap()
        .into_iter()
        .filter(crate::features::sessions::seen::listed)
        .collect();
    (stored, outside)
}

/// The rail's sessions, by id or key: the served rows it lists (no
/// `unlisted`, `use-app-data.ts`' `railSessions` and `shown-apps.ts`'
/// `splitHidden`), and how many of them are open (the served `open`, the
/// rail's `openNow`).
fn sessions_screen(fx: &Fixture) -> (BTreeSet<String>, u32) {
    let (stored, outside) = served(fx);
    let mut open = 0;
    let mut rail = BTreeSet::new();
    for row in stored.iter().filter(|s| s.unlisted.is_none()) {
        open += u32::from(row.open);
        rail.insert(row.id.clone());
    }
    for row in outside.iter().filter(|c| c.unlisted.is_none()) {
        open += u32::from(row.open);
        rail.insert(crate::features::sessions::seen::key_of(row));
    }
    (rail, open)
}

/// Bot's listed sessions (in its counts and whole lists), by id or key.
fn bots_listed(fx: &Fixture) -> BTreeSet<String> {
    world::gather(&fx.state)
        .unwrap()
        .sessions
        .into_iter()
        .filter(|r| r.unlisted.is_none())
        .map(|r| r.id)
        .collect()
}

/// An archived session and a forgotten project's sessions (one stuck, so
/// "open"): Bot's sessions count, its "N open" and the card's are the
/// rail's.
#[test]
fn bots_sessions_are_the_rails() {
    let fx = persona("devon");
    let (before, open_before) = sessions_screen(&fx);
    let before = u32::try_from(before.len()).unwrap();
    assert_eq!(bot_count(&fx, Of::Sessions, Said::Any), before);
    crate::history::instance_archive_impl(&fx.state, &fx.sessions["dark-mode-tokens"]).unwrap();
    let infra = project_id(&fx, "infra");
    {
        let storage = fx.state.storage.lock().unwrap();
        storage.projects().set_forgotten(&infra, true).unwrap();
    }
    let (screen, open) = sessions_screen(&fx);
    let screen = u32::try_from(screen.len()).unwrap();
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
    let (lines, _) = crate::features::bot::tools::count::card(&reads, BotLang::En);
    let said = format!("sessions {screen} ({open} open)");
    assert!(
        lines.iter().any(|l| l.contains(&said)),
        "{said} in {lines:?}"
    );
}

/// A conversation open in a desktop app the user turned off in Settings ›
/// Desktop apps: it leaves Bot's sessions count, and its "N open", as it
/// leaves the rail and Home (`sessions::shown::conversation_unlisted`, the
/// rule they share).
/// One of `fx`'s conversation-index sessions (an open one when it has
/// one) made open now in the Claude app (its place names its host app):
/// its key.
fn open_in_the_claude_app(fx: &Fixture) -> String {
    use crate::features::conversations::places::Host;
    use crate::features::conversations::scan::{LiveEntry, LiveModel, Place};
    let mut rows: Vec<_> = crate::features::conversations::commands::list_indexed(&fx.state)
        .unwrap()
        .into_iter()
        .filter(crate::features::sessions::seen::listed)
        .collect();
    rows.sort_by_key(|c| std::cmp::Reverse(c.live));
    let open_one = rows.first().expect("a conversation-index session");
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
    crate::features::sessions::seen::key_of(open_one)
}

/// Turns the Claude app's sessions off in Settings › Desktop apps.
fn turn_off_the_claude_app(fx: &Fixture) {
    let storage = fx.state.storage.lock().unwrap();
    storage
        .app_settings()
        .set("show_sessions_from.claude-app", "0")
        .unwrap();
}

#[test]
fn a_session_in_an_app_turned_off_leaves_bots_count() {
    let fx = persona("sam");
    open_in_the_claude_app(&fx);
    let (before, open_before) = sessions_screen(&fx);
    let before = u32::try_from(before.len()).unwrap();
    assert_eq!(bot_count(&fx, Of::Sessions, Said::Any), before);
    assert_eq!(bot_count(&fx, Of::Sessions, Said::Open), open_before);
    turn_off_the_claude_app(&fx);
    let (screen, open) = sessions_screen(&fx);
    let screen = u32::try_from(screen.len()).unwrap();
    assert_eq!(screen, before - 1, "its conversation is off the rail");
    assert_eq!(open, open_before - 1, "and off what is open");
    assert_eq!(bot_count(&fx, Of::Sessions, Said::Any), screen);
    assert_eq!(bot_count(&fx, Of::Sessions, Said::Open), open);
}

/// 0.5.11 (one rule in Rust, used by every screen and by Bot): the
/// sessions the rail lists are the ones the backend serves without an
/// `unlisted`, and they are Bot's listed sessions, the same set, with an
/// archived session, a forgotten project's and one in an app turned off
/// on the fixture. Each one the rail leaves out says why, in the words Bot
/// reads.
#[test]
fn the_rails_served_list_is_bots_listed_sessions() {
    let fx = persona("sam");
    let archived = fx.sessions["map-pins"].clone();
    let forgotten = fx.sessions["rsvp-form"].clone();
    crate::history::instance_archive_impl(&fx.state, &archived).unwrap();
    let wedding = project_id(&fx, "wedding-site");
    fx.state
        .storage
        .lock()
        .unwrap()
        .projects()
        .set_forgotten(&wedding, true)
        .unwrap();
    let turned_off = open_in_the_claude_app(&fx);
    turn_off_the_claude_app(&fx);
    let (rail, _) = sessions_screen(&fx);
    assert_eq!(rail, bots_listed(&fx), "the rail's served list is Bot's");
    for id in [&archived, &forgotten, &turned_off] {
        assert!(!rail.contains(id), "{id} is on the rail");
    }
    let (stored, outside) = served(&fx);
    let w = world::gather(&fx.state).unwrap();
    let said = |id: &str| {
        w.sessions
            .iter()
            .find(|r| r.id == id)
            .and_then(|r| r.unlisted.clone())
    };
    for (id, why) in [
        (&archived, crate::features::sessions::shown::ARCHIVED),
        (
            &forgotten,
            crate::features::sessions::shown::PROJECT_FORGOTTEN,
        ),
    ] {
        let row = stored.iter().find(|s| &s.id == id).unwrap();
        assert_eq!(row.unlisted.as_deref(), Some(why), "{id} served");
        assert_eq!(said(id).as_deref(), Some(why), "{id} Bot's");
    }
    let row = outside
        .iter()
        .find(|c| crate::features::sessions::seen::key_of(c) == turned_off)
        .unwrap();
    let why = crate::features::sessions::shown::APP_TURNED_OFF;
    assert_eq!(row.unlisted.as_deref(), Some(why), "served");
    assert_eq!(said(&turned_off).as_deref(), Some(why), "Bot's");
}

/// Parks `name`'s session (it's at its limit) until its reset, as
/// `parked::instance_park_impl` records it.
fn park(fx: &Fixture, name: &str) -> String {
    let id = fx.sessions[name].clone();
    let storage = fx.state.storage.lock().unwrap();
    let raw = serde_json::json!({
        &id: {
            "account_id": "a", "account_label": "A", "parked_at_ms": fx.now,
            "resets_at_ms": null, "confidence": "estimated", "pack_dir": "",
            "offers": 0, "snoozed_until_ms": null, "quiet": false,
        }
    });
    storage
        .app_settings()
        .set("parked_instances", &raw.to_string())
        .unwrap();
    id
}

/// 0.5.11: "open" is what Home shows, and a parked session isn't open.
/// Home's open count (the served rows it lists, the parked ones apart,
/// each by its served `open`), the rail's (its served list's `open`) and
/// Bot's "N open" are one number, with a parked session on the fixture;
/// Bot still says how many are parked when asked.
#[test]
fn home_the_rail_and_bot_say_one_open_count_with_a_parked_session() {
    let fx = persona("devon");
    let (_, open_before) = sessions_screen(&fx);
    let parked = park(&fx, "e2e-flake");
    let (stored, outside) = served(&fx);
    let row = stored.iter().find(|s| s.id == parked).unwrap();
    assert!(row.parked.is_some(), "the fixture's session is parked");
    assert!(!row.open, "a parked session isn't open");
    let home = stored
        .iter()
        .filter(|s| s.parked.is_none() && s.unlisted.is_none() && s.open)
        .count()
        + outside
            .iter()
            .filter(|c| c.unlisted.is_none() && c.open)
            .count();
    let home = u32::try_from(home).unwrap();
    let (_, rail) = sessions_screen(&fx);
    assert_eq!(rail, open_before - 1, "e2e-flake, at its limit, was open");
    assert_eq!(home, rail, "Home's open count is the rail's");
    assert_eq!(
        bot_count(&fx, Of::Sessions, Said::Open),
        rail,
        "Bot's N open"
    );
    assert_eq!(
        bot_count(&fx, Of::Sessions, Said::Parked),
        1,
        "Bot's parked"
    );
    let w = world::gather(&fx.state).unwrap();
    assert_eq!(
        w.sessions
            .iter()
            .find(|r| r.id == parked)
            .and_then(|r| r.state),
        Some(crate::features::bot::dto::BotState::Parked)
    );
    // The counts card's "(N open)" says the same.
    let reads = AppReads::new(&fx.state, fx.now);
    let (lines, _) = crate::features::bot::tools::count::card(&reads, BotLang::En);
    let said = format!("({rail} open)");
    assert!(
        lines.iter().any(|l| l.contains(&said)),
        "{said} in {lines:?}"
    );
}

/// Needs you's needs of a project's sessions, by project id.
fn needs_of_project(fx: &Fixture, project: &str) -> usize {
    use crate::features::notifications::needs;
    let sources = needs::read_sources(&fx.state, fx.now);
    needs::work_out(&sources)
        .0
        .iter()
        .filter(|need| need.project_id.as_deref() == Some(project))
        .count()
}

/// 0.5.11: Needs you leaves a forgotten project's needs out, by the
/// Projects screen's rule (`manage::is_forgotten`), and shows them again
/// once the project is worked in, as the rail and Bot do.
#[test]
fn needs_you_leaves_a_forgotten_project_out_until_it_is_worked_in() {
    let fx = persona("devon");
    let infra = project_id(&fx, "infra");
    let id = infra.to_string();
    let before = needs_of_project(&fx, &id);
    assert!(before > 0, "tf-cleanup, stuck in infra, needs the user");
    {
        let storage = fx.state.storage.lock().unwrap();
        storage.projects().set_forgotten(&infra, true).unwrap();
    }
    assert_eq!(needs_of_project(&fx, &id), 0, "forgotten: out of Needs you");
    worked_in_now(&fx.state.storage.lock().unwrap(), &infra);
    assert_eq!(needs_of_project(&fx, &id), before, "worked in since: back");
}

/// 0.5.11 (the gate, must 85: "Wie viele Umzüge gibt es?" over a card
/// saying "moves 2" was answered "Drei"): in German the card names each
/// kind in German beside its key, the count the same.
#[test]
fn the_german_card_names_each_kind_in_german() {
    let fx = persona("gate");
    let reads = AppReads::new(&fx.state, fx.now);
    let (en, _) = crate::features::bot::tools::count::card(&reads, BotLang::En);
    let (de, _) = crate::features::bot::tools::count::card(&reads, BotLang::De);
    let moves = card_says(&fx, "moves");
    assert!(
        de.iter()
            .any(|l| l.contains(&format!("Umzüge (moves) {moves}"))),
        "{de:?}"
    );
    assert!(!en.iter().any(|l| l.contains("Umzüge")), "{en:?}");
}

/// 0.5.11 (the key reader's ruling on the gate's rows 10, 51, 52, 55 and
/// 76): longrun's Cursor Account carried a 0 % reading, the most room of
/// all, because the fixtures seeded one wherever `quota::reports_limits`
/// holds, and that holds for a tool with no adapter. On every fixture, an
/// Account whose tool's adapter reports no limits (Grok, OpenCode) or
/// that has no adapter at all (Cursor) has no reading: the Usage screen
/// shows it no window figure, and Bot's room line says it "has no usage
/// reading", never ranks it.
#[test]
fn an_account_whose_tool_reports_no_limits_has_no_reading_on_any_fixture() {
    let mut seen_without = 0;
    for name in super::FIXTURES {
        let fx = persona(name);
        let w = world::gather(&fx.state).unwrap();
        let room = crate::features::bot::usage::room(
            BotLang::En,
            &w.accounts,
            &crate::features::bot::environment::clock_env(w.now_ms),
        );
        let storage = fx.state.storage.lock().unwrap();
        for folder in storage.accounts().list().unwrap() {
            let tool = folder.harness.as_str();
            if super::maintainer::seeds_a_reading(tool) {
                continue;
            }
            seen_without += 1;
            for shown in crate::features::quota::shown_all(&fx.state, &storage, &folder, w.now_ms) {
                for window in [&shown.five_hour, &shown.weekly].into_iter().flatten() {
                    assert!(
                        window.percentage.is_none(),
                        "{name}: {} ({tool}) shows a reading on the Usage screen",
                        folder.label
                    );
                }
            }
            let Some(at) = room
                .rows
                .iter()
                .position(|row| row.folders.iter().any(|f| f == folder.id.as_str()))
            else {
                continue;
            };
            let sentence = &room.sentences[at].0;
            assert!(
                sentence.ends_with("has no usage reading."),
                "{name}: {} ({tool}): {sentence}",
                folder.label
            );
        }
    }
    assert!(
        seen_without >= 4,
        "the fixtures hold Accounts with no reading"
    );
}

//! ADR-0040 §7 (AJ-E3836 step 17): **the `＠` picker's lines.** Typing
//! `＠` in Bot's question box opens the entity picker (the pickers rule):
//! **Suggested** first (the chips already in this topic, then the
//! sessions that need the user or are working), then **All** by kind
//! (sessions, projects, Accounts, Apps, pools, tasks), paged, with the
//! words typed after `＠` as its search over the names. Each line is a
//! record by kind and id (the chip carries only that), with code's words
//! placing it ("Claude app · web-app"; an Account's room in the runway's
//! words, "61% left · 5-hour"). It reads the same records Bot's look-up
//! does ([`super::world::gather`]); nothing is written.

use std::sync::Arc;

use super::dto::{BotMentionInfo, BotRowInfo, BotState};
use super::history::Meta;
use super::world::World;
use crate::error::AppResult;
use crate::features::ai::tools::RefKind;
use crate::paging::{Page, PageRequest, SortKey, page};
use crate::state::AppState;

/// A page of the picker, unless the window asks for fewer.
pub const MENTION_PAGE: usize = 8;

/// The most characters of a search taken.
const QUERY_MAX: usize = 40;

/// The most suggested lines.
const SUGGESTED_MAX: usize = 5;

/// Where a session is: its App and its project.
fn session_place(row: &BotRowInfo) -> Option<String> {
    let parts: Vec<&str> = [row.app_label.as_deref(), row.project.as_deref()]
        .into_iter()
        .flatten()
        .filter(|p| !p.trim().is_empty())
        .collect();
    (!parts.is_empty()).then(|| parts.join(" \u{b7} "))
}

/// An Account's room in the runway's words: "61% left · 5-hour".
fn account_place(row: &BotRowInfo) -> Option<String> {
    let used = row.used_percent?;
    let left = 100u32.saturating_sub(used);
    Some(match row.window.as_deref().filter(|w| !w.is_empty()) {
        Some(window) => format!("{left}% left \u{b7} {window}"),
        None => format!("{left}% left"),
    })
}

fn line(kind: RefKind, row: &BotRowInfo, place: Option<String>) -> BotMentionInfo {
    BotMentionInfo {
        kind,
        id: row.id.clone(),
        name: row.title.clone(),
        place,
        suggested: false,
        app_id: row.app_id.clone(),
        provider: row.provider.clone(),
        desktop: row.desktop,
    }
}

fn named(kind: RefKind, id: &str, name: &str, place: Option<String>) -> BotMentionInfo {
    BotMentionInfo {
        kind,
        id: id.to_owned(),
        name: name.to_owned(),
        place,
        suggested: false,
        app_id: None,
        provider: None,
        desktop: false,
    }
}

/// Every record a chip can name, in the picker's order of kinds; names
/// the guard hid are left out (a chip shows its name).
#[must_use]
pub fn all_lines(world: &World, apps: &[(String, String)]) -> Vec<BotMentionInfo> {
    let mut out: Vec<BotMentionInfo> = Vec::new();
    let mut sessions: Vec<&BotRowInfo> = world.sessions.iter().collect();
    sessions.sort_by_key(|row| std::cmp::Reverse(row.at_ms.unwrap_or(0)));
    out.extend(
        sessions
            .into_iter()
            .map(|row| line(RefKind::Session, row, session_place(row))),
    );
    out.extend(
        world
            .projects
            .iter()
            .map(|p| named(RefKind::Project, &p.id, &p.name, None)),
    );
    out.extend(
        world
            .accounts
            .iter()
            .map(|row| line(RefKind::Account, row, account_place(row))),
    );
    out.extend(
        apps.iter()
            .map(|(id, name)| named(RefKind::App, id, name, None)),
    );
    out.extend(world.pools.iter().map(|row| line(RefKind::Pool, row, None)));
    out.extend(
        world
            .tasks
            .iter()
            .map(|row| line(RefKind::Task, row, row.pool.clone())),
    );
    out.retain(|l| !l.name.trim().is_empty() && !l.id.trim().is_empty());
    let hidden: std::collections::HashSet<(RefKind, String)> = world
        .sessions
        .iter()
        .chain(&world.tasks)
        .filter(|row| row.name_hidden)
        .map(|row| {
            let kind = if row.kind == super::dto::BotRowKind::Task {
                RefKind::Task
            } else {
                RefKind::Session
            };
            (kind, row.id.clone())
        })
        .collect();
    out.retain(|l| !hidden.contains(&(l.kind, l.id.clone())));
    out
}

/// The picker's lines for `query`: nothing typed, Suggested (`topic`'s
/// chips, then the sessions that need the user or are working) and then
/// All; typed, the names that start with it, then those that hold it,
/// then those whose place does.
#[must_use]
pub fn lines_for(
    all: Vec<BotMentionInfo>,
    topic: &[super::dto::BotRef],
    world: &World,
    query: &str,
) -> Vec<BotMentionInfo> {
    let words = query.trim().to_lowercase();
    if !words.is_empty() {
        let rank = |l: &BotMentionInfo| {
            let name = l.name.to_lowercase();
            if name.starts_with(&words) {
                Some(0)
            } else if name.contains(&words) {
                Some(1)
            } else if l
                .place
                .as_deref()
                .is_some_and(|p| p.to_lowercase().contains(&words))
            {
                Some(2)
            } else {
                None
            }
        };
        let mut ranked: Vec<(u8, BotMentionInfo)> = all
            .into_iter()
            .filter_map(|l| rank(&l).map(|r| (r, l)))
            .collect();
        ranked.sort_by_key(|(r, _)| *r);
        return ranked.into_iter().map(|(_, l)| l).collect();
    }
    let needs: std::collections::BTreeSet<&str> = world
        .sessions
        .iter()
        .filter(|row| {
            matches!(
                row.state,
                Some(BotState::AsksYou | BotState::Stuck | BotState::Failed | BotState::Working)
            )
        })
        .map(|row| row.id.as_str())
        .collect();
    let mut suggested: Vec<BotMentionInfo> = Vec::new();
    let mut rest: Vec<BotMentionInfo> = Vec::new();
    let in_topic = |l: &BotMentionInfo| topic.iter().position(|r| r.kind == l.kind && r.id == l.id);
    let mut from_topic: Vec<(usize, BotMentionInfo)> = Vec::new();
    for line in all {
        if let Some(at) = in_topic(&line) {
            from_topic.push((at, line));
        } else if line.kind == RefKind::Session && needs.contains(line.id.as_str()) {
            suggested.push(line);
        } else {
            rest.push(line);
        }
    }
    from_topic.sort_by_key(|(at, _)| *at);
    let mut first: Vec<BotMentionInfo> = from_topic.into_iter().map(|(_, l)| l).collect();
    first.extend(suggested);
    let spill = first.split_off(first.len().min(SUGGESTED_MAX));
    for l in &mut first {
        l.suggested = true;
    }
    first.extend(spill);
    first.extend(rest);
    first
}

/// The chips asked with in the current topic, newest first, once each.
fn topic_refs(state: &AppState) -> Vec<super::dto::BotRef> {
    let mut out: Vec<super::dto::BotRef> = Vec::new();
    for turn in super::commands::topic_turns(state, 12).unwrap_or_default() {
        let meta: Meta = serde_json::from_str(&turn.entities).unwrap_or_default();
        for r in meta.refs {
            if !out.iter().any(|o| o.kind == r.kind && o.id == r.id) {
                out.push(r);
            }
        }
    }
    out
}

/// A page of the picker's lines for `query` (see [`lines_for`]).
///
/// # Errors
///
/// The records can't be read; a cursor this app didn't make.
pub fn bot_mention_impl(
    state: &Arc<AppState>,
    query: &str,
    request: &PageRequest,
) -> AppResult<Page<BotMentionInfo>> {
    let query: String = query.chars().take(QUERY_MAX).collect();
    let world = super::world::gather(state)?;
    let apps = super::world::app_rows(state);
    let lines = lines_for(all_lines(&world, &apps), &topic_refs(state), &world, &query);
    let ordered: Vec<(i64, BotMentionInfo)> = lines
        .into_iter()
        .enumerate()
        .map(|(i, l)| (i64::try_from(i).unwrap_or(i64::MAX), l))
        .collect();
    let request = PageRequest {
        limit: u32::try_from(request.limit_or(MENTION_PAGE).min(MENTION_PAGE * 4)).ok(),
        ..request.clone()
    };
    Ok(page(ordered, |(i, _)| SortKey::new([*i], ""), &request)?.map(|(_, l)| l))
}

/// The `＠` picker's lines (see [`bot_mention_impl`]).
///
/// # Errors
///
/// As [`bot_mention_impl`].
#[tauri::command]
pub async fn bot_mention(
    state: tauri::State<'_, Arc<AppState>>,
    query: String,
    page: PageRequest,
) -> AppResult<Page<BotMentionInfo>> {
    crate::ipc::blocking(state.inner(), "Bot", move |state| {
        bot_mention_impl(state, &query, &page)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::bot::dto::{BotRef, BotRowKind};
    use crate::features::bot::world::{Named, empty_row};

    fn session(id: &str, name: &str, state: Option<BotState>, at: i64) -> BotRowInfo {
        BotRowInfo {
            state,
            at_ms: Some(at),
            app_label: Some("Claude app".to_owned()),
            project: Some("web-app".to_owned()),
            ..empty_row(BotRowKind::Session, id.to_owned(), name.to_owned())
        }
    }

    fn world() -> World {
        World {
            sessions: vec![
                session("s1", "Login refactor", Some(BotState::Idle), 3),
                session("s2", "Cart endpoints", Some(BotState::AsksYou), 2),
                session("s3", "Port the parser", Some(BotState::Finished), 1),
            ],
            projects: vec![Named {
                id: "p1".to_owned(),
                name: "web-app".to_owned(),
            }],
            accounts: vec![BotRowInfo {
                used_percent: Some(39),
                window: Some("5-hour".to_owned()),
                ..empty_row(BotRowKind::Account, "a1".to_owned(), "Work Max".to_owned())
            }],
            ..World::default()
        }
    }

    /// Nothing typed: the topic's chips first, then what needs the user,
    /// marked suggested; then All, sessions newest first.
    #[test]
    fn suggested_first_then_all() {
        let world = world();
        let topic = vec![BotRef {
            kind: RefKind::Project,
            id: "p1".to_owned(),
            name: "web-app".to_owned(),
            at: 0,
        }];
        let out = lines_for(all_lines(&world, &[]), &topic, &world, "");
        let names: Vec<(&str, bool)> = out.iter().map(|l| (l.name.as_str(), l.suggested)).collect();
        assert_eq!(
            names,
            [
                ("web-app", true),
                ("Cart endpoints", true),
                ("Login refactor", false),
                ("Port the parser", false),
                ("Work Max", false),
            ]
        );
        assert_eq!(out[1].place.as_deref(), Some("Claude app \u{b7} web-app"));
        assert_eq!(out[4].place.as_deref(), Some("61% left \u{b7} 5-hour"));
    }

    /// Typed: names that start with it, then that hold it, then places.
    #[test]
    fn typed_words_search_the_names_then_the_places() {
        let world = world();
        let out = lines_for(all_lines(&world, &[]), &[], &world, "web");
        let names: Vec<&str> = out.iter().map(|l| l.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "web-app",
                "Login refactor",
                "Cart endpoints",
                "Port the parser"
            ]
        );
        assert!(out.iter().all(|l| !l.suggested));
    }

    /// A name the guard hid is never a line (a chip shows its name).
    #[test]
    fn a_hidden_name_is_left_out() {
        let mut world = world();
        world.sessions[0].name_hidden = true;
        let out = lines_for(all_lines(&world, &[]), &[], &world, "");
        assert!(out.iter().all(|l| l.id != "s1"));
    }
}

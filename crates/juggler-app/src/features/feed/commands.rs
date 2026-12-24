//! The feed over IPC (D-118): one page at a time, newest first; and a
//! post's More or Less like this ([`prefs`], AJ-E3713).

pub mod prefs;

use std::sync::Arc;

use super::dto::{FeedFiltersInfo, FeedItemInfo};
use super::page::{self, Ask};
use crate::error::{AppError, AppResult};
use crate::paging::{Page, PageRequest};
use crate::state::AppState;

/// One page of the activity feed past `request`'s cursor, narrowed by
/// `filters` (D-118, AJ-E3702 R1): every journal's items after the start,
/// at most a page from each, merged newest first.
///
/// # Errors
///
/// A cursor this app didn't make; the typed storage error.
pub fn feed_page_impl(
    state: &Arc<AppState>,
    request: &PageRequest,
    filters: &FeedFiltersInfo,
) -> AppResult<Page<FeedItemInfo>> {
    let limit = request.limit_or(page::FEED_PAGE);
    let before = request.cursor.as_deref().map(page::key_of).transpose()?;
    // AJ-E3713 R5: Running keeps the items of the sessions running now
    // (the read model's rows, read before the storage lock below).
    // 0.5.7 (D-176): every session working now, in the user's own apps
    // too (by its key), as the rail reads them.
    let mut ask = Ask::of(filters);
    if ask.state.as_deref() == Some("running") {
        use crate::features::sessions::seen;
        let rows = crate::features::sessions::list::instances_shared_snapshot(state)?;
        let others = seen::outside_open(state)
            .into_iter()
            .filter(crate::features::conversations::dto::ConversationInfo::at_work)
            .map(|row| seen::key_of(&row));
        ask = ask.with_running(
            // 0.5.2 G73: working as the rail reads it, never by status alone.
            rows.into_iter()
                .filter(crate::features::sessions::read_model::working_now)
                .map(|row| row.id)
                .chain(others),
        );
    }
    // The conversation index first, with no storage lock held: it takes
    // its own.
    // AJ-E3705: one time budget for the transcripts the page reads.
    let budget = super::turns::Budget::page();
    let more = super::conversations::read(state, before, &ask, limit, &budget)?;
    let mut page = {
        let storage = state.storage.lock().map_err(|_| AppError::StatePoisoned)?;
        page::page_for(&storage, request, &ask, more)?
    };
    // 0.5.2 G44: each post about a session named as the rail names it
    // (the one rule over its row), with no storage lock held.
    name_sessions(state, &mut page.items);
    // AJ-E3704 G6: a day's fullest window named by its Account (D-62).
    super::usage_days::name_accounts(state, &mut page.items);
    // AJ-E3705: what each turn was, from its transcript, where its App's
    // turn ends are seen (Last messages on), with no storage lock held.
    super::turns::mark(state, &mut page.items);
    super::turns::attach(state, &mut page.items, &budget);
    // AJ-E3706: a pull request a turn opened gets its own card, once.
    super::shipped::note_turn_prs(state, &page.items);
    // AJ-E3713 R6a: each turn's diff stat, with no storage lock held.
    super::changes::attach(state, &mut page.items);
    Ok(page)
}

/// Names the page's posts about sessions by the one rule
/// ([`crate::features::sessions::names::names_of`]): one read of the
/// page's sessions, a part of the page's time (`changes::PAGE_BUDGET`).
pub fn name_sessions(state: &Arc<AppState>, items: &mut [FeedItemInfo]) {
    let ids: Vec<String> = items
        .iter()
        .filter_map(super::items::named_session)
        .map(str::to_owned)
        .collect();
    let names =
        crate::features::sessions::names::names_of(state, &ids, crate::commands::now_millis());
    super::items::name_sessions(items, &names);
}

/// AJ-E3706: the user's click on a pull request's "Check its state":
/// looked up through their own `gh`, only now (see
/// [`super::shipped::look_up`]).
///
/// # Errors
///
/// In words: not a GitHub pull request, no `gh`, or offline or signed
/// out; the link still opens.
#[tauri::command]
pub async fn feed_pr_look_up(
    state: tauri::State<'_, Arc<AppState>>,
    url: String,
) -> AppResult<super::dto::FeedPrInfo> {
    crate::ipc::blocking(state.inner(), "the pull request", move |state| {
        super::shipped::look_up(state, &url)
    })
    .await
}

/// One page of the activity feed (see [`feed_page_impl`]).
///
/// # Errors
///
/// A cursor this app didn't make; the typed storage error.
#[tauri::command]
pub async fn feed_page(
    state: tauri::State<'_, Arc<AppState>>,
    request: PageRequest,
    filters: FeedFiltersInfo,
) -> AppResult<Page<FeedItemInfo>> {
    crate::ipc::blocking(state.inner(), "feed", move |state| {
        feed_page_impl(state, &request, &filters)
    })
    .await
}

//! 0.5.5 J20 (docs/design/growing-lists.md S5, step 2): a page of a
//! stored conversation read with no follow: History › Replay reads an
//! ended session's transcript a page at a time, from its newest turns
//! back, through the same reader and redaction as a followed one
//! (`Feeds::earlier`), never the whole file in one answer.

use std::path::Path;

use juggler_adapter::stored_turns::StoredWindow;
use juggler_adapters::conversation_feed::{FeedTurn, Layout, Lines};
use juggler_adapters::last_turns::{Back, scan_back};

use super::dto::{EarlierPageInfo, TurnInfo, turn_info};
use super::{PAGE_MAX, generation_of, stored_page, template};

/// The `max` turns (at most [`PAGE_MAX`]) before `before` in the
/// conversation stored at `path` (its newest when `None`), redacted.
#[must_use]
pub fn read_page(path: &Path, before: Option<u64>, max: usize) -> EarlierPageInfo {
    let max = max.clamp(1, PAGE_MAX);
    if juggler_adapters::stored_turns::is_store(path) {
        let window = before.map_or(StoredWindow::Last, StoredWindow::Before);
        return match stored_page(path, window, max, Lines::Session) {
            Some(page) => EarlierPageInfo {
                state: "shown".to_owned(),
                generation: generation_of(path, 0, 0),
                turns: page
                    .turns
                    .iter()
                    .map(|turn| {
                        turn_info(turn, generation_of(path, 0, 0), false, Layout::Stretches)
                    })
                    .collect(),
                earlier: page.earlier,
            },
            None => EarlierPageInfo::without("unreadable"),
        };
    }
    from_back(
        scan_back(path, before, max, &template(Lines::Session)),
        |file| generation_of(path, file, 0),
        turn_info,
    )
}

/// A backward read's page as the page is given it (a followed one's
/// earlier pages too): its turns as `info` makes them, under the read's
/// generation (`generation` from the file read), or why there are none.
pub(super) fn from_back<E>(
    read: Result<Back, E>,
    generation: impl FnOnce(u64) -> u32,
    info: impl Fn(&FeedTurn, u32, bool, Layout) -> TurnInfo,
) -> EarlierPageInfo {
    match read {
        Ok(Back::Page(page)) => {
            let generation = generation(page.file);
            let layout = page.log.layout();
            EarlierPageInfo {
                state: "shown".to_owned(),
                generation,
                turns: page
                    .log
                    .turns()
                    .iter()
                    .map(|turn| info(turn, generation, false, layout))
                    .collect(),
                earlier: page.log.earlier(),
            }
        }
        Ok(Back::Compressed) => EarlierPageInfo::without("compressed"),
        Err(_) => EarlierPageInfo::without("unreadable"),
    }
}

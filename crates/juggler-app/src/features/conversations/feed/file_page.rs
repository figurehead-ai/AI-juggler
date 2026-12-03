//! 0.5.5 J20 (docs/design/growing-lists.md S5, step 2): a page of a
//! stored conversation read with no follow: History › Replay reads an
//! ended session's transcript a page at a time, from its newest turns
//! back, through the same reader and redaction as a followed one
//! (`Feeds::earlier`), never the whole file in one answer.

use std::path::Path;

use juggler_adapter::stored_turns::StoredWindow;
use juggler_adapters::conversation_feed::{Layout, Lines};
use juggler_adapters::last_turns::{Back, scan_back};

use super::dto::{EarlierPageInfo, turn_info};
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
    match scan_back(path, before, max, &template(Lines::Session)) {
        Ok(Back::Page(page)) => {
            let generation = generation_of(path, page.file, 0);
            let layout = page.log.layout();
            EarlierPageInfo {
                state: "shown".to_owned(),
                generation,
                turns: page
                    .log
                    .turns()
                    .iter()
                    .map(|turn| turn_info(turn, generation, false, layout))
                    .collect(),
                earlier: page.log.earlier(),
            }
        }
        Ok(Back::Compressed) => EarlierPageInfo::without("compressed"),
        Err(_) => EarlierPageInfo::without("unreadable"),
    }
}

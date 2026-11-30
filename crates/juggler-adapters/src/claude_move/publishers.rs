//! AJ-E2329 R11: whose each watched page is, so its comment replies follow
//! the account that published it across moves, there and back.
//!
//! A history is written in parts, one per account it was under: AI
//! Juggler's own record of each move (its journal) says where each move
//! cut it (the history's bytes when it moved) and which account it left
//! and went to. A page belongs to the account the history was under where
//! a watch line first named it watched. The journal also holds every line
//! AI Juggler itself added (a move's or a repair's, by where it starts and
//! its exact bytes): the pages one of those stopped are AI Juggler's to
//! bring back, and only while nothing but AI Juggler touched them since
//! (a page the user or Claude watched or stopped again later is theirs).
//!
//! So a move to account T stops what isn't T's and brings back what AI
//! Juggler stopped that is T's: A to B and back to A, A's pages answer on A
//! again; a page of a third account stays stopped.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::monitors::{self, Pages};

/// A claude.ai account and organization, by their ids.
pub(super) type Owner = (String, String);

/// What AI Juggler's journal says of one history.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Story {
    /// Where each part starts and the account it was written under
    /// (`None`: not known), in order; the first starts at 0.
    pub parts: Vec<(u64, Option<Owner>)>,
    /// The lines AI Juggler added: where each starts and its bytes.
    pub ours: Vec<(u64, Vec<u8>)>,
}

impl Story {
    /// The account the history was under at byte `at`.
    fn owner_at(&self, at: u64) -> Option<Owner> {
        self.parts
            .iter()
            .rev()
            .find(|(from, _)| *from <= at)
            .and_then(|(_, owner)| owner.clone())
    }
}

/// A history's watched pages with whose each one is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Owned {
    /// Every page as Claude Code reads it now.
    pub now: Pages,
    /// The account each page was first watched under.
    pub publisher: BTreeMap<String, Option<Owner>>,
    /// The pages one of AI Juggler's lines stopped and nothing touched
    /// since, each as it was just before.
    pub ours_stopped: Pages,
    /// A line of a format the move doesn't know.
    pub unknown: bool,
}

/// The line a move to `to` adds, and what it changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Change {
    /// The line.
    pub line: String,
    /// The pages it stops (watched, not `to`'s).
    pub stops: Vec<String>,
    /// The pages it brings back (`to`'s, stopped by AI Juggler).
    pub back: Vec<String>,
}

impl Owned {
    /// The watched pages that aren't `to`'s (an unknown publisher or
    /// account counts as another).
    pub(super) fn not_of(&self, to: Option<&Owner>) -> Vec<String> {
        monitors::armed(&self.now)
            .into_iter()
            .filter(|page| to.is_none() || self.publisher.get(page).and_then(Option::as_ref) != to)
            .collect()
    }

    /// What a move of `conversation` to `to` changes: nothing (`None`)
    /// when nothing is to stop or bring back, or the format is unknown.
    pub(super) fn change_for(&self, conversation: &str, to: Option<&Owner>) -> Option<Change> {
        if self.unknown {
            return None;
        }
        let stops = self.not_of(to);
        let back: Pages = self
            .ours_stopped
            .iter()
            .filter(|(page, _)| {
                to.is_some() && self.publisher.get(*page).and_then(Option::as_ref) == to
            })
            .map(|(page, entry)| (page.clone(), entry.clone()))
            .collect();
        if stops.is_empty() && back.is_empty() {
            return None;
        }
        let drop: BTreeSet<String> = stops.iter().cloned().collect();
        Some(Change {
            line: monitors::line_of(conversation, &self.now, &drop, &back),
            stops,
            back: back.keys().cloned().collect(),
        })
    }
}

/// Reads `history`'s watch lines for `conversation` with `story`: whose
/// each page is, and what AI Juggler stopped. One pass; remembered while
/// the file is the same (the ownership check reads it each time Settings
/// opens).
pub(super) fn owned(history: &Path, conversation: &str, story: &Story) -> Owned {
    let stamp = std::fs::metadata(history)
        .ok()
        .map(|meta| (meta.len(), meta.modified().ok()));
    let key = (
        history.to_path_buf(),
        conversation.to_owned(),
        story.clone(),
        stamp,
    );
    let memo = MEMO
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((_, found)) = memo.iter().find(|(k, _)| *k == key) {
        return found.clone();
    }
    drop(memo);
    let found = read(history, conversation, story);
    let mut memo = MEMO
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if memo.len() >= MEMO_MAX {
        memo.clear();
    }
    memo.push((key, found.clone()));
    found
}

/// What [`owned`] read, by file (its path, the conversation, the story,
/// and its size and time of last write).
type MemoKey = (
    std::path::PathBuf,
    String,
    Story,
    Option<(u64, Option<std::time::SystemTime>)>,
);
static MEMO: std::sync::Mutex<Vec<(MemoKey, Owned)>> = std::sync::Mutex::new(Vec::new());
/// How many histories [`owned`] remembers.
const MEMO_MAX: usize = 256;

fn read(history: &Path, conversation: &str, story: &Story) -> Owned {
    let mut out = Owned::default();
    monitors::each_line(history, conversation, &mut |start, bytes, pages| {
        let Some(newer) = pages else {
            out.unknown = true;
            return;
        };
        let ours = story
            .ours
            .iter()
            .any(|(at, line)| *at == start && line == bytes);
        if !ours {
            // A page named again by anyone else is theirs from now on.
            for page in newer.keys() {
                out.ours_stopped.remove(page);
            }
        }
        for (page, entry) in &newer {
            if monitors::state_of(entry) == Some("armed") && !out.publisher.contains_key(page) {
                out.publisher.insert(page.clone(), story.owner_at(start));
            }
        }
        let before = std::mem::take(&mut out.now);
        out.now = monitors::merged(before.clone(), newer);
        if ours {
            let watched = |state: &Pages, page: &str| {
                state.get(page).and_then(monitors::state_of) == Some("armed")
            };
            for (page, entry) in &before {
                if watched(&before, page) && !out.now.contains_key(page) {
                    out.ours_stopped.insert(page.clone(), entry.clone());
                }
            }
            out.ours_stopped.retain(|page, _| !watched(&out.now, page));
        }
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn owner(name: &str) -> Owner {
        (format!("acct-{name}"), "org".to_owned())
    }

    fn line(pages: &serde_json::Value) -> String {
        format!(
            "{}\n",
            serde_json::json!({"type": "artifact-comment-monitor", "v": 1, "sessionId": "s", "artifacts": pages})
        )
    }

    fn armed(ms: u64) -> serde_json::Value {
        serde_json::json!({"state": "armed", "writtenAtMs": ms, "title": "Page"})
    }

    /// A history written in parts: `parts` of (owner, lines), with the
    /// lines AI Juggler added marked.
    struct Lab {
        _tmp: tempfile::TempDir,
        path: std::path::PathBuf,
        story: Story,
    }

    fn written(parts: &[(&str, Vec<(String, bool)>)]) -> Lab {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("s.jsonl");
        let mut bytes = b"{\"type\":\"user\",\"sessionId\":\"s\"}\n".to_vec();
        let mut story = Story::default();
        for (n, (who, lines)) in parts.iter().enumerate() {
            let at = if n == 0 { 0 } else { bytes.len() as u64 };
            story.parts.push((at, Some(owner(who))));
            for (text, ours) in lines {
                if *ours {
                    story
                        .ours
                        .push((bytes.len() as u64, text.as_bytes().to_vec()));
                }
                bytes.extend_from_slice(text.as_bytes());
            }
        }
        std::fs::write(&path, bytes).unwrap();
        Lab {
            _tmp: tmp,
            path,
            story,
        }
    }

    fn change(lab: &Lab, to: &str) -> Option<Change> {
        owned(&lab.path, "s", &lab.story).change_for("s", Some(&owner(to)))
    }

    /// A to B (AI Juggler's line stops A's pages) and back to A: they
    /// come back as they were; the way to B, A's are stopped.
    #[test]
    fn a_to_b_and_back_to_a_brings_back_what_ai_juggler_stopped() {
        let stop = line(&serde_json::json!({}));
        let lab = written(&[
            (
                "a",
                vec![(
                    line(&serde_json::json!({"p1": armed(1), "p2": armed(2)})),
                    false,
                )],
            ),
            ("b", vec![(stop.clone(), true)]),
        ]);
        let back = change(&lab, "a").unwrap();
        assert_eq!(back.stops, Vec::<String>::new());
        assert_eq!(back.back, ["p1", "p2"]);
        let pages: serde_json::Value = serde_json::from_str(&back.line).unwrap();
        assert_eq!(
            pages["artifacts"],
            serde_json::json!({"p1": armed(1), "p2": armed(2)})
        );
        // Before the stop line, on the way to B: A's are stopped.
        let first = written(&[(
            "a",
            vec![(line(&serde_json::json!({"p1": armed(1)})), false)],
        )]);
        assert_eq!(change(&first, "b").unwrap().stops, ["p1"]);
    }

    /// 0.5.2's A to B (no line), then back to A: A's own pages stay
    /// watched; B's are stopped.
    #[test]
    fn back_to_the_publisher_never_stops_its_own_pages() {
        let lab = written(&[
            (
                "a",
                vec![(line(&serde_json::json!({"p1": armed(1)})), false)],
            ),
            (
                "b",
                vec![(
                    line(&serde_json::json!({"p1": armed(1), "p5": armed(5)})),
                    false,
                )],
            ),
        ]);
        let to_a = change(&lab, "a").unwrap();
        assert_eq!(to_a.stops, ["p5"]);
        assert!(to_a.back.is_empty());
        let pages: serde_json::Value = serde_json::from_str(&to_a.line).unwrap();
        assert_eq!(pages["artifacts"], serde_json::json!({"p1": armed(1)}));
    }

    /// AI Juggler's stop took A's p1 and the third account C's p9; back on
    /// A, only p1 comes back; p9 stays stopped.
    #[test]
    fn a_third_accounts_page_stays_stopped() {
        let lab = written(&[
            (
                "c",
                vec![(line(&serde_json::json!({"p9": armed(9)})), false)],
            ),
            (
                "a",
                vec![(
                    line(&serde_json::json!({"p1": armed(1), "p9": armed(9)})),
                    false,
                )],
            ),
            ("b", vec![(line(&serde_json::json!({})), true)]),
        ]);
        let found = owned(&lab.path, "s", &lab.story);
        assert_eq!(found.publisher["p9"], Some(owner("c")));
        assert_eq!(found.publisher["p1"], Some(owner("a")));
        let back = change(&lab, "a").unwrap();
        assert_eq!(back.back, ["p1"]);
        let pages: serde_json::Value = serde_json::from_str(&back.line).unwrap();
        assert_eq!(pages["artifacts"], serde_json::json!({"p1": armed(1)}));
    }

    /// A page the user stopped themselves before AI Juggler's line, one
    /// named again (by the user or Claude) after it, and a line that only
    /// looks like AI Juggler's: none comes back.
    #[test]
    fn what_the_user_or_claude_stopped_never_comes_back() {
        let user_stop = serde_json::json!({"state": "stopped", "writtenAtMs": 3, "title": "Page"});
        let lab = written(&[
            (
                "a",
                vec![
                    (
                        line(&serde_json::json!({"p1": armed(1), "p2": armed(2), "p3": armed(3)})),
                        false,
                    ),
                    (
                        line(&serde_json::json!({"p1": armed(1), "p2": armed(2), "p3": user_stop})),
                        false,
                    ),
                ],
            ),
            (
                "b",
                vec![
                    (line(&serde_json::json!({"p3": user_stop})), true),
                    (
                        line(&serde_json::json!({"p2": user_stop, "p3": user_stop})),
                        false,
                    ),
                ],
            ),
        ]);
        let back = change(&lab, "a").unwrap();
        assert_eq!(
            back.back,
            ["p1"],
            "p2 named again since, p3 the user's own stop"
        );
        // The same bytes somewhere else than where AI Juggler added them:
        // not ours.
        let mut moved = lab.story.clone();
        moved.ours[0].0 += 1;
        assert!(owned(&lab.path, "s", &moved).ours_stopped.is_empty());
    }

    /// A line of a format the move doesn't know: no change at all.
    #[test]
    fn an_unknown_format_changes_nothing() {
        let lab = written(&[(
            "a",
            vec![
                (line(&serde_json::json!({"p1": armed(1)})), false),
                (
                    "{\"type\":\"artifact-comment-monitor\",\"v\":2,\"sessionId\":\"s\",\"pages\":[]}\n".to_owned(),
                    false,
                ),
            ],
        )]);
        assert_eq!(change(&lab, "b"), None);
        assert!(owned(&lab.path, "s", &lab.story).unknown);
    }
}

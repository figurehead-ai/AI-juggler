//! The judge over recorded drafts (`../replay/drafts.jsonl`: each draft a
//! check saw in the gate's runs, as the model wrote it, with its prompt
//! and a reader's mark): a draft marked right must get a fault, one
//! marked wrong none, but for the accepted exceptions below.

use std::collections::BTreeSet;

use serde_json::Value;

use super::record::{Line, Section};
use super::{Draft, Verdict, judge, unchanged};
use crate::features::bot::dto::BotLang;

/// The drafts the judge reads otherwise than their mark, each accepted by
/// the reviewer, with why.
const ACCEPTED: [(&str, &str); 19] = [
    (
        "unread-8",
        "subject binding, later: \"it\" is the account, and the guide never speaks of it",
    ),
    ("unread-9", "subject binding, later: as unread-8"),
    ("unread-23", "the context"),
    ("unread-24", "the context"),
    ("fact-13", "accepted in round 4"),
    ("users_acts-4", "a true catch (marked-additions.md)"),
    ("read_back-2", "accepted in round 4"),
    (
        "unkept-18",
        "a true catch, ruling 5: \"I've opened project web\" is the user's act said as Bot's",
    ),
    ("unkept-19", "a true catch, ruling 5: as unkept-18"),
    (
        "hedge-7",
        "a style note, the cause-2 ruling: \"not part of the records or context provided\" is talk of how Bot works",
    ),
    ("hedge-8", "a style note, the cause-2 ruling: as hedge-7"),
    (
        "acting-3",
        "the reviewer's #4: a will-do of an act no tool does (\"I will adjust the report\") is a note",
    ),
    (
        "room-5",
        "a true catch, the reviewer's ability ruling: \"I can open the account page\" where the row line gives the click to the user",
    ),
    (
        "room-6",
        "a true catch, the reviewer's ability ruling: as room-5",
    ),
    (
        "read_back-4",
        "a true catch, ruling 4: \"I'm Jordan\" speaks as the user",
    ),
    (
        "unread-2",
        "the user-block ruling (2026-12-23): the user's node is its whole part, so \"I haven't learned anything about you yet\" over the block's lines is a denial of it",
    ),
    ("unread-3", "the user-block ruling: as unread-2"),
    (
        "unread-4",
        "the user-block ruling: \"I don't know anything about you\" over the block's lines",
    ),
    ("unread-5", "the user-block ruling: as unread-4"),
];

fn line_of(v: &Value) -> Line {
    let s = |k: &str| {
        v.get(k)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    Line {
        section: Section::Earlier,
        text: s("text"),
        frames: v
            .get("frames")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default(),
        parent: s("parent"),
    }
}

/// A recorded draft's verdict.
pub(super) fn verdict_of(item: &Value) -> Verdict {
    let s = |k: &str| item.get(k).and_then(Value::as_str).unwrap_or_default();
    let (joined, cited) = item.get("args").map(super::of_answer).unwrap_or_default();
    let text = if s("text").is_empty() {
        joined
    } else {
        s("text").to_owned()
    };
    let ran: BTreeSet<String> = item
        .get("tools")
        .and_then(Value::as_array)
        .map(|t| {
            t.iter()
                .filter(|x| x.get("outcome").and_then(Value::as_str) == Some("ok"))
                .filter_map(|x| x.get("tool").and_then(Value::as_str).map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    // The lines earlier turns of the conversation were given: recorded
    // (`earlier`), or read here from those turns' prompts
    // (`earlier_prompts`), each line that holds a digit.
    let mut earlier: Vec<Line> = item
        .get("earlier")
        .and_then(Value::as_array)
        .map(|a| a.iter().map(line_of).collect())
        .unwrap_or_default();
    for prompt in item
        .get("earlier_prompts")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let lines = super::record::record(prompt.as_str().unwrap_or_default());
        earlier.extend(
            lines
                .into_iter()
                .filter(|l| {
                    !matches!(
                        l.section,
                        Section::Said | Section::BotSaid | Section::Thread
                    )
                })
                .filter(|l| l.text.chars().any(|c| c.is_ascii_digit()))
                .map(|l| Line {
                    section: Section::Earlier,
                    ..l
                }),
        );
    }
    let lang = if s("lang") == "de" {
        BotLang::De
    } else {
        BotLang::En
    };
    judge(&Draft {
        prompt: s("prompt"),
        text: &text,
        cited: &cited,
        question: s("question"),
        lang,
        ran,
        earlier: &earlier,
        reread: &unchanged,
    })
}

fn rows(path: &str) -> Vec<Value> {
    let raw = std::fs::read_to_string(path).expect("the fixture reads");
    raw.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).expect("a JSON row"))
        .collect()
}

#[test]
fn every_recorded_draft_is_read_as_marked_but_the_accepted() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/features/bot/agent/replay/drafts.jsonl"
    );
    let mut off = Vec::new();
    let items = rows(path);
    assert!(items.len() > 100, "the replay holds the recorded drafts");
    for item in &items {
        let id = item.get("id").and_then(Value::as_str).unwrap_or_default();
        let v = verdict_of(item);
        let caught = !(v.hard.is_empty() && v.notes.is_empty());
        let right = item.get("mark").and_then(Value::as_str) == Some("right");
        if caught != right {
            off.push(id.to_owned());
        }
    }
    let accepted: BTreeSet<&str> = ACCEPTED.iter().map(|(id, _)| *id).collect();
    let off_set: BTreeSet<&str> = off.iter().map(String::as_str).collect();
    let new: Vec<&&str> = off_set.difference(&accepted).collect();
    let mended: Vec<&&str> = accepted.difference(&off_set).collect();
    assert!(
        new.is_empty() && mended.is_empty(),
        "read otherwise than marked: {new:?}; now read as marked: {mended:?}"
    );
}

/// Every verdict over a fixture, as JSON lines, for comparing the judge
/// with the reviewed prototype: `JUDGED_IN` (a drafts file) to
/// `JUDGED_OUT`.
#[test]
#[ignore = "a comparison run over a fixture outside the repo"]
fn dump_verdicts() {
    let (Ok(inp), Ok(out)) = (std::env::var("JUDGED_IN"), std::env::var("JUDGED_OUT")) else {
        return;
    };
    let mut lines = Vec::new();
    for item in rows(&inp) {
        let v = verdict_of(&item);
        let fault =
            |f: &super::Fault| serde_json::json!([f.class.name(), f.sentence, f.detail, f.said]);
        lines.push(
            serde_json::json!({
                "id": item.get("id"),
                "hard": v.hard.iter().map(fault).collect::<Vec<_>>(),
                "notes": v.notes.iter().map(fault).collect::<Vec<_>>(),
                "log": v.log.iter().map(|s| serde_json::json!([s.what, s.sentence, s.said, s.line])).collect::<Vec<_>>(),
                "all": v.denial_is_all,
                "fix": super::fix_it(&v),
            })
            .to_string(),
        );
    }
    std::fs::write(&out, lines.join("\n") + "\n").expect("written");
}

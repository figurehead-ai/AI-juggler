//! AJ-E3819 R8: what the user told Bot is never said about another record.

#![allow(
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use super::about_named;
use crate::features::bot::dto::BotRowKind;
use crate::features::bot::world::empty_row;

fn memory(id: &str, text: &str, about: Option<&str>) -> crate::features::bot::dto::BotRowInfo {
    crate::features::bot::dto::BotRowInfo {
        about: about.map(str::to_owned),
        ..empty_row(BotRowKind::Memory, id.into(), text.into())
    }
}

/// The 0.5.5 round's invented recall: "what do I call web?" with only a
/// name for api held gets no memory (so "the payments agent" can't be
/// said as web's); "what do I call api?" gets api's; a question naming no
/// record keeps every memory; one naming a record keeps that record's.
#[test]
fn a_name_for_one_record_is_never_offered_as_anothers() {
    let rows = vec![
        memory("m1", "the payments agent", Some("api")),
        memory("m2", "I review pull requests on Fridays", None),
        memory("m3", "matters most", Some("web app")),
    ];
    assert!(about_named(rows.clone(), "what do I call web?").is_empty());
    let api = about_named(rows.clone(), "What do I call api?");
    assert_eq!(api.len(), 1);
    assert_eq!(api[0].id, "m1");
    assert_eq!(
        about_named(rows.clone(), "what did I ask you to remember?").len(),
        3
    );
    let named = about_named(rows, "what did I tell you about the web app?");
    assert_eq!(
        named.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
        ["m3"]
    );
}

/// 0.5.5's round: "when do I review pull requests?" finds the user's note
/// "I review pull requests on Fridays" (two of its words or more); a
/// question sharing none, or one word only, finds nothing.
#[test]
fn a_note_is_found_by_the_words_it_shares_with_the_question() {
    #![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]
    let storage = juggler_core::storage::Storage::open_in_memory().unwrap();
    storage
        .raw_conn()
        .execute(
            "INSERT INTO memory_records (id, subject_key, subject_id, version, kind, scope_kind,
                 tier, priority, authority, untrusted, source_kind, confidence, as_of_ms, text,
                 created_ms)
             VALUES ('m1', 'note:pr', 'sub-pr', 1, 'note', 'global', 'long', 1, 'user', 0,
                     'settings', 1, 0, 'I review pull requests on Fridays', 0)",
            [],
        )
        .unwrap();
    let found = super::notes_matching(&storage, "when do I review pull requests?");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].title, "I review pull requests on Fridays");
    assert!(super::notes_matching(&storage, "what is 3+5").is_empty());
    assert!(super::notes_matching(&storage, "what happens on Fridays?").is_empty());
}

/// 0.5.5's round: "which session matters most to me?" gets what the user
/// said matters most, not their names or notes.
#[test]
fn what_matters_most_is_the_focus() {
    let mut focus = memory("m4", "web", Some("web"));
    focus.memory_key = Some("focus:global".into());
    let rows = vec![memory("m1", "the payments agent", Some("api")), focus];
    let kept = about_named(rows.clone(), "which session matters most to me?");
    assert_eq!(
        kept.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
        ["m4"]
    );
    // A name question about web, with only web's focus held: no name.
    assert!(about_named(rows, "what do I call web?").is_empty());
}

/// 0.5.5's round: code's sentences for what the user said matters most,
/// and for a memory question nothing told answers.
#[test]
fn what_was_told_or_not_is_codes_sentence() {
    let mut focus = memory("m4", "web", Some("web"));
    focus.memory_key = Some("focus:global".into());
    let said = super::focus_told("which session matters most to me?", &[focus]).map(|d| d.sentence);
    assert_eq!(
        said.as_deref(),
        Some("You told me \u{201c}web\u{201d} matters most.")
    );
    let none = super::nothing_told("what did I ask you to remember?", &[]).map(|d| d.sentence);
    assert_eq!(
        none.as_deref(),
        Some("You haven't asked me to remember anything about that.")
    );
    let name = super::nothing_told("what do I call web?", &[]).map(|d| d.sentence);
    assert_eq!(
        name.as_deref(),
        Some("You haven't told me a name for that.")
    );
    assert!(super::nothing_told("what are my sessions", &[]).is_none());
}

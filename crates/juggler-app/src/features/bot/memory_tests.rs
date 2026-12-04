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

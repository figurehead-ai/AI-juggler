//! Remember's refusals (split from the tools' tests, 0.5.11).
#![allow(clippy::unwrap_used, reason = "a test: a failed step fails the test")]

use super::*;

/// 0.5.11 (the gate, must 18 and 19 on Apple's model): "remember: call
/// blog-rss the feed thing" passed as kind name about the session is told
/// it is that record's alias; a long name with no record stays told it
/// takes only the name.
#[test]
fn a_name_about_a_record_is_told_it_is_an_alias() {
    let fixture = Fixture::new();
    let stop = stop();
    let mut refs = RefTable::default();
    refs.issue(&fixture.world.sessions[0]);
    let registry = registry();
    let said = vec!["remember: call r1 the feed thing please now".to_owned()];
    let said_cx = ToolCx {
        user_words: &said,
        ..cx(&fixture, &refs, &stop, true)
    };
    let call = |about: &str| {
        registry.get("remember").unwrap().call(
            &serde_json::json!({
                "text": "remember: call r1 the feed thing please now",
                "about": about,
                "kind": "name",
            }),
            &said_cx,
        )
    };
    assert_eq!(
        call("r1"),
        Err(ToolError::Refused(super::super::more::NAME_OF_A_RECORD))
    );
    assert!(
        matches!(call(""), Err(ToolError::Refused(why)) if why != super::super::more::NAME_OF_A_RECORD)
    );
}

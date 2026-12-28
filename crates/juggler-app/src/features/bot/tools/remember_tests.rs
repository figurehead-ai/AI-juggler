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

/// 0.5.7 (P3 run, must 19): "forget that" right after the note finds the
/// note, though the model passed the session's name as the handle; words
/// that name something else of their own still find nothing.
#[test]
fn forget_that_takes_the_note_just_given() {
    let mut note = row(BotRowKind::Memory, "call blog-rss the feed thing", None);
    note.memory_key = Some("alias:blog-rss".to_owned());
    let (fixture, refs, stop, registry) = (
        Fixture {
            memories: vec![note],
            ..Fixture::new()
        },
        RefTable::default(),
        stop(),
        registry(),
    );
    let said = vec![
        "remember: call blog-rss the feed thing".to_owned(),
        "is the feed thing done?".to_owned(),
        "forget that".to_owned(),
    ];
    let forget = |args: serde_json::Value| {
        let cx = ToolCx {
            user_words: &said,
            ..cx(&fixture, &refs, &stop, true)
        };
        registry.get("forget").unwrap().call(&args, &cx)
    };
    for args in [
        serde_json::json!({"ref": "blog-rss", "words": "forget that"}),
        serde_json::json!({"ref": "", "words": "forget that"}),
        serde_json::json!({"ref": "", "words": "the feed thing"}),
    ] {
        let out = forget(args.clone()).unwrap();
        assert!(out.draft.is_some(), "{args}");
        assert!(
            out.facts[0].contains("call blog-rss the feed thing"),
            "{args}: {:?}",
            out.facts
        );
    }
    // 0.5.11 (the coordinator's ruling on p9): words the user didn't say
    // pick nothing, so after their own "forget that" the made-up words
    // still find the note they point at.
    let out = forget(serde_json::json!({"ref": "", "words": "forget my pizza order"})).unwrap();
    assert!(
        out.facts[0].contains("call blog-rss the feed thing"),
        "{:?}",
        out.facts
    );
    // Words that name something else of their own, in their own message,
    // still find nothing.
    let mut theirs = said.clone();
    theirs.push("forget my pizza order".to_owned());
    let cx = ToolCx {
        user_words: &theirs,
        ..cx(&fixture, &refs, &stop, true)
    };
    assert_eq!(
        registry.get("forget").unwrap().call(
            &serde_json::json!({"ref": "", "words": "forget my pizza order"}),
            &cx
        ),
        Err(ToolError::Refused(super::super::forget::FORGET_NONE))
    );
}

/// AJ-E3819 R4: `memory_recall`'s rows fit its result size (ADR-0040
/// §3.4, 250 tokens) as the step shows them: a page of the longest
/// memories (280 characters each) is cut to what fits, the first always
/// kept, `more` set; a page of short ones is kept whole.
#[test]
fn memory_recall_fits_its_result_size() {
    let memory = |n: usize, words: &str| {
        let mut row = row(BotRowKind::Memory, words, None);
        row.id = format!("m{n}");
        row.at_ms = Some(NOW - 3 * 86_400_000);
        row
    };
    let long = "a".repeat(40) + &" and the longer part of the note".repeat(8);
    let long = long.chars().take(280).collect::<String>();
    let longs: Vec<BotRowInfo> = (0..8).map(|n| memory(n, &long)).collect();
    let kept = super::super::more::within_result(longs, 250);
    assert!(!kept.is_empty() && kept.len() < 8, "{}", kept.len());
    let shown: Vec<String> = kept
        .iter()
        .enumerate()
        .map(|(n, row)| {
            crate::features::bot::agent::prompt::row_line(&format!("r{n}"), row, NOW, 0)
        })
        .collect();
    let tokens = crate::features::ai::run::estimate(&shown.join("\n"));
    assert!(tokens <= 250, "{tokens} tokens for {} rows", kept.len());
    let shorts: Vec<BotRowInfo> = (0..8)
        .map(|n| memory(n, "call api the payments agent"))
        .collect();
    assert_eq!(super::super::more::within_result(shorts, 250).len(), 8);
}

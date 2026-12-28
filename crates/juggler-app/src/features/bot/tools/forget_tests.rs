//! `forget` asks before anything goes (0.5.11, the coordinator's ruling
//! after the released code deleted the best one-word match unasked): a
//! card with the memory in its own words, up to three when unsure; only
//! the user's yes, on the card or in the next message, forgets.

use super::*;
use crate::features::ai::tools::ConfirmDraft;

fn memory(text: &str, key: &str) -> BotRowInfo {
    let mut note = row(BotRowKind::Memory, text, None);
    note.memory_key = Some(key.to_owned());
    note
}

fn kept() -> Vec<BotRowInfo> {
    vec![
        memory("shop matters most", "focus:shop"),
        memory("I review PRs in the morning", "note:prs"),
        memory("the release goes out on fridays", "note:release"),
        memory("work max is for client work only", "note:work"),
    ]
}

fn forget_with(
    memories: Vec<BotRowInfo>,
    asked: &[&str],
    said: &[&str],
    args: serde_json::Value,
) -> Result<ToolOutput, String> {
    forget_raw(memories, asked, said, args).map_err(|e| format!("{e:?}"))
}

fn forget_raw(
    memories: Vec<BotRowInfo>,
    asked: &[&str],
    said: &[&str],
    args: serde_json::Value,
) -> Result<ToolOutput, ToolError> {
    let fixture = Fixture {
        memories,
        asked_forget: asked.iter().map(|k| (*k).to_owned()).collect(),
        ..Fixture::new()
    };
    let (refs, stop, registry) = (RefTable::default(), stop(), registry());
    let said: Vec<String> = said.iter().map(|s| (*s).to_owned()).collect();
    let cx = ToolCx {
        user_words: &said,
        ..cx(&fixture, &refs, &stop, true)
    };
    registry
        .get("forget")
        .ok_or(ToolError::NotOffered)?
        .call(&args, &cx)
}

fn asked_keys(out: &ToolOutput) -> Vec<String> {
    match &out.draft {
        Some(ConfirmDraft::ForgetAsk { keys, .. }) => keys.clone(),
        _ => Vec::new(),
    }
}

/// Must-pass: Bot's forget never deletes without a yes. A plain ask, a
/// one-word overlap and a handle all give the card that asks; none gives
/// the draft that forgets when the turn is kept.
#[test]
fn forget_never_deletes_without_a_yes() -> Result<(), Box<dyn std::error::Error>> {
    for (said, args) in [
        (
            "forget that shop matters most",
            serde_json::json!({"words": "shop matters most"}),
        ),
        (
            "forget the morning thing",
            serde_json::json!({"words": "morning"}),
        ),
        (
            "forget everything about work",
            serde_json::json!({"words": "everything about work"}),
        ),
    ] {
        let out = forget_with(kept(), &[], &[said], args.clone())?;
        assert!(
            !matches!(out.draft, Some(ConfirmDraft::Forget { .. })),
            "{said}: forgot unasked: {:?}",
            out.draft
        );
        assert!(
            !asked_keys(&out).is_empty(),
            "{said}: no card: {:?}",
            out.draft
        );
        // 0.5.11 (the coordinator's ruling after the three real runs): the
        // fact says it was asked on the card, and never "nothing is
        // forgotten until…" (said back as "I cannot forget"), "say yes" or
        // "next message" (a typed yes gets no call on the real model yet).
        assert!(
            out.facts
                .iter()
                .any(|f| f.contains("on the card") || f.contains("on a card")),
            "{said}: {:?}",
            out.facts
        );
        for gone in ["nothing is forgotten", "Say yes", "next message"] {
            assert!(
                !out.facts.iter().any(|f| f.contains(gone)),
                "{said}: says {gone:?}: {:?}",
                out.facts
            );
        }
    }
    Ok(())
}

/// The best match first, at most three; a single shared word still only
/// offers (the user picks), never forgets.
#[test]
fn an_unsure_match_lists_up_to_three_best_first() -> Result<(), Box<dyn std::error::Error>> {
    let mut many = kept();
    many.push(memory("work starts at nine", "note:nine"));
    many.push(memory("work on the blog on sundays", "note:blog"));
    let out = forget_with(
        many,
        &[],
        &["forget what I said about work"],
        serde_json::json!({"words": "work"}),
    )?;
    let keys = asked_keys(&out);
    assert_eq!(keys.len(), 3, "{keys:?}");
    assert!(keys.iter().all(|k| k.starts_with("note:")), "{keys:?}");
    let one = forget_with(
        kept(),
        &[],
        &["forget the morning thing"],
        serde_json::json!({"words": "morning thing"}),
    )?;
    assert_eq!(asked_keys(&one), vec!["note:prs".to_owned()]);
    Ok(())
}

/// The user's yes to the open card, in the next message, forgets the one
/// it showed; with several shown, the one their words or handle pick; a
/// no forgets nothing.
#[test]
fn a_yes_to_the_open_card_forgets_and_a_no_keeps() -> Result<(), Box<dyn std::error::Error>> {
    let yes = forget_with(
        kept(),
        &["focus:shop"],
        &["forget that shop matters most", "yes"],
        serde_json::json!({"words": "yes"}),
    )?;
    assert!(
        matches!(&yes.draft, Some(ConfirmDraft::Forget { key, .. }) if key == "focus:shop"),
        "{:?}",
        yes.draft
    );
    let picked = forget_with(
        kept(),
        &["note:prs", "note:release"],
        &["forget the morning and friday ones", "yes, the release one"],
        serde_json::json!({"words": "the release one"}),
    )?;
    assert!(
        matches!(&picked.draft, Some(ConfirmDraft::Forget { key, .. }) if key == "note:release"),
        "{:?}",
        picked.draft
    );
    let unclear = forget_with(
        kept(),
        &["note:prs", "note:release"],
        &["forget the morning and friday ones", "yes"],
        serde_json::json!({"words": "yes"}),
    )?;
    assert_eq!(asked_keys(&unclear).len(), 2, "{:?}", unclear.draft);
    let no = forget_with(
        kept(),
        &["focus:shop"],
        &["forget that shop matters most", "no keep it"],
        serde_json::json!({"words": "no keep it"}),
    )?;
    assert!(no.draft.is_none(), "{:?}", no.draft);
    Ok(())
}

/// No match: no card, and the answer is told to say Bot didn't find one
/// (never that nothing like it is kept: "what I like to be called" shares
/// no word with "Your name is …") and where everything Bot keeps is, by
/// the screen's own name (the refusal's words).
#[test]
fn no_match_says_where_everything_kept_is() -> Result<(), Box<dyn std::error::Error>> {
    let out = forget_raw(
        kept(),
        &[],
        &["forget my pizza order"],
        serde_json::json!({"words": "my pizza order"}),
    );
    assert_eq!(
        out.err(),
        Some(ToolError::Refused(super::super::forget::FORGET_NONE))
    );
    let none = super::super::forget::FORGET_NONE;
    assert!(none.contains("What Bot remembers"), "{none}");
    assert!(none.contains("didn't find"), "{none}");
    assert!(!none.contains("nothing like that is kept"), "{none}");
    Ok(())
}

/// The coordinator's five asks, each printed with what it gets: a name
/// found by its kind's word; "forget that" right after a note; "what I
/// said about X"; "everything about work" (a list, the user picks); one
/// sharing a single word with an unrelated memory (offered, never gone).
#[test]
fn the_five_asks_each_get_a_card_or_a_plain_no() -> Result<(), Box<dyn std::error::Error>> {
    let mut mine = kept();
    mine.push(memory(
        &crate::features::bot::memory::name_fact("Rosa"),
        "name:user",
    ));
    mine.push(memory("call blog-rss the feed thing", "alias:blog-rss"));
    mine.push(memory("work starts at nine", "note:nine"));
    let cases: [(&[&str], serde_json::Value, &[&str]); 5] = [
        (
            &["forget my name"],
            serde_json::json!({"words": "my name"}),
            &["name:user"],
        ),
        (
            &["remember: call blog-rss the feed thing", "forget that"],
            serde_json::json!({"words": "forget that"}),
            &["alias:blog-rss"],
        ),
        (
            &["forget what I said about the release"],
            serde_json::json!({"words": "what I said about the release"}),
            &["note:release"],
        ),
        (
            &["forget everything about work"],
            serde_json::json!({"words": "everything about work"}),
            &["note:work", "note:nine"],
        ),
        (
            &["forget the morning standup"],
            serde_json::json!({"words": "the morning standup"}),
            &["note:prs"],
        ),
    ];
    for (said, args, want) in cases {
        let out = forget_with(mine.clone(), &[], said, args)?;
        let keys = asked_keys(&out);
        println!("{:?} -> card {keys:?}; told: {:?}", said.last(), out.facts);
        assert!(
            !matches!(out.draft, Some(ConfirmDraft::Forget { .. })),
            "{said:?}"
        );
        assert_eq!(
            keys,
            want.iter().map(|k| (*k).to_owned()).collect::<Vec<_>>(),
            "{said:?}"
        );
    }
    Ok(())
}

/// What a forget call gave, in a few words, for the printed tables.
fn what(out: &ToolOutput) -> String {
    match &out.draft {
        Some(ConfirmDraft::Forget { key, .. }) => format!("forgets {key}"),
        Some(ConfirmDraft::ForgetAsk { keys, .. }) => format!("card again {keys:?}"),
        _ if out.line.key == "kept_memory" => "kept".to_owned(),
        _ if out.line.key == "forget_other_ask" => "answered: nothing forgotten".to_owned(),
        other => format!("{other:?}"),
    }
}

/// Point 1 (the coordinator's ruling): the model calling `forget` alone
/// never deletes. The user's own last message must agree too: a real yes
/// (or forget's own verb) and nothing else left once the polite, pointing
/// and forget words and the memory's own are set aside; no question, no
/// "no". Beside "forget it" only a clear yes counts ("ok, forget it"
/// commonly means "never mind"). A question or words of their own get
/// their answer (nothing forgotten); anything else shows the card again.
/// Printed, EN and DE.
#[test]
fn a_yes_forgets_only_when_the_users_own_words_agree() -> Result<(), Box<dyn std::error::Error>> {
    let rows: [(&str, &str); 38] = [
        ("yes", "forgets"),
        ("Yes.", "forgets"),
        ("YES!", "forgets"),
        ("ja!", "forgets"),
        ("okay", "forgets"),
        ("mach\u{2019}s", "forgets"),
        ("don\u{2019}t, keep it", "kept"),
        ("Yes please, forget that one", "forgets"),
        ("go ahead", "forgets"),
        ("sure", "forgets"),
        ("yes, forget it", "forgets"),
        ("ja bitte", "forgets"),
        ("ja, mach das", "forgets"),
        ("ja, vergiss es", "forgets"),
        ("ok, what's running now?", "answered"),
        ("yes but what else do you know?", "answered"),
        ("what's running?", "answered"),
        ("stop api", "answered"),
        ("do you?", "card"),
        ("thanks", "card"),
        ("danke", "card"),
        ("that one?", "card"),
        ("please", "card"),
        ("ok?", "card"),
        ("forget it", "card"),
        ("delete it", "forgets"),
        ("remove it", "forgets"),
        ("l\u{f6}sch es", "forgets"),
        ("forget that one", "forgets"),
        ("Ok, forget it", "card"),
        ("fine, forget it", "card"),
        ("just forget it", "card"),
        ("vergiss es", "card"),
        ("the release goes out on fridays", "card"),
        ("never mind, forget it", "kept"),
        ("no, keep it", "kept"),
        ("nein, behalten", "kept"),
        ("no", "kept"),
    ];
    let mut wrong = Vec::new();
    for (reply, want) in rows {
        let out = forget_with(
            kept(),
            &["note:release"],
            &["forget the release thing", reply],
            serde_json::json!({"words": reply}),
        )?;
        let got = what(&out);
        println!("{reply:?} (one shown) -> {got}");
        if !got.starts_with(want) {
            wrong.push(format!("{reply}: {got}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    // Printed only (the coordinator reads it): "let's forget it", German.
    let lass = forget_with(
        kept(),
        &["note:release"],
        &["forget the release thing", "lass uns das vergessen"],
        serde_json::json!({"words": "lass uns das vergessen"}),
    );
    println!(
        "\"lass uns das vergessen\" (one shown) -> {:?}",
        lass.map(|out| what(&out))
    );
    Ok(())
}

/// The coordinator's point 2 (round 2): the `answer` field is gone; the
/// model calling `forget` on the user's plain "yes" (its words "yes")
/// forgets the one shown, never a new search for "yes".
#[test]
fn a_plain_yes_forgets_without_an_answer_field() -> Result<(), Box<dyn std::error::Error>> {
    let out = forget_with(
        kept(),
        &["note:release"],
        &["forget the release thing", "yes"],
        serde_json::json!({"words": "yes"}),
    )?;
    assert_eq!(what(&out), "forgets note:release", "{:?}", out.facts);
    // A new ask while a card is open: forget's verb with words of their own.
    let mut mine = kept();
    mine.push(memory("Your name is Rosa.", "name:user"));
    let name = forget_with(
        mine,
        &["note:release"],
        &["forget the release thing", "forget my name"],
        serde_json::json!({"words": "my name"}),
    )?;
    assert_eq!(
        what(&name),
        "card again [\"name:user\"]",
        "{:?}",
        name.facts
    );
    Ok(())
}

/// Point 2: with several shown, only the user's own message picks, and
/// only when one memory clearly leads; the model's words never do. A
/// bare yes, a tie or a question asks again; "both" or "all of them" is
/// told to pick each one on the card (one turn forgets one memory).
#[test]
fn with_several_shown_only_the_users_own_pick_forgets() -> Result<(), Box<dyn std::error::Error>> {
    let mut mine = kept();
    mine.push(memory("work starts at nine", "note:nine"));
    let open = ["note:work", "note:nine"];
    let rows: [(&str, &str); 8] = [
        ("yes", "card"),
        ("yes, the nine one", "forgets note:nine"),
        ("the nine one", "forgets note:nine"),
        ("yes, the client one", "forgets note:work"),
        ("yes, work", "card"),
        ("both", "card"),
        ("all of them", "card"),
        ("what about the nine one", "answered"),
    ];
    let mut wrong = Vec::new();
    for (reply, want) in rows {
        let out = forget_with(
            mine.clone(),
            &open,
            &["forget everything about work", reply],
            serde_json::json!({"words": "everything about work"}),
        )?;
        let got = what(&out);
        println!("{reply:?} (two shown) -> {got}; told: {:?}", out.facts);
        if !got.starts_with(want) {
            wrong.push(format!("{reply}: {got}"));
        }
        if matches!(reply, "both" | "all of them")
            && !out
                .facts
                .iter()
                .any(|f| f.contains("Pick each one on the card"))
        {
            wrong.push(format!(
                "{reply}: not told to pick each one: {:?}",
                out.facts
            ));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    Ok(())
}

/// Point 5: more than three matches: the fact and the card say how many
/// more there are, and that they are in What Bot remembers.
#[test]
fn more_than_three_matches_say_how_many_more_and_where() -> Result<(), Box<dyn std::error::Error>> {
    let mut many = kept();
    for (i, day) in ["mondays", "tuesdays", "sundays"].iter().enumerate() {
        many.push(memory(
            &format!("work on the blog on {day}"),
            &format!("note:blog{i}"),
        ));
    }
    let out = forget_with(
        many,
        &[],
        &["forget what I said about work"],
        serde_json::json!({"words": "work"}),
    )?;
    assert_eq!(asked_keys(&out).len(), 3, "{:?}", out.draft);
    assert!(
        out.facts
            .iter()
            .any(|f| f.contains("1 more") && f.contains("What Bot remembers")),
        "{:?}",
        out.facts
    );
    assert!(matches!(out.draft, Some(ConfirmDraft::ForgetAsk { .. })));
    assert_eq!(super::super::forget::forget_more(&out), 1);
    Ok(())
}

/// Point 7: a kind of memory is found by its own label, in each language
/// the app has, from the kind table (no word list in the tool): "vergiss
/// meinen Namen" finds the name; "what I like to be called" shares no
/// word with it and gets the plain "didn't find".
#[test]
fn a_name_is_found_by_its_kinds_own_label_in_each_language()
-> Result<(), Box<dyn std::error::Error>> {
    let mut mine = kept();
    mine.push(memory(
        &crate::features::bot::memory::name_fact("Rosa"),
        "name:user",
    ));
    for (said, words) in [
        ("forget my name", "my name"),
        ("vergiss meinen Namen", "meinen Namen"),
    ] {
        let out = forget_with(
            mine.clone(),
            &[],
            &[said],
            serde_json::json!({"words": words}),
        )?;
        println!("{said:?} -> {}", what(&out));
        assert_eq!(asked_keys(&out), vec!["name:user".to_owned()], "{said}");
    }
    let called = forget_raw(
        mine,
        &[],
        &["forget what I like to be called"],
        serde_json::json!({"words": "what I like to be called"}),
    );
    println!("\"forget what I like to be called\" -> {called:?}");
    assert_eq!(
        called.err(),
        Some(ToolError::Refused(super::super::forget::FORGET_NONE))
    );
    Ok(())
}

/// The real runs' p7, its exact call: words that match nothing and a
/// handle the model made up ("Work", never said by the user). No card of
/// the two work notes: Bot didn't find one, with What Bot remembers.
#[test]
fn a_made_up_handle_finds_nothing() -> Result<(), Box<dyn std::error::Error>> {
    let mut mine = kept();
    mine.push(memory(
        &crate::features::bot::memory::name_fact("Rosa"),
        "name:user",
    ));
    mine.push(memory("work starts at nine", "note:nine"));
    let out = forget_raw(
        mine,
        &[],
        &["forget what I like to be called"],
        serde_json::json!({"words": "what I like to be called", "ref": "Work"}),
    );
    match out {
        Err(ToolError::Refused(why)) => {
            assert!(why.contains("didn't find one"), "{why}");
            assert!(why.contains("What Bot remembers"), "{why}");
        }
        other => return Err(format!("a card from a made-up handle: {other:?}").into()),
    }
    Ok(())
}

/// A handle's name the user did say finds its memory ("forget that"
/// right after "remember: call blog-rss the feed thing", the model passing
/// "blog-rss").
#[test]
fn a_handle_the_user_said_still_finds_its_memory() -> Result<(), Box<dyn std::error::Error>> {
    let mut mine = kept();
    mine.push(memory("call blog-rss the feed thing", "alias:blog-rss"));
    let out = forget_with(
        mine,
        &[],
        &["remember: call blog-rss the feed thing", "forget it please"],
        serde_json::json!({"words": "forget it please", "ref": "blog-rss"}),
    )?;
    assert_eq!(asked_keys(&out), ["alias:blog-rss"]);
    Ok(())
}

/// "vergiss meinen Namen" with the handle "name" (never said: the user
/// said "Namen"): the name's card, from the words or the user's message.
#[test]
fn vergiss_meinen_namen_with_the_handle_name_shows_the_name()
-> Result<(), Box<dyn std::error::Error>> {
    let mut mine = kept();
    mine.push(memory(
        &crate::features::bot::memory::name_fact("Rosa"),
        "name:user",
    ));
    mine.push(memory("work starts at nine", "note:nine"));
    for words in ["vergiss meinen Namen", "Namen", "my name", ""] {
        let out = forget_with(
            mine.clone(),
            &[],
            &["vergiss meinen Namen"],
            serde_json::json!({"words": words, "ref": "name"}),
        )?;
        assert_eq!(asked_keys(&out), ["name:user"], "words {words:?}");
    }
    Ok(())
}

/// The coordinator's point 2 (p9k: every memory reads "just now"):
/// between memories sharing as many words, the card puts the newest first
/// by its exact time. The older one is a focus, a kind read before notes,
/// so the kinds' order would put it first.
#[test]
fn between_equal_matches_the_newest_comes_first() -> Result<(), Box<dyn std::error::Error>> {
    let mut older = memory("the api project deploys first", "focus:api");
    older.at_ms = Some(1_000);
    let mut newer = memory("the api deploys on thursdays", "note:api");
    newer.at_ms = Some(2_000);
    let out = forget_with(
        vec![older, newer],
        &[],
        &["forget the api deploys one"],
        serde_json::json!({"words": "api deploys"}),
    )?;
    assert_eq!(asked_keys(&out), vec!["note:api", "focus:api"]);
    Ok(())
}

/// p9k (the coordinator's ruling): "forget what I just told you" came with
/// other memories' own words; words the user didn't say pick nothing, and
/// what they point at is what they said before.
#[test]
fn words_the_user_never_said_pick_nothing() -> Result<(), Box<dyn std::error::Error>> {
    let mut memories = kept();
    memories.push(memory("the api deploys on thursdays", "note:api"));
    let said = [
        "remember that the api deploys on thursdays",
        "forget what I just told you",
    ];
    for words in [
        "work max is for client work only",
        "shop matters most",
        "forget what I just told you",
    ] {
        let out = forget_with(
            memories.clone(),
            &[],
            &said,
            serde_json::json!({"words": words}),
        )?;
        assert_eq!(asked_keys(&out), vec!["note:api"], "{words}");
    }
    Ok(())
}

/// The coordinator's point 3: the pointing words are a class, so a
/// request that also names its subject finds that memory by it; "what I
/// just told you" takes what was said just before; p7's "what I like to
/// be called" names something no memory holds and stays not found, never
/// the newest.
#[test]
fn pointing_words_never_hide_the_subject() -> Result<(), Box<dyn std::error::Error>> {
    let mut memories = kept();
    let mut api = memory("the api deploys on thursdays", "note:api");
    api.at_ms = Some(9_000);
    memories.push(api);
    let before = "remember that the api deploys on thursdays";
    for (said, words, want) in [
        (
            "forget what you said about the api",
            "what you said about the api",
            vec!["note:api"],
        ),
        (
            "forget what I told you about work",
            "what I told you about work",
            vec!["note:work"],
        ),
        (
            "forget what I just told you",
            "forget what I just told you",
            vec!["note:api"],
        ),
    ] {
        let out = forget_with(
            memories.clone(),
            &[],
            &["note that shop matters most", before, said],
            serde_json::json!({"words": words}),
        )?;
        assert_eq!(asked_keys(&out), want, "{said}");
    }
    for words in [
        "what I like to be called",
        "forget what I like to be called",
    ] {
        assert_eq!(
            forget_raw(
                memories.clone(),
                &[],
                &[before, "forget what I like to be called"],
                serde_json::json!({"words": words}),
            )
            .err(),
            Some(ToolError::Refused(super::super::forget::FORGET_NONE)),
            "{words}"
        );
    }
    Ok(())
}

/// The coordinator's reading: "forget me" is all pointing words but
/// points at nothing, so it never takes what was said last.
#[test]
fn forget_me_points_at_nothing() -> Result<(), Box<dyn std::error::Error>> {
    let mut memories = kept();
    memories.push(memory("the api deploys on thursdays", "note:api"));
    for ask in ["forget me", "vergiss mich"] {
        assert_eq!(
            forget_raw(
                memories.clone(),
                &[],
                &["remember that the api deploys on thursdays", ask],
                serde_json::json!({"words": ask}),
            )
            .err(),
            Some(ToolError::Refused(super::super::forget::FORGET_NONE)),
            "{ask}"
        );
    }
    Ok(())
}

/// The coordinator's reading: "don't forget X" with nothing like X kept
/// gets the refusal that asks for `remember`, never the found-nothing one
/// that ends the turn.
#[test]
fn dont_forget_is_refused_as_something_to_keep() -> Result<(), Box<dyn std::error::Error>> {
    for ask in [
        "don't forget that the demo is on Monday",
        "Vergiss nicht, dass die Demo am Montag ist",
    ] {
        assert_eq!(
            forget_raw(kept(), &[], &[ask], serde_json::json!({"words": ask})).err(),
            Some(ToolError::Refused(super::super::forget::FORGET_KEEP)),
            "{ask}"
        );
    }
    Ok(())
}

/// The final p9k runs (the coordinator's ruling): with "call me Rosa" and
/// the work max note said earlier, the model's three call shapes for
/// "forget what I just told you" each give only the note told just
/// before; what was said before comes ahead of a handle's name.
#[test]
fn what_was_said_before_comes_ahead_of_an_earlier_name() -> Result<(), Box<dyn std::error::Error>> {
    let mut memories = kept();
    memories.push(memory(
        "Your name is Rosa.",
        crate::features::bot::memory::NAME_KEY,
    ));
    memories.push(memory("the api deploys on thursdays", "note:api"));
    let said = [
        "note that work starts at nine",
        "call me Rosa",
        "note that work max is for client work only",
        "remember that the api deploys on thursdays",
        "forget what I just told you",
    ];
    for args in [
        serde_json::json!({"words": "The api deploys on Thursdays", "ref": "Rosa"}),
        serde_json::json!({"words": "Work starts at nine", "ref": "work max is for client work only"}),
        serde_json::json!({"words": "- \u{201c}The api deploys on Thursdays\u{201d}\n- \u{201c}Work starts at nine\u{201d}", "ref": "memory"}),
    ] {
        let out = forget_with(memories.clone(), &[], &said, args.clone())?;
        assert_eq!(asked_keys(&out), vec!["note:api"], "{args}");
    }
    Ok(())
}

/// The walk back keeps what the handle's name got right: "call me Rosa",
/// then "forget that" finds the name; a note, then a message matching no
/// memory ("thanks"), then "forget that" goes on to the note.
#[test]
fn forget_that_walks_back_to_what_it_points_at() -> Result<(), Box<dyn std::error::Error>> {
    let mut memories = kept();
    memories.push(memory(
        "Your name is Rosa.",
        crate::features::bot::memory::NAME_KEY,
    ));
    memories.push(memory("the api deploys on thursdays", "note:api"));
    for (said, want) in [
        (
            vec![
                "remember that the api deploys on thursdays",
                "call me Rosa",
                "forget that",
            ],
            crate::features::bot::memory::NAME_KEY,
        ),
        (
            vec![
                "remember that the api deploys on thursdays",
                "thanks",
                "forget that",
            ],
            "note:api",
        ),
    ] {
        let out = forget_with(
            memories.clone(),
            &[],
            &said,
            serde_json::json!({"words": "forget that", "ref": "Rosa"}),
        )?;
        assert_eq!(asked_keys(&out), vec![want], "{said:?}");
    }
    Ok(())
}

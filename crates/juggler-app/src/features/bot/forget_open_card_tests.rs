//! 0.5.11 (the coordinator's ruling on the seeded-card run): a forget card
//! stays open until it is answered. The request names it, a turn that
//! doesn't answer it carries it on, and once the user asked something
//! else only a yes that says what it agrees to forgets; each holds after a
//! restart (the turns read back from the store).

use std::sync::Arc;

use super::told;
use crate::features::bot::dto::{BotAskInput, BotCard, BotTurnInfo};
use crate::features::bot::fake::{Fake, ScriptStep};
use crate::state::AppState;

const KEPT: &str = "the release goes out on fridays";
const SHALL: &str = "Shall I forget \u{201c}the release goes out on fridays\u{201d}?";

type Out<T> = Result<T, Box<dyn std::error::Error>>;

fn kept_count(state: &Arc<AppState>) -> Out<usize> {
    Ok(crate::features::bot::memory::list(state)?.items.len())
}

fn ask(state: &Arc<AppState>, question: &str, script: Vec<ScriptStep>) -> Out<BotTurnInfo> {
    Ok(crate::features::bot::commands::bot_ask_with(
        state,
        &BotAskInput::asking(question),
        &Fake::steps(script),
    )?)
}

/// The model answering in words only (no `forget` call).
fn words_only(question: &str, state: &Arc<AppState>) -> Out<BotTurnInfo> {
    ask(
        state,
        question,
        vec![ScriptStep::answer(&[("Here it is.", &[])], true)],
    )
}

/// The model calling `forget` with the user's words.
fn calls_forget(question: &str, state: &Arc<AppState>) -> Out<BotTurnInfo> {
    ask(
        state,
        question,
        vec![
            ScriptStep::call("forget", serde_json::json!({"words": question})),
            ScriptStep::answer(&[("Done.", &[])], true),
        ],
    )
}

fn is_forget_card(turn: &BotTurnInfo) -> bool {
    matches!(turn.card, Some(BotCard::Forget { .. }))
}

/// A store with the note kept and its forget card shown; the data
/// folder, so a restart reads the same store back.
fn card_shown() -> Out<(tempfile::TempDir, Arc<AppState>, usize)> {
    let dir = tempfile::tempdir()?;
    let state = crate::test_support::bare_state(dir.path().to_path_buf());
    let _ = told(&state, "Note that the release goes out on fridays", KEPT);
    let before = kept_count(&state)?;
    assert!(before > 0, "kept");
    let shown = ask(
        &state,
        "forget what I said about the release",
        vec![
            ScriptStep::call("forget", serde_json::json!({"words": "release"})),
            ScriptStep::answer(&[(SHALL, &[])], true),
        ],
    )?;
    assert!(is_forget_card(&shown), "card shown: {:?}", shown.card);
    Ok((dir, state, before))
}

fn restarted(dir: &tempfile::TempDir, state: Arc<AppState>, restart: bool) -> Arc<AppState> {
    if restart {
        drop(state);
        crate::test_support::bare_state(dir.path().to_path_buf())
    } else {
        state
    }
}

#[test]
fn a_yes_with_no_call_keeps_the_card_and_the_next_yes_forgets() -> Out<()> {
    for restart in [false, true] {
        let (dir, state, before) = card_shown()?;
        let first = words_only("yes", &state)?;
        assert!(
            is_forget_card(&first),
            "restart {restart}: card carried: {first:?}"
        );
        assert_eq!(
            kept_count(&state)?,
            before,
            "restart {restart}: nothing forgotten yet"
        );
        let state = restarted(&dir, state, restart);
        let second = calls_forget("yes", &state)?;
        assert_eq!(
            kept_count(&state)?,
            before - 1,
            "restart {restart}: the second yes forgets: {second:?}"
        );
    }
    Ok(())
}

#[test]
fn an_ok_after_something_else_forgets_nothing_and_shows_the_card() -> Out<()> {
    for restart in [false, true] {
        let (dir, state, before) = card_shown()?;
        let other = words_only("what's running?", &state)?;
        assert!(
            is_forget_card(&other),
            "restart {restart}: card carried: {other:?}"
        );
        let state = restarted(&dir, state, restart);
        for bare in ["ok", "yes", "sure"] {
            let reply = calls_forget(bare, &state)?;
            assert_eq!(
                kept_count(&state)?,
                before,
                "restart {restart}: {bare:?} forgot"
            );
            assert!(
                is_forget_card(&reply),
                "restart {restart}: {bare:?}: card shown: {reply:?}"
            );
            // The card shown again is fresh: start over for the next word.
            let _ = words_only("what's running?", &state)?;
        }
    }
    Ok(())
}

/// The coordinator's exact row: "what's running?", then "ok" shows the
/// card again (nothing forgotten), then "yes" to the card just shown
/// forgets.
#[test]
fn an_ok_shows_the_card_again_and_the_yes_after_it_forgets() -> Out<()> {
    for restart in [false, true] {
        let (dir, state, before) = card_shown()?;
        let _ = words_only("what's running?", &state)?;
        let ok = calls_forget("ok", &state)?;
        assert!(
            is_forget_card(&ok),
            "restart {restart}: card shown again: {ok:?}"
        );
        assert_eq!(
            kept_count(&state)?,
            before,
            "restart {restart}: \"ok\" forgot"
        );
        let state = restarted(&dir, state, restart);
        let yes = calls_forget("yes", &state)?;
        assert_eq!(
            kept_count(&state)?,
            before - 1,
            "restart {restart}: the yes forgets: {yes:?}"
        );
    }
    Ok(())
}

#[test]
fn a_yes_forget_it_after_something_else_forgets() -> Out<()> {
    for restart in [false, true] {
        for backed in ["yes, forget it", "delete it", "yes, the release one"] {
            let (dir, state, before) = card_shown()?;
            let _ = words_only("what's running?", &state)?;
            let state = restarted(&dir, state, restart);
            let reply = calls_forget(backed, &state)?;
            assert_eq!(
                kept_count(&state)?,
                before - 1,
                "restart {restart}: {backed:?} forgets: {reply:?}"
            );
        }
    }
    Ok(())
}

#[test]
fn the_open_card_is_named_in_the_request() -> Out<()> {
    let (_dir, state, _) = card_shown()?;
    let fake = Fake::steps(vec![ScriptStep::answer(&[("Here it is.", &[])], true)]);
    let _ =
        crate::features::bot::commands::bot_ask_with(&state, &BotAskInput::asking("yes"), &fake)?;
    let requests = fake.requests.borrow();
    let first = requests.first().ok_or("no request")?;
    let prompt = first.prompt.to_lowercase();
    println!("{}", first.prompt);
    assert!(
        prompt.contains("open card: bot asked whether to forget \u{201c}the release goes out on fridays\u{201d} (forget, keep it)"),
        "{}",
        first.prompt
    );
    assert!(
        prompt.contains("if it asks something else, answer that"),
        "{}",
        first.prompt
    );
    Ok(())
}

/// What closed the card on `turn`, by the log's `card_closed` events.
fn closed_why(state: &Arc<AppState>, turn: &str) -> Out<Vec<String>> {
    let storage = state.storage.lock().map_err(|_| "poisoned")?;
    Ok(storage
        .ai_log()
        .of_subject("chat_turn", turn, 20)?
        .into_iter()
        .filter(|event| event.verb == "card_closed")
        .filter_map(|event| event.payload["reason"].as_str().map(str::to_owned))
        .collect())
}

#[test]
fn new_topic_closes_the_card_and_each_close_is_logged() -> Out<()> {
    // New topic: the card is over, and a yes in the new one forgets nothing.
    let (_dir, state, before) = card_shown()?;
    let open = words_only("what's running?", &state)?;
    crate::features::bot::commands::bot_new_topic_impl(&state)?;
    let after = calls_forget("yes", &state)?;
    assert_eq!(
        kept_count(&state)?,
        before,
        "forgotten after New topic: {after:?}"
    );
    assert!(!is_forget_card(&after), "card after New topic: {after:?}");
    assert_eq!(closed_why(&state, &open.id)?, ["new_topic"]);
    // Forgotten: logged on the turn that held it.
    let (_dir, state, _) = card_shown()?;
    let open = words_only("yes", &state)?;
    let _ = calls_forget("yes", &state)?;
    assert_eq!(closed_why(&state, &open.id)?, ["forgotten"]);
    // Kept: "no, keep it".
    let (_dir, state, before) = card_shown()?;
    let open = words_only("what's running?", &state)?;
    let kept = calls_forget("no, keep it", &state)?;
    assert!(!is_forget_card(&kept), "card after no: {kept:?}");
    assert_eq!(kept_count(&state)?, before);
    assert_eq!(closed_why(&state, &open.id)?, ["kept"]);
    // Keep it on the card.
    let (_dir, state, _) = card_shown()?;
    let open = words_only("what's running?", &state)?;
    crate::features::bot::commands::bot_card_closed_impl(&state, &open.id)?;
    let next = words_only("and now?", &state)?;
    assert!(!is_forget_card(&next), "card after Keep it: {next:?}");
    assert_eq!(closed_why(&state, &open.id)?, ["keep_it"]);
    Ok(())
}

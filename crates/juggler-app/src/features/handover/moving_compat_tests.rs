//! AJ-E2022 V1 (J5, D-127, D-128): the switch with Move hidden by the
//! signed configuration file. A file whose `claude_app_move_on` (or
//! `claude_code_move_on`) is off, signed with a key made in the test, goes
//! through the app's own pass (verified, merged, the compat gate put in
//! effect); the switch screen's offer for two Claude profiles of one kind
//! then holds a block the user can't clear, so the screen shows Copy
//! alone, and its words name the tool and the version (R4). With the file
//! back to nothing, Move is offered again, with no update.

use super::*;

/// Puts the compiled gate and configuration back however the test ends.
/// nextest runs each test in its own process (`.config/nextest.toml`), so
/// no other test ever sees the file's gate.
struct BackToCompiled;

impl Drop for BackToCompiled {
    fn drop(&mut self) {
        juggler_adapter::compat::install(juggler_adapter::compat::Gate::default());
        crate::features::remote_config::install(crate::features::remote_config::Snapshot::default());
    }
}

/// The offer's blocks the user can't clear (any one hides Move).
fn hidden_by(offer: &MoveOfferInfo) -> Vec<String> {
    offer
        .blocks
        .iter()
        .filter(|block| block.kind == MoveBlockKind::Setup)
        .map(|block| block.words.clone())
        .collect()
}

/// `sides` as two Claude Code accounts in a terminal (no app profile).
fn terminal(sides: &mut Sides, version: &str) {
    for side in [&mut sides.request.source, &mut sides.request.target] {
        side.host_dir = None;
        side.version = Some(version.to_owned());
    }
    sides.source_place = None;
    sides.target_place = None;
}

#[test]
fn a_signed_file_turning_the_app_move_off_leaves_copy_alone_and_says_which_version() {
    clones_on_any_disk();
    let lab = lab();
    let _back = BackToCompiled;
    let before = offer_of(&lab.state, &lab.sides, &Scripted::default());
    assert!(before.applies);
    assert!(hidden_by(&before).is_empty(), "{:?}", before.blocks);

    let now = crate::features::remote_config::pass_with_test_file(
        &lab.state,
        serde_json::json!({"claude_app_move_on": false}),
    );
    assert!(now.file.is_some(), "the signed file verified and is in use");
    let offer = offer_of(&lab.state, &lab.sides, &Scripted::default());
    assert!(offer.applies);
    assert_eq!(
        hidden_by(&offer),
        [
            "Move for Claude app 5.11492.5 is turned off for now while AI Juggler checks a problem with it. Copy still works"
        ],
        "Move hidden, Copy the switch, the words naming the tool and its version"
    );

    // The file fixed (nothing turned off): Move is offered again.
    crate::features::remote_config::pass_with_test_file(&lab.state, serde_json::json!({}));
    let again = offer_of(&lab.state, &lab.sides, &Scripted::default());
    assert!(hidden_by(&again).is_empty(), "{:?}", again.blocks);
}

#[test]
fn a_signed_file_turning_the_terminal_move_off_leaves_copy_alone_and_says_which_version() {
    clones_on_any_disk();
    let mut lab = lab();
    terminal(&mut lab.sides, "2.1.4");
    let _back = BackToCompiled;
    let before = offer_of(&lab.state, &lab.sides, &Scripted::default());
    assert!(before.applies);
    assert!(hidden_by(&before).is_empty(), "{:?}", before.blocks);

    // The app's switch alone doesn't touch the terminal's move.
    crate::features::remote_config::pass_with_test_file(
        &lab.state,
        serde_json::json!({"claude_app_move_on": false}),
    );
    let other = offer_of(&lab.state, &lab.sides, &Scripted::default());
    assert!(hidden_by(&other).is_empty(), "{:?}", other.blocks);

    crate::features::remote_config::pass_with_test_file(
        &lab.state,
        serde_json::json!({"claude_code_move_on": false}),
    );
    let offer = offer_of(&lab.state, &lab.sides, &Scripted::default());
    assert_eq!(
        hidden_by(&offer),
        [
            "Move for Claude Code 2.1.4 is turned off for now while AI Juggler checks a problem with it. Copy still works"
        ]
    );
}

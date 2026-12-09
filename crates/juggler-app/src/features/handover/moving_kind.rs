//! D-178 (amends D-127): Move and Copy are both always offered on the
//! switch sheet, in the same place. A Move that can't run between these
//! two sides says why, in plain words, and stays there disabled; nothing
//! appears or disappears by condition (the maintainer, 2026-12-06: "we
//! can't have menu options showing sometimes and not other times").
//!
//! This module decides when Move can never run between the two sides
//! (another tool, a tool that only copies, an app on one side and a
//! terminal on the other), and with which words.

use std::sync::Arc;

use super::{MoveBlockInfo, MoveBlockKind, MoveOfferInfo};
use crate::state::AppState;

/// What the switch's two sides are, as far as moving goes.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SidesShape {
    /// The tool's adapter can move a conversation in place.
    pub moves_in_place: bool,
    /// (from an app profile, into a desktop App) when the sides could be
    /// told; `None`: unknown sides keep the Move, said as blocked.
    pub sides: Option<(bool, bool)>,
}

/// Why Move never runs between two sides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum NotHere {
    /// The target is another tool (by its name: "Codex").
    OtherTool(String),
    /// The tool only copies between its accounts.
    CopiesOnly,
    /// An app on one side, a terminal on the other (`into_app`: the
    /// target is the app).
    AppAndTerminal { into_app: bool },
}

impl NotHere {
    /// In plain words, with what happens instead.
    pub(crate) fn words(&self) -> String {
        match self {
            Self::OtherTool(name) => format!(
                "Moving works only between accounts of the same app. {name} gets a copy."
            ),
            Self::CopiesOnly => {
                "This app can't move a conversation between its accounts, so the other account gets a copy.".to_owned()
            }
            Self::AppAndTerminal { into_app } => format!(
                "Moving works only app to app, or terminal to terminal. The {} gets a copy.",
                if *into_app { "app" } else { "terminal" }
            ),
        }
    }
}

/// Why Move never runs between these sides; `None`: it can (or may: what
/// stops it now is said as its block). `other_tool` names the target
/// tool when it isn't the source's; `shape` is `None` before the sides
/// are read.
pub(crate) fn not_here(other_tool: Option<String>, shape: Option<SidesShape>) -> Option<NotHere> {
    if let Some(name) = other_tool {
        return Some(NotHere::OtherTool(name));
    }
    let shape = shape?;
    if !shape.moves_in_place {
        return Some(NotHere::CopiesOnly);
    }
    match shape.sides {
        Some((from_app, into_app)) if from_app != into_app => {
            Some(NotHere::AppAndTerminal { into_app })
        }
        _ => None,
    }
}

/// What resolved `sides` are, as far as moving goes (`into_place`: the
/// target is a desktop App the user picked).
pub(super) fn shape_of(sides: &super::Sides, into_place: bool) -> SidesShape {
    SidesShape {
        moves_in_place: sides.adapter.in_place_move().is_some(),
        sides: sides
            .stop
            .is_none()
            .then_some((sides.source_place.is_some(), into_place)),
    }
}

/// The target tool's name when it isn't the source's tool. Sides that
/// can't be read count as the same tool, so what stops reading them is
/// said as Move's block.
pub(super) fn other_tool(
    state: &Arc<AppState>,
    session_id: &str,
    target_profile_id: &str,
) -> Option<String> {
    let (_, target) =
        crate::commands::find_profile_with_account_arc(state, target_profile_id).ok()?;
    let (_, source) = super::super::source::handover_source(state, session_id).ok()?;
    (source.harness != target.harness)
        .then(|| crate::features::subscriptions::tool_words(state, target.harness.as_str()))
}

/// The offer when Move never runs here: shown disabled, with `why`.
pub(super) fn never(why: &NotHere) -> MoveOfferInfo {
    MoveOfferInfo {
        not_here: Some(why.words()),
        ..MoveOfferInfo::default()
    }
}

/// A Move that can't run now, for `why` (a setup block: Move shown
/// disabled with the reason).
pub(super) fn blocked(why: String) -> MoveOfferInfo {
    MoveOfferInfo {
        applies: true,
        blocks: vec![MoveBlockInfo {
            kind: MoveBlockKind::Setup,
            words: why,
        }],
        ..MoveOfferInfo::default()
    }
}

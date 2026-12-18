#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test: a failed step fails the test"
)]

use super::{BOT_STEP, NoBudgetRow, Piece, assemble, row_for};

fn piece(section: &'static str, items: &[&str]) -> Piece {
    Piece {
        section,
        items: items.iter().map(|s| (*s).to_owned()).collect(),
        ..Piece::default()
    }
}

/// ADR-0040 §2.4: each `BotStep` row fits its window exactly (shares,
/// output and margin), core sections first; a window under 4,096 has no
/// row (the single-shot path), and a larger window takes the largest row
/// it holds.
#[test]
fn the_bot_step_rows_fit_their_windows() {
    for row in &BOT_STEP {
        assert_eq!(row.total(), row.window, "{}", row.window);
        let cores: Vec<bool> = row.shares.iter().map(|s| s.core).collect();
        assert!(
            cores.windows(2).all(|w| w[0] || !w[1]),
            "core sections lead"
        );
        let mut drops: Vec<u8> = row
            .shares
            .iter()
            .filter(|s| !s.core)
            .map(|s| s.drop)
            .collect();
        drops.sort_unstable();
        drops.dedup();
        assert_eq!(drops.len(), row.shares.iter().filter(|s| !s.core).count());
    }
    assert_eq!(row_for(&BOT_STEP, 2048), Err(NoBudgetRow));
    assert_eq!(row_for(&BOT_STEP, 4096).unwrap().window, 4096);
    assert_eq!(row_for(&BOT_STEP, 6000).unwrap().window, 4096);
    assert_eq!(row_for(&BOT_STEP, 32768).unwrap().window, 8192);
}

/// A core section is never cut: past the whole window it is
/// `CoreOverflow`.
#[test]
fn a_core_section_past_the_window_overflows() {
    let row = row_for(&BOT_STEP, 4096).unwrap();
    let long = "word ".repeat(4000);
    let error = assemble(row, &[piece("goal", &[&long])]).unwrap_err();
    assert_eq!(error.section, "goal");
    assert_eq!(error.share, 200);
    assert!(assemble(row, &[piece("goal", &["What time is it now?"])]).is_ok());
}

/// 0.5.7 (three must-pass turns failed `TooLong` with no words): a core
/// section a little past its share takes the room the other core
/// sections leave, then the droppable sections' tails, the lowest drop
/// order first; the question is still asked.
#[test]
fn a_core_section_past_its_share_takes_the_droppable_tail() {
    let row = row_for(&BOT_STEP, 4096).unwrap();
    let share = |s: &str| row.share(s).unwrap().tokens as usize;
    // Every core section full to its share, the instructions 40 past it.
    // Seven letters estimate as two tokens.
    let full = |s: &str, extra: usize| "abcdefg".repeat((share(s) + extra) / 2);
    let world: Vec<String> = (0..80)
        .map(|i| format!("{i} · a world line, ranked"))
        .collect();
    let conversation: Vec<String> = (0..40)
        .map(|i| format!("{i} · an earlier question"))
        .collect();
    let world_refs: Vec<&str> = world.iter().map(String::as_str).collect();
    let conversation_refs: Vec<&str> = conversation.iter().map(String::as_str).collect();
    let mut pieces: Vec<super::Piece> = row
        .shares
        .iter()
        .filter(|s| s.core)
        .map(|s| {
            let extra = if s.section == "instructions" { 40 } else { 0 };
            piece(s.section, &[&full(s.section, extra)])
        })
        .collect();
    pieces.push(piece("world", &world_refs));
    pieces.push(piece("conversation", &conversation_refs));
    let out = assemble(row, &pieces).unwrap();
    assert!(out.section("instructions").is_some());
    // The conversation (drop order 1) gave its room first: its tail went.
    let said = out.section("conversation").map_or(0, |t| t.lines().count());
    assert!(said < 40, "{said}");
    // The world kept its head.
    assert!(out.section("world").unwrap().starts_with("0 · "));
    assert!(
        out.tokens <= row.window - row.output - row.margin,
        "{}",
        out.tokens
    );
}

/// Droppable sections take items newest first within their share and
/// say how many were left out; an item placed in an earlier section
/// isn't placed again (one fact, one slot).
#[test]
fn droppable_sections_fill_by_share_one_fact_one_slot() {
    let row = row_for(&BOT_STEP, 4096).unwrap();
    let many: Vec<String> = (0..200)
        .map(|i| format!("{i} · a step line of the ledger"))
        .collect();
    let refs: Vec<&str> = many.iter().map(String::as_str).collect();
    let out = assemble(
        row,
        &[
            piece("last_result", &["shared fact", "r1 web, working"]),
            piece("ledger", &refs),
            piece("earlier_results", &["shared fact", "older"]),
        ],
    )
    .unwrap();
    assert!(out.section("ledger").unwrap().starts_with("0 · "));
    let cut = out.cut.iter().find(|(s, _)| *s == "ledger").unwrap().1;
    assert!(cut > 100, "{cut}");
    assert_eq!(out.section("earlier_results"), Some("older"));
    assert!(out.tokens <= 4096 - 250 - 246);
}

/// The tokens a 4K step holds in all (its window less the output and the
/// margin).
fn room_of(row: &super::BudgetRow) -> usize {
    (row.window - row.output - row.margin) as usize
}

/// Bot v3 §3.1: the smart context (`world`) is elastic. On a first step
/// it takes all the room the core sections leave, past its share; on a
/// later step the last result takes its own room first, and the smart
/// context shrinks.
#[test]
fn the_smart_context_takes_the_room_the_others_leave() {
    let row = row_for(&BOT_STEP, 4096).unwrap();
    let floor = row.share("world").unwrap().tokens;
    let world: Vec<String> = (0..400)
        .map(|i| format!("{i} \u{b7} a world line, ranked"))
        .collect();
    let world_refs: Vec<&str> = world.iter().map(String::as_str).collect();
    let first = assemble(
        row,
        &[
            piece("instructions", &["Answer the question."]),
            piece("world", &world_refs),
        ],
    )
    .unwrap();
    let first_world = crate::features::ai::run::estimate(first.section("world").unwrap());
    assert!(first_world > floor * 4, "{first_world} of {floor}");
    assert!(first.tokens <= room_of(row) as u32);
    let result = "a result line ".repeat(150);
    let later = assemble(
        row,
        &[
            piece("instructions", &["Answer the question."]),
            piece("world", &world_refs),
            piece("last_result", &[&result]),
        ],
    )
    .unwrap();
    assert_eq!(later.section("last_result"), Some(result.as_str()));
    let later_world = crate::features::ai::run::estimate(later.section("world").unwrap());
    assert!(later_world < first_world, "{later_world} vs {first_world}");
    assert!(later.tokens <= room_of(row) as u32);
}

/// A native engine's tools: an empty section that reserves its share, so
/// the smart context never counts on the room its framework uses.
#[test]
fn a_reserved_section_keeps_its_room() {
    let row = row_for(&BOT_STEP, 4096).unwrap();
    // More than the whole window, so the smart context is cut either way.
    let world: Vec<String> = (0..1500).map(|i| format!("{i} \u{b7} a line")).collect();
    let world_refs: Vec<&str> = world.iter().map(String::as_str).collect();
    let tools = Piece {
        section: "tools",
        reserve: 350,
        ..Piece::default()
    };
    let bare = assemble(row, &[piece("world", &world_refs)]).unwrap();
    let held = assemble(row, &[tools, piece("world", &world_refs)]).unwrap();
    let size =
        |a: &super::Assembled| crate::features::ai::run::estimate(a.section("world").unwrap());
    assert!(
        size(&held) + 340 <= size(&bare),
        "{} vs {}",
        size(&held),
        size(&bare)
    );
}

/// 0.5.10 (rows 66-69 on Apple's model): an item of facts too long for
/// the room left keeps its leading facts, cut at a line's end (Bot v3:
/// one fact a line, never "; "), instead of being skipped while shorter
/// items after it go in; one whose first fact line doesn't fit is still
/// left out.
#[test]
fn a_long_item_keeps_its_leading_facts() {
    let row = row_for(&BOT_STEP, 4096).unwrap();
    let room = room_of(row);
    let filler = "x".repeat(room * 7 / 2 - 400);
    let node = "Bot reports:\ntimes=9:00 AM,1:00 PM,6:00 PM\nchange_by=tell Bot\n".to_owned()
        + &"more facts\n".repeat(200);
    let out = assemble(row, &[piece("world", &[&filler, &node, "short"])]).unwrap();
    let world = out.section("world").unwrap();
    assert!(
        world.contains("Bot reports:\ntimes=9:00 AM,1:00 PM,6:00 PM"),
        "{}",
        &world[world.len().saturating_sub(300)..]
    );
    assert!(!world.contains(&"more facts\n".repeat(100)));
    let first_too_long = "y".repeat(room * 4) + "\nthe rest";
    let out = assemble(row, &[piece("world", &[&filler, &first_too_long, "short"])]).unwrap();
    assert!(!out.section("world").unwrap().contains("yyyy"));
}

/// 0.5.10 (run 9, case 84: "all read" with 2 unread; the line counting
/// them was cut for room): a listing's head and its first facts (the
/// counts of the states its names carry) stay with the names that fit; a
/// room too small for the head and a fact leaves the listing out, never
/// "complete: 9" alone.
#[test]
fn a_listings_head_with_its_counts_survives_a_tight_fit() {
    let row = row_for(&BOT_STEP, 4096).unwrap();
    let room = room_of(row);
    let listing = "Every one of your notifications (read by code, complete: 9):\n  - 2 unread\n  - \u{201c}team-a is almost out of room \u{b7} unread\u{201d}\n"
        .to_owned()
        + &"  - \u{201c}a notification\u{201d}\n".repeat(300)
        + "  - no other notifications";
    let filler = "x".repeat(room * 7 / 2 - 400);
    let out = assemble(row, &[piece("world", &[&filler, &listing])]).unwrap();
    let world = out.section("world").unwrap();
    assert!(
        world.contains("(read by code, complete: 9):\n  - 2 unread\n  - \u{201c}team-a"),
        "{}",
        &world[world.len().saturating_sub(300)..]
    );
    assert!(!world.contains("no other notifications"));
    // Room for the head and no fact: nothing of the listing goes in.
    let head_ends = listing.find('\n').unwrap();
    assert_eq!(
        super::leading_facts(&listing, |part| part.len() <= head_ends + 4),
        None
    );
    let kept = super::leading_facts(&listing, |part| part.len() < head_ends + 20).unwrap();
    assert!(kept.ends_with("  - 2 unread"), "{kept}");
}

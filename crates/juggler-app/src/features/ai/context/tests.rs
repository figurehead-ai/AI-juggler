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

/// 0.5.10 (rows 66-69 on Apple's model): a line of facts too long for the
/// room left keeps its leading facts, cut at a "; ", instead of being
/// skipped while shorter lines after it go in; one whose first fact
/// doesn't fit is still left out.
#[test]
fn a_long_line_keeps_its_leading_facts() {
    let row = row_for(&BOT_STEP, 4096).unwrap();
    let share = row.share("world").unwrap().tokens as usize;
    let filler = "x".repeat(share * 4 - 400);
    let node =
        "Bot reports: 3 a day, at 9:00 AM, 1:00 PM and 6:00 PM; you change them by telling me; "
            .to_owned()
            + &"more facts ".repeat(200);
    let out = assemble(row, &[piece("world", &[&filler, &node, "short"])]).unwrap();
    let world = out.section("world").unwrap();
    assert!(
        world.contains("Bot reports: 3 a day, at 9:00 AM, 1:00 PM and 6:00 PM"),
        "{}",
        &world[world.len().saturating_sub(300)..]
    );
    assert!(!world.contains("more facts more facts"));
    let first_too_long = "y".repeat(share * 4) + "; the rest";
    let out = assemble(row, &[piece("world", &[&filler, &first_too_long, "short"])]).unwrap();
    assert!(!out.section("world").unwrap().contains("yyyy"));
}

/// 0.5.10 (run 9, case 84: "all read" with 2 unread; the line counting
/// them was cut for room): a listing's head, which counts the states its
/// names carry, stays whole with the names that fit; a room too small
/// for the whole head leaves the line out, never "complete: 9." alone.
#[test]
fn a_listings_head_with_its_counts_survives_a_tight_fit() {
    let row = row_for(&BOT_STEP, 4096).unwrap();
    let share = row.share("world").unwrap().tokens as usize;
    let listing = "Every one of your notifications (read by code, complete: 9; 2 unread): \u{201c}team-a is almost out of room \u{b7} unread\u{201d}; "
        .to_owned()
        + &"\u{201c}a notification\u{201d}, ".repeat(300)
        + "; no other notifications";
    let filler = "x".repeat(share * 4 - 400);
    let out = assemble(row, &[piece("world", &[&filler, &listing])]).unwrap();
    let world = out.section("world").unwrap();
    assert!(
        world.contains("(read by code, complete: 9; 2 unread): \u{201c}team-a"),
        "{}",
        &world[world.len().saturating_sub(300)..]
    );
    assert!(!world.contains("no other notifications"));
    // Room for "… complete: 9" and no more: nothing of the line goes in.
    let head_ends = listing.find("): ").unwrap();
    assert_eq!(
        super::leading_facts(&listing, |part| part.len() < head_ends),
        None
    );
    let kept = super::leading_facts(&listing, |part| part.len() < head_ends + 80).unwrap();
    assert!(kept.contains("complete: 9; 2 unread): "), "{kept}");
}

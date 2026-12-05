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

/// A core section is never cut: past its share it is `CoreOverflow`.
#[test]
fn a_core_section_past_its_share_overflows() {
    let row = row_for(&BOT_STEP, 4096).unwrap();
    let long = "word ".repeat(400);
    let error = assemble(row, &[piece("goal", &[&long])]).unwrap_err();
    assert_eq!(error.section, "goal");
    assert_eq!(error.share, 250);
    assert!(assemble(row, &[piece("goal", &["What time is it now?"])]).is_ok());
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

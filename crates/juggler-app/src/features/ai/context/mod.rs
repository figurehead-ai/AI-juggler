//! ADR-0037 §5's context assembler, its core (ADR-0040 §2.4, AJ-E3836):
//! **the context is rebuilt for every request, never compacted**
//! (ADR-0038 §5). A request's context is sections under a budget row:
//!
//! - **core** sections are never cut: one that doesn't fit its share is
//!   [`CoreOverflow`], a failed test in every build;
//! - **droppable** sections take items (lines, newest first) until their
//!   share is used, and when the whole still doesn't fit, they are dropped
//!   lowest drop order first;
//! - **one fact, one slot:** an item already placed in an earlier section
//!   isn't placed again.
//!
//! Rows are compiled data, one per window ([`BudgetRow`]); a request picks
//! the largest row its engine's window holds ([`row_for`]). `BotStep` is
//! the first row family ([`BOT_STEP`]); the digest's and the watches'
//! rows join it here rather than copying it.

use crate::features::ai::run::estimate;

/// One section's share in a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Share {
    /// The section's name.
    pub section: &'static str,
    /// Never cut.
    pub core: bool,
    /// When droppable: dropped in this order, 1 first; 0 for core.
    pub drop: u8,
    /// Its most tokens.
    pub tokens: u32,
}

/// A budget row: the sections' shares for one window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BudgetRow {
    /// The row family's name (`bot_step`).
    pub name: &'static str,
    /// The window it is for, in tokens.
    pub window: u32,
    /// The sections, in the order the prompt holds them.
    pub shares: &'static [Share],
    /// The output's tokens.
    pub output: u32,
    /// The margin kept free.
    pub margin: u32,
}

impl BudgetRow {
    /// Every share, the output and the margin together.
    #[must_use]
    pub const fn total(&self) -> u32 {
        let mut sum = self.output + self.margin;
        let mut i = 0;
        while i < self.shares.len() {
            sum += self.shares[i].tokens;
            i += 1;
        }
        sum
    }

    /// The share of `section`.
    #[must_use]
    pub fn share(&self, section: &str) -> Option<&Share> {
        self.shares.iter().find(|s| s.section == section)
    }
}

const fn core(section: &'static str, tokens: u32) -> Share {
    Share {
        section,
        core: true,
        drop: 0,
        tokens,
    }
}

const fn droppable(section: &'static str, drop: u8, tokens: u32) -> Share {
    Share {
        section,
        core: false,
        drop,
        tokens,
    }
}

/// ADR-0040 §2.4's `BotStep` rows: one agent step's context.
pub const BOT_STEP: [BudgetRow; 2] = [
    BudgetRow {
        name: "bot_step",
        window: 4096,
        // 0.5.6 (north star §2): `here` first and core; the smart context
        // (`world`) beside the results, dropped only after the older
        // sections; the scratchpad is small (no `note` tool is offered).
        // A native engine's tool shapes are counted by its framework
        // inside the `tools` share (its tools section stays empty).
        // 0.5.7 (the coordinator's ruling on follow-ups): the `thread`
        // (the last exchanges and the records talked about) first and
        // core, above `here`; the older questions' ledger keeps one line.
        // The control run: the last three exchanges (thread 330, from
        // the scratchpad, which no `note` tool uses, and the ledger) and
        // three short examples (instructions 700, from the smart
        // context's droppable share).
        shares: &[
            core("thread", 330),
            core("here", 150),
            core("instructions", 700),
            core("card", 200),
            core("tools", 450),
            core("goal", 200),
            core("scratchpad", 60),
            droppable("world", 4, 380),
            droppable("last_result", 5, 900),
            droppable("ledger", 3, 130),
            droppable("earlier_results", 2, 100),
            droppable("conversation", 1, 50),
        ],
        output: 250,
        margin: 196,
    },
    BudgetRow {
        name: "bot_step",
        window: 8192,
        shares: &[
            core("thread", 500),
            core("here", 300),
            core("instructions", 750),
            core("card", 350),
            core("tools", 650),
            core("goal", 300),
            core("scratchpad", 200),
            droppable("world", 4, 900),
            droppable("last_result", 5, 2500),
            droppable("ledger", 3, 400),
            droppable("earlier_results", 2, 500),
            droppable("conversation", 1, 250),
        ],
        output: 300,
        margin: 292,
    },
];

// Build-time: every row fits its window.
const _: () = {
    let mut i = 0;
    while i < BOT_STEP.len() {
        assert!(BOT_STEP[i].total() <= BOT_STEP[i].window);
        i += 1;
    }
};

/// No row fits the window (ADR-0040 §8: the single-shot path answers).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoBudgetRow;

/// The largest row of `rows` that `window` holds.
///
/// # Errors
///
/// [`NoBudgetRow`]: the window is smaller than every row.
pub fn row_for(rows: &[BudgetRow], window: u32) -> Result<&BudgetRow, NoBudgetRow> {
    rows.iter()
        .filter(|row| row.window <= window)
        .max_by_key(|row| row.window)
        .ok_or(NoBudgetRow)
}

/// A core section past its share: a failed test in every build.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoreOverflow {
    /// The section.
    pub section: &'static str,
    /// Its tokens.
    pub tokens: u32,
    /// Its share.
    pub share: u32,
}

/// One section's content: a heading (or none) and its items, newest or
/// most important first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Piece {
    /// The section.
    pub section: &'static str,
    /// Its heading line, written once before its items.
    pub heading: Option<String>,
    /// Its items, each a line or a block.
    pub items: Vec<String>,
    /// A line said when items were left out ("and 4 more"), counted in
    /// its share.
    pub folded: Option<String>,
}

/// What was assembled.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Assembled {
    /// The sections, in the row's order, each as text.
    pub sections: Vec<(&'static str, String)>,
    /// Items left out, per section.
    pub cut: Vec<(&'static str, usize)>,
    /// Sections dropped whole.
    pub dropped: Vec<&'static str>,
    /// The estimated tokens of all sections.
    pub tokens: u32,
}

impl Assembled {
    /// The section's text, when it was placed.
    #[must_use]
    pub fn section(&self, name: &str) -> Option<&str> {
        self.sections
            .iter()
            .find(|(s, _)| *s == name)
            .map(|(_, text)| text.as_str())
    }

    /// Every placed section in order, a blank line between.
    #[must_use]
    pub fn text(&self, of: &[&str]) -> String {
        self.sections
            .iter()
            .filter(|(s, text)| of.contains(s) && !text.is_empty())
            .map(|(_, text)| text.as_str())
            .collect::<Vec<_>>()
            .join("\n\n")
    }
}

fn tokens_of(text: &str) -> u32 {
    if text.is_empty() { 0 } else { estimate(text) }
}

/// Assembles `pieces` under `row`.
///
/// # Errors
///
/// [`CoreOverflow`]: a core section doesn't fit its share.
pub fn assemble(row: &BudgetRow, pieces: &[Piece]) -> Result<Assembled, CoreOverflow> {
    let mut out = Assembled::default();
    let mut placed_items: Vec<&str> = Vec::new();
    let mut sizes: Vec<(&'static str, u8, u32)> = Vec::new();
    for share in row.shares {
        let Some(piece) = pieces.iter().find(|p| p.section == share.section) else {
            continue;
        };
        let mut text = piece.heading.clone().unwrap_or_default();
        if share.core {
            for item in &piece.items {
                if !text.is_empty() {
                    text.push('\n');
                }
                text.push_str(item);
            }
            let tokens = tokens_of(&text);
            if tokens > share.tokens {
                return Err(CoreOverflow {
                    section: share.section,
                    tokens,
                    share: share.tokens,
                });
            }
            out.sections.push((share.section, text));
            sizes.push((share.section, 0, tokens));
            out.tokens = out.tokens.saturating_add(tokens);
            continue;
        }
        // Droppable: items by share, one fact one slot.
        let fold = piece.folded.as_deref().map_or(0, tokens_of);
        let mut kept = 0usize;
        let mut cut = 0usize;
        for item in &piece.items {
            if placed_items.contains(&item.as_str()) {
                continue;
            }
            let candidate = if text.is_empty() {
                item.clone()
            } else {
                format!("{text}\n{item}")
            };
            if tokens_of(&candidate).saturating_add(fold) > share.tokens {
                cut += 1;
                continue;
            }
            text = candidate;
            placed_items.push(item.as_str());
            kept += 1;
        }
        if kept == 0 {
            if cut > 0 {
                out.cut.push((share.section, cut));
            }
            continue;
        }
        if cut > 0 {
            out.cut.push((share.section, cut));
        }
        if let Some(folded) = &piece.folded {
            text.push('\n');
            text.push_str(folded);
        }
        let tokens = tokens_of(&text);
        out.sections.push((share.section, text));
        sizes.push((share.section, share.drop, tokens));
        out.tokens = out.tokens.saturating_add(tokens);
    }
    // The whole within the window: drop the lowest droppable first.
    let room = row.window.saturating_sub(row.output + row.margin);
    let mut order: Vec<(&'static str, u8, u32)> =
        sizes.into_iter().filter(|(_, drop, _)| *drop > 0).collect();
    order.sort_by_key(|(_, drop, _)| *drop);
    for (section, _, tokens) in order {
        if out.tokens <= room {
            break;
        }
        out.sections.retain(|(s, _)| *s != section);
        out.dropped.push(section);
        out.tokens = out.tokens.saturating_sub(tokens);
    }
    Ok(out)
}

#[cfg(test)]
mod tests;

//! ADR-0037 §5's context assembler, its core (ADR-0040 §2.4, AJ-E3836):
//! **the context is rebuilt for every request, never compacted**
//! (ADR-0038 §5). A request's context is sections under a budget row:
//!
//! - **core** sections are never cut. One past its share takes the room
//!   the other core sections leave, then the droppable shares' room, the
//!   lowest drop order first (their tails go); only core sections past the
//!   whole window are [`CoreOverflow`] (0.5.7: three must-pass turns failed
//!   `TooLong` with no words, the instructions, the tools offered and the
//!   now line a few tokens past their fixed shares);
//! - **droppable** sections take items (lines, newest first) until their
//!   share is used, and when the whole still doesn't fit, they are dropped
//!   lowest drop order first;
//! - **one fact, one slot:** an item already placed in an earlier section
//!   isn't placed again;
//! - **elastic** (Bot v3 §3.1): one droppable section, the smart context,
//!   takes all the room the others leave. Unused core room flows to it,
//!   and on later steps the results' sections take theirs first, so it
//!   shrinks as they grow; its share is only the least it is promised;
//! - **spare** (0.5.11, `docs/design/bot-model-adapters.md`): a section
//!   that reserves nothing and takes only the room the elastic one
//!   leaves, at most its share. A model's adapter examples are one: an
//!   enhancement that gives way to the smart context, never a cut of it.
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
    /// Its most tokens (an elastic section's: the least it gets).
    pub tokens: u32,
    /// Takes all the room the other sections leave (Bot v3 §3.1).
    pub elastic: bool,
    /// Reserves nothing: takes the room the elastic section leaves, at
    /// most its share (0.5.11).
    pub spare: bool,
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
    /// Bot v3 §3.1: the most room the elastic section (the smart
    /// context) can have, on a step with nothing but the core sections:
    /// the window less the output, the margin and every core share.
    #[must_use]
    pub fn elastic_room(&self) -> u32 {
        let core: u32 = self
            .shares
            .iter()
            .filter(|s| s.core)
            .map(|s| s.tokens)
            .sum();
        self.window
            .saturating_sub(self.output + self.margin)
            .saturating_sub(core)
    }

    /// Every share a section is promised, the output and the margin
    /// together (a spare share is promised nothing).
    #[must_use]
    pub const fn total(&self) -> u32 {
        let mut sum = self.output + self.margin;
        let mut i = 0;
        while i < self.shares.len() {
            if !self.shares[i].spare {
                sum += self.shares[i].tokens;
            }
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
        elastic: false,
        spare: false,
    }
}

const fn droppable(section: &'static str, drop: u8, tokens: u32) -> Share {
    Share {
        section,
        core: false,
        drop,
        tokens,
        elastic: false,
        spare: false,
    }
}

const fn elastic(section: &'static str, drop: u8, tokens: u32) -> Share {
    Share {
        section,
        core: false,
        drop,
        tokens,
        elastic: true,
        spare: false,
    }
}

const fn spare(section: &'static str, drop: u8, tokens: u32) -> Share {
    Share {
        section,
        core: false,
        drop,
        tokens,
        elastic: false,
        spare: true,
    }
}

/// ADR-0040 §2.4's `BotStep` rows: one agent step's context.
///
/// Bot v3 §3.1 (the five-angle review: on the 4K row the smart context
/// got 380 tokens and was dropped first, while the instructions took 790
/// to 915 and about 1.3K sat unused on step 1): the tools 350; the user
/// (`you`, never stripped, only shortened) 250; the screen (`here`) 120;
/// `now` (the time, quiet hours and the next report) 40; the smart context (`world`) elastic, taking
/// every token the other sections leave. The thread is core but empty on
/// a first question, so its room flows to the smart context too.
/// 0.5.11 (the gate, the maintainer's ruling): the instructions are
/// 0.5.10's again, 770 (they measured 84 of 253 on the gate against 51
/// for slice 3's 450-token text); their room comes from the smart
/// context's least share (on a first step it still takes every token
/// the others leave). 0.5.11 (`docs/design/bot-model-adapters.md`, the
/// 0.5.80 gate: a core `tuning` share of 220 came out of the smart
/// context's room, which is the room its lines are chosen in, and facts
/// 0.5.70's context held went missing): a model's adapter examples are a
/// spare share, placed after the smart context in the room it leaves, so
/// they never cut it. 0.5.11 (the reviewers on "What do you know about
/// me?": the 8K request used 1,853 of 8,192 tokens and the user's card
/// was cut to 400): on the 8K row the card takes 800, from the latest
/// result's share (2,290 to 1,890); the 4K row's card shortens from its
/// bottom.
pub const BOT_STEP: [BudgetRow; 2] = [
    BudgetRow {
        name: "bot_step",
        window: 4096,
        shares: &[
            core("thread", 330),
            core("you", 250),
            core("here", 120),
            core("now", 40),
            core("instructions", 770),
            core("tools", 350),
            core("card", 200),
            core("goal", 200),
            core("scratchpad", 60),
            elastic("world", 4, 330),
            droppable("last_result", 5, 720),
            droppable("ledger", 3, 130),
            droppable("earlier_results", 2, 100),
            droppable("conversation", 1, 50),
            spare("tuning", 6, 220),
        ],
        output: 250,
        margin: 196,
    },
    BudgetRow {
        name: "bot_step",
        window: 8192,
        shares: &[
            core("thread", 500),
            core("you", 800),
            core("here", 300),
            core("now", 60),
            core("instructions", 770),
            core("tools", 650),
            core("card", 350),
            core("goal", 300),
            core("scratchpad", 200),
            elastic("world", 4, 630),
            droppable("last_result", 5, 1890),
            droppable("ledger", 3, 400),
            droppable("earlier_results", 2, 500),
            droppable("conversation", 1, 250),
            spare("tuning", 6, 220),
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
    /// The tokens it takes however short its text: a native engine's
    /// tool shapes, which its framework sends beside an empty `tools`
    /// section (so the elastic section never counts on that room).
    pub reserve: u32,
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
    /// Each section's budget and the tokens it took, in the row's order
    /// (0.5.11, Bot debug log: per-block budgets, Bot v3 §3.1): a core
    /// section's share, a droppable one's share after the core sections,
    /// the elastic one's room left. Said for the log only.
    pub budgets: Vec<(&'static str, u32, u32)>,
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

    /// The sections `of`, in the order `of` names them (0.5.11: a spare
    /// share is placed last in its row but read where the request puts
    /// it, and an aside turn's question goes after its context).
    #[must_use]
    pub fn text_in(&self, of: &[&str]) -> String {
        of.iter()
            .filter_map(|want| {
                self.sections
                    .iter()
                    .find(|(s, text)| s == want && !text.is_empty())
                    .map(|(_, text)| text.as_str())
            })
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
/// [`CoreOverflow`]: the core sections don't fit the window, every
/// droppable share given up.
pub fn assemble(row: &BudgetRow, pieces: &[Piece]) -> Result<Assembled, CoreOverflow> {
    let mut out = Assembled::default();
    let mut placed_items: Vec<&str> = Vec::new();
    let cores = core_texts(row, pieces);
    let shares = droppable_room(row, &cores)?;
    let room = row.window.saturating_sub(row.output + row.margin);
    // (section, drop order, text, tokens), in the order placed.
    let mut placed: Vec<(&'static str, u8, String, u32)> = cores
        .iter()
        .map(|(section, text, tokens)| (*section, 0, text.clone(), *tokens))
        .collect();
    let mut budget_of: Vec<(&'static str, u32)> = row
        .shares
        .iter()
        .filter(|share| share.core)
        .map(|share| (share.section, share.tokens))
        .collect();
    let mut used: u32 = cores.iter().map(|(_, _, t)| *t).sum();
    // The fixed droppable sections first, then the elastic one, which
    // takes all the room they leave (Bot v3 §3.1), then a spare one in
    // the room the elastic one leaves.
    let order = row
        .shares
        .iter()
        .filter(|s| !s.core && !s.elastic && !s.spare)
        .chain(row.shares.iter().filter(|s| s.elastic))
        .chain(row.shares.iter().filter(|s| s.spare));
    for share in order {
        let Some(piece) = pieces.iter().find(|p| p.section == share.section) else {
            continue;
        };
        let share_tokens = if share.elastic {
            room.saturating_sub(used)
        } else if share.spare {
            share.tokens.min(room.saturating_sub(used))
        } else {
            shares
                .iter()
                .find(|(s, _)| *s == share.section)
                .map_or(share.tokens, |(_, t)| *t)
        };
        budget_of.push((share.section, share_tokens));
        let (text, cut) = fill(piece, share_tokens, &mut placed_items);
        if cut > 0 {
            out.cut.push((share.section, cut));
        }
        let Some(text) = text else {
            continue;
        };
        let tokens = tokens_of(&text);
        used = used.saturating_add(tokens);
        placed.push((share.section, share.drop, text, tokens));
    }
    // In the row's order.
    let mut sizes: Vec<(&'static str, u8, u32)> = Vec::new();
    for share in row.shares {
        if let Some((_, budget)) = budget_of.iter().find(|(s, _)| *s == share.section) {
            let took = placed
                .iter()
                .find(|(s, ..)| *s == share.section)
                .map_or(0, |(.., tokens)| *tokens);
            out.budgets.push((share.section, *budget, took));
        }
        if let Some((section, drop, text, tokens)) =
            placed.iter().find(|(s, ..)| *s == share.section)
        {
            out.sections.push((section, text.clone()));
            sizes.push((section, *drop, *tokens));
            out.tokens = out.tokens.saturating_add(*tokens);
        }
    }
    // The whole within the window: drop the lowest droppable first.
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

/// A droppable section's text within `share_tokens`: its items, most
/// important first, one fact one slot (an item `placed` in an earlier
/// section isn't placed again), and how many were cut; no text when none
/// fitted.
fn fill<'p>(
    piece: &'p Piece,
    share_tokens: u32,
    placed: &mut Vec<&'p str>,
) -> (Option<String>, usize) {
    let mut text = piece.heading.clone().unwrap_or_default();
    let fold = piece.folded.as_deref().map_or(0, tokens_of);
    let joined = |text: &str, part: &str| {
        if text.is_empty() {
            part.to_owned()
        } else {
            format!("{text}\n{part}")
        }
    };
    let mut kept = 0usize;
    let mut cut = 0usize;
    for item in &piece.items {
        if placed.contains(&item.as_str()) {
            continue;
        }
        let candidate = joined(&text, item);
        if tokens_of(&candidate).saturating_add(fold) > share_tokens {
            cut += 1;
            // 0.5.10 (AJ-E3888, rows 66-69 on Apple's model: the Bot
            // reports node, the one the question was about, was skipped
            // whole while two shorter, weaker nodes after it fitted): an
            // item of facts, most important first, that doesn't fit whole
            // keeps its leading facts that do, cut at a line's end (Bot
            // v3: facts come one a line).
            let fits =
                |part: &str| tokens_of(&joined(&text, part)).saturating_add(fold) <= share_tokens;
            if let Some(part) = leading_facts(item, fits) {
                text = joined(&text, &part);
                placed.push(item.as_str());
                kept += 1;
            }
            continue;
        }
        text = candidate;
        placed.push(item.as_str());
        kept += 1;
    }
    if kept == 0 {
        return (None, cut);
    }
    if let Some(folded) = &piece.folded {
        text.push('\n');
        text.push_str(folded);
    }
    (Some(text), cut)
}

/// The longest lead of `item`'s facts that `fits`, cut at a line's end:
/// its head and the fact lines under it (Bot v3: every section's facts
/// come one a line, never joined by "; "); none when not even its first
/// fact line fits.
fn leading_facts(item: &str, fits: impl Fn(&str) -> bool) -> Option<String> {
    // The head alone says nothing: at least its first fact line.
    let ends: Vec<usize> = item.match_indices('\n').map(|(at, _)| at).skip(1).collect();
    ends.into_iter()
        .rev()
        .map(|at| item[..at].to_owned())
        .find(|part| fits(part))
}

/// Each core section's text and tokens, in the row's order.
fn core_texts(row: &BudgetRow, pieces: &[Piece]) -> Vec<(&'static str, String, u32)> {
    row.shares
        .iter()
        .filter(|share| share.core)
        .filter_map(|share| {
            let piece = pieces.iter().find(|p| p.section == share.section)?;
            let mut text = piece.heading.clone().unwrap_or_default();
            for item in &piece.items {
                if !text.is_empty() {
                    text.push('\n');
                }
                text.push_str(item);
            }
            let tokens = tokens_of(&text).max(piece.reserve);
            Some((share.section, text, tokens))
        })
        .collect()
}

/// The droppable shares once the core sections are placed: what the core
/// sections take past their own shares comes first from the room the
/// other core sections leave, then from the droppable shares, the lowest
/// drop order first, so a droppable section's tail goes and the question
/// is still asked.
///
/// # Errors
///
/// [`CoreOverflow`] (the first core section past its share): the core
/// sections need more than every share holds.
fn droppable_room(
    row: &BudgetRow,
    cores: &[(&'static str, String, u32)],
) -> Result<Vec<(&'static str, u32)>, CoreOverflow> {
    let mut over = 0_u32;
    let mut slack = 0_u32;
    let mut first: Option<CoreOverflow> = None;
    for share in row.shares.iter().filter(|s| s.core) {
        let tokens = cores
            .iter()
            .find(|(s, _, _)| *s == share.section)
            .map_or(0, |(_, _, t)| *t);
        if tokens > share.tokens {
            over = over.saturating_add(tokens - share.tokens);
            first.get_or_insert(CoreOverflow {
                section: share.section,
                tokens,
                share: share.tokens,
            });
        } else {
            slack = slack.saturating_add(share.tokens - tokens);
        }
    }
    let mut need = over.saturating_sub(slack);
    let mut shares: Vec<(&'static str, u8, u32)> = row
        .shares
        .iter()
        .filter(|s| !s.core && !s.spare)
        .map(|s| (s.section, s.drop, s.tokens))
        .collect();
    shares.sort_by_key(|(_, drop, _)| *drop);
    for (_, _, tokens) in &mut shares {
        let take = need.min(*tokens);
        *tokens -= take;
        need -= take;
    }
    if need > 0 {
        return Err(first.unwrap_or(CoreOverflow {
            section: "core",
            tokens: over,
            share: slack,
        }));
    }
    Ok(shares.into_iter().map(|(s, _, t)| (s, t)).collect())
}

#[cfg(test)]
mod tests;

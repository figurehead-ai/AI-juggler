//! A chat turn's two time limits (the coordinator's ruling, 2026-12-23,
//! with the reviewer's four conditions):
//!
//! - **The gathering limit** ([`Budget::gather_ms`], 25 s from the send).
//!   It never checks the quick parts (the user's card, what they told, the
//!   graph walk, the screen): they take milliseconds and always run whole.
//!   It bounds the two slow parts:
//!   - the question's meaning and the senses that read it: an embedding
//!     ends by the limit ([`crate::features::bot::model::embeds_by`]), and
//!     past it none is asked. Seeds then come from the graph, keywords and
//!     phrases, the designed walk;
//!   - the capability card's listings ([`count::card_by`]). A kind past
//!     the limit is on the card as "not read yet", never a count or none.
//!
//!   What was left out is logged as `left_out`, with the time.
//! - **The bar** ([`Budget::bar_ms`], 60 s from the send). A redraft or a
//!   forced last step runs only if it can end under it: 60 s less the
//!   time since the send must be at least the step estimate (the slowest
//!   step seen this turn or the last, else [`STEP_GUESS_MS`]). Otherwise
//!   the turn ends at once, logged as `budget_reached` with the numbers.
//!   The first step always runs, even past the bar: a true answer late
//!   beats none. A turn that ends past the bar is logged `over_bar`, so the
//!   cause gets fixed.

use super::budget::STEP_GUESS_MS;
#[allow(
    clippy::wildcard_imports,
    reason = "the run's own module: its types and imports"
)]
use super::*;
use crate::features::bot::tools::count;

/// The slowest model step of the last chat turn, in milliseconds: the
/// app's, or a test thread's own (tests run at once).
#[cfg(not(test))]
static LAST_SLOWEST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

#[cfg(not(test))]
fn last_slowest() -> u64 {
    LAST_SLOWEST.load(std::sync::atomic::Ordering::Relaxed)
}

#[cfg(not(test))]
fn keep_slowest(ms: u64) {
    LAST_SLOWEST.store(ms, std::sync::atomic::Ordering::Relaxed);
}

#[cfg(test)]
thread_local! {
    static LAST_SLOWEST: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
fn last_slowest() -> u64 {
    LAST_SLOWEST.get()
}

#[cfg(test)]
fn keep_slowest(ms: u64) {
    LAST_SLOWEST.set(ms);
}

impl Run<'_, '_> {
    /// Milliseconds since the user's send: the run's own count, or the
    /// clock's, whichever is more.
    pub(super) fn since_send_ms(&self) -> u64 {
        self.used
            .ms
            .max(u64::try_from(self.sent.elapsed().as_millis()).unwrap_or(u64::MAX))
    }

    /// Whether the gathering limit has passed.
    pub(super) fn gathering_over(&self) -> bool {
        self.gather_by.is_some_and(|by| Instant::now() >= by)
    }

    /// The capability card, its listings read until the gathering limit.
    pub(super) fn read_card(&mut self, lang: BotLang) {
        let part = Instant::now();
        let (card, counted, not_read) = count::card_by(self.cx.reads, lang, self.gather_by);
        self.parts.push(("card", elapsed_ms(part)));
        self.card = card;
        self.counts.extend(counted);
        self.card_counts = self.counts.len();
        // A kind with no count, left out or its read failed: a none of it
        // denies what wasn't read (the reviewer, 2026-12-23).
        for unread in not_read {
            if let Some(spec) = crate::features::ai::kinds::KINDS
                .iter()
                .find(|s| s.key == unread.key)
            {
                self.unread_kinds |= super::counted::kind_bit(spec.kind);
            }
            if unread.by_limit {
                self.left_behind(unread.key, "its listing, past the gathering limit");
            }
        }
    }

    /// The question's meaning, unless the gathering limit has passed.
    pub(super) fn read_meaning(&mut self) {
        if self.cx.kind == RunKind::Sub {
            return;
        }
        if self.gathering_over() {
            self.left_behind("meaning", "not ready: the gathering limit passed first");
            return;
        }
        let asked = Instant::now();
        self.meaning = crate::features::bot::meaning::of(
            self.model,
            &crate::features::bot::seed::sections(),
            &ranked_text(self.goal),
            self.goal.lang,
        );
        // Its seeds then come from the graph, keywords and phrases alone;
        // a slow helper goes on loading in the background (it's kept).
        let english = self.goal.lang == BotLang::En && !self.goal.question.trim().is_empty();
        if self.meaning.is_none() && english {
            let why = format!("not ready after {} ms", elapsed_ms(asked));
            let by = if self.gathering_over() {
                "gather_limit"
            } else {
                "embed_wait"
            };
            self.left_out_by(by, "meaning", &why);
        }
    }

    /// Whether the question is about the user, and whether it is clearly
    /// an aside (both read from its meaning), unless the gathering limit
    /// has passed: then neither.
    pub(super) fn read_senses(&mut self) -> bool {
        let (cx, goal) = (self.cx, self.goal);
        if cx.kind == RunKind::Sub {
            return false;
        }
        if self.gathering_over() {
            self.left_behind("senses", "not read: the gathering limit passed first");
            return false;
        }
        // Bot v3 §3.4: a question whose meaning (embeddings, never a word
        // list) is about the user seeds their own node at full weight.
        let about_user = sense::about_user(self.model, &goal.question, goal.lang);
        // 0.5.11: only the request's order and one data line follow it.
        self.aside = !about_user && sense::clearly_aside(self.model, &goal.question, goal.lang);
        about_user
    }

    /// Logs a part the gathering limit left out, with the time since the
    /// send.
    fn left_behind(&self, part: &str, why: &str) {
        self.left_out_by("gather_limit", part, why);
    }

    /// Logs a part left out `by` a limit, with the time since the send.
    fn left_out_by(&self, by: &str, part: &str, why: &str) {
        let at_ms = self.since_send_ms();
        crate::features::bot::debug_log::note("left_out", || {
            serde_json::json!({
                "by": by,
                "limit_ms": self.budget.gather_ms,
                "items": [{ "part": part, "why": why, "at_ms": at_ms }],
            })
        });
    }

    /// A model step took `ms`.
    pub(super) fn step_took(&mut self, ms: u64) {
        self.slowest_ms = self.slowest_ms.max(ms);
    }

    /// Whether another model step (`what`: a redraft or the forced last
    /// step) can end under the bar. The first step always can; past it,
    /// `false` is logged as `budget_reached` with the numbers.
    pub(super) fn step_fits(&self, what: &str) -> bool {
        if self.cx.kind != RunKind::Turn || self.budget.bar_ms == 0 || self.used.steps == 0 {
            return true;
        }
        let since = self.since_send_ms();
        let known = self.slowest_ms.max(last_slowest());
        let estimate = if known == 0 { STEP_GUESS_MS } else { known };
        let fits = self.budget.bar_ms.saturating_sub(since) >= estimate;
        if !fits {
            crate::features::bot::debug_log::note("budget_reached", || {
                serde_json::json!({
                    "reached": "bar",
                    "before": what,
                    "since_send_ms": since,
                    "estimate_ms": estimate,
                    "bar_ms": self.budget.bar_ms,
                    "kept": self.kept.len(),
                })
            });
        }
        fits
    }

    /// The run's end in the log: the wall's own count beside the real
    /// time (the reviewer, 2026-12-23), and `over_bar` for a turn that
    /// ended past the bar. Keeps this turn's slowest step for the next.
    pub(super) fn ended_noted(&self, started: Instant) {
        let run_ms = elapsed_ms(started);
        crate::features::bot::debug_log::note("run_used", || {
            serde_json::json!({
                "used_ms": self.used.ms,
                "waited_ms": self.cx.waited_ms,
                "run_ms": run_ms,
                "wall_ms": self.budget.wall_ms,
            })
        });
        if self.cx.kind != RunKind::Turn {
            return;
        }
        if self.slowest_ms > 0 {
            keep_slowest(self.slowest_ms);
        }
        let since = self.since_send_ms();
        if self.budget.bar_ms > 0 && since > self.budget.bar_ms {
            let setup_ms: u64 = self.parts.iter().map(|(_, ms)| ms).sum();
            crate::features::bot::debug_log::note("over_bar", || {
                serde_json::json!({
                    "since_send_ms": since,
                    "bar_ms": self.budget.bar_ms,
                    "waited_ms": self.cx.waited_ms,
                    "setup_ms": setup_ms,
                    "steps": self.used.steps,
                    "slowest_step_ms": self.slowest_ms,
                })
            });
        }
    }
}

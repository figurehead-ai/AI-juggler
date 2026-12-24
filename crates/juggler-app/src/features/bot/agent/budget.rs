//! ADR-0040 §2.2: a run's budgets, compiled data versioned with the
//! prompt ([`super::prompt::AGENT_PROMPT_VERSION`]): a change re-runs the
//! real-model gate (ADR-0034 §3.2's rule).

use std::time::Duration;

use serde::{Deserialize, Serialize};

/// What started a run (ADR-0040 §1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunKind {
    /// The user's question in Bot.
    Turn,
    /// A `delegate` call in another run.
    Sub,
    /// The user's Start on a background job's confirm card.
    Background,
}

impl RunKind {
    /// Its word in storage and the log.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Turn => "turn",
            Self::Sub => "sub",
            Self::Background => "background",
        }
    }
}

/// One budget row (ADR-0040 §2.2's table).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Budget {
    /// Model steps.
    pub steps: u32,
    /// Tool calls (a heavy tool counts 2).
    pub tools: u32,
    /// Sub-agents in all.
    pub subs: u32,
    /// Sub-agents running at once.
    pub subs_at_once: u32,
    /// Wall time, in milliseconds (the first step's wait in the broker
    /// not counted).
    pub wall_ms: u64,
    /// Tokens in and out over all steps, on a 4,096 window.
    pub tokens_small: u32,
    /// The same on an 8,192 window or more.
    pub tokens_large: u32,
    /// Errors: bad arguments, unknown refs, refused calls, malformed steps.
    pub errors: u32,
    /// How long after the send the smart context may gather, in
    /// milliseconds (0: no limit). A slow part past it is left out whole
    /// and told as not read (the coordinator's ruling, 2026-12-23).
    #[serde(default)]
    pub gather_ms: u64,
    /// The bar a chat turn ends under, in milliseconds from the send (0:
    /// none): a redraft or a forced step runs only if it can end under it.
    /// The first step always runs.
    #[serde(default)]
    pub bar_ms: u64,
}

/// What a model step takes when no step was timed yet (the coordinator,
/// 2026-12-23: Apple's on-device model took 6 to 9 s a step).
pub const STEP_GUESS_MS: u64 = 9_000;

impl Budget {
    /// The row for `kind`.
    #[must_use]
    pub const fn of(kind: RunKind) -> Self {
        match kind {
            RunKind::Turn => TURN,
            RunKind::Sub => SUB,
            RunKind::Background => BACKGROUND,
        }
    }

    /// The token budget on a `window`-token engine.
    #[must_use]
    pub const fn tokens(&self, window: u32) -> u32 {
        if window >= 8192 {
            self.tokens_large
        } else {
            self.tokens_small
        }
    }

    /// The wall time.
    #[must_use]
    pub const fn wall(&self) -> Duration {
        Duration::from_millis(self.wall_ms)
    }

    /// The row as a run holds it: its wall time
    /// [`juggler_core::clock::patient`] (0.5.11, D-200: on a test's pinned
    /// clock a loaded machine never ends a run early, so the gate's path
    /// is the model's alone; the gate times each turn and fails one over
    /// 60 s).
    #[must_use]
    pub fn held(self) -> Self {
        let patient = |ms: u64| {
            if ms == 0 {
                0
            } else {
                u64::try_from(juggler_core::clock::patient(Duration::from_millis(ms)).as_millis())
                    .unwrap_or(u64::MAX)
            }
        };
        Self {
            wall_ms: patient(self.wall_ms),
            gather_ms: patient(self.gather_ms),
            bar_ms: patient(self.bar_ms),
            ..self
        }
    }
}

/// A foreground question. Its wall counts from the user's send (the
/// turn's setup and smart context included, `RunCx::waited_ms`): 40 s.
/// The smart context gathers for 25 s from the send at most, and a
/// redraft or the forced last step runs only if it can end under the
/// 60 s bar (the coordinator's ruling, 2026-12-23); the first step always
/// runs.
pub const TURN: Budget = Budget {
    steps: 8,
    tools: 12,
    subs: 3,
    subs_at_once: 2,
    wall_ms: 40_000,
    tokens_small: 24_000,
    tokens_large: 40_000,
    errors: 4,
    gather_ms: 25_000,
    bar_ms: 60_000,
};

/// A sub-agent: no sub-agents of its own (depth 1).
pub const SUB: Budget = Budget {
    steps: 6,
    tools: 8,
    subs: 0,
    subs_at_once: 0,
    wall_ms: 60_000,
    tokens_small: 12_000,
    tokens_large: 20_000,
    errors: 3,
    gather_ms: 0,
    bar_ms: 0,
};

/// A background job, run in slices (§6.3).
pub const BACKGROUND: Budget = Budget {
    steps: 200,
    tools: 400,
    subs: 20,
    subs_at_once: 2,
    wall_ms: 2 * 60 * 60 * 1000,
    tokens_small: 400_000,
    tokens_large: 400_000,
    errors: 20,
    gather_ms: 0,
    bar_ms: 0,
};

/// 0.5.7 (item 1): a Bot report's run on a model on this Mac (Apple's
/// 4,096-token window): its records are given, so it answers within three
/// steps instead of reading on until the window is spent (the real-engine
/// test: tool reads crowded the report's lines out and it wrote "I
/// couldn't find any records").
pub const REPORT_ON_DEVICE: Budget = Budget {
    steps: 3,
    tools: 3,
    subs: 0,
    subs_at_once: 0,
    wall_ms: 2 * 60 * 1000,
    tokens_small: 16_000,
    tokens_large: 20_000,
    errors: 3,
    gather_ms: 0,
    bar_ms: 0,
};

/// ADR-0042 §4.1: a Bot report's run (a background run's kind, its own
/// row): 24 model steps, 40 tool calls, 6 sub-agents (2 at once), 5
/// minutes of work, 60,000 tokens, 6 errors.
pub const REPORT: Budget = Budget {
    steps: 24,
    tools: 40,
    subs: 6,
    subs_at_once: 2,
    wall_ms: 5 * 60 * 1000,
    tokens_small: 60_000,
    tokens_large: 60_000,
    errors: 6,
    gather_ms: 0,
    bar_ms: 0,
};

// ADR-0040 §2.2: at most two sub-agents at once in any run.
const _: () =
    assert!(TURN.subs_at_once <= 2 && BACKGROUND.subs_at_once <= 2 && REPORT.subs_at_once <= 2);

/// How a run has used its budget.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Used {
    /// Model steps.
    pub steps: u32,
    /// Tool calls, weighted.
    pub tools: u32,
    /// Sub-agents started.
    pub subs: u32,
    /// Tokens in and out.
    pub tokens: u32,
    /// Milliseconds of work.
    pub ms: u64,
    /// Errors.
    pub errors: u32,
}

/// Which budget a run reached.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reached {
    /// Model steps.
    Steps,
    /// Tool calls.
    Tools,
    /// Tokens.
    Tokens,
    /// Wall time.
    Wall,
    /// Errors.
    Errors,
}

impl Used {
    /// The first budget `self` has reached, if any, leaving room for one
    /// more step of `step_tokens`.
    #[must_use]
    pub fn reached(&self, budget: &Budget, window: u32, step_tokens: u32) -> Option<Reached> {
        if self.steps >= budget.steps {
            Some(Reached::Steps)
        } else if self.tools >= budget.tools {
            Some(Reached::Tools)
        } else if self.tokens.saturating_add(step_tokens) > budget.tokens(window) {
            Some(Reached::Tokens)
        } else if self.ms >= budget.wall_ms {
            Some(Reached::Wall)
        } else if self.errors >= budget.errors {
            Some(Reached::Errors)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{BACKGROUND, Budget, REPORT, REPORT_ON_DEVICE, RunKind, SUB, TURN};

    /// ADR-0040 §2.2's build-time check: each row holds at least two full
    /// steps of its window and no more steps than its tokens can pay for;
    /// a sub-agent starts none of its own.
    #[test]
    fn each_budget_row_fits_its_windows() {
        for budget in [TURN, SUB, BACKGROUND, REPORT, REPORT_ON_DEVICE] {
            for window in [4096, 8192] {
                let tokens = budget.tokens(window);
                assert!(tokens >= 2 * window, "{budget:?} {window}");
                assert!(budget.steps >= 2);
                assert!(budget.tools >= budget.steps);
            }
        }
        assert_eq!(SUB.subs, 0);
        assert_eq!(Budget::of(RunKind::Turn), TURN);
    }
}

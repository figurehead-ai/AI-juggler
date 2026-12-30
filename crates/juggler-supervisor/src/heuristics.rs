//! Stuck/waiting/quota heuristics (SPEC §5.1, AJ-E405).
//!
//! The engine is deliberately **pure over injected inputs and clocks**:
//! evaluations take `now_ms` from the caller so tests and the fixture
//! corpus can time-travel without sleeping. Rules:
//!
//! - **Stuck?** — no output ≥ `stuck_no_output_secs` AND CPU below
//!   `stuck_cpu_max_pct` AND transcript mtime stale ≥ the same window.
//!   `?` is permanent honesty: this is a heuristic. Never when the
//!   tool's own record says its last turn ended: a session waiting for
//!   the person is quiet by design, however long.
//! - **Needs you** — an unterminated permission/wait prompt in the output
//!   tail, unchanged for ≥ `waiting_prompt_secs`.
//! - **Quota blocked** — non-zero exit whose output tail carries a
//!   rate-limit signature. Emits immediately (no debounce): an exit is
//!   a fact, not a trend.
//!
//! Debounce (Req.4): a heuristic state must hold for **2 consecutive
//! evaluations ≥ 30 s apart** before it is emitted; recovery on resumed
//! output is immediate (Req.5). No automatic action ever follows an
//! emission (SPEC §7) — the caller only records and shows.

use std::collections::HashMap;

use juggler_core::model::{AttentionReason, SessionId, SessionStatus};
use serde::{Deserialize, Serialize};

/// User-tunable thresholds (SPEC §5.1 "thresholds user-tunable").
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct HeuristicThresholds {
    /// No-output window that feeds the Stuck rule, seconds.
    pub stuck_no_output_secs: u64,
    /// CPU % below which the Stuck rule can fire.
    pub stuck_cpu_max_pct: f64,
    /// Transcript-mtime staleness that feeds the Stuck rule, seconds.
    pub stuck_transcript_stale_secs: u64,
    /// How long an unchanged prompt must sit before Needs-you fires.
    pub waiting_prompt_secs: u64,
}

impl Default for HeuristicThresholds {
    fn default() -> Self {
        Self {
            stuck_no_output_secs: 300,
            stuck_cpu_max_pct: 5.0,
            stuck_transcript_stale_secs: 300,
            waiting_prompt_secs: 120,
        }
    }
}

/// Debounce contract: consecutive evaluations at least this far apart.
pub const DEBOUNCE_GAP_SECS: u64 = 30;

/// Measured inputs for one Instance at evaluation time.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HeuristicInputs {
    /// When output last arrived (epoch ms); `None` when never.
    pub last_output_ms: Option<i64>,
    /// Current CPU % summed over the process tree; `None` unsampled.
    pub cpu_pct: Option<f64>,
    /// Transcript file mtime (epoch ms); `None` when there is no transcript.
    pub transcript_mtime_ms: Option<i64>,
    /// The output tail ends with an unterminated permission/wait prompt.
    pub prompt_alive: bool,
    /// The tool's own record says its last turn ended (its adapter's
    /// `ToolLive::last_turn`): the session waits for the person.
    pub turn_ended: bool,
    /// Evaluation clock (epoch ms) — injected, never wall-read.
    pub now_ms: i64,
}

/// An emitted attention state plus its structured reason.
#[derive(Clone, Debug, PartialEq)]
pub struct AttentionTransition {
    /// The lifecycle status to record (`stuck`/`waiting_user`/`quota_blocked`).
    pub status: SessionStatus,
    /// Structured reason: rule id, measured inputs, since timestamp.
    pub reason: AttentionReason,
}

/// True when the output tail ends with an unterminated permission/wait
/// prompt. Prompt patterns are deliberately conservative substrings —
/// a false "healthy" is recoverable, a false accusation is not.
#[must_use]
pub fn prompt_alive(tail: &str) -> bool {
    let last = tail
        .lines()
        .rev()
        .map(str::trim_end)
        .find(|line| !line.is_empty())
        .unwrap_or("");
    if last.is_empty() {
        return false;
    }
    let prompts: [&str; 8] = [
        "(y/n)",
        "[y/n]",
        "(yes/no)",
        "do you want to",
        "allow",
        "permission",
        "press enter",
        "waiting for input",
    ];
    let lower = last.to_lowercase();
    // A prompt that has already been answered ends with a choice marker.
    let answered =
        lower.ends_with("... yes") || lower.ends_with("... no") || lower.ends_with("(accepted)");
    !answered && prompts.iter().any(|pattern| lower.contains(pattern))
}

/// True when an output tail carries a vendor rate-limit signature.
/// Negative-evidence wording: these are *observed signatures*, not a
/// claim about any vendor's behaviour.
#[must_use]
pub fn quota_signature(tail: &str) -> bool {
    let signatures: [&str; 8] = [
        "rate limit",
        "rate_limit",
        "usage limit reached",
        "usage_limit_reached",
        "quota exceeded",
        "quota_exceeded",
        "you've reached your limit",
        "plan limit",
    ];
    let lower = tail.to_lowercase();
    signatures.iter().any(|signature| lower.contains(signature))
}

/// AJ-E1509: true when an output tail says the tool couldn't sign in
/// (expired or missing credentials). Restarting can't fix that, so a
/// crash with this signature is never restarted. Observed signatures,
/// like [`quota_signature`].
#[must_use]
pub fn signin_signature(tail: &str) -> bool {
    let signatures: [&str; 9] = [
        "invalid api key",
        "please run /login",
        "not logged in",
        "authentication_error",
        "authentication failed",
        "oauth token has expired",
        "token expired",
        "please log in",
        "401 unauthorized",
    ];
    let lower = tail.to_lowercase();
    signatures.iter().any(|signature| lower.contains(signature))
}

#[derive(Debug, Default, Clone)]
struct DebounceState {
    candidate: Option<(AttentionTransition, i64)>,
    confirmed_at: Option<i64>,
}

/// The heuristic engine: one instance per app, debounce state per session.
pub struct HeuristicEngine {
    /// AJ-E1505: read on every evaluation, so a change in Settings
    /// applies at the next tick (no restart).
    thresholds: std::sync::RwLock<HeuristicThresholds>,
    states: std::sync::Mutex<HashMap<SessionId, DebounceState>>,
}

impl HeuristicEngine {
    /// Creates an engine with the given (user-tunable) thresholds.
    #[must_use]
    pub fn new(thresholds: HeuristicThresholds) -> Self {
        Self {
            thresholds: std::sync::RwLock::new(thresholds),
            states: std::sync::Mutex::new(HashMap::new()),
        }
    }

    /// The active thresholds (the caller persists/edits these).
    #[must_use]
    pub fn thresholds(&self) -> HeuristicThresholds {
        self.thresholds
            .read()
            .map_or_else(|poisoned| *poisoned.into_inner(), |guard| *guard)
    }

    /// AJ-E1505: replaces the thresholds live; the next evaluation reads
    /// them (a candidate already counting keeps its debounce clock).
    pub fn set_thresholds(&self, thresholds: HeuristicThresholds) {
        match self.thresholds.write() {
            Ok(mut guard) => *guard = thresholds,
            Err(poisoned) => *poisoned.into_inner() = thresholds,
        }
    }

    fn stuck_rule(&self, inputs: &HeuristicInputs, stuck_secs: u64) -> bool {
        if inputs.prompt_alive {
            return false; // an alive prompt is WaitingUser territory —
            // accusing it of Stuck would erode badge trust
        }
        if inputs.turn_ended {
            return false; // its turn finished: idle at its prompt, not stuck
        }
        let Some(last_output) = inputs.last_output_ms else {
            return false; // never produced output — Starting, not Stuck
        };
        let no_output_secs = (inputs.now_ms - last_output) / 1000;
        if no_output_secs < stuck_secs.cast_signed() {
            return false;
        }
        // CPU above the threshold means it is working, not stuck; an
        // unsampled CPU (None) does NOT block the rule — output silence
        // plus a stale transcript is the primary evidence.
        if let Some(cpu) = inputs.cpu_pct
            && cpu > self.thresholds().stuck_cpu_max_pct
        {
            return false; // busy CPU means working, not stuck
        }
        if let Some(mtime) = inputs.transcript_mtime_ms {
            let stale_secs = (inputs.now_ms - mtime) / 1000;
            if stale_secs < self.thresholds().stuck_transcript_stale_secs.cast_signed() {
                return false; // transcript keeps growing — it is working
            }
        }
        true
    }

    fn waiting_rule(&self, inputs: &HeuristicInputs) -> bool {
        if !inputs.prompt_alive {
            return false;
        }
        match inputs.last_output_ms {
            // The prompt itself was output; it must have sat unanswered.
            Some(last_output) => {
                (inputs.now_ms - last_output) / 1000
                    >= self.thresholds().waiting_prompt_secs.cast_signed()
            }
            None => false,
        }
    }

    /// One evaluation. Returns the transition to emit (if any): a newly
    /// confirmed heuristic state, or `Running` recovery when a formerly
    /// attentioned Instance is healthy again. Debounced per Req.4.
    pub fn evaluate(
        &self,
        session: &SessionId,
        inputs: &HeuristicInputs,
    ) -> Option<AttentionTransition> {
        self.evaluate_for(session, inputs, None)
    }

    /// [`evaluate`](Self::evaluate) with the Instance's Provider's own
    /// no-output threshold (AJ-E1004 Req.1); `None` uses the global one.
    pub fn evaluate_for(
        &self,
        session: &SessionId,
        inputs: &HeuristicInputs,
        provider_stuck_secs: Option<u64>,
    ) -> Option<AttentionTransition> {
        use std::sync::MutexGuard;
        let stuck_secs = provider_stuck_secs.unwrap_or(self.thresholds().stuck_no_output_secs);
        let mut states: MutexGuard<'_, HashMap<SessionId, DebounceState>> =
            self.states.lock().ok()?;
        let state = states.entry(session.clone()).or_default();

        let candidate: Option<AttentionTransition> = if self.stuck_rule(inputs, stuck_secs) {
            Some(AttentionTransition {
                status: SessionStatus::Stuck,
                reason: AttentionReason {
                    rule: "stuck_no_output".into(),
                    inputs: vec![
                        format!(
                            "no output {}m",
                            (inputs.now_ms - inputs.last_output_ms.unwrap_or_default()) / 60_000
                        ),
                        // AJ-E1004 Req.1: the threshold it was judged
                        // against, shown with the reason.
                        format!("threshold {}m", stuck_secs / 60),
                        format!(
                            "cpu {}%",
                            inputs
                                .cpu_pct
                                .map_or("unsampled".to_string(), |cpu| format!("{cpu:.1}"))
                        ),
                        format!(
                            "transcript stale {}",
                            inputs
                                .transcript_mtime_ms
                                .map_or("no transcript".into(), |mtime| {
                                    format!("{}m", (inputs.now_ms - mtime) / 60_000)
                                })
                        ),
                    ],
                    since_ms: inputs.last_output_ms.unwrap_or(inputs.now_ms),
                },
            })
        } else if self.waiting_rule(inputs) {
            Some(AttentionTransition {
                status: SessionStatus::WaitingUser,
                reason: AttentionReason {
                    rule: "waiting_prompt".into(),
                    inputs: vec![
                        "prompt alive".into(),
                        format!(
                            "no output {:.1}m",
                            (inputs.now_ms - inputs.last_output_ms.unwrap_or_default()) / 60_000
                        ),
                    ],
                    since_ms: inputs.last_output_ms.unwrap_or(inputs.now_ms),
                },
            })
        } else {
            None
        };

        let Some(transition) = candidate else {
            // Healthy inputs: clear the debounce ladder. (Recovery for a
            // previously confirmed state is event-driven via `recover`.)
            state.candidate = None;
            state.confirmed_at = None;
            return None;
        };
        let same_rule = state
            .candidate
            .as_ref()
            .is_some_and(|(prior, _)| prior.reason.rule == transition.reason.rule);
        let first_seen_at = if same_rule {
            state
                .candidate
                .as_ref()
                .map_or(inputs.now_ms, |(_, at)| *at)
        } else {
            inputs.now_ms
        };
        let gap_ok = inputs.now_ms - first_seen_at >= DEBOUNCE_GAP_SECS.cast_signed() * 1000;
        state.candidate = Some((transition.clone(), first_seen_at));
        if gap_ok && state.confirmed_at.is_none() {
            state.confirmed_at = Some(inputs.now_ms);
            Some(transition)
        } else {
            None
        }
    }

    /// Immediate recovery (Req.5): output resumed on a session currently
    /// in a heuristic state. The caller maps this to `Running` (or
    /// `Finished` when the process already exited) and emits.
    pub fn recover(&self, session: &SessionId) -> Option<SessionStatus> {
        let mut states = self.states.lock().ok()?;
        let state = states.get_mut(session)?;
        if state.confirmed_at.is_some() {
            state.candidate = None;
            state.confirmed_at = None;
            Some(SessionStatus::Running)
        } else {
            state.candidate = None;
            state.confirmed_at = None;
            None
        }
    }

    /// Immediate exit classification (Req.4 exception): non-zero exit +
    /// rate-limit signature → [`SessionStatus::QuotaBlocked`] with evidence.
    /// `resets_at_ms` rides along when a quota window is known.
    pub fn classify_exit(
        &self,
        exit_code: i32,
        tail: &str,
        now_ms: i64,
        resets_at_ms: Option<i64>,
    ) -> Option<AttentionTransition> {
        if exit_code == 0 || !quota_signature(tail) {
            return None;
        }
        let mut inputs = vec![
            format!("exit code {exit_code}"),
            "rate-limit signature in output".into(),
        ];
        if let Some(resets) = resets_at_ms {
            inputs.push(format!("resets in {}m", (resets - now_ms) / 60_000));
        }
        Some(AttentionTransition {
            status: SessionStatus::QuotaBlocked,
            reason: AttentionReason {
                rule: "quota_exit".into(),
                inputs,
                since_ms: now_ms,
            },
        })
    }

    /// Drops debounce state (session ended / re-adopted).
    pub fn forget(&self, session: &SessionId) {
        if let Ok(mut states) = self.states.lock() {
            states.remove(session);
        }
    }

    /// The heuristic state confirmed for `session` now (its candidate
    /// passed the debounce, and no healthy evaluation or recovery has
    /// cleared it since): what a session whose state is kept nowhere else
    /// reads as.
    #[must_use]
    pub fn confirmed(&self, session: &SessionId) -> Option<SessionStatus> {
        let states = self.states.lock().ok()?;
        let state = states.get(session)?;
        state.confirmed_at?;
        state
            .candidate
            .as_ref()
            .map(|(transition, _)| transition.status)
    }

    /// Every session whose confirmed state ([`Self::confirmed`]) is
    /// `status` now; `None` when the state can't be read (a poisoned
    /// lock): not known, which a list of what needs the user must never
    /// read as "none".
    #[must_use]
    pub fn confirmed_as(&self, status: SessionStatus) -> Option<Vec<SessionId>> {
        let states = self.states.lock().ok()?;
        Some(
            states
                .iter()
                .filter(|(_, state)| {
                    state.confirmed_at.is_some()
                        && state
                            .candidate
                            .as_ref()
                            .is_some_and(|(transition, _)| transition.status == status)
                })
                .map(|(session, _)| session.clone())
                .collect(),
        )
    }

    /// The sessions it holds debounce state for.
    #[must_use]
    pub fn tracked(&self) -> Vec<SessionId> {
        self.states
            .lock()
            .map(|states| states.keys().cloned().collect())
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T0: i64 = 1_728_800_000_000;

    fn engine() -> HeuristicEngine {
        HeuristicEngine::new(HeuristicThresholds {
            stuck_no_output_secs: 300,
            stuck_cpu_max_pct: 5.0,
            stuck_transcript_stale_secs: 300,
            waiting_prompt_secs: 120,
        })
    }

    fn stuck_inputs(
        secs_since_output: i64,
        cpu: Option<f64>,
        transcript_stale: i64,
    ) -> HeuristicInputs {
        HeuristicInputs {
            last_output_ms: Some(T0 - secs_since_output * 1000),
            cpu_pct: cpu,
            transcript_mtime_ms: Some(T0 - transcript_stale * 1000),
            prompt_alive: false,
            turn_ended: false,
            now_ms: T0,
        }
    }

    /// The confirmed states read as a whole: a stuck one listed, and an
    /// unreadable state (a lock a panic poisoned) is not known, never none.
    #[test]
    fn the_confirmed_states_read_whole_or_not_known() {
        let engine = std::sync::Arc::new(engine());
        let session = SessionId::new("c-stuck");
        let inputs = stuck_inputs(400, None, 400);
        assert!(engine.evaluate(&session, &inputs).is_none());
        assert_eq!(engine.confirmed_as(SessionStatus::Stuck), Some(vec![]));
        let later = HeuristicInputs {
            now_ms: T0 + 31_000,
            ..inputs
        };
        assert!(engine.evaluate(&session, &later).is_some());
        assert_eq!(
            engine.confirmed_as(SessionStatus::Stuck),
            Some(vec![session])
        );
        assert_eq!(
            engine.confirmed_as(SessionStatus::WaitingUser),
            Some(vec![])
        );
        let held = std::sync::Arc::clone(&engine);
        let poisoned = std::thread::spawn(move || {
            let _guard = held.states.lock();
            std::panic::panic_any("the lock is held as this thread fails");
        })
        .join();
        assert!(poisoned.is_err());
        assert_eq!(engine.confirmed_as(SessionStatus::Stuck), None);
    }

    /// 0.5.7: a session whose state is kept nowhere else (a conversation
    /// in the user's own terminal) reads its confirmed state here, and a
    /// healthy evaluation clears it.
    #[test]
    fn the_confirmed_state_is_read_back_until_cleared() {
        let engine = engine();
        let session = SessionId::new("c-stuck");
        let inputs = stuck_inputs(400, None, 400);
        assert!(engine.evaluate(&session, &inputs).is_none());
        assert_eq!(engine.confirmed(&session), None, "a candidate only");
        assert_eq!(engine.tracked(), vec![session.clone()]);
        let later = HeuristicInputs {
            now_ms: T0 + 31_000,
            ..inputs
        };
        assert!(engine.evaluate(&session, &later).is_some());
        assert_eq!(engine.confirmed(&session), Some(SessionStatus::Stuck));
        // Still stuck: told once, still read as stuck.
        assert!(engine.evaluate(&session, &later).is_none());
        assert_eq!(engine.confirmed(&session), Some(SessionStatus::Stuck));
        // It wrote again: healthy.
        let moved = HeuristicInputs {
            last_output_ms: Some(T0 + 30_000),
            transcript_mtime_ms: Some(T0 + 30_000),
            ..later
        };
        assert!(engine.evaluate(&session, &moved).is_none());
        assert_eq!(engine.confirmed(&session), None);
        engine.forget(&session);
        assert!(engine.tracked().is_empty());
    }

    #[test]
    fn stuck_requires_two_evals_30s_apart() {
        let engine = engine();
        let session = SessionId::new("s-stuck");
        let inputs = stuck_inputs(400, Some(0.3), 400);
        assert!(engine.evaluate(&session, &inputs).is_none());
        // Same rule, 25 s later: still debounced.
        assert!(
            engine
                .evaluate(
                    &session,
                    &HeuristicInputs {
                        now_ms: T0 + 25_000,
                        ..inputs
                    }
                )
                .is_none()
        );
        // 31 s later: confirmed.
        let transition = engine
            .evaluate(
                &session,
                &HeuristicInputs {
                    now_ms: T0 + 31_000,
                    ..inputs
                },
            )
            .expect("confirmed after gap");
        assert_eq!(transition.status, SessionStatus::Stuck);
        assert_eq!(transition.reason.rule, "stuck_no_output");
        assert!(
            transition
                .reason
                .inputs
                .iter()
                .any(|input| input.contains("no output"))
        );
        assert!(
            transition
                .reason
                .inputs
                .iter()
                .any(|input| input.contains("cpu 0.3%"))
        );
        // AJ-E1004: the threshold is shown with the reason.
        assert!(
            transition
                .reason
                .inputs
                .iter()
                .any(|input| input == "threshold 5m")
        );
    }

    /// AJ-E1505: "Stuck after" is read live — a quiet 8-minute build is
    /// Stuck at the 5-minute default, not once the user raises it to 10,
    /// and Stuck again when it's lowered back, with no new engine.
    #[test]
    fn a_changed_threshold_applies_at_the_next_evaluation() {
        let engine = engine();
        let session = SessionId::new("s-build");
        let quiet = stuck_inputs(8 * 60, Some(0.3), 8 * 60);
        let confirm = |engine: &HeuristicEngine, start: i64| {
            let first = engine.evaluate(
                &session,
                &HeuristicInputs {
                    now_ms: start,
                    ..quiet
                },
            );
            let second = engine.evaluate(
                &session,
                &HeuristicInputs {
                    now_ms: start + 31_000,
                    ..quiet
                },
            );
            first.or(second)
        };
        let raised = HeuristicThresholds {
            stuck_no_output_secs: 10 * 60,
            stuck_transcript_stale_secs: 10 * 60,
            ..engine.thresholds()
        };
        engine.set_thresholds(raised);
        assert_eq!(engine.thresholds(), raised);
        assert!(
            confirm(&engine, T0).is_none(),
            "8 min quiet is under a 10 min threshold"
        );

        engine.set_thresholds(HeuristicThresholds {
            stuck_no_output_secs: 5 * 60,
            stuck_transcript_stale_secs: 5 * 60,
            ..raised
        });
        let transition = confirm(&engine, T0 + 60_000).expect("stuck again at 5 min");
        assert_eq!(transition.status, SessionStatus::Stuck);
        assert!(
            transition
                .reason
                .inputs
                .iter()
                .any(|input| input == "threshold 5m")
        );
    }

    #[test]
    fn a_provider_threshold_overrides_the_global_one_and_is_shown() {
        let engine = engine();
        let session = SessionId::new("s-slow-provider");
        // 400 s silent: Stuck under the global 5 min, not under a
        // Provider configured for 15 min.
        let inputs = stuck_inputs(400, Some(0.3), 400);
        for at in [0, 31_000] {
            let probe = HeuristicInputs {
                now_ms: T0 + at,
                ..inputs
            };
            assert!(engine.evaluate_for(&session, &probe, Some(900)).is_none());
        }
        let inputs = stuck_inputs(1_000, Some(0.3), 1_000);
        assert!(engine.evaluate_for(&session, &inputs, Some(900)).is_none());
        let transition = engine
            .evaluate_for(
                &session,
                &HeuristicInputs {
                    now_ms: T0 + 31_000,
                    ..inputs
                },
                Some(900),
            )
            .expect("confirmed past the Provider's threshold");
        assert!(
            transition
                .reason
                .inputs
                .iter()
                .any(|input| input == "threshold 15m")
        );
    }

    #[test]
    fn an_alive_prompt_is_waiting_never_stuck() {
        let engine = engine();
        let session = SessionId::new("s-prompt");
        let inputs = HeuristicInputs {
            prompt_alive: true,
            ..stuck_inputs(400, Some(0.1), 400)
        };
        // Silence that would trip Stuck, but the prompt is alive — the
        // Waiting rule owns it (checked in waiting_rule).
        assert!(engine.evaluate(&session, &inputs).is_none());
        assert!(
            engine
                .evaluate(
                    &session,
                    &HeuristicInputs {
                        now_ms: T0 + 31_000,
                        ..inputs
                    }
                )
                .is_some_and(|transition| transition.status == SessionStatus::WaitingUser)
        );
    }

    #[test]
    fn a_finished_turn_is_idle_never_stuck() {
        let engine = engine();
        let session = SessionId::new("s-idle");
        // Quiet well past the threshold, with no transcript file to look
        // at (OpenCode's sessions live in a database), but its own record
        // says the turn ended: it waits for the person.
        let idle = HeuristicInputs {
            transcript_mtime_ms: None,
            turn_ended: true,
            ..stuck_inputs(3_600, Some(0.1), 0)
        };
        for later in [0, 31_000, 62_000] {
            let at = HeuristicInputs {
                now_ms: T0 + later,
                ..idle
            };
            assert!(engine.evaluate(&session, &at).is_none());
        }
        // The same silence mid-turn is still probably stuck.
        let stalled = SessionId::new("s-stalled");
        let mid_turn = HeuristicInputs {
            turn_ended: false,
            ..idle
        };
        assert!(engine.evaluate(&stalled, &mid_turn).is_none());
        assert!(
            engine
                .evaluate(
                    &stalled,
                    &HeuristicInputs {
                        now_ms: T0 + 31_000,
                        ..mid_turn
                    }
                )
                .is_some_and(|transition| transition.status == SessionStatus::Stuck)
        );
    }

    #[test]
    fn busy_cpu_never_stuck() {
        let engine = engine();
        let session = SessionId::new("s-busy");
        assert!(
            engine
                .evaluate(&session, &stuck_inputs(400, Some(87.0), 400))
                .is_none()
        );
    }

    #[test]
    fn fresh_transcript_blocks_stuck() {
        let engine = engine();
        let session = SessionId::new("s-writing");
        // Silent on stdout but the transcript keeps growing: working.
        assert!(
            engine
                .evaluate(&session, &stuck_inputs(400, Some(0.3), 20))
                .is_none()
        );
    }

    #[test]
    fn waiting_prompt_fires_after_window_and_debounce() {
        let engine = engine();
        let session = SessionId::new("s-wait");
        let inputs = HeuristicInputs {
            last_output_ms: Some(T0 - 150_000), // prompt printed 2.5m ago
            cpu_pct: Some(0.1),
            transcript_mtime_ms: Some(T0 - 150_000),
            prompt_alive: true,
            turn_ended: false,
            now_ms: T0,
        };
        assert!(engine.evaluate(&session, &inputs).is_none());
        let transition = engine
            .evaluate(
                &session,
                &HeuristicInputs {
                    now_ms: T0 + 31_000,
                    ..inputs
                },
            )
            .expect("waiting confirmed");
        assert_eq!(transition.status, SessionStatus::WaitingUser);
        assert_eq!(transition.reason.rule, "waiting_prompt");
    }

    #[test]
    fn output_resume_recovers_immediately() {
        let engine = engine();
        let session = SessionId::new("s-recover");
        let inputs = stuck_inputs(400, Some(0.3), 400);
        engine.evaluate(&session, &inputs);
        engine
            .evaluate(
                &session,
                &HeuristicInputs {
                    now_ms: T0 + 31_000,
                    ..inputs
                },
            )
            .expect("stuck confirmed");
        assert_eq!(engine.recover(&session), Some(SessionStatus::Running));
        // Idempotent: recovering a healthy session is a no-op.
        assert_eq!(engine.recover(&session), None);
    }

    #[test]
    fn quota_exit_classifies_immediately() {
        let engine = engine();
        let transition = engine
            .classify_exit(
                1,
                "Error: usage limit reached until 5pm",
                T0,
                Some(T0 + 3_600_000),
            )
            .expect("quota signature");
        assert_eq!(transition.status, SessionStatus::QuotaBlocked);
        assert_eq!(transition.reason.rule, "quota_exit");
        assert!(
            transition
                .reason
                .inputs
                .iter()
                .any(|input| input.contains("exit code 1"))
        );
        // Plain crash: not quota.
        assert!(engine.classify_exit(139, "segfault", T0, None).is_none());
        // Success exit: never attention.
        assert!(
            engine
                .classify_exit(0, "usage limit reached", T0, None)
                .is_none()
        );
    }

    #[test]
    fn prompt_patterns_answer_vs_alive() {
        assert!(prompt_alive("Do you want to proceed? (y/n)"));
        assert!(prompt_alive("Allow file write? [y/n]"));
        assert!(!prompt_alive("turn 3/10"));
        assert!(!prompt_alive("... yes"));
        assert!(!prompt_alive(""));
    }

    #[test]
    fn thresholds_are_tunable() {
        let mut thresholds = HeuristicThresholds::default();
        assert_eq!(thresholds.stuck_no_output_secs, 300);
        thresholds.stuck_no_output_secs = 30;
        thresholds.stuck_transcript_stale_secs = 30;
        let engine = HeuristicEngine::new(thresholds);
        let session = SessionId::new("s-fast");
        // 60 s of silence trips a 30 s window (still debounced once).
        let inputs = stuck_inputs(60, Some(0.2), 60);
        assert!(engine.evaluate(&session, &inputs).is_none());
        assert!(
            engine
                .evaluate(
                    &session,
                    &HeuristicInputs {
                        now_ms: T0 + 31_000,
                        ..inputs
                    }
                )
                .is_some()
        );
    }
}

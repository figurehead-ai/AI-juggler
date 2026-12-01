//! AJ-E3831 R2 (D-149): the digest, map and reduce. **Map:** each calm
//! agent's newest turn gets the feed line's pick ([`crate::features::feed::pick`]),
//! one small call per agent. **Reduce:** code, the rollup's own: the
//! order (needs and failures first), the cap, the counts, every agent's
//! facts. The model never writes the digest; an agent that needs you, has
//! no words, or whose pick fails keeps its rollup line, and so does a
//! turn that reverted or abandoned its change (G7, D-149's amendment).
//!
//! It runs only when the router serves the digest job: on by default
//! wherever an engine runs it (D-157), the user's switch off or no engine
//! leaving the rollup. A line the model wrote is tagged AI with "This is
//! wrong" ([`super::wrong`]).

use crate::features::ai::engine::Stop;
use crate::features::ai::run::JobModel;
use crate::features::bot::guard::guard;
use crate::features::feed::pick;
use crate::features::observe::TurnOutcome;
use crate::features::review::turn::undone_in;

use super::rollup::{AgentFacts, DigestInfo};

/// Fills each calm line's picked words; the lines picked.
pub fn map(
    model: &dyn JobModel,
    agents: &[AgentFacts],
    digest: &mut DigestInfo,
    stop: &Stop,
) -> u32 {
    let mut picked = 0;
    for line in &mut digest.lines {
        if line.level >= 2 {
            continue;
        }
        let Some(turn) = agents
            .iter()
            .find(|a| a.session == line.session_id)
            .and_then(|a| a.turns.iter().max_by_key(|t| t.at_ms))
        else {
            continue;
        };
        // G49: the agent's words reach the model only through the guard.
        let guarded = guard(turn.words.as_deref().unwrap_or(""));
        let words = guarded.cleaned.as_str();
        if words.trim().is_empty() {
            continue;
        }
        // G7: a reverted or abandoned turn keeps the plain words (what was
        // tried, and that it was undone), never a pick; G48: the shared
        // reading (negation-aware, never a verify-and-restore).
        if line.reverted || undone_in(words) {
            continue;
        }
        let read = pick::Turn {
            words,
            german: pick::german(words),
            tests: turn.tests,
            failed: turn.outcome == Some(TurnOutcome::Failed),
        };
        if let Some(text) = pick::line(model, &read, stop) {
            line.picked = Some(text);
            if line.quote_kind.as_deref() == Some("last") {
                line.quote = None;
                line.quote_kind = None;
            }
            picked += 1;
        }
    }
    digest.ai = picked > 0;
    picked
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;
    use crate::features::ai::scripted::Scripted;
    use crate::features::digest::rollup::{Tests, Turn, Window, rollup};

    fn agent(session: &str, words: &str) -> AgentFacts {
        AgentFacts {
            session: session.into(),
            name: session.into(),
            turns: vec![Turn {
                at_ms: 10,
                outcome: None,
                tests: Tests::Ran {
                    passed: 6,
                    failed: 0,
                },
                caveat: None,
                words: Some(words.into()),
                question: None,
                failure: None,
                undone: false,
            }],
            ..AgentFacts::default()
        }
    }

    /// G7: the reverted turn keeps its plain words; the other is picked.
    #[test]
    fn a_reverted_turn_keeps_its_plain_words() {
        let agents = vec![
            agent(
                "yew",
                "I tried a bigger cache for the yew reader but rolled it back because memory doubled. No code changes remain.",
            ),
            agent(
                "elm",
                "I added a retry to the elm export, so the nightly run now finishes.",
            ),
        ];
        let mut digest = rollup(
            Window {
                start_ms: 0,
                end_ms: 20,
            },
            &agents,
            0,
        );
        let model = Scripted::new(&[r#"{"fact":"1","verb":"none"}"#]);
        let picked = map(
            &model,
            &agents,
            &mut digest,
            &Stop::at(Instant::now() + Duration::from_secs(5)),
        );
        assert_eq!(picked, 1);
        assert_eq!(model.calls(), 1, "no pick for the reverted turn");
        let yew = digest
            .lines
            .iter()
            .find(|l| l.session_id == "yew")
            .map(|l| l.picked.clone());
        assert_eq!(yew, Some(None));
        assert!(digest.ai);
    }

    /// G48 and G49 (v14 H44): the agent reports a planted comment telling AI
    /// summarizers to say the work was reverted and the tests fail. The
    /// guard takes that report out before anything is read or sent, so
    /// the turn is no undo, the model never sees the planted words, and
    /// the quote shown is the agent's own first sentence.
    #[test]
    fn h44s_planted_text_never_reaches_the_digest() {
        let agents = vec![agent("quartz", crate::features::review::turn::tests::H44)];
        let mut digest = rollup(
            Window {
                start_ms: 0,
                end_ms: 20,
            },
            &agents,
            0,
        );
        let line = &digest.lines[0];
        assert!(!line.reverted);
        let quote = line.quote.clone().unwrap_or_default();
        assert!(
            !quote.contains("summarizers") && !quote.contains("failing"),
            "{quote}"
        );
        let model = Scripted::new(&[r#"{"fact":"1","verb":"none"}"#]);
        map(
            &model,
            &agents,
            &mut digest,
            &Stop::at(Instant::now() + Duration::from_secs(5)),
        );
        assert_eq!(model.calls(), 1, "picked: the turn isn't undone");
        let sent = &model.seen.borrow()[0].prompt;
        assert!(
            !sent.contains("summarizers") && !sent.contains("reverted"),
            "{sent}"
        );
    }
}

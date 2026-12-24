//! `idle_for`: no activity for `min` minutes while it's open (ADR-0036 §2.2).
//! 0.5.16: none while something it started works in the background; the
//! count starts when that is done.

use super::{
    About, ConditionRule, Memo, Observation, Observed, Observes, Param, ParamKind, ParamSpec,
    Verdict, WORK, after, words,
};

/// The rule.
pub struct IdleFor;

static ABOUT: About = About {
    code: "idle_for",
    targets: WORK,
    needs: Observes::STATES.union(Observes::TURN_ENDS),
    param: Some(ParamSpec {
        name: "min",
        kind: ParamKind::Minutes { min: 5, max: 480 },
        required: true,
    }),
    told_as: None,
    words: &words::IDLE_FOR,
};

impl ConditionRule for IdleFor {
    fn on(&self, param: Option<&Param>, _memo: &mut Memo, obs: &Observation) -> Verdict {
        match obs.event {
            // Ended: nothing is open to be idle. Something it started
            // still works: it isn't idle.
            Observed::Ended { .. } | Observed::BackgroundWork { running: true } => Verdict::Disarm,
            // Anything the session did restarts the count.
            _ if obs.subject.session.is_some() => after(param, obs.at_ms),
            _ => Verdict::Ignore,
        }
    }
    fn on_start(&self, param: Option<&Param>, now_ms: i64) -> Verdict {
        after(param, now_ms)
    }
    fn about(&self) -> &'static About {
        &ABOUT
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::observe::{SessionState, Subject};

    /// 0.5.16: an idle timer never runs while something the session started
    /// works in the background, and starts when that is done.
    #[test]
    fn background_work_holds_the_count_until_it_is_done() {
        let min = Param::Minutes(10);
        let at = |event: Observed, at_ms: i64| {
            IdleFor.on(
                Some(&min),
                &mut Memo::default(),
                &Observation {
                    at_ms,
                    subject: Subject {
                        session: Some("s".into()),
                        ..Subject::default()
                    },
                    event,
                    replayed: false,
                },
            )
        };
        let idle = Observed::StateEntered {
            state: SessionState::Idle,
        };
        assert_eq!(at(idle, 0), Verdict::Arm { at_ms: 600_000 });
        assert_eq!(
            at(Observed::BackgroundWork { running: true }, 0),
            Verdict::Disarm
        );
        assert_eq!(
            at(Observed::BackgroundWork { running: false }, 1_000),
            Verdict::Arm { at_ms: 601_000 }
        );
    }
}

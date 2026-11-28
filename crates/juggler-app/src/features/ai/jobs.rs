//! ADR-0034 §2 (AJ-E3802): the AI jobs the router serves, each with its
//! three needs, its own flag (D-130) and the user's own switch (D-157).
//!
//! **A job's flag decides whether it exists in this build at all;** every
//! flag is `OffOnly`: the remote file may stop a job everywhere, never
//! start one. **Within a job that exists, its verdict decides** (the
//! `models` section, data): a model serves the job only with a `beta` or
//! `ships` verdict, and `not_yet` keeps the plain path with its one-line
//! why on the Models page.
//!
//! **The user's own switch, per job** (the setting [`beta_key`] names):
//! - D-157 (0.5.3): the feed's AI summary, the turn review, the digest
//!   and Bot's watch confirm card are **on by default** wherever an engine
//!   runs them, on a `beta` verdict as on a `ships` one. The user turns
//!   each off on its own in Settings › AI › Models, and none of them is
//!   labelled Beta: what they write is tagged AI, with "This is wrong".
//!   The accuracy bars (D-130, D-149) are per-release targets, measured
//!   each release (`docs/RELEASING.md`), not ship gates.
//! - D-157 amended the same day: **Bot's written answers too** (Bot is AI
//!   only, D-144), with their own switch. No job is an opt-in Beta now;
//!   [`JobSpec::opt_in`] stays for one that must be (the 0.6 orchestrator's
//!   stricter bar, D-123): its `beta` verdict serves only with its switch
//!   turned on, `ships` with none.
//!
//! | Job | Flag default | Switch default | Verdict on Apple's model today |
//! |---|---|---|---|
//! | Feed summary | on | on (D-157) | `beta`: on, tagged AI; the agent's words are the fallback |
//! | Turn review | on | on (D-157) | `beta`: on; the code-only review is the no-model path (AJ-E3820) |
//! | Bot | on | on (D-157, amended) | `beta`: on, tagged AI; refuses to records when a draft fails its check |
//! | Digest | on | on (D-157) | `beta`: on; the code roundup is the no-model path |
//! | Watches from Bot | on | on (D-157: the confirm card) | `not_yet`: Bot fills the Watches form; its confirm card rides Bot's AI (AJ-E3830) |
//!
//! Attention isn't routed: it is decided by code from the facts (D-117),
//! with no model in the loop, so it needs no engine. Its verdict in the
//! `models` section is a record, not a route.

use juggler_remote_config::RemoteMode;

use super::engine::{Needs, Tier};
use super::models::Job;
use crate::features::flags::Flag;

/// A job the router serves: which one, what it needs, and its flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JobSpec {
    /// The job (its verdicts' field in the `models` section).
    pub job: Job,
    /// Its three needs.
    pub needs: Needs,
    /// Its own flag: whether it exists in this build.
    pub flag: &'static Flag,
    /// The user turns it on (an opt-in Beta, D-130; none since D-157's
    /// amendment); `false`: on by default where an engine runs it, the user
    /// may turn it off (D-157).
    pub opt_in: bool,
}

/// The feed summary's flag: on (AJ-E3831); the agent's own words are its
/// no-model path and the fallback for a refused draft (D-154, D-157).
pub const FEED_ON: Flag = Flag {
    name: "ai_feed_on",
    default: true,
    remote: RemoteMode::OffOnly,
};

/// The turn review's flag: on (AJ-E3820 R4): the review is built
/// (`features::review`), so its verdict decides: a `beta` or `ships`
/// verdict serves it while the user's switch is on (D-157); otherwise the
/// code-only review.
pub const REVIEW_ON: Flag = Flag {
    name: "ai_review_on",
    default: true,
    remote: RemoteMode::OffOnly,
};

/// Bot's flag (named `ai_chat_on` on the wire, D-136 kept it).
pub const BOT_ON: Flag = Flag {
    name: "ai_chat_on",
    default: true,
    remote: RemoteMode::OffOnly,
};

/// The digest's flag: on; the code roundup is its no-model path (D-132).
pub const DIGEST_ON: Flag = Flag {
    name: "ai_digest_on",
    default: true,
    remote: RemoteMode::OffOnly,
};

/// Watches from Bot: on; its `not_yet` verdict keeps "Bot drafts a whole
/// watch" off, and Bot fills the Watches form with what code verified
/// (D-153); the user's switch for it is Bot's confirm card (D-157).
pub const WATCHES_ON: Flag = Flag {
    name: "ai_watches_on",
    default: true,
    remote: RemoteMode::OffOnly,
};

/// The feed summary: a finished turn's one line (ADR-0033, D-154).
pub const FEED: JobSpec = JobSpec {
    job: Job::Feed,
    needs: Needs {
        context_tokens: 1_024,
        tools: false,
        tier: Tier::Unknown,
    },
    flag: &FEED_ON,
    opt_in: false,
};

/// The turn review: what a turn did, checked against the facts.
pub const REVIEW: JobSpec = JobSpec {
    job: Job::Review,
    needs: Needs {
        context_tokens: 2_048,
        tools: false,
        tier: Tier::Unknown,
    },
    flag: &REVIEW_ON,
    opt_in: false,
};

/// Bot's answer: look-ups, then a cited answer (ADR-0034 §6).
pub const BOT: JobSpec = JobSpec {
    job: Job::Bot,
    needs: Needs {
        context_tokens: 4_096,
        tools: true,
        tier: Tier::Unknown,
    },
    flag: &BOT_ON,
    opt_in: false,
};

/// The digest: a rollup of what happened while away.
pub const DIGEST: JobSpec = JobSpec {
    job: Job::Digest,
    needs: Needs {
        context_tokens: 4_096,
        tools: false,
        tier: Tier::Unknown,
    },
    flag: &DIGEST_ON,
    opt_in: false,
};

/// A watch drafted from a Bot request (a typed rule, ADR-0036).
pub const WATCHES: JobSpec = JobSpec {
    job: Job::Watches,
    needs: Needs {
        context_tokens: 2_048,
        tools: false,
        tier: Tier::Unknown,
    },
    flag: &WATCHES_ON,
    opt_in: false,
};

/// Every job the router serves, in the order the query lists them.
pub const JOBS: [&JobSpec; 5] = [&FEED, &REVIEW, &BOT, &DIGEST, &WATCHES];

/// Every job's flag, for the app's flag list ([`crate::features::flags`]).
pub const FLAGS: [&Flag; 5] = [&FEED_ON, &REVIEW_ON, &BOT_ON, &DIGEST_ON, &WATCHES_ON];

/// The app setting that holds the user's own switch for `job`: `1` on,
/// `0` off, none (or anything else) the job's default ([`switch_on`]).
/// Named `ai_beta_*` since D-130's opt-in Betas; D-157 kept the key, so a
/// job the user turned off stays off. Written only through
/// `ai_beta_set`, so the answer is told at once.
#[must_use]
pub fn beta_key(job: Job) -> String {
    format!("{BETA_PREFIX}{}", job.name())
}

/// Whether the user's switch for `spec` is on, from its stored value: `1`
/// on, `0` off; never set, the job's default (on, unless it is an opt-in
/// Beta: D-157).
#[must_use]
pub fn switch_on(spec: &JobSpec, stored: Option<&str>) -> bool {
    match stored {
        Some("1") => true,
        Some("0") => false,
        _ => !spec.opt_in,
    }
}

/// Every Beta switch's key starts with this (reserved: the general
/// settings command refuses it).
pub const BETA_PREFIX: &str = "ai_beta_";

/// The app setting that holds the user's own model for `job` (AJ-E3812's
/// per-job override): a model id, or empty for Automatic. Written only
/// through `ai_job_pick_set`, which checks the model may serve the job.
#[must_use]
pub fn pick_key(job: Job) -> String {
    format!("{PICK_PREFIX}{}", job.name())
}

/// Every per-job pick's key starts with this (reserved: the general
/// settings command refuses it).
pub const PICK_PREFIX: &str = "ai_pick_";

/// The routed job `job`'s spec (attention has none).
#[must_use]
pub fn of(job: Job) -> Option<&'static JobSpec> {
    JOBS.iter().copied().find(|spec| spec.job == job)
}

/// The routed job named `name` (its field name in the `models` section).
#[must_use]
pub fn by_name(name: &str) -> Option<&'static JobSpec> {
    JOBS.iter().copied().find(|spec| spec.job.name() == name)
}

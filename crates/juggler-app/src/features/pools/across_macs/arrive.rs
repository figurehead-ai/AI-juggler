//! R3/R4: what a message from another Mac comes to on the Mac that runs
//! its recipient. Every check runs here, through the same decision point
//! the pool's own Mac uses:
//!
//! 1. **This Mac's Fleet permission for the sender's Mac**: Control lets
//!    its pools' messages in; with View, this Mac's members are Watched
//!    there and are never messaged (R3).
//! 2. **The sender**: a session the sending Mac lists in the pool (its
//!    roster: one writer), or the person there. Anyone else is refused.
//! 3. **The recipient**: in the pool by this Mac's own reading of the
//!    owner's rules, seals included ([`super::places`]).
//! 4. **The hop limit per chain** (D-140): past it the message waits for
//!    the person, as it would on one Mac.
//! 5. **The talk rules** for the pair (or its connection), as
//!    [`juggler_core::pools::talk::decide`] reads them.
//! 6. **Waking**: only where the recipient works at Full (or a rule
//!    allows delivering), and never while the pool's delivery is stopped
//!    (`allowed(pool, deliver_to_session)`); otherwise it waits in the
//!    inbox.

use juggler_core::agent_access::{AgentAction, Decision, PoolAccess, decide};
use juggler_core::pools::Placement;
use juggler_core::pools::talk::{self, HoldReason, PoolTalk, Reach, RefuseReason, Route, Talk};
use juggler_core::storage::{MemberRef, PoolRole};
use juggler_link::Permission;

/// What a message from another Mac comes to for one recipient here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Arrival {
    /// Into the recipient's inbox; `wake` when it's woken (D-29).
    Deliver {
        /// Woken rather than left to read it next.
        wake: bool,
    },
    /// Waits for the person here, with why.
    Hold(Held),
    /// Refused, with why (the sending Mac shows the words).
    Refuse(Refused),
}

/// Why a message waits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    /// The pool's talk rules say ask first, or the recipient can only be
    /// watched until it's continued in AI Juggler.
    Talk(HoldReason),
    /// The chain reached the pool's hop limit (D-140).
    HopLimit,
}

/// Why a message is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// This Mac lets the sender's Mac view only: its members are Watched
    /// there, never messaged.
    ViewOnly,
    /// The sending Mac doesn't list the sender in the pool.
    UnknownSender,
    /// The recipient isn't in the pool, as this Mac reads it.
    NotAMember,
    /// The pool's talk rules block it.
    Talk(RefuseReason),
}

impl Refused {
    /// What the sender is told.
    #[must_use]
    pub const fn words(self) -> &'static str {
        match self {
            Self::ViewOnly => {
                "That computer lets this one view only, so its sessions can be watched but not messaged. Its user can change it in Fleet."
            }
            Self::UnknownSender => {
                "That computer doesn't know the sender as a member of this pool."
            }
            Self::NotAMember => "That session isn't in this pool any more.",
            Self::Talk(why) => why.words(),
        }
    }
}

/// The sender as the sending Mac lists it in the pool.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sender {
    /// How the pool names it (its Work item, else its session).
    pub member: MemberRef,
    /// Its role there.
    pub role: PoolRole,
}

/// One message's way in. `sender` is `None` for the person on the
/// sending Mac (their message is theirs to send: only the recipient's
/// side applies). `listed` says whether the sending Mac's roster has the
/// sender (always true for the person).
#[derive(Clone, Debug)]
pub struct Incoming<'a> {
    /// This Mac's Fleet permission for the sending Mac.
    pub grant: Permission,
    /// The sender, when an agent.
    pub sender: Option<&'a Sender>,
    /// The sending Mac lists the sender in the pool.
    pub listed: bool,
    /// The recipient's place in the pool, as this Mac reads it.
    pub recipient: Option<&'a Placement>,
    /// How the pool names the recipient on its own (its Work item, else
    /// its session): what a connection's talk rule names.
    pub anchor: &'a MemberRef,
    /// How it can be reached.
    pub reach: Reach,
    /// Agent messages in this chain so far (D-140).
    pub hops: u32,
}

/// R3/R4: decides one message for one recipient on this Mac.
#[must_use]
pub fn arrival(access: &PoolAccess, talk_rules: &PoolTalk, incoming: &Incoming<'_>) -> Arrival {
    if incoming.grant != Permission::Control {
        return Arrival::Refuse(Refused::ViewOnly);
    }
    if !incoming.listed {
        return Arrival::Refuse(Refused::UnknownSender);
    }
    let Some(recipient) = incoming.recipient else {
        return Arrival::Refuse(Refused::NotAMember);
    };
    let Some(sender) = incoming.sender else {
        // The person's message: no talk rule or hop count applies to it.
        return Arrival::Deliver { wake: false };
    };
    if incoming.hops >= access.hop_limit {
        return Arrival::Hold(Held::HopLimit);
    }
    let mut own = access.clone();
    if let Some(level) = &recipient.level {
        // D-62 decision 12: its own level replaces the pool's for it.
        own.level = Some(
            juggler_core::agent_access::AccessLevel::parse(&level.level)
                .unwrap_or(juggler_core::agent_access::AccessLevel::Read),
        );
        own.custom = level
            .custom_actions
            .split(',')
            .filter_map(AgentAction::parse)
            .collect();
    }
    let wakes = decide(
        &own,
        true,
        recipient.role == PoolRole::Observer,
        AgentAction::DeliverToSession,
        0,
        Some(incoming.hops),
    ) == Decision::Allow;
    match talk::decide(
        talk_rules,
        (&sender.member, sender.role),
        (incoming.anchor, recipient.role),
        incoming.reach,
        wakes,
        // Within one pool: no pool link is crossed.
        Route {
            linked: false,
            sealed: false,
        },
    ) {
        Talk::Deliver { wake } => Arrival::Deliver { wake },
        Talk::Hold(why) => Arrival::Hold(Held::Talk(why)),
        Talk::Refuse(why) => Arrival::Refuse(Refused::Talk(why)),
    }
}

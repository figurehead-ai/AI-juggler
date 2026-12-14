//! The smart context's pieces, for the ablation that proves each one
//! carries facts (Bot memory v2 §13's gate, AJ-E3886): the reasoning
//! questions, the keyword and phrase index over the graph, the declared
//! links the sync writes, and the topic's earlier turns; and (AJ-E3888,
//! §11's gate) Bot memory v2's own: the Patterns that count what
//! happened, and the States that hold what is so. In a build every
//! piece is always on ([`on`] is `true`); only a test, on its own thread,
//! can take one out to measure what it adds. No mode ships.

/// One piece of the smart context.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Piece {
    /// Each kind's reasoning questions, attached to the context.
    Questions,
    /// The names and memories' words in the graph's keyword and phrase
    /// index.
    Index,
    /// The links the pack declares, written at the sync (an Account's
    /// sessions, a pool's members, a session's tasks).
    Links,
    /// The conversation's topic and its earlier turns.
    Topic,
    /// What happened, counted: Patterns (and the Events under them), in
    /// the context and in a record's rank.
    Patterns,
    /// What holds: States (a project's usual Account, the user's name).
    States,
}

#[cfg(test)]
std::thread_local! {
    /// The pieces a test took out on its thread.
    static OFF: std::cell::RefCell<Vec<Piece>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Whether `piece` is on: always, in a build.
#[must_use]
pub fn on(piece: Piece) -> bool {
    #[cfg(test)]
    {
        !OFF.with(|off| off.borrow().contains(&piece))
    }
    #[cfg(not(test))]
    {
        let _ = piece;
        true
    }
}

/// The ablation (tests): exactly `pieces` off on this thread (none: all
/// on again).
#[cfg(test)]
pub fn set_off(pieces: &[Piece]) {
    OFF.with(|off| *off.borrow_mut() = pieces.to_vec());
}

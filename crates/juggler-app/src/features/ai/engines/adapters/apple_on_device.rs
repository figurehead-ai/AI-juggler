//! Apple's on-device model (the 4K row). Each example answers a gap a
//! control run proved on the gate's 0.5.70 requests (recorded with
//! `AIJ_BANK_REQUESTS` in the 0.5.72 run, answered offline): the context
//! held what the answer needed, and the model did otherwise. Written on
//! other wording than the bank's.

use super::ModelAdapter;

/// Apple's on-device model's adapter.
pub const ADAPTER: ModelAdapter = ModelAdapter {
    model_id: "apple-on-device",
    examples: &[
        // Must 18, 19 and 64: a name for a record and what matters to the
        // user, with the remember line given, were read as questions
        // (records, guide and world calls); nothing was kept. 0.5.74: with
        // the example the long-running fixture called it as kind name and
        // was refused; the kinds an alias and a focus take are named.
        "the user names a record their own way, or says what matters to them, asking nothing \u{2192} remember(kind alias or focus, about the record's handle, text their words), say what you kept.",
        // Must 53: "I cannot open" while <context> said the answer's row
        // opens the record.
        "asked to open or show a record \u{2192} name it and say its row under your answer opens it; never say you can't open it.",
        // Must 35: last month's figures per account and the user's own
        // billing rule were given; the answer said there was no
        // breakdown per client.
        "figures per client, team or person \u{2192} each account's figures in <context>, estimates as estimates; an account named for them, or billed through per <user>, is theirs.",
        // Must 79 (long-running fixture): "keeps no time of change for
        // any account" was given; the answer named a pool as the account.
        "which record of a kind changed last, when <context> says that kind keeps no time of change \u{2192} say so; never name another kind's record.",
        // Must 29 (Sam): "No report has been posted yet" was given; the
        // answer was "I didn't say anything in my last report".
        "asked what something said, when <context> says none was posted yet \u{2192} say so, and when the next can come; never as if one was sent.",
    ],
};

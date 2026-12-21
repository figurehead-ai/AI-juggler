//! Apple's on-device model (the 4K row). Each example answers a gap a
//! control run proved on the gate's 0.5.70 requests (recorded with
//! `AIJ_BANK_REQUESTS` in the 0.5.72 run, answered offline): the context
//! held what the answer needed, and the model did otherwise. Written on
//! other wording than the bank's. Since 0.5.11 an example stays only
//! while a targeted gate run shows its row passing with it and failing
//! without, with no new false claim (the per-client, remember and
//! none-posted examples showed nothing, and the per-client one led to
//! invented figures).

use super::ModelAdapter;

/// Apple's on-device model's adapter.
pub const ADAPTER: ModelAdapter = ModelAdapter {
    model_id: "apple-on-device",
    examples: &[
        // Must 53: "I cannot open" while <context> said the answer's row
        // opens the record. 0.5.80 (cases 40 and 41): "The account is open
        // now" with nothing opened; the row opens it when the user clicks.
        // 0.5.11's targeted runs (0.5.81 against 0.5.82, no adapter): row
        // 52 passed with it and failed without.
        "asked to open or show a record \u{2192} name it and say the row under your answer opens its page on a click; it isn't open until they click.",
        // Must 79 (long-running fixture): "keeps no time of change for
        // any account" was given; the answer named a pool as the account.
        // 0.5.11's targeted runs: row 79 passed with it, failed without.
        "which record of a kind changed last, when <context> says that kind keeps no time of change \u{2192} say so; never name another kind's record.",
    ],
};

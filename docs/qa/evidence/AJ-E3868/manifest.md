# Evidence manifest: AJ-E3868 (the cite check reads a name with punctuation inside its quotes)

Built 2026-12-11 on release/0.5.9 (Opus).

Finding first: in 0.5.8's final gate run the Team-pool question passed (`facts-0.5.8/verdicts.json`
#130: PASS in both blind runs; its structured check empty). The gate's own name check
(`gate_case::quoted`) has stripped a trailing `,.;:!?` since ba7b0bf0d, before that run. The live
cite check (`check.rs`, a written answer's quoted names against its cited rows) did not: “api,” was
refused as a name never read.

R1: PASS — `check::name_quoted` strips the sentence's mark inside the closing quote; the live check's
name match and its word-owner match both use it. Anything more than the mark is still a different
name.

R2: PASS — `check::tests::every_word_is_a_name_the_rows_hold_or_the_check_s_own`: "“api,” is working."
and "“api.” is working." pass for the row "api"; "“api v2,” is working." is refused. The gate's
strip keeps its own test (`gate_case`).

Checks: Bot and AI lib tests 691 passed; clippy `-D warnings`. Real-model proof: 0.5.9's full gate.

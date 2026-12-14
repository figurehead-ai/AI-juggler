# Evidence manifest: AJ-E3866 (a quoted name takes its cited row's own spelling)

Built 2026-12-11 on release/0.5.9 (Opus). From 0.5.8's gate (#133, #135, #195: "“Work” is out
of usage" for the Account "work", beside one named "Work").

R1: PASS — `agent::mend::spelled_as_rows`, called by the answer step on every kept sentence and lead
(`answer::spelled_as_cited`, the sentence's own cites resolved to their rows' titles): a quoted name
(curly, German or straight quotes; a mark inside the closing quote kept) that equals a cited row's
title only up to letter case, when exactly one cited title matches that way and none matches exactly,
is written in the row's spelling. Tests: `mend::tests::a_quoted_name_takes_its_cited_rows_spelling`
("“Work”" → "“work”" for ["work"]; left for ["work", "Work"]; "„Arbeit“" → "„arbeit“") and
`answer::tests::a_quoted_name_takes_its_cited_rows_spelling` (through the answer step: “Work” [r1]
for the Account "work" comes out “work”; citing both, it is left).

R2: PASS — a name differing in more than case ("“Works”") is left as written, for the cite check
(the same mend test).

Also (prompt version 11): every reply is told to say names "as given, untranslated"
(`prompt::german_names_tests`), the 0.5.8 probe's German finding ("arbeit → privat" for the move
"work → personal"); the instructions still fit their share in every row (`thread_tests`, at 4 096
tokens). No added model call.

Checks: `cargo nextest run -p juggler-app --lib -E 'test(/bot::/) | test(/ai::/)'` 691 passed; clippy
`-D warnings`. Real-model proof: 0.5.9's full gate (cases #133, #135, #195 on facts).

# Evidence manifest: AJ-E3869 (context lines never echoed into a reply)

Built 2026-12-11 on release/0.5.9 (Opus). From 0.5.8's gate #124 ("- caps: 2 (Personal · under its
cap, Work · near its cap) Your monatslimits are: …").

R1: PASS — the plain reply's tidy step (`agent::given::tidy`) first takes a context line's machine
form ("- kind: n (…)", a lower-case kind, a count, a bracket) off the start of a line; a line that is
only the echo is dropped when the reply says anything else.

R2: PASS — the facts stay when the reply says them in words, and an echo alone is never the whole
answer dropped (it goes to the checks as before). `given::tests::a_context_lines_echo_is_left_out`:
#124's line comes out "Your monthly caps are: …"; an echo on its own line before a sentence goes;
"- Sign the build: 2 steps (one left)" and "- notes: see below" are not echoes.

Checks: Bot and AI lib tests 691 passed; clippy `-D warnings`. Real-model proof: 0.5.9's full gate
(#124 reads clean).

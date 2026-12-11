# Evidence manifest: AJ-E3867 (no bare "(." after a cut label)

Built 2026-12-11 on release/0.5.9 (Opus). From 0.5.8's gate #211 ("You have 3 tasks: 1 ready (.
2 blocked (.").

Root cause (reproduced through the answer step): a bracket holding a list of cut session labels
("1 ready (“a · …”, “b · …”).") was read as the sentence's list (after its colon) and split at the
comma inside the brackets, leaving "1 ready (". A mark inside the closing quote left "(.)" the same
way.

R1: PASS — `agent::mend::emptied_brackets`, run first in the rebuild: a bracket left holding only gaps
and punctuation goes whole, as one gap (no list is read inside it); an end mark it held ends the
sentence after it. A bracket that keeps words keeps them ("One session (the newest) is working.").

R2: PASS — `mend::tests::a_bracket_of_cut_labels_goes_whole`: "You have 3 tasks: 1 ready (“a · …”).
2 blocked (“b · …”)." → "You have 3 tasks: 1 ready. 2 blocked.", and the list-in-brackets and
mark-inside-quote forms the same.

Checks: Bot and AI lib tests 691 passed; clippy `-D warnings`. Real-model proof: 0.5.9's full gate
(#211 reads clean).

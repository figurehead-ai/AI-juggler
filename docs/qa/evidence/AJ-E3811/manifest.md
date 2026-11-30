# Evidence manifest: AJ-E3811 (the recommendation: the best model for this Mac, Apple's first when it passes)

Rewritten 2026-11-28 on release/0.5.3 (Opus). Built in 205265182 (the pure function and its
matrix); the facts read through the OS seams, the reason's words and the feed into the router and
the Models screen came with AJ-E3802 and AJ-E3812, and this manifest's 2026-11-18 PENDING rows were
stale. The words live in `ui/src/screens/settings/ai/models-words.ts` (the Models screen's words
file), not `feed-words.ts` as the task names it.

The run: `cargo test -p juggler-app --lib -- features::ai`, 2026-11-28 (Opus; every test below
passed). Vitest: `ui/src/screens/settings/ai/models-pane.test.tsx`.

| Req | Proof (exact) | Threshold | Observed | Verdict | Date | Reviewer |
|---|---|---|---|---|---|---|
| R1 the seam reader | `engines::Registry::mac_facts` (the chip and memory from `juggler_platform::ai::machine`, the free disk from `juggler_platform::room::free_space` on the data folder's disk, Apple Intelligence from the Apple engine's last probe; unknown fails closed); `engines::tests::a_chip_the_build_doesnt_know_is_newer_than_all` | read through the OS seams, unknown fails closed | passed | PASS (test) | 2026-11-28 | Opus |
| R1 on a real Mac | the first pre-push walk (Sonnet, 2026-11-20, Dev release build 75a5aaca6), [models-1.jpg](../AJ-E3812/captures/models-1.jpg) | this Mac's facts on screen | "This Mac · M5 · 96 GB · 136 GB free", Apple Intelligence On, "96 GB · needs 8 GB"; checked by eye by Opus 2026-11-28 | PASS (walk, Opus-checked) | 2026-11-28 | Opus |
| R2 | `models::recommend_tests::every_mac_in_the_matrix_gets_its_one_answer` (8 GB and 16 GB with Apple Intelligence on; an empty or unread list still gives the built-in Apple entry; Apple narrowed to no pass falls through); `catalog_tests::a_16_gb_mac_with_apple_intelligence_sees_every_model_and_apple_is_recommended` | Apple's model first, "built in" | passed | PASS (test) | 2026-11-28 | Opus |
| R3 | the same matrix test, `fixtures/recommend-matrix.json`: exactly size plus 10 GB free fits, one byte under says "not enough disk" with the bytes needed; 8 GB says "not enough memory"; Intel gives nothing; a withdrawn model falls to the next | the most-passing model that fits, else nothing and why | passed | PASS (test) | 2026-11-28 | Opus |
| R4 | `models-words.ts` `reasonBuiltIn`, `reasonInstalled`, `reasonSmallest`, `reasonMost`; vitest `models-pane.test.tsx` "none installed: Apple's model recommended with Use it…" (the line "no download, no disk"); `python3 scripts/plain_words_lint.py` | one plain line from the facts, from the words file | passed; `plain-words-lint: OK`; on the real Mac, models-1.jpg: "Apple Intelligence is on, so it's already part of this Mac: no download, no disk." | PASS (test) | 2026-11-28 | Opus |
| R5 | `models/recommend.rs` (table-driven over the typed section, no model id in it); the matrix test calls it twice per case | the same facts and list, the same answer | passed | PASS (test) | 2026-11-28 | Opus |
| R6 | `service_tests::the_recommendation_is_the_automatic_default` (Apple Intelligence on: Bot on Apple's model, "Recommended"; off: no recommendation, Apple's card "Only"); `service::recommendation` is the one function both `service::answer_for` and the Models screen's `catalog_now` call; a list change: the matrix's withdrawn and narrowed cases | feeds Automatic and the Models screen; changes with Apple Intelligence and the list | passed | PASS (test) | 2026-11-28 | Opus |
| R6 Apple Intelligence turned off by hand on the real Mac | the Models screen's Recommended changes | as the test | not walked | walk batch (D-137, with AJ-E3802's on/off walk) | | |
| Perf: under 10 ms | `models::recommend_tests::every_answer_comes_in_under_ten_milliseconds` (every matrix Mac, a hundred times; a7d94e57d) | < 10 ms each | slowest 0.21 ms (debug build) | PASS (test) | 2026-11-28 | Opus |

Left, so the task stays IN-PROGRESS: the Apple Intelligence off walk on the real Mac (walk batch,
D-137).

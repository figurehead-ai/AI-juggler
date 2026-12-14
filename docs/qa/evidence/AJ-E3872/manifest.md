# Evidence manifest: AJ-E3872 (Bot's knowledge base: the guide and AI Juggler's features)

Step 1 built 2026-12-11 on release/0.5.9 (Opus). Found by the maintainer on 0.5.8: "How often do you
create bot reports?" was answered "There is no information…". The guide was already bundled
(`bot/tools/guide.rs`, every page by `include_str!`, cut at its headings, ranked by BM25), but only
as the `guide` tool the model had to choose to call.

R1: PARTIAL — the guide is bundled at build time and cut by heading with its own index (it was);
world-model `guide` nodes and a FAQ are not built yet.

R2: PARTIAL — the reports topic's live facts (times, triggers) are reached by the maintainer's own
words: `topics_matched("How often do you create bot reports?")` and "When do Bot reports come?" now
match `reports` (`about::tests`). Features as world-model nodes are still to come.
2026-12-12 (df1750633): features as world-model nodes read live, `bot/features.rs`: Bot reports,
watches, usage readings, the progress note (`features::tests::{the_reports_node_reads_its_schedule_live,the_feature_nodes_say_their_settings}`).
Still PARTIAL: the Floor, cleanup, alerts and the Notification Centre, backups, AI models and
notification settings have no node yet.

R3: PASS (the guide part) — `guide::passage` puts the guide's passage into every call's smart
context when the guide is sure of it (the question names its page, its title or its heading:
`PAGE_FIRST`), after the live facts and saying that a fact about this user wins where they differ;
at most 400 characters, markdown and links read as plain words. `a_sure_question_brings_its_passage`
("How do I make a watch?" → Watches; none for "thx", "what is 3+5", "Recommend a good book.") and
`the_smart_context_carries_the_passage` (Bot's own smart context read, the passage last).

R3b: PASS (the coordinator's follow-up: questions that name no title) — every page carries the
questions people ask of it (a hidden `<!-- asks: … -->` line under its title, never part of a
passage), and the question's own embedding (the one the smart context already makes) is held
against them (`meaning::of`, the pages' words embedded once in a call of their own). Matching a
question against passages or headings was tried first and failed on Apple's embedding (2 of 8 right,
"tell me a joke" above real questions). Calibrated on 16 questions written before the pages'
questions (`guide_meaning_calibrates`, real helper): at a margin of +0.05 a page's passage comes
for 7 of 16, none wrong (right pages +0.054 to +0.248; nearest wrong +0.040; small talk at most
+0.027). Below that, "Guide pages that may help" offers the nearest three within -0.08, each with
its opening sentence, plus the page the words name, for the model to read with `guide` or leave:
the wanted page is among them for 12 of 16. Within a page reached by meaning, a section headed by
the question's own kind of verb wins ("Add an app"). An aside turn gets no pages offered, but keeps
a sure passage (a how-to reads as an aside). A passage goes first in the world section after the
vet step (a droppable section keeps its first lines; before the vet step it shifted the vet lines'
places, and the vet step dropped it). Tests: `a_question_naming_no_title_reaches_its_page_by_meaning`
(the three, with their calibrated values), `every_page_has_its_questions_and_never_shows_them`,
`the_passage_goes_first`.

With the real model in the loop (`real_model_loop_tests`, `AIJ_LOOP_ONLY`, Apple's on-device
model, 2026-12-11): "How do I add another Claude profile?" is answered from Accounts › Add an app
(10.3 s); "what happens when an account runs out?" says you can carry a conversation over by
switching accounts (8.6 s), though not the limits side; "can work move to my other account
automatically?" is still wrong (5.2 s: its nearest pages are What's open, Pools, What AI Juggler
touches and Moves; Switch account, which says AI Juggler never switches for you, isn't among them).
Left for step 6's persona cases. "thx" and "tell me a joke" carried no guide line.

The anchor round after (the coordinator: users' own words, three pages at most): switching and
usage-and-limits took the persona bank's phrasings ("switch when limits hit", "keep this going on
personal", "can i keep going with chatgpt instead", "why did claude stop talking to me", "will i get
charged more"); pools.md says nothing of moving accounts, so it took none. A may-help line holds
three pages, the page the words name taking the last place. On the real model again: the profile
question right (10.6 s); "an account runs out" right on carrying it over and Switch account (7.9
s); "move automatically" now offered Switch account and says a conversation can be carried over,
but hedges "I cannot confirm" instead of "AI Juggler never switches for you" (4.8 s). The two
account questions, the profile question, "thx" and "tell me a joke" are must-pass items 46 to 50.
These two questions are no longer held out of the calibration.

R4 (2026-12-14, release/0.5.10, Opus): the places a teaching answer names are in-app links, by id.

| R | Verdict | Proof |
|---|---|---|
| R4 | PASS | `ui/src/lib/bot-places.test.ts` (9): a Settings path opens its pane and section by the key Settings' own links take (`targetOf`), as far as Settings has it ("Settings › Accounts › Add an app" links "Settings › Accounts"); System Settings, unknown paths and plain mentions stay words; a quoted guide title with its section, "the guide's <title>" and a heading found on one page only link `guide:<page>#<anchor>`, only in an answer that speaks of the guide; every page of the list links. `ui/src/components/bot/bot-place-links.test.tsx` (3): through the shell's `BotNavProvider`, a click sends `aij:open-settings` with `usage-readings`, and the guide route gets `{kind: "guide", id: "accounts#add-an-app"}`; the words are unchanged; nothing links in an answer naming nothing the app has. Rust: `trust::guide_pages::tests::{every_page_has_its_title_and_its_sections_their_anchors,anchors_follow_the_repository_s_rule,guide_pages_ts_is_written}` and `trust::tests::a_guide_section_opens_only_for_a_known_page_and_a_plain_anchor` (every bundled page and each section's anchor opens; an unknown page doesn't). Gallery `_gallery/99-bot-place-links/teach-{dark,light}-1280.png`, checked by eye; `bot-gallery.spec.ts` › teach holds both links' targets. |


R5: PASS — the passage comes from the smart context on every engine, whether or not a tool runs.

R6: PASS — `every_page_is_found_by_its_title`: "Tell me about <title>" finds each of the 34 pages
first. It found three faults, fixed: "settings" was read as "sett" (the page's "-ing" taken off
after its plural), "AI Juggler" named the AI models page, and a title said word for word counted for
nothing ("This Mac" went to Fleet, "Switch account" to Accounts).

R7: PASS (a report, as asked) — `scripts/guide_staleness.py`, in verify-static and as `just
guide-staleness`, with a selftest: it flags a "Settings › A › B" path no pane, section, row or group
in the app is called any more (macOS's System Settings aside), and a page whose code (a `covers:`
line, else the feature folder of its name) changed in later commits than the page. Its first run
found two stale paths, fixed in this step: bot.md's learning switch ("Learn from how you use AI
Juggler", below the memory list, just above What Bot noticed) and switching.md's "Context packs &
secrets" (now "Handovers and keys"). The six pages whose code changed after them were read against
their code and brought up to date (b9fe1b55c: bot, watches, projects, tasks; pools and processes had
no user-facing change), and the report now compares the code at the page's commit with HEAD, tests
aside: 0 flags.

R8: the persona cases — in 0.5.9's gate (step 6), on the Mac's own model, judged by facts.

Tests: Bot, AI, reports and learning lib tests, 800 passed; clippy clean.

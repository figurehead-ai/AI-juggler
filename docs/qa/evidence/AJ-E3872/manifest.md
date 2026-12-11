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

R3: PASS (the guide part) — `guide::passage` puts the guide's passage into every call's smart
context when the guide is sure of it (the question names its page, its title or its heading:
`PAGE_FIRST`), after the live facts and saying that a fact about this user wins where they differ;
at most 400 characters, markdown and links read as plain words. `a_sure_question_brings_its_passage`
("How do I make a watch?" → Watches; none for "thx", "what is 3+5", "Recommend a good book.") and
`the_smart_context_carries_the_passage` (Bot's own smart context read, the passage last).

R4: TODO — in-app links to the guide page or the settings page.

R5: PASS — the passage comes from the smart context on every engine, whether or not a tool runs.

R6: PASS — `every_page_is_found_by_its_title`: "Tell me about <title>" finds each of the 34 pages
first. It found three faults, fixed: "settings" was read as "sett" (the page's "-ing" taken off
after its plural), "AI Juggler" named the AI models page, and a title said word for word counted for
nothing ("This Mac" went to Fleet, "Switch account" to Accounts).

R7: PASS (a report, as asked) — `scripts/guide_staleness.py`, in verify-static and as `just
guide-staleness`, with a selftest: it flags a "Settings › A › B" path no pane, section, row or group
in the app is called any more (macOS's System Settings aside), and a page whose code (a `covers:`
line, else the feature folder of its name) changed in later commits than the page. Its first run
found two stale paths, fixed in this step: bot.md's learning switch (now at the top of What Bot
remembers, "Learn from how you use AI Juggler") and switching.md's "Context packs & secrets" (now
"Handovers and keys"). Left to read: bot, pools, processes, projects, tasks and watches pages, whose
code changed after them.

R8: the persona cases — in 0.5.9's gate (step 6), on the Mac's own model, judged by facts.

Tests: Bot, AI, reports and learning lib tests, 800 passed; clippy clean.

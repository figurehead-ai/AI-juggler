# Evidence manifest — AJ-E3834

Task: `docs/tasks/E38-chat.md` AJ-E3834. Bot's panel has two modes, docked and overlay, with a pin to switch, and the default follows the room left. Built with AJ-E2114 to the approved mock (2026-11-30). Captures are AJ-E2114's (`../AJ-E2114/captures/`).

| Req | Result | Evidence | Walked |
|---|---|---|---|
| R1 | PASS (test + gallery) | Docked is today's panel beside the page, reflowing it, with the page's own layout deciding its column (AJ-E2114 R1). `bot-docking.test.tsx` ("with room, docked"); `captures/session-bot-docked-1440-*.jpg` | gallery |
| R2 | PASS (test + gallery) | Overlay floats over the page with a soft shadow, inset 8 px and rounded, with no dimming and no reflow: the page keeps its column under it. Esc or a press outside closes it; Bot's own icon toggles it (`bot-docking.test.tsx`; `captures/session-bot-floating-1280-*.jpg`). The 1100 px window rule and its dimmed sheet are gone; the room rule replaces them | gallery |
| R3 | PASS (test + gallery) | The pin in Bot's header: pressed means docked. Its tooltip says what a press does ("Float Bot over the page" / "Keep Bot beside the page"); `aria-pressed` | gallery |
| R4 | PASS (test) | Docked while the page keeps at least 640 px beside Bot (`dockingFor`, `DOCK_ROOM`), measured on the room Bot and the page share, before paint. The pin's choice is remembered (`aij.bot.dock`) and wins. The review's note: the first time Bot floats by itself, a hint at the pin, "Pin to keep Bot beside the page.", is shown once (`aij.bot.pinHint`) | — |
| R5 | PASS (test) | One panel, two placements: the conversation, its draft and its place are the store's, so switching modes loses nothing (`bot-docking.test.tsx`, "switching modes keeps the conversation's draft") | — |
| R6 | PASS (test + axe) | Floating, Bot is a non-modal dialog (`role="dialog"`, `aria-modal="false"`, labelled "Bot"). Focus moves to its question box on open (the store's focusKey) and back to Bot's icon on close (D-136, unchanged). Bot's × has a visible focus ring. There's no slide. axe 0 critical/serious in both modes, both themes (`side-panels-gallery.spec.ts`) | gallery |
| R7 | PASS (tests) | The default by room, the pin, Esc and a press outside, the state kept across modes, the remembered pick, the hint once (`bot-docking.test.tsx`, 6 tests; gallery 1280 and 1024) | — |

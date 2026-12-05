# E36 — Calm attention: only what needs you is loud, on every screen (0.5, D-117)

> Source: the maintainer, 2026-11-14, on Home and the rail: they "look like
> a Christmas tree… if users feel everything is a disaster then nothing is
> a disaster". On the round-2 mock: "calm it even more… subheadings and
> borders… more subtle but still readable", and "app icons different color
> tones, so those that have alerts and need attention are brighter… or
> those that are selected". Approving it: "Yes that is good, but don't lose
> the collapsable sections and subagent and session collapsables… I don't
> see them in your designs". On scope: "0.5 should revamp every screen we
> have with this new calm model." Ruled as D-117.
>
> The research (ISA-101, ISA-18.2, EEMUA 191, alarm fatigue, calm
> technology), the audit of today's Home and rail, and the proposal with
> every token and contrast number are in
> [`docs/research/calm-attention/`](../research/calm-attention/). The
> round-2 mock's captures: `docs/qa/evidence/AJ-E3601/mock-r2-{dark,light}.png`.
>
> **The rule this epic builds.** Every fact stays on screen; only its
> loudness changes. Four levels, read from one place (`attentionLevel()`):
> - **L3 Broken:** red, a glyph, at most one tinted block per area.
> - **L2 Needs you:** an amber word and dot, no fills; an inferred
>   ("probably") state draws a hollow ring.
> - **L1 Note:** a quiet glyph beside neutral text.
> - **L0 Calm:** the grey hierarchy (ink, ink-2, section, muted, faint).
>
> Each need is loud **once per area**. One filled primary button per view.
> Nothing loops (0.4.5's `.dot-live` three-iteration rule and
> `idle.spec.ts` stay). Round 2's look: section labels in
> `--color-section`, no card borders, no row dividers, filled controls,
> ghost secondary buttons, App icons muted at rest and in full colour at
> L2/L3, when selected or current, and on hover or focus.
>
> **Every collapsible stays** (D-117 point 3): the rail's sections, App and
> profile group headers, session rows that unfold their subagents, and
> every other disclosure. Chevrons stay, muted at rest, always visible on
> hover and focus, operable from the keyboard. A screen pass that loses one
> fails.
>
> **The screen pass** (AJ-E3604…AJ-E3616; Home's is AJ-E3701). Every screen
> task carries these requirements, in this order, and adds its own after
> them:
> 1. An audit of the screen's loud elements against the budget (the
>    audit's table form: element, condition, kind, loud or not, what it
>    repeats), written before any change.
> 2. The calm pass: tokens, levels and round 2's look applied, every
>    collapsible and chevron kept.
> 3. The attention-budget test (AJ-E3601) extended to the screen's
>    fixtures.
> 4. Contrast and axe, both themes.
> 5. A Sonnet persona glance (5 s and 10 s) and walk by hand, its verdicts
>    checked by Opus before they're recorded.
> 6. The design-quality critique (PRINCIPLES' reviewer checklist, ≥ 4 on
>    every line).
> 7. Before and after captures on the review page, each with a note on
>    what changed.
>
> **Order.** AJ-E3601 and AJ-E3602 first; then Home's new layout
> (AJ-E3701, which carries Home's calm pass); then the rail and the
> screens by traffic ([0.5-order.md](../plan/0.5-order.md) batch 5);
> AJ-E3617 closes the epic before the 0.5 Stable.

### AJ-E3601 The calm foundation: tokens, attentionLevel(), the OS settings, the beta-only classic flag and the validation kit | Status: IN-PROGRESS (2026-11-28: R1, R2, R4–R7 and R9 pass; R3 superseded by PAT-COLOR-4, its replacement passing (ee26b18fd removed the last words saying App icons are muted); R8's baseline glance run on 0.5.3 and the Increase Contrast captures left for the walk batch (D-137): docs/qa/evidence/AJ-E3601/manifest.md) | Priority P0 | Effort L | Depends: —
**Goal**: One source for how loud anything is, the tokens that draw it, and the tests that keep the noise from growing back.
**User story**: As someone with eight sessions on three Apps, I see at a glance the two things that need me, because nothing else on screen is shouting.
**UI**: yes
**Usability reasoning** (Opus, 2026-11-28, written down for the 0.5.3 release gate and re-checked against the built tokens, attentionLevel() and the OS settings; the walk batch re-checks it on screen):
(1) Everyone who opens AI Juggler: they expect the screen to be quiet when nothing needs them, and the one thing that does to stand out. No name or icon of its own: it is the look of every screen.
(2) A newcomer sees four levels told apart by words and marks, never by colour alone (PAT-COLOR-5): a count's mark for what needs you, "To review" for what finished, plain rows for the rest. App icons in full colour, their state in the dot, the words and the order (PAT-COLOR-4). Nothing to choose or download.
(3) Value: the one thing that needs you is found at a glance across the rail, Home and the header, because each need is loud once per area (D-117). It lives in one place, `attentionLevel()` and the tokens, so no screen invents its own loudness.
(4) Empty: nothing needs you, so nothing is loud, and the rail and Home say so in plain words. The hidden classic flag is for comparison only and never offered (Beta only, R5).
(5) None: it follows macOS's own Increase Contrast and Reduce Motion, read with no prompt.
(6) Watch for a muted or faded App icon reading as "closed" or "broken" (removed by PAT-COLOR-4); an amber fill behind words (COL-5); a level that a colour-blind person can't tell (every level has its word or mark).
**Requirements**:
1. `attentionLevel(item): 0 | 1 | 2 | 3` SHALL live in `ui/src/lib/attention.ts`, beside `attentionWords`, and be the one source the rail, Home, the bell, the tray and the legend read. It is fed by the item's need, state, "probably" flag, runway, This Mac's pressure and notices, with no per-tool branch (the architecture standard). The mapping is the proposal's §(a) table: L3 for stopped with an error or crashed, a limit with no Account that has room, an Account out while a session runs on it, a failed or rolled-back switch, degraded readings, critical memory pressure; L2 for asks you, probably asks you, probably stuck, a limit with somewhere to continue, cut off, a sign-in an App's sessions need, a budget cap hit, an agent's message waiting, ≤ 10 % left on a live session, warning pressure; L1 for done and to review, low runway no live session depends on, leftovers, an update, not measured, renewal within 7 days, kept alive or paused, uncommitted files; L0 for the rest.
2. The tokens SHALL be added to `ui/src/styles.css` under the names agreed with the 0.4 line (which reuses them for 0.4.6's pools): `--color-section`, `--color-fill`, `--tone-saturate`, `--tone-opacity`, `--color-divider`, `--color-count` / `--color-count-ink`, `--color-count-alarm` and its ink, `--level-3`, `--level-2`, `--level-1-done`, `--level-1-live`; the dark status colours retuned to the proposal's §(c) values (danger `#ff8578`, warning `#e8b25a`, live `#7bbfcc`, success `#79c3a0`, danger-soft `#ff857824`), light unchanged; the body's radial washes and the logo glow removed.
3. Superseded by PAT-COLOR-4 (AJ-E1550 requirement 5, a8b428be7, 2026-11-23: greyed App icons looked broken): App icons are always in full colour; `.app-tone` stays only as a marker class on the image `AppIcon` renders and on the `ProfileBadge` dot, with no filter, and state is the dot, the words and the order. Nothing is baked into assets (the run-time icons ruling). (rewritten 2026-11-28: was "muted at rest, full colour at L2/L3, when selected or current, and on hover or focus")
4. macOS Increase Contrast (`prefers-contrast: more`) SHALL raise dividers to hairline and hairline to faint, turn ghost buttons into bordered ones; Reduce Motion SHALL turn off the 600 ms entry fade. (rewritten 2026-11-28: the `saturate(.5)` App icons and the tone transition are superseded by PAT-COLOR-4, App icons always in full colour) No setting of AI Juggler's own.
5. A hidden `aij.attention=classic` flag (localStorage, read in a try/catch) SHALL restore the 0.4 look for side-by-side walks during the 0.5 beta only: no Settings UI, no baselines, and a test that fails once the version is a 0.5 Stable while the flag's code is still present (AJ-E3617 removes it).
6. The attention-budget test SHALL exist (`ui/tests/visual/attention-budget.spec.ts`), on the `allStatuses`, a typical and a flood fixture, per area, both themes, reading computed styles: (i) warning- or danger-painted elements ≤ the distinct L2/L3 items plus the Needs you count; (ii) no amber fill; (iii) ≤ 1 `danger-soft` block; (iv) exactly one filled accent button per view; (v) no infinite animation (`document.getAnimations()`); (vi) every row's `data-level` equals `attentionLevel()`; (vii) every chevron of a collapsible present and visible on hover and focus. Each screen task adds its fixtures to it.
7. The colourfulness metric SHALL be a script in the repo (`scripts/qa/colourfulness.py`, Hasler–Süsstrunk M and the loud-pixel share per area), run on the gallery captures with the proposal's §(f) targets (rail loud ≤ 1.5 %, main loud ≤ 1.2 %, rail M ≤ main M + 1, the all-clear captures unchanged).
8. The glance test (5 s and 10 s, both themes; "How many things need you? Which first? Is anything broken? What is running fine?") and the colour-vision simulation (protan, deutan, tritan; L2 and L3 told apart by shape) SHALL be written as a reusable walk sheet in `docs/qa/0.5-walks/calm-glance.md`, with the 0.5.3 build as the baseline run (the classic flag's look only beside it, while AJ-E3617 hasn't removed it). (rewritten 2026-11-28: "today's build" of 2026-11-14 is gone; the baseline is run on 0.5.3)
9. Contrast SHALL be gated: `ui/tests/visual/contrast.spec.ts` gains the count-badge pairs, `--color-section`, and an APCA check in dark (warning ≥ Lc 60, danger ≥ Lc 52 on every surface); the `lib/mark-hues` tests re-run against the new status hues (ΔE ≥ 0.12).
**UI/UX reasoning**: ISA-101's grey baseline and ISA-18.2's priority by consequence and time to respond (research §2); preattentive pop-out needs a unique feature (research §1.4); WCAG 1.4.1 (never colour alone: the word, glyph and shape carry every level); PRINCIPLES §7 (a colour hierarchy, not one grey band) and §9 (one primary action).
**Performance budget**: `attentionLevel()` ≤ 0.05 ms per item (10,000 items in ≤ 500 ms in vitest); the tone change ≤ 150 ms; no added layout or paint at rest (`idle.spec.ts` stays green).
**Quality gates**: verify-static; the new vitest table covers every row of the proposal's §(a) mapping; contrast.spec and axe green in both themes; the attention-budget test green on its three fixtures; `idle.spec.ts` green.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E3601/manifest.md`, R1–R9; the colourfulness report before and after on the gallery's Home and rail captures; the glance sheet's baseline run on the 0.5.3 build (Sonnet, verdicts checked by Opus).
**Visual testing**: the gallery's Home, rail and status states at 1024 and 1280, both themes, with and without Increase Contrast; the classic flag's captures only on the review page, never as baselines.
**Files to touch**: `ui/src/lib/attention.ts`, `ui/src/styles.css`, `ui/src/components/AppIcon.tsx`, `ui/src/components/ProfileBadge.tsx`, `ui/src/components/RailHeader.tsx`, `ui/src/lib/mark-hues.ts`, `ui/tests/visual/attention-budget.spec.ts` (new), `ui/tests/visual/contrast.spec.ts`, `ui/tests/visual/fixtures/`, `scripts/qa/colourfulness.py` (new), `docs/qa/0.5-walks/calm-glance.md` (new).
**Research basis**: `docs/research/calm-attention/proposal.md` §(a)–(c2), §(f); `audit.md` §1 (root causes) and §6 (the count); `research.md` §§1–3.
**Handover note**: another session may already be editing `ui/src/styles.css` and an `attention-tokens` test on `release/0.5`: read the tree and its log first, build on what is there, and never commit its files (`git commit -- <paths>`). The level is computed in the UI from data the backend already sends; if a fact is missing, add it to the read model, not a tool check in the UI. Keep `.dot-live` at three iterations; the proposal's "remove it" is replaced by 0.4.5's rule. Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: the walk batch (R8).

### AJ-E3602 One count of what needs you: L2 and L3, in the rail, the bell, the title and the tray | Status: DONE (2026-11-30: R1–R6 PASS, `docs/qa/evidence/AJ-E3602/manifest.md`; R1's tray and badge by its Rust tests on 0346830c2; R3 amended to the approved mock) | Priority P0 | Effort S | Depends: AJ-E3601
**Goal**: The number that says "things waiting on you" means exactly that, and agrees everywhere.
**User story**: As someone glancing at the bell, the number is how many things wait on me, not how many I could look at.
**UI**: yes
**Usability reasoning** (Opus, 2026-11-30, for what this batch adds: the flood heads in Needs you, Home's title in a flood, the count in the window's title; the walk batch re-checks it on screen):
(1) Someone running many agents at once who glances at the rail, Home or the window list (⌘`, Mission Control, the Window menu) to learn how many things wait on them. The words are the ones they already know: "Needs you", "need you", the same kinds as the rows ("ask you", "probably stuck", "limit reached").
(2) A newcomer with five or fewer needs sees nothing new: one number everywhere, and the window's title reads "AI Juggler · Home — 3 need you". Past five, Needs you shows a short head over each kind ("6 ask you") with the rows under it, and anything that broke sits first, on its own. Home's title says the same in a line: "7 need you: 1 stopped with an error, 6 ask". There is nothing to choose, set up or download.
(3) Value: in a flood the user sees its shape (most of it asks, one thing broke) without reading every row, and the broken thing comes first (ISA-18.2's flood handling). The window's title gives the bell's number outside the window. Nothing is repeated: the heads are words over rows the list already had, and the title carries the bell's own number.
(4) With nothing waiting there are no heads and no count in the title ("AI Juggler · Home"). With five or fewer, the list is as before.
(5) None: no OS prompt. The window's title is set as before, with no permission.
(6) Watch for: a head read as a row you can click (it is words only, never a stop for the keys, as "To review" is); "6 need you: 6 ask" reading as repeated words when one kind is all there is (it stays, so the title always names the kinds); a count in the window's title read as unread mail (it is the bell's number, in the bell's words).
**Requirements**:
1. The rail's Needs you count, the bell, Home's title and pinned zone, the window title and the tray SHALL count L2 and L3 items only, each once (D-117 point 5), from `attentionLevel()`.
2. "Done, review it" items (L1) SHALL stay listed at the end of Needs you under a faint "To review" label and not be counted; Home's counts line names them ("1 to review").
3. A count SHALL take the colour of the highest level it holds: neutral (`--color-count`) at L0–L2, with an amber mark for L2 on the rail's and the pinned zone's counts, and red (`--color-count-alarm`) only when it holds an L3 item. The bell's badge stays neutral at L2, with no dot, as the approved calm mock and the audit's H4 draw it. (Amended 2026-11-30 to the approved mock-up, which the build follows, from "an amber dot for L2" on every count. Opus's design call, recorded per decide-by-the-goal.)
4. In Open now, a session that needs you SHALL keep its place and its word, drawn as an amber dot with the word in normal ink; the loud copy is its Needs you row (D-47 point 2 as amended by D-117).
5. The flood rule SHALL apply: past 5 open L2/L3 items, Needs you groups them by kind ("4 ask you · 2 probably stuck · 1 limit reached") with amber on the group heads only, L3 items never grouped away; Home's title says the same.
6. `ui/src/count-agreement.test.tsx` SHALL prove the numbers agree on the `allStatuses` and flood fixtures, reviews included and excluded.
**UI/UX reasoning**: "one queue, one badge" (deep/11 §1.1, AJ-E3104); ISA-18.2's flood handling; NN/g on notification badges (a count that includes non-actionable items trains users to ignore it).
**Performance budget**: the count recomputes in ≤ 1 ms for 500 items; no extra IPC.
**Quality gates**: verify-static; the count-agreement test; the attention-budget test's count assertions.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E3602/manifest.md`, R1–R6; captures of the rail, bell and Home title with 3 needs and 1 review, and with the flood fixture.
**Visual testing**: the bell at L0, L2 and L3; Needs you with reviews; the flood fixture; both themes, 1280 and 1024.
**Files to touch**: `ui/src/lib/attention.ts`, `ui/src/components/NotificationBell.tsx`, `ui/src/components/RailSections.tsx`, `ui/src/components/PlaceBoardParts.tsx`, `ui/src/screens/Home.tsx`, `crates/juggler-app/src/features/notifications/tray.rs`, `ui/src/count-agreement.test.tsx`.
**Research basis**: `docs/research/calm-attention/proposal.md` §(a) rules 4–5, §(d) "The one change that needs a ruling"; D-47; D-117 point 5.
**Handover note**: the tray reads its count in Rust; compute the level there from the same rules (one table, tested against the TypeScript one with a shared fixture) rather than a second mapping that can drift.

### AJ-E3603 The rail and the header, calm | Status: IN-PROGRESS (2026-11-28: R1–R5 (R5: the L3 rows), R7 and R9 pass; ← and → fold and unfold every collapsible in the rail; R6's persona walk and R8's before and after captures left for the walk batch (D-137); the list renumbered 2026-11-28, so the legend is R9) | Priority P0 | Effort M | Depends: AJ-E3601, AJ-E3602
**Goal**: The rail is calmer than the content, and the header spends no colour on chrome.
**User story**: As someone with the rail open all day, I see my sessions in quiet rows and only the ones that need me stand out.
**Requirements**:
1. An audit of the rail's and the header's loud elements against the budget (the audit's R and H rows refreshed on the current tree), before any change.
2. The calm pass on the rail and the header: section labels in `--color-section`; Open now and every section head without icon or cyan; no row left edge in the App colour; a 6 px App dot on rows; Working a static calm dot; the ↗, pin and drag handle on hover, focus or the selected row; row titles medium ink-2 (selected and Needs you rows semibold ink); the rail-foot New session neutral; the clean-up control a ghost button; the avatar neutral; one hairline between the rail and the main area. Every collapsible kept: Needs you, Open now, Inactive apps, Recent, App and profile group headers, session rows that unfold subagents, the folded rail's groups; each chevron muted at rest, visible on hover and focus, and operable with the keyboard (Enter, Space, ← and →).
3. The attention-budget test SHALL cover the rail and the header on its three fixtures.
4. Contrast and axe, both themes, every rail density (Comfortable, Compact, Minimal).
5. (Added 2026-11-19, the coordinating session's check of the Models screen captures.) The rail's L3 rows ("✕ Stopped with an error" and the like) SHALL follow the same budget on every page, Settings included: one quiet mark per need, never a whole line of loud text; the rail-and-header budget test SHALL include an L3-heavy fixture.
6. A Sonnet persona glance and walk by hand (the vibe-coder with 8 sessions on 3 Apps, a newcomer with 1 App, a heavy day with 14 open, 7 needs and a crash), verified by Opus.
7. The design-quality critique.
8. Before and after captures on the review page, each with what changed.
9. The legend (`LegendPopover`, `indicator.tsx`) SHALL describe the four levels and drop "a row's left edge is its app's colour".
**UI/UX reasoning**: the rail is periphery (calm technology, research §4); Linear's dimmer sidebar; PRINCIPLES §5 (say a thing once) and D-69 (one colour, its App's dot).
**Performance budget**: no new render on hover beyond the hovered row; rail scroll at 60 fps with 50 rows.
**Quality gates**: verify-static; the rail's existing keyboard, drag and order tests green; the attention-budget test.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E3603/manifest.md`, R1–R9; the colourfulness report on the rail captures (rail M ≤ main M + 1).
**Visual testing**: the rail in all three densities, folded and open, App, Project and Account lenses, all-clear, typical and flood, both themes, 1024 and 1280.
**Files to touch**: `ui/src/components/RailSections.tsx`, `rail-groups.tsx`, `RailFolded.tsx`, `RailHeader.tsx`, `PlaceBoardParts.tsx`, `PlaceHeader.tsx`, `row/SessionRow.tsx`, `AppHeader.tsx`, `MainNav.tsx`, `UserMenu.tsx`, `LegendPopover.tsx`, `ui/src/lib/rail-items.ts`.
**Research basis**: `docs/research/calm-attention/audit.md` §§3–4 (the rail and header inventory); `proposal.md` §(c2), §(d) rows R1–R33 and H1–H6.
**Handover note**: the maintainer could not see the chevrons in the round-2 mock; the captures on the review page must show each collapsible with its chevron, at rest and on hover. Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: the walk batch.

### AJ-E3604 Projects, calm: the Projects screen and the project page | Status: IN-PROGRESS (2026-11-30: R1–R4, R6 and R7 PASS, `docs/qa/evidence/AJ-E3604/manifest.md`; R5, the persona glance and walk, is the release walk batch's, D-137) | Priority P0 | Effort M | Depends: AJ-E3601, AJ-E3603
**Goal**: Projects shows where work is happening, with only the projects that need you standing out.
**User story**: As someone with twelve projects, I find the one with a stuck session at a glance.
**UI**: yes
**Usability reasoning** (Opus, 2026-11-30, written before the calm pass; re-checked against the built screen in the manifest's R6):
(1) Someone with several projects who wants to know where work is happening and which project needs them: Projects opens from the top bar, ⌘K and a project page's crumb; a project's page from its row, the rail's project lens, ⌘K and a session's crumb. They expect every project in one list, the most recently worked first, with only the one that has a stuck, asking or failed session standing out; on a project's page, its state once in its header, then what is open there, its checkout and who works there. Names, icons, columns and tabs stay; nothing new to learn.
(2) Projects: "Projects", "12 projects, the most recently worked first.", the search and New project (the view's one filled button). Each row: the project's mark, name, folder and when it was last worked; under Needs you, "Nothing waiting" in muted words, or the most pressing need said once at its level (the amber dot and "1 stuck" or "1 asks you" at L2, the red ✕ and "1 failed" at L3) with the rest after it in quiet words ("· 1 to review"); work to review alone is a note (a quiet ✓ and muted words). Sessions ("5 sessions · 2 open", a still teal dot while one works, never a pulse), Tasks and Tokens this week as plain facts; a folder that moved is a note on its row (its page says it with Relocate…). The column heads are quiet labels without a rule, the rows apart by space. A project's page: its mark and name, the same needs line as its row, "2 working" in neutral words with the still teal dot; the facts line (folder, branch, ahead or behind, "15 files not committed", "1 rules file differs") in quiet words, each a door. Overview: the four tiles, Activity, Who did the work, Open sessions, The checkout (files not committed, sessions sharing the checkout and a rules file that differs are notes: a quiet glyph, ink words, the kit's button), Apps (launch rows on their tone without an outline; Usual a neutral tag; "% left" amber only when an App that low has live work, the level in the words), Agents, How this work travelled and Checkouts, with no rules between rows and no dashed boxes. Nothing to download.
(3) Value: twelve projects in one look with only what needs you loud, so the stuck one is found without reading every row; on the page, a checkout's notes read as facts to act on when convenient, not alarms. It repeats no other surface: the rail's Needs you raises a need while it is fresh and Home pins it; Projects says where it is; the project page is the detail.
(4) Loading: rows shaped like the list ("Still loading…" after 3 s), the shell's banner with Retry if the read never answers. Empty: "No projects yet. A project appears when a session runs in its folder." with New project…, without a dashed box; a search that finds nothing says so; a project with no sessions: "Nothing started from AI Juggler here yet" (or what would appear) with Start first session; a project's Usage with no usage says so in a line, without a dashed box; a folder that moved: the page's banner with Relocate… on every tab.
(5) None: it reads the app's own lists and git's state of the project's folder; Open in Finder or the editor and Compare… are the user's own clicks.
(6) Watch for: a need no longer a coloured pill (its mark and words, loud once per row; "to review" a quiet ✓); "2 working" no longer a teal pill and the working dot no longer pulsing; "files not committed" and "rules differ" no longer amber (notes: nothing is lost while they wait; the words and the doors stay); the Usual tag no longer violet; the rules under the column heads and between rows gone; "folder missing" no longer red on the row (the page's banner keeps its red ✕ and Relocate…).
**Requirements**:
1. An audit of the loud elements on the Projects screen and the project page (its header chips, tabs and lists) against the budget.
2. The calm pass: project state glyphs muted at L0–L1, amber or red only at L2–L3; the project's colour ring replaced by a neutral count; related lists without borders or dividers; one filled primary per view. Every collapsible kept (project groups, the sessions list's App groups and subagent rows), chevrons as D-117 point 3.
3. The attention-budget test extended to the Projects fixtures.
4. Contrast and axe, both themes.
5. A Sonnet persona glance and walk by hand, verified by Opus.
6. The design-quality critique.
7. Before and after captures on the review page, each with what changed.
**UI/UX reasoning**: PRINCIPLES §11 (active first) and §12 (every object has a door); the budget's one loud mark per fact per area.
**Performance budget**: no regression on the Projects screen's first paint (the gallery's timing).
**Quality gates**: verify-static; the attention-budget test; the projects screen tests.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E3604/manifest.md`, R1–R7.
**Visual testing**: Projects and a project page, typical and busy fixtures, both themes, 1024 and 1280.
**Files to touch**: `ui/src/screens/projects/`, `ui/src/pages/ProjectPage.tsx`, `ui/src/pages/project/`, `ui/src/components/RelatedList.tsx`.
**Research basis**: `docs/research/calm-attention/proposal.md` §(b), §(g) phase C.
**Handover note**: Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: the walk batch.

### AJ-E3605 Pools, calm, on 0.4.6's calm pool redesign | Status: IN-PROGRESS (2026-11-30: R1–R4, R6 and R7 PASS on the redesign merged with v0.4.6, `docs/qa/evidence/AJ-E3605/manifest.md`; R5, the persona glance and walk, is the release walk batch's, D-137) | Priority P0 | Effort M | Depends: AJ-E3601, AJ-E3603, 0.4.6's calm pool redesign merged into release/0.5
**Goal**: Pools reads as one calm system with the rest of the app, built on the redesign the 0.4 line ships.
**User story**: As someone running a pool of four agents, I see which one waits on me, and the canvas doesn't flash at me otherwise.
**UI**: yes
**Usability reasoning** (Opus, 2026-11-30, written before the calm pass on 0.4.6's calm pool redesign (0f61081b4, merged with v0.4.6); re-checked against the built screens in the manifest's R6):
(1) Someone who runs agents together in a pool and comes to see how it goes: Pools from the top bar, a pool from its card, the rail's pool row, ⌘K or a session's Pools tab; New pool from the Pools screen. They expect the canvas to show who is in the pool and who talks to whom, quiet while the agents work, with the one member that waits on them standing out; the inspector beside it (the pool's side column since AJ-E2114: it hides, shows and folds to a slim edge) to say what the chosen thing is and what to do about it. Names, places, the canvas, the List view and the wizard's steps stay; nothing new to learn.
(2) The Pools screen: each pool a card on its tone (no outline, no amber or accent edge) with its canvas in small, its name and where it works, and its line ("6 sessions · 3 need you · 2 tasks moving") with the need said once by the amber mark beside it. A pool's page: its header (the name, Project pool and sealed as neutral tags, "3 need you" the one amber door), the canvas with its nodes on their tone, a working member's dot still and without a glow, a member that waits on you its amber word and dot (L2, once), one that stopped by itself its red word and mark (L3), lines quiet at rest; an ask or a paused line opened on its node reads on the inset tone with its answers as the kit's quiet buttons, the first filled in neutral, never an amber box. The inspector: the chosen thing's head with its level said once, its asks and answers, a waiting message's Deliver as a neutral button. The List view: members and who talks to whom as rows on the page's tone without outlines or rules. New pool: D-126's rich steps as 0.4.6 built them to the kit (the logo cards, the chosen card's ring, the one Suggested tag, the preview), its review's "Before it can work" the one amber place, and one filled primary per step. Nothing to download.
(3) Value: four or forty agents on one canvas, and the one that waits on you is found at a glance because nothing else on the canvas is amber; the answer is on its node or in the inspector, so it never takes a trip. It repeats no other surface loudly: the rail's Needs you and Home raise the same ask while it is fresh; the canvas shows where in the pool it sits.
(4) Loading: the screen's and the page's skeletons ("Still loading…" after 3 s). Empty: Pools with no pool says so in a line with New pool, no dashed box; a pool with nobody in it opens on its setup (the planned team and the checklist); a pool with no messages yet says so in the List view in a line.
(5) None of its own: the agent tools' offer (Turn on team tools) and a desktop App's connector are primed where they are offered (PAT-OSP, unchanged by this pass).
(6) Watch for: an ask on a node no longer an amber box (its node's amber word and dot still lead to it, and its answers sit under it on the inset tone); "sealed" no longer a red chip (it is a setting, not a failure: a neutral tag with its words); the Pools card no longer outlined in amber while a pool waits on you (its line says so in amber, once); a working member's dot without its teal halo (still teal, still there); the pool page and the List view without outlines reading as one area (the page's tone holds them).
**Requirements**:
1. An audit of the loud elements on the Pools screen, a pool's page and canvas, and the new-pool wizard, made on 0.4.6's calm pool redesign once it is merged into `release/0.5`, never on the older look.
2. The calm pass, reusing the token names 0.4.6 already uses: a member waiting on you amber once per area, a paused pool or failed delivery at its level, lines and nodes calm at rest; the wizard's steps calm with one primary. Every collapsible kept (member groups, threads, the canvas's group nodes, task lists), chevrons as D-117 point 3.
3. The attention-budget test extended to the pool fixtures (canvas included).
4. Contrast and axe, both themes.
5. A Sonnet persona glance and walk by hand, verified by Opus.
6. The design-quality critique.
7. Before and after captures on the review page, each with what changed.
**UI/UX reasoning**: the same attention grammar everywhere (UI consistency); the canvas teaches by structure, not colour.
**Performance budget**: the canvas keeps its current frame budget; no looping animation on lines or nodes.
**Quality gates**: verify-static; the attention-budget test; the pools tests.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E3605/manifest.md`, R1–R7.
**Visual testing**: the Pools screen, a pool page with its canvas, the wizard, both themes, 1024 and 1280.
**Files to touch**: `ui/src/screens/pools/`, `ui/src/pages/PoolPage.tsx`, `ui/src/pages/pool/`, `ui/src/components/PoolCards.tsx`.
**Research basis**: `docs/research/calm-attention/proposal.md` §(g) phase C; D-116 (desktop sessions as full pool members, 0.4.6).
**Handover note**: don't start before 0.4.6's pool redesign is merged into `release/0.5`; check which tokens it already defines and reuse them, never a second set. Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: the walk batch (D-126: New pool stays rich).

### AJ-E3606 Tasks, calm | Status: IN-PROGRESS (2026-11-30: R1–R4, R6 and R7 PASS, `docs/qa/evidence/AJ-E3606/manifest.md`; R5, the persona glance and walk, is the release walk batch's, D-137) | Priority P0 | Effort S | Depends: AJ-E3601, AJ-E3603
**Goal**: The task board shows what is blocked on you, quietly showing everything else.
**User story**: As someone with thirty tasks across two pools, I see the one awaiting my approval first.
**UI**: yes
**Usability reasoning** (Opus, 2026-11-30, written before the calm pass; re-checked against the built screen in the manifest's R6):
(1) Someone running agents in pools, opening Tasks from the top bar to see what the agents are doing and what waits on them. They expect a board of columns by state, quiet, with the one thing that needs them easy to spot. Its name and icon stay; nothing new to learn.
(2) A newcomer sees four columns (Ready, In progress, In review, Blocked), cards with a title, where it sits and who has it, and "Show: To do · Done · Cancelled" for the rest. A held change or a session request reads "Asks you" with the amber dot, once, on its card; "To review" carries a quiet ✓; a blocked card says what it waits on in plain words. No colour stands alone: every mark has its word. Nothing to choose or download.
(3) Value: the board answers "what needs me here?" at a glance, because only a need is amber and the card actions stay quiet (one filled button per view: the open task's own answer). It repeats no other surface: the rail's Needs you lists the same needs as rows; the board shows them in their place among the work.
(4) Empty: each column says so in one quiet line ("Nothing waits on your review."), no dashed box; with no tasks at all the subtitle says what the agents will write here. A filter that finds nothing says so in the column.
(5) None: the screen reads the app's own data; no OS prompt.
(6) Watch for: a reader thinking "In review" no longer needs them now that it's no longer amber (it keeps its ✓ and "To review" words, and stays listed under Needs you's To review); a red "Waits on" read as broken (it is calm now: a blocked task is a fact, not a failure); "High" priority losing its pop (it keeps an arrow and medium weight).
**Requirements**:
1. An audit of the loud elements on the Tasks screen (board, cards, filters, a task's detail) against the budget.
2. The calm pass: a held change awaiting you L2 once; in review and blocked L1; done L0; cards without borders; status chips muted; filters as filled segmented controls. Every collapsible kept (columns, pool groups, a task's events), chevrons as D-117 point 3.
3. The attention-budget test extended to the Tasks fixtures.
4. Contrast and axe, both themes.
5. A Sonnet persona glance and walk by hand, verified by Opus.
6. The design-quality critique.
7. Before and after captures on the review page, each with what changed.
**UI/UX reasoning**: one loud mark per fact per area; PRINCIPLES §11.
**Performance budget**: the board with 500 tasks paints in ≤ 200 ms (no regression).
**Quality gates**: verify-static; the attention-budget test; the tasks tests.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E3606/manifest.md`, R1–R7.
**Visual testing**: the board and a task, both themes, 1024 and 1280.
**Files to touch**: `ui/src/screens/tasks/`, `ui/src/pages/tasks/`, `ui/src/components/TaskNeeds.tsx`.
**Research basis**: `docs/research/calm-attention/proposal.md` §(g) phase C.
**Handover note**: Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: the walk batch.

### AJ-E3607 Accounts and Apps, calm: the Accounts screen, the Account page and the App page | Status: IN-PROGRESS (2026-11-30: R1–R4, R6 and R7 PASS, `docs/qa/evidence/AJ-E3607/manifest.md`; R5, the persona glance and walk, is the release walk batch's, D-137) | Priority P0 | Effort M | Depends: AJ-E3601, AJ-E3603
**Goal**: Runway reads as calm grey until an Account is really short or out with work on it.
**User story**: As someone on four subscriptions, I see which Account is out while a session waits, and the others don't compete for my eye.
**UI**: yes
**Usability reasoning** (Opus, 2026-11-30, written before the calm pass; re-checked against the built screen in the manifest's R6):
(1) Someone on several subscriptions, opening Accounts from the top bar (or the top bar's "1 account out") to see how much room each Account has, which Apps use it and where new work should go; an Account's page from a card's name, an App's page from the rail or a row. They expect a list of their subscriptions, each with its limits as meters and its Apps under it, quiet, with the one that is out while work runs on it easy to spot. Names and icons stay; nothing new to learn.
(2) A newcomer sees a definition line (an account is a subscription, an app is where you work with it), "Best for new work: …", Accounts and Apps as a switch with counts, and a card per Account: its colour disc and name, its plan line, each limit as a ring with "62% left · resets at 2:53 AM", the last 7 days' tokens, then its Apps with "2 sessions now" and Open. The meter's colour is the room (green plenty, teal in between, amber low, a full red ring when out: PAT-COLOR, as Home's runway draws it); the words go amber only when an Account at 10 % or less has a session working on it, and an Account out while work runs on it is the one red, tinted line with where the work can go. Out with nothing running is a note: its Out glyph stays red, its words ("Out · resets 5:43 AM") ink-2, no tint; on the Apps view an App's room chip is loud only where that App's own sessions are what stops. Every mark has its words. Nothing to choose or download; "Measure its limits" runs the tool's own check in place.
(3) Value: "which Account can take my next session, and is any of my running work about to stop?" answered at a glance, because only room that matters to live work is loud. It repeats no other surface: Home's Runway by account is the one-line summary, Needs you raises the live Account that ran out; Accounts is where the detail and the Apps live.
(4) Empty: no Account yet says so with Find my apps (the one filled button) and Add an app; an Account no App uses says so with "Add its app"; a tool that reports no limits says so in one line; a window not measured says "Not measured yet" with Measure its limits, never an empty ring.
(5) None: the screen reads the app's own data; Measure its limits runs the tool's own usage check (no OS prompt); Go to it and Start on the Apps view are the existing actions with their own priming (docs/design/os-prompts.md), unchanged.
(6) Watch for: a healthy meter turning green where it was violet (the colour is the room on every runway now, Home's included, and the accent is for actions); an Account out with nothing running no longer tinted or in red words (its glyph is still red and it still says Out and when it resets: nothing of yours is stopped); a low Account (20 %) with no session at its limit not amber (it says "20% left" and draws the amber meter; the words go amber when work is about to stop); a renewal within 7 days a quiet note, no longer an amber chip (it is still said with its glyph and date).
**Requirements**:
1. An audit of the loud elements on the Accounts screen (Accounts and the Apps section), the Account page and the App page against the budget.
2. The calm pass (amended 2026-11-30 from "runway meters neutral when healthy", which predates AJ-E1550): runway meters in the room's colour, as every runway meter is since AJ-E1550 (the maintainer's amendment, 2026-11-23, DESIGN-SYSTEM §5.13; Home's runway already so); the words' colour is the level: amber at ≤ 10 % with a live session, red when out with live work; "Out" with nothing running muted with its reset time; "Measure its limits" an ink-2 link; Account discs kept (D-69); App icons in the App tone; cards without borders. Every collapsible kept (Account groups, the Apps section's profile groups, launch settings), chevrons as D-117 point 3.
3. The attention-budget test extended to the Accounts fixtures, the Out fixtures included.
4. Contrast and axe, both themes.
5. A Sonnet persona glance and walk by hand, verified by Opus.
6. The design-quality critique.
7. Before and after captures on the review page, each with what changed.
**UI/UX reasoning**: a meter is a value, not an alarm, until it crosses a threshold that matters (research §2, ISA-101 "normal is grey").
**Performance budget**: no regression on the Accounts screen's first paint.
**Quality gates**: verify-static; the attention-budget test; the accounts and Out-filter tests.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E3607/manifest.md`, R1–R7.
**Visual testing**: Accounts, an Account page and an App page, healthy, low and out, both themes, 1024 and 1280.
**Files to touch**: `ui/src/screens/accounts/`, `ui/src/pages/AccountPage.tsx`, `ui/src/pages/account/`, `ui/src/pages/app/`, `ui/src/components/AccountRunway.tsx`, `ui/src/components/RenewalChip.tsx`.
**Research basis**: `docs/research/calm-attention/proposal.md` §(d) rows M11, M24–M26.
**Handover note**: Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: the walk batch.

### AJ-E3608 Usage, calm | Status: IN-PROGRESS (2026-11-30: R1–R4, R6 and R7 PASS, `docs/qa/evidence/AJ-E3608/manifest.md`; R5, the persona glance and walk, is the release walk batch's, D-137) | Priority P0 | Effort S | Depends: AJ-E3601, AJ-E3603
**Goal**: Usage keeps its charts' colours (they are data) and drops the status colour around them.
**User story**: As someone reading last week's spend, the charts are the colourful part and nothing else distracts.
**UI**: yes
**Usability reasoning** (Opus, 2026-11-30, written before the calm pass; re-checked against the built screen in the manifest's R6):
(1) Someone on several subscriptions checking what their sessions used and cost, from the top bar's Usage. They expect a dashboard: the figures, the charts by account, model and project, each Account's limits and their history, and what the cost bought.
(2) A newcomer sees the range (24 h to All), four figures with their change against the period before as a neutral arrow and percent, the charts in each Account's own colour (the same colour as everywhere else), the runway cards, the cost cuts, and the monthly caps. A change is a fact, never good or bad news in green or amber. Every estimate wears "~" and says it is the API's price, not the bill. Nothing to download; "Set a monthly cap" opens its own sheet.
(3) Value: reading spend without alarm noise, so the two things that do need a look stand out: a cap that is near or over (an amber dot, its percent and the bar) and the sessions that crashed or were probably stuck (their marks in the sheet). It duplicates nothing: Needs you raises the cap; Usage shows its month.
(4) Empty: with no Account in, one card says what will appear and offers Find my apps (the one filled button); a range with no usage says so on each chart; no caps says what a cap does and that nothing is ever stopped.
(5) None: it reads the app's own summaries; no OS prompt.
(6) Watch for: a cost going up no longer reading as bad news (the arrow and words say up or down; judging it is the reader's); a cap over its amount drawn amber, not red (nothing is stopped: it is a decision, L2, not a failure); the chart colours mistaken for status (they are Accounts, data, as the legend says).
**Requirements**:
1. An audit of the loud elements on Usage (dashboard tiles, runway cards, cost review, wasted spend) against the budget.
2. The calm pass: chart series keep their categorical colours (data, not status); tiles and cards without borders; only wasted spend on a crashed or stuck session or a cap hit takes a level colour; filters filled. Every collapsible kept (per-Account and per-project sections, the cost review's rows), chevrons as D-117 point 3.
3. The attention-budget test extended to the Usage fixtures, with chart marks excluded by role.
4. Contrast and axe, both themes.
5. A Sonnet persona glance and walk by hand, verified by Opus.
6. The design-quality critique.
7. Before and after captures on the review page, each with what changed.
**UI/UX reasoning**: data colour is categorical and stays (proposal §(b)); the "Readable and visual" ruling.
**Performance budget**: no regression on the Usage first paint.
**Quality gates**: verify-static; the attention-budget test; the usage tests.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E3608/manifest.md`, R1–R7.
**Visual testing**: Usage at a quiet and a busy week, both themes, 1024 and 1280.
**Files to touch**: `ui/src/screens/Usage.tsx`, `ui/src/components/usage/`.
**Research basis**: `docs/research/calm-attention/proposal.md` §(b) "Charts on Usage keep their categorical colours".
**Handover note**: the attention-budget test must not count chart marks as loud; mark them with a role or test id rather than a colour exception. Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: the walk batch.

### AJ-E3609 History, calm | Status: IN-PROGRESS (2026-11-30: R1–R4, R6 and R7 PASS, `docs/qa/evidence/AJ-E3609/manifest.md`; R5, the persona glance and walk, is the release walk batch's, D-137) | Priority P1 | Effort S | Depends: AJ-E3601, AJ-E3603
**Goal**: History is a quiet record, with failures marked once.
**User story**: As someone looking for yesterday's session, I scan a calm list and spot the one that crashed.
**UI**: yes
**Usability reasoning** (Opus, 2026-11-30, written before the calm pass; re-checked against the built screen in the manifest's R6):
(1) Someone looking for a past session (yesterday's, the one that crashed, the one where something was said), opening History from the top bar or ⌘K's "Search History for …"; a project's History tab is the same list for that project. They expect a quiet list by day, newest first, one search box, and the failure easy to spot. Its name and icon stay; nothing new to learn.
(2) A newcomer sees "History", one line on what it holds ("Every session that has ended, in AI Juggler and in your other apps, by day."), Ended and Archived (with its count) as a switch, the search ("Search by title, project, branch, date or what was said"), the Project, App and Tool filters, then a heading per day (Today, Yesterday, a date) over rows: the App's icon with the App's colour at its corner (the same mark as the rail's), the title, "project · App · when", and the state at the line's end in quiet words ("Ended", "Stopped", "Handed over"). A session that stopped with an error is the one loud row: the red ✕ mark and "Stopped with an error" in red, no tint. "Archived" and "Archived in its app" are quiet tags. A search's matching words show under their row. Nothing to choose or download.
(3) Value: find a past session and see at a glance which one failed, across AI Juggler's and the other apps' sessions, with one search over titles, projects, branches, dates and what was said. It repeats no other surface: the rail shows what is open now; Needs you raises a failure while it is fresh; History is the record.
(4) Empty: "No ended sessions yet."; the Archived list says nothing is archived and that archiving deletes nothing; a search that finds nothing says so, with the link to search the other apps' words (Settings › Privacy). Paged as today; a page that can't be read says so with Try again.
(5) None: it reads the app's own records and the tools' local history; searching the other apps' words is a setting, not an OS prompt.
(6) Watch for: the state's dot gone from the icon's corner (the corner now carries the App's colour, as in the rail; a state that matters has its mark before its word); "Stopped" (you stopped it) reading as a failure (it stays quiet: only an error is red); the day headings no longer a tinted band (still headings, set apart by space).
**Requirements**:
1. An audit of the loud elements on History against the budget.
2. The calm pass: ended sessions L0; a crash or failed switch L3 glyph and word, no fills; rows without dividers; the corner dot only the App's (the audit's root cause 6). Every collapsible kept (day groups, a session's subagents), chevrons as D-117 point 3.
3. The attention-budget test extended to the History fixtures.
4. Contrast and axe, both themes.
5. A Sonnet persona glance and walk by hand, verified by Opus.
6. The design-quality critique.
7. Before and after captures on the review page, each with what changed.
**UI/UX reasoning**: history is past, so at most L3 for what failed; PRINCIPLES §5.
**Performance budget**: paged as today; no regression.
**Quality gates**: verify-static; the attention-budget test.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E3609/manifest.md`, R1–R7.
**Visual testing**: History, both themes, 1024 and 1280.
**Files to touch**: `ui/src/screens/History.tsx`, `ui/src/pages/SessionsList.tsx`.
**Research basis**: `docs/research/calm-attention/audit.md` §1 root cause 6.
**Handover note**: Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: the walk batch.

### AJ-E3610 This Mac, calm: This Mac, Processes and your Macs | Status: IN-PROGRESS (2026-11-30: R1–R4, R6 and R7 PASS, `docs/qa/evidence/AJ-E3610/manifest.md`; R5, the persona glance and walk, is the release walk batch's, D-137) | Priority P1 | Effort S | Depends: AJ-E3601, AJ-E3603
**Goal**: This Mac is grey when the Mac is fine, amber under warning pressure, red at critical.
**User story**: As someone whose Mac is busy, I see the one session holding 9 GB, not a dashboard of coloured gauges.
**UI**: yes
**Usability reasoning** (Opus, 2026-11-30, written before the calm pass; re-checked against the built screen in the manifest's R6):
(1) Someone whose Mac feels slow, or who wonders whether it can take another session: This Mac opens from the top bar's line ("This Mac · Plenty of room") or the folded rail's dot; Processes from This Mac's Processes tab, the top bar's "to clean up" and the nav; your Macs (Fleet) from the nav and ⌘⇧F. They expect the Mac's state in one line, what is using it, and the heavy one named; on Processes, what was left behind; on your Macs, which Macs are connected. Names and icons stay.
(2) A newcomer sees the state first: "Plenty of room" with a faint dot in quiet words (nothing to do), "Getting tight" with the amber ▲ and why (L2), "Under pressure" with the red ■ and why (L3), said once. Memory as a gauge in named parts in greys and stripes (AI tools, other apps and macOS, kept compressed, available), Processor and Swap as plain gauges; Processor or Swap takes its level's strong colour when its own reason put the Mac past plenty, so the cause is seen where it is measured, and the memory gauge keeps its parts told apart (who holds the memory is the point) with the pressure note under it. "What's using it" groups by tool, folded; "Working your Mac hard" names the heavy session with its figure, the one amber figure on the page. "Left behind" is a quiet note (L1) with Clean up. Processes: the figures as plain numbers, "didn't stop" the one loud figure (the red ✕ and its words, once: AI Juggler's own stop didn't take and only you can end it, L3 as a failed switch is); each row's state a neutral word with its glyph (left behind a quiet ⚠, didn't stop a red ✕, working a teal glyph). Your Macs: each Mac's connection and sync as neutral tags with their glyph; only a sync that diverged (both Macs changed one thing) is amber. Nothing to download.
(3) Value: "is my Mac all right, and if not, what is doing it?" answered at a glance, because grey means fine and only a real threshold colours. It repeats no other surface: the top bar's line and the rail's Needs you heavy row are the summaries; This Mac is the detail, Processes the controls, your Macs the other computers.
(4) Before the first sample: "Measuring this Mac" (a skeleton), then an error with Retry if it never comes; no AI tool running says so in one line; nothing left behind hides the section; no process needs you says so in the table; no Mac paired shows how pairing works, with Link's switch.
(5) None from This Mac and Processes (the app's own readings; stopping a process is AI Juggler's own, confirmed in its sheet). Your Macs' Link switch can cause macOS's local-network prompt (`local-network` in docs/design/os-prompts.md, primed by our sheet first), unchanged.
(6) Watch for: "Plenty of room" no longer green (calm is grey: nothing needs doing; the words still say it); the memory gauge's AI tools part no longer violet (the accent is for actions; the parts are told by their place and legend); a heavy session's figure amber only under "Working your Mac hard", not again in its group; "Left behind" no longer amber (a note: it costs memory, nothing stops; a leftover working the Mac hard is a heavy session, amber there); "Connected" a neutral tag with a green dot, no longer a green chip (connected is normal); "Degraded" a quiet note, no longer amber (it still syncs).
**Requirements**:
1. An audit of the loud elements on This Mac, Processes, Cleanup and the Macs (Fleet) screen against the budget.
2. The calm pass: "Plenty of room" a faint static dot with muted text; warning pressure L2, critical L3; leftovers L1 (L2 when heavy); gauges neutral until a threshold; Fleet chips muted. Every collapsible kept (process trees, per-session groups, peers), chevrons as D-117 point 3.
3. The attention-budget test extended to the This Mac fixtures (calm, warning, critical).
4. Contrast and axe, both themes.
5. A Sonnet persona glance and walk by hand, verified by Opus.
6. The design-quality critique.
7. Before and after captures on the review page, each with what changed.
**UI/UX reasoning**: ISA-101 (normal is grey); proposal §(d) H1–H2.
**Performance budget**: no regression; no added polling.
**Quality gates**: verify-static; the attention-budget test; the machine-state agreement test.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E3610/manifest.md`, R1–R7.
**Visual testing**: This Mac calm, warning and critical; Processes; Macs; both themes, 1024 and 1280.
**Files to touch**: `ui/src/screens/ThisMacScreen.tsx`, `ui/src/screens/processes/`, `ui/src/screens/FleetScreen.tsx`, `ui/src/components/this-mac-parts.tsx`, `ui/src/components/this-mac-memory.tsx`.
**Research basis**: `docs/research/calm-attention/proposal.md` §(a) L3/L2 rows for This Mac; §(d) H1–H2.
**Handover note**: keep the `.dot-live` three-iteration rule on the status dot (0.4.5); never an infinite pulse. Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: the walk batch.

### AJ-E3611 The session pages, calm | Status: IN-PROGRESS (2026-11-30: R1–R4, R6 and R7 PASS, `docs/qa/evidence/AJ-E3611/manifest.md`; R5, the persona glance and walk, is the release walk batch's, D-137) | Priority P0 | Effort M | Depends: AJ-E3601, AJ-E3603
**Goal**: A session's page says its state once, loudly only when it needs you, and keeps the conversation the brightest thing.
**User story**: As someone reading a session, I see what it asks me in one place and read the rest without competing badges.
**UI**: yes
**Usability reasoning** (Opus, 2026-11-30, written before the calm pass; re-checked against the built pages in the manifest's R6):
(1) Someone running several sessions, opening one from the rail, Home or a notification to read it, answer it, or see why it stopped. They expect the conversation (or its terminal) as the main thing, the state said once in the head, where it runs and its runway in the side column, and its tabs (Overview, Subagents, Usage, Processes, Pools, History). Names, tabs, the side column and its toggle (AJ-E2114) stay; nothing new to learn.
(2) A newcomer sees the head: the App's icon, the title, one state tag and the App chip, then the facts line. The tag says the state at its level: "Asks you · 3 min" in amber with the amber dot, "Stopped with an error" in red with the red ✕, "Working" in calm ink with a still teal dot, "Ended yesterday" in calm ink with no mark. Under it the conversation is the brightest area; a question waiting is said once more where you answer it ("Claude asks you", the amber dot), with the view's one filled button, Go to it. A turn that asks says "asks you" quietly; a step whose command failed says "✕ 1 failed" in words, not red. On Subagents, each state is a word with its glyph (▷ Running in teal, ✓ Done in green, ✕ Failed in red), the counts above in calm ink. No colour stands alone; nothing to choose or download.
(3) Value: the page answers "what does it want from me, or what broke?" in the head, and "what do I do?" with one filled button, because the head, the turn and the card no longer shout the same thing three times and nothing pulses. It repeats no other surface: the rail's Needs you lists the session; the page says it once in its head and once where you reply.
(4) Empty: no transcript here says so in one quiet line in the conversation card; a session with no subagents has no Subagents tab; Usage with nothing measured says so; Processes with none says so (all unchanged).
(5) None: the pages read the app's own data; no OS prompt.
(6) Watch for: Working no longer pulsing read as stuck (its teal dot breathes as it arrives, the terminal or the conversation shows the work, and "Live" stays); the head's Go to it no longer filled while the question card shows (it is still there, with ↵, and leads again once nothing asks); a subagent's Failed no longer a red pill (its ✕ is red and "Needs attention" still lists it); a failed command inside a turn no longer red (the agent goes on; the session's own failure is the head's red).
**Requirements**:
1. An audit of the loud elements on the session page (head, chips, tabs, the conversation, the subagents tab, usage, the reply area) against the budget.
2. The calm pass: the state word at its level once in the head; chips muted; the reply area's one primary; the turn marks calm; the App icon in the App tone. Every collapsible kept: the subagents tree and session rows that unfold their subagents, folded turns and tool calls, the conversation's long outputs; chevrons as D-117 point 3.
3. The attention-budget test extended to the session-page fixtures.
4. Contrast and axe, both themes.
5. A Sonnet persona glance and walk by hand, verified by Opus.
6. The design-quality critique.
7. Before and after captures on the review page, each with what changed.
**UI/UX reasoning**: the conversation is the subject (E34); one loud mark per fact per area.
**Performance budget**: no regression on opening a session (AJ-E3401's budgets).
**Quality gates**: verify-static; the attention-budget test; the session page and subagents keyboard tests.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E3611/manifest.md`, R1–R7.
**Visual testing**: a working, an asking, an ended and a crashed session; the subagents tab unfolded; both themes, 1024 and 1280.
**Files to touch**: `ui/src/pages/session/`, `ui/src/pages/subagents/`, `ui/src/components/ConversationPage.tsx`.
**Research basis**: `docs/research/calm-attention/proposal.md` §(b), §(g) phase C.
**Handover note**: E34's new blocks (AJ-E3401…AJ-E3405) land on the same pages; whichever lands second follows the other's tokens, never a parallel style. Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: the walk batch.

### AJ-E3612 Settings, calm | Status: IN-PROGRESS (2026-11-30: R1–R4, R6 and R7 PASS, `docs/qa/evidence/AJ-E3612/manifest.md`; R5, the persona glance and walk, is the release walk batch's, D-137) | Priority P1 | Effort S | Depends: AJ-E3601, AJ-E3603
**Goal**: Settings is quiet, with only a setting that blocks work (a sign-in, a permission) at its level.
**User story**: As someone changing one setting, I find it without a page of coloured cards.
**UI**: yes
**Usability reasoning** (Opus, 2026-11-30, written before the calm pass; re-checked against the built panes in the manifest's R6):
(1) Someone changing one setting (the theme, an App's Keep alive, a notification, a renewal date, what agents may do), from the top bar's Settings, ⌘, or a link from another screen (a Go to tip's Set up, Needs you's settings link). They expect Apple's System Settings: a sidebar of panes with a search, each pane its grouped sections of rows, each row an icon, its words and its control. Names, icons and places stay; nothing new to learn.
(2) A newcomer sees the sidebar (each pane's icon tile in navigation's violet, the pane shown filled), the search, the pane's title, and its sections: rows with their chip lit in the accent's soft step while on, the switch filled while on, one line of why under each, and the rare behind folds with their chevrons (Terminal, quiet hours, What's in it, the Floor's hidden Apps, each pool's access). D-126's rich look stays whole (it is a making screen); D-117 sets only its status colour: nothing amber or red on a normal day. A fact about a setting (a Keep alive paused, an App that can't be started from here, a disk nearly full, two dates that differ) is a note: the quiet info glyph and ink-2 words. A permission granted says ✓ On, not a green pill; one not given says what still works and offers Set up… (the only kind of row that could be L2, and only when it stops work, which no optional permission here does). Nothing to download.
(3) Value: find the one setting and see what is on, without a page of coloured notes competing for the eye. It repeats no other surface loudly: Needs you, the rail and Home raise what blocks work (a sign-in, an Account out, a Keep alive that gave up); Settings is where it is changed.
(4) Empty: a section with nothing yet says so in its row (Your apps: "Apps you add show here"; Muted: "Nothing is muted"; Renewal dates with no Account), and a search with no match says so in one line.
(5) Set up… for the exact window raises macOS's Accessibility prompt and the terminal-tabs switch raises Automation once per terminal, each primed in its row's words (docs/design/os-prompts.md), unchanged by this pass; nothing else here prompts.
(6) Watch for: a paused Keep alive or an App that can't start no longer in amber words (said in its row with its glyph, and still raised in the rail and on Home); "On" for the exact window no longer a green pill (✓ On); the renewal row's "Its apps say different dates" a note, its Choose… unchanged; switches and the pane shown staying violet (rich mode: the accent marks what is on and where you are, never a status); the restore sheet's other-computer warning on the neutral tone with its ⚠ mark, no amber fill.
**Requirements**:
1. An audit of the loud elements in Settings (every pane, search, the Privacy page) against the budget.
2. The calm pass: panes without card borders; switches and segmented controls filled; one primary per pane; a missing permission or sign-in at L2 once; Serious-choice tips muted until opened. Every collapsible kept (advanced sections, per-Account rows), chevrons as D-117 point 3.
3. The attention-budget test extended to the Settings fixtures.
4. Contrast and axe, both themes.
5. A Sonnet persona glance and walk by hand, verified by Opus.
6. The design-quality critique.
7. Before and after captures on the review page, each with what changed.
**UI/UX reasoning**: Apple HIG settings (grouped, quiet); PRINCIPLES §4 (fold the rare).
**Performance budget**: no regression.
**Quality gates**: verify-static; the attention-budget test; the settings tests.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E3612/manifest.md`, R1–R7.
**Visual testing**: each Settings pane, both themes, 1024 and 1280.
**Files to touch**: `ui/src/screens/Settings.tsx`, `ui/src/screens/settings/`, `ui/src/screens/PrivacyScreen.tsx`, `ui/src/components/SettingsSections.tsx`.
**Research basis**: `docs/research/calm-attention/proposal.md` §(c2) usage changes.
**Handover note**: Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: the walk batch.

### AJ-E3613 First run, calm | Status: IN-PROGRESS (2026-11-30: R1–R4, R6 and R7 PASS, `docs/qa/evidence/AJ-E3613/manifest.md`; R5, the persona glance and walk, is the release walk batch's, D-137) | Priority P1 | Effort S | Depends: AJ-E3601, AJ-E3603
**Goal**: The first minutes feel calm and confident, with one primary action per step.
**User story**: As a newcomer, I see what was found and the one next step, without a wall of badges.
**UI**: yes
**Usability reasoning** (Opus, 2026-11-30, written before the calm pass; re-checked against the built steps in the manifest's R6):
(1) Someone who has just installed AI Juggler, often with one App, sometimes three: the Welcome opens by itself, its Get started opens the setup wizard; later, Accounts' Add an app and the Welcome's Add a fresh app open the same steps. They expect to be walked through, step by step (the onboarding rule: hand-holding, each Mac permission explained, OS prompts announced before they appear), and the screen to tell them plainly what was found and the one thing to press next. Names, steps and places stay as they are (D-118 keeps the layout); nothing new to learn.
(2) The Welcome: the app's mark, "Let's get you set up", what was found in a line, Get started (the view's one filled button) and Add a fresh app, the feature cards with their clips (three plays, then still). The wizard: the steps beside with each one's value, the step's title, and a sticky foot with the step's one primary last. Your apps: each tool a group with its logo, its rows with a tick, the App's dot, the name, Terminal or Desktop, the sign-in and when it was used in muted words ("In use now" with a still teal dot, never teal words), Details behind the app's chevron; a tool not installed yet, a place the scan could only partly check, a folder that is very large are notes (the quiet info glyph and ink-2 words, never an amber box). Sign in: each App still to sign in says so once, with the amber mark beside ink words (the one L2 of first run: work can't start on it until it signs in); signed in is a ✓ beside neutral words. Mac access: one card per permission with the dialog macOS will show and what to click; Allowed is a ✓ beside neutral words. Meet Bot: what Bot does, then the first check of the Mac's built-in AI (H22) with Turn on as the step's one fill, and while it checks a still dot, never a spinner. A bring-in that fails is the one red mark (✕) in its outcome with Try again beside it. Nothing to download.
(3) Value: the first minutes teach what colour means in AI Juggler (a first impression sets it for everything after): grey is fine, amber needs you, red broke. A newcomer sees what was found and the one next step without a wall of coloured boxes, so the one sign-in that waits, or the one copy that failed, is found at a glance. It repeats no other surface: Accounts shows each App afterwards; the rail and Home raise a sign-in once work waits on it.
(4) Loading: "Looking for your apps on this computer…" while the scan runs, the Welcome's "Looking at what's on this computer…". Empty: nothing found says so with Add an app and Add from another folder…; a scan that fails says so with Try again. Every step can wait: Finish later, Skip this step, Not now.
(5) Mac access primes each permission it asks for (Accessibility, Screen Recording where a tool can show a preview): the card shows the dialog macOS will show, what to click and what happens if you say no, before Allow raises it (PAT-OSP, `docs/design/os-prompts.md`); Meet Bot's Turn on announces the helper's prompt ("macOS may ask once") before it starts; Keep running's login item says macOS will show its notice. This pass changes none of them.
(6) Watch for: "Codex isn't installed" no longer an amber box (it is a note: you can still bring its setups in); "Running in a terminal" no longer teal words (a still teal dot); "Allowed" no longer green words (✓ beside them); the sign-in step's amber marks read as an error (they are the one thing waiting, and each has its Sign in); a failed row's words no longer red (the outcome under the list carries the ✕ and Try again); the list without its outline still reading as one list (the group heads' band holds it together).
**Requirements**:
1. An audit of the loud elements in first run (Welcome, the scan and its found rows, Found / Likely / Guessed, the access step, Add provider and the fresh-Account step) against the budget.
2. The calm pass: confidence levels as quiet glyphs and words (L1), a sign-in needed L2 once, one primary per step, cards without borders, App icons in the App tone. Every collapsible kept ("More found", advanced options), chevrons as D-117 point 3.
3. The attention-budget test extended to the first-run fixtures.
4. Contrast and axe, both themes.
5. A Sonnet persona glance and walk by hand (a newcomer with 1 App, one with 3), verified by Opus.
6. The design-quality critique.
7. Before and after captures on the review page, each with what changed.
**UI/UX reasoning**: PRINCIPLES §3 and §14; a first impression sets the meaning of colour for everything after.
**Performance budget**: no regression on the first-run journey's timings.
**Quality gates**: verify-static; the attention-budget test; the first-run journey test.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E3613/manifest.md`, R1–R7.
**Visual testing**: every first-run step, both themes, 1024 and 1280.
**Files to touch**: `ui/src/screens/FirstRun.tsx`, `FirstRunSteps.tsx`, `FirstRunFoundRow.tsx`, `FirstRunMore.tsx`, `FreshAccountStep.tsx`, `AddProviderSheet.tsx`, `ui/src/components/Welcome.tsx`, `AccessStep.tsx`.
**Research basis**: `docs/research/calm-attention/proposal.md` §(g) phase C.
**Handover note**: D-118 keeps first run unchanged in layout; this task changes only its look. Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: the walk batch (D-126: the wizard keeps its rich steps; the pass only calms colour).

### AJ-E3614 Sheets, dialogs and toasts, calm | Status: IN-PROGRESS (2026-11-30: R1–R4, R6 and R7 PASS, `docs/qa/evidence/AJ-E3614/manifest.md`; R5, the persona glance and walk, is the release walk batch's, D-137) | Priority P1 | Effort M | Depends: AJ-E3601, AJ-E3603
**Goal**: Every sheet and dialog has one primary, and a toast is loud only when something broke.
**User story**: As someone switching a session, the sheet tells me the one choice to make without a row of coloured buttons.
**UI**: yes
**Usability reasoning** (Opus, 2026-11-30, written before the calm pass from the audit and the before captures; re-checked against the built sheets in the manifest's R6):
(1) Everyone, many times a day: starting a session (New session, ⌘N), switching or continuing one (Switch account…, the limit), quitting, deleting or restarting, finding anything (⌘K), reading a result (a toast) or what the window says above a screen (a banner). They expect a macOS sheet or alert: a title that names what it is about, the facts, and one default button (Apple HIG alerts); a toast that says it worked and goes; a banner only when something is worth a look. Names, icons, places and words stay; nothing new to learn.
(2) A newcomer sees each sheet with its header icon, title and one line of why; its choices as cards or rows with their logos; what the choice does in a grey summary panel; one filled button, last, that answers Return (Cancel ghost to its left; a destructive confirm red, never the default); folds with their chevrons. D-126's rich look stays whole on making and deciding sheets (DESIGN-SYSTEM §2.3): the accent marks the chosen card, the current step and the one Suggested tag. D-117 sets only status colour: amber only where work waits on the user (the Move that restarts apps with work running, a sign-in a launch needs), red only where something broke (a failed return, the service not answering). A fact (low room, a process the safety check won't touch, a backup's other computer, a rules file that differs) is a note: its quiet glyph beside ink-2 words. Toasts are neutral, a failure the one loud kind. The palette's highlighted row is the selected look, not an accent block. Nothing to download.
(3) Value: the one decision in a sheet is found at once because nothing else in it competes (one fill, no tinted cards, no amber or green pills on plain facts), and a toast or banner draws the eye only when something broke. It repeats no other surface loudly: what needs you is raised by the rail, Home and Needs you; a sheet states its own consequence once.
(4) Empty or unavailable: each sheet keeps its own empty and blocked words (no other app can take this session; the palette's "No sessions yet"; the service not answering, said once in the window's banner and as a quiet note in the palette). Unchanged by this pass.
(5) The OS-prompt priming sheets (PAT-OSP, `docs/design/os-prompts.md`) raise macOS's own prompts after Continue: their words and structure are the registry's, unchanged; this pass changes only the look they share (the frame, the buttons). No other sheet prompts.
(6) Watch for: the limit's Continue card no longer violet (its Suggested tag and its filled button still lead); the switch's What happens panel grey instead of violet (it is DESIGN-SYSTEM §8's surface-2 summary panel, rows apart by space); a toast's ✓ no longer in a coloured circle; an error toast tinted red without a red outline; the update banner's Review a filled grey, not the view's one fill; "Won't stop it" and "not started by AI Juggler: left running" in quiet words (the safety check working, not a failure); the wrong-account dialog's amber frame gone, its ⚠ amber instead.
**Requirements**:
1. An audit of the loud elements in every sheet, dialog, popover and toast (New session, switch and continue flows, quit, delete, restart, pool and project sheets, the palette, the Ask card, banners) against the budget.
2. The calm pass: one filled primary per sheet; destructive actions red text on a ghost or bordered button, filled only in a destructive confirm; toasts neutral except an L3 one; banners at their level, one tinted block at most. Every collapsible kept (folded options, "Why?" tips, advanced sections), chevrons as D-117 point 3.
3. The attention-budget test extended to the sheet and dialog fixtures.
4. Contrast and axe, both themes.
5. A Sonnet persona glance and walk by hand, verified by Opus.
6. The design-quality critique.
7. Before and after captures on the review page, each with what changed.
**UI/UX reasoning**: PRINCIPLES §9; Apple HIG alerts (one default button).
**Performance budget**: a sheet opens in ≤ 150 ms (no regression).
**Quality gates**: verify-static; the attention-budget test; the dialogs' keyboard tests.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E3614/manifest.md`, R1–R7.
**Visual testing**: each sheet and dialog in the gallery, both themes, 1024 and 1280.
**Files to touch**: `ui/src/screens/NewSession.tsx`, `ui/src/screens/new-session/`, `ui/src/components/SwitchFlow.tsx`, `ContinueDialog.tsx`, `QuitSheet.tsx`, `DeleteInstanceDialog.tsx`, `RestartApp.tsx`, `Toast.tsx`, `ToastStack.tsx`, `Banner.tsx`, `AskCard.tsx`, `GoToPalette.tsx`, `ui/src/components/palette/`.
**Research basis**: `docs/research/calm-attention/proposal.md` §(a) rule 3, §(d) M27.
**Handover note**: Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: the walk batch.

### AJ-E3615 The menu-bar menu and notifications, calm | Status: IN-PROGRESS (2026-11-30: R1–R4, R6 and R7 PASS, `docs/qa/evidence/AJ-E3615/manifest.md`; R5, the persona walk (a day with a crash and two asks), is the release walk batch's, D-137) | Priority P1 | Effort S | Depends: AJ-E3601, AJ-E3602
**Goal**: The menu-bar icon and macOS notifications speak up for L3, for L2 only if the user asks, and never for L0 or L1.
**User story**: As someone working in another app, I'm interrupted when a session breaks, not when one finishes normally, unless I chose that.
**UI**: yes (the menu-bar item and the notifications are drawn by the system; Settings › Notifications is ours)
**Usability reasoning** (Opus, 2026-11-30, written from the audit before the calm pass; re-checked against the built menu and notification path in the manifest's R6):
(1) Someone working in another app (an editor, a browser) while agents run, who glances at the menu bar or gets a macOS notification. They expect the menu-bar icon to stay quiet unless something broke, its number to be the bell's, a notification only for the kinds they turned on, and a sound only when something broke. The words are the ones they know from the rail and the centre: "Needs you", "To review", "Open now", "stopped with an error".
(2) A newcomer sees AI Juggler's icon in the menu bar with the count beside it, as before; a small red mark on the icon only while something is broken, or an amber one while something waits that they asked to be told about. The menu lists Needs you with what broke first, each row with the rail's mark (a red ✕ broken, an amber dot waiting, a hollow ring when AI Juggler only infers it), then one quiet "To review" line, Open now, and the actions. Notifications are the kinds they turned on in Settings › Notifications; the crash switch now reads "A session crashes or stops with an error", so a session that broke can reach them. Nothing to set up, choose or download; no new setting.
(3) Value: away from the window, the user learns that something broke without opening anything, and a broken session can finally reach them outside AI Juggler (it never could). Finishes, resets, low room nothing runs on and the digest stay notes: silent and gathered into the minute's one notification. It repeats nothing loudly: the icon, the menu and the bell carry one count in one set of words, and each need is one row.
(4) Empty: nothing needs you, so no count, no mark, "Nothing needs you" in the menu and "AI Juggler · nothing needs you" on hover. With every kind off (the default but watches), nothing reaches the user outside AI Juggler; the icon's red mark still shows an L3 (it is the bell's twin, not a notification), unless that need is muted.
(5) No new OS prompt. Notifications stay behind the `notifications` entry of the registry (PAT-OSP, `docs/design/os-prompts.md`): turning the relabelled crash switch on goes through the same sheet. The sound is the system's default and obeys macOS's own per-app "Play sound for notifications" switch, which the system's prompt already names ("alerts, sounds, and icon badges").
(6) Watch for: the icon's red mark read as unread mail (the count stays the bell's number; the mark only means broken); the amber mark read as broken (shape and words say which; the hover and VoiceOver name what broke); a row's ✕ read as "dismiss" (the row opens its notice, as before); a crash AI Juggler restarts pinging twice (the restart is told once, the failure only if it isn't restarted); an Account almost out with nothing running on it no longer coming at once (a note now: silent, in the minute's batch).
**Requirements**:
1. An audit of the menu-bar icon's states, the menu's rows and every notification kind against the four levels.
2. The calm pass: the menu-bar icon's alert state only at L3 (and L2 when the user's existing notification settings ask); the menu's rows at their levels with one count (AJ-E3602); notifications and their sound tied to the level through the existing settings and mutes; no new setting.
3. The attention-budget rules applied to the menu's rendered rows (a test over the tray's model: one loud row per L2/L3 item, none for L0–L1).
4. The menu's contrast in both macOS appearances, and VoiceOver labels naming the level in words.
5. A Sonnet persona walk (a day with a crash and two asks), verified by Opus.
6. The design-quality critique.
7. Before and after captures of the menu and each notification kind on the review page, each with what changed.
**UI/UX reasoning**: Apple HIG notifications (interrupt for what's time-sensitive); research §3 (alarm fatigue).
**Performance budget**: the menu opens in ≤ 100 ms; no added wake-ups at rest.
**Quality gates**: verify-static; the tray model tests; the notification mute tests.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E3615/manifest.md`, R1–R7.
**Visual testing**: the menu bar icon at L0, L2 and L3; the menu; each notification kind; light and dark.
**Files to touch**: `crates/juggler-app/src/features/notifications/tray.rs`, `crates/juggler-app/src/features/notifications/`, `ui/src/screens/settings/NotificationsPane.tsx`.
**Research basis**: `docs/research/calm-attention/proposal.md` §(g) phase C ("Tray icon states and notification sounds tied to L3 only").
**Handover note**: the tray computes its level in Rust from the shared table AJ-E3602 introduces; no second mapping. Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: the walk batch.

### AJ-E3616 The Floor's HUD and list, calm where it applies | Status: IN-PROGRESS (2026-11-30: R1–R4, R6 and R7 PASS, `docs/qa/evidence/AJ-E3616/manifest.md`; R5, the persona glance and walk, is the release walk batch's, D-137; the Floor's golden frames to re-approve from CI's run) | Priority P1 | Effort S | Depends: AJ-E3601, AJ-E3603
**Goal**: The Floor keeps its playful scene, and its signals follow the same four levels.
**User story**: As someone watching the Floor, the desk that needs me stands out the same way its row does in the rail.
**UI**: yes (the Floor's HUD is drawn natively over its scene; the Floor list is a page of the main window)
**Usability reasoning** (Opus, 2026-11-30, written from the audit before the calm pass; re-checked against the built HUD and list in the manifest's R6):
(1) Someone who keeps the Floor open beside their work to watch many sessions at once, and who opens the Floor list from the Floor button or ⌘K for the same facts in rows. They expect the desk that needs them to stand out the way its row does in the rail, a crash to look worse than a question, and a finished session to read as good news, not an alarm. The words are the ones they know: ASKS, STUCK, CRASHED, DONE, OUT, LOW on the Floor; "Asks you", "Stopped with an error", "Done, review it" in the list.
(2) A newcomer sees the same office, people and logos as before. Over a desk that waits on them, a flag with an amber edge and amber word; over one that broke, red; a finished one says DONE in plain words with a quiet tick. A floor's tab says how many wait there in its own ink, red only while something on it broke. The building's floor lines keep their words, what broke first. In the list each row leads with the rail's mark: an amber dot (a ring when AI Juggler only infers it), a red ✕, a quiet ✓ to review. Nothing to set up, choose or download; no new setting.
(3) Value: the Floor and the rail agree. One glance at the Floor finds the one or two things that need the user, because the other colours (the green of done, the blue of ready, the amber of low room nothing runs on, the red of a limit that only waits) no longer compete with them. The level comes from the same rule as the rail's, worked out in the feed, so nothing on the Floor is louder or quieter than its row. Nothing is said twice loudly: the flag is a need's one loud copy on the Floor, the counts are neutral.
(4) Empty: nothing needs you, so no flags but the area names, every tab without a count, the building's lines "ALL CALM", and the list's "Waiting on you 0" chip disabled. A session parked until its reset sleeps at its desk with no flag, as the rail lists it calm.
(5) None: the Floor asks the system for nothing new; it follows macOS's Reduce Motion as before.
(6) Watch for: a finished session missed because DONE is no longer green (the tick and the word stay, and the rail's "To review" still lists it); a parked session read as forgotten (its pose and its card say "Parked"); a count read as "nothing broke" because it is no longer amber (red when something broke, and the flag over the desk is red); a note that gave way in a crowded view (it comes back closer, as a name does; what needs you never gives way).
**Requirements**:
1. An audit of the Floor's HUD (labels, flags, the View menu, hover cards, counts) and the Floor list against the four levels.
2. The calm pass where it applies: the HUD's colour accents aligned to L2 and L3 only; the scene's tool looks and logos untouched (they are identity and art, not status); the Floor list rows on the rail's grammar. Every collapsible kept (the Floor list's groups, the View menu's sections), chevrons as D-117 point 3.
3. The attention-budget test extended to the Floor list; the HUD's signal table checked against `attentionLevel()` in the Floor's own tests.
4. Contrast and axe on the Floor list; the HUD's text contrast over the scene, day and night.
5. A Sonnet persona glance and walk by hand, verified by Opus.
6. The design-quality critique.
7. Before and after captures on the review page, each with what changed.
**UI/UX reasoning**: the Floor already shows states by its people; colour accents follow the shared levels so the two views agree.
**Performance budget**: the Floor's frame and memory budgets unchanged (AJ-E3513).
**Quality gates**: verify-static; the Floor's golden frames updated once, each checked by eye.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E3616/manifest.md`, R1–R7.
**Visual testing**: the Floor's golden frames with a need and a crash, day and night; the Floor list, both themes.
**Files to touch**: `crates/juggler-floor-render/`, `crates/juggler-floor/`, `ui/src/pages/floor/`.
**Research basis**: `docs/research/calm-attention/proposal.md` §(g) phase C; E35's signal table (AJ-E3509).
**Handover note**: the Floor is native (wgpu); pass the level from the feed (AJ-E3505), never recompute it in the renderer. Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: the walk batch, with its golden frames.

### AJ-E3617 The calm app closed: the classic flag removed, the principles and the guide written, the whole app walked | Status: IN-PROGRESS (Opus, 2026-11-30: R1–R3 PASS, the classic flag removed, PRINCIPLES §15 and the guide's colours page linked from the legend, `docs/qa/evidence/AJ-E3617/manifest.md`; R4's whole-app walk and R5's colourfulness report PENDING for the release walk batch, D-137) | Priority P0 | Effort S | Depends: AJ-E3602…AJ-E3616, AJ-E3701
**Goal**: The 0.5 Stable ships one calm look on every screen, documented, with nothing of the old look left.
**User story**: As the maintainer, I promote 0.5 to Stable knowing no screen was left on the old look and the beta's comparison flag is gone.
**UI**: yes (one link in the legend; no screen changes look)
**Usability reasoning** (Opus, 2026-11-30, written before building; re-checked against the built legend in the manifest's R3):
(1) Anyone who opens the `?` legend at the foot of the rail or on Home to learn what a red ✕, an amber dot or a green tick means, and who wants more than the legend's one line each. The link's words, "What the colours mean", are the guide page's own title and the question they came with.
(2) A newcomer sees the legend as before, with one quiet accent link under it that opens the guide's page in the browser. The page says the four levels in words first (Broken, Needs you, To review, Calm), what each looks like, what is counted, and that an App's icon is always in full colour. Nothing to choose, set up or download.
(3) Value: the legend stays short, and the full meaning is one click away instead of nowhere. The page is the one written grammar the legend, PRINCIPLES §15 and the attention-budget test share (proposal §(e)), so they can't drift apart. Removing the hidden classic look changes nothing on screen: it was never offered, and the calm look was already the only one anyone saw.
(4) Empty: the legend has no state of its own; the link is always there, as the guide is. No network needed to read the legend; the page opens in the browser like the other guide links (Watches, Switch).
(5) None: no OS prompt. The browser opens through the app's existing guide link, which accepts only the guide's own pages.
(6) Watch for: the link read as a button that changes something (it is accent words, as Watches' "How watches work"); the page's words and the legend's disagreeing (the page quotes the legend's own words, checked by eye in R3).
**Requirements**:
1. The `aij.attention=classic` flag and every code path behind it SHALL be removed before 0.5 goes Stable; AJ-E3601's guard test passes.
2. PRINCIPLES.md SHALL gain "15. An attention budget" with the four levels and the budget's rules, and its reviewer checklist a line for it.
3. The user guide SHALL gain "What the colours mean" (the four levels, words first, the App tone), linked from the legend.
4. A whole-app glance and walk on the release candidate (every screen of D-117 point 6, the three personas), Sonnet, verified by Opus, with nothing scored under 4.
5. The colourfulness report across the whole gallery, before (0.4.x) and after, on the review page.
**UI/UX reasoning**: one grammar for the legend, the docs, the captures and the tests (proposal §(e)).
**Performance budget**: n/a.
**Quality gates**: verify-static; `docs_links_check`; the attention-budget test across every screen's fixtures.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E3617/manifest.md`, R1–R5.
**Visual testing**: the review page complete: every screen's before and after.
**Files to touch**: `ui/src/lib/attention.ts`, `docs/design/PRINCIPLES.md`, `docs/guide/`, `ui/src/components/LegendPopover.tsx`.
**Research basis**: D-117 point 4 and point 6.
**Handover note**: if the maintainer asks for a user-facing choice after living with the calm default, the proposal's §(e) "Emphasis: Standard / Strong" is the 0.6 candidate; it needs its own ruling. Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: last, after AJ-E3602…AJ-E3616 and AJ-E3701.

### AJ-E3618 Making and editing screens, rich: the audit's worst list and the shared kit (D-126) | Status: IN-PROGRESS (Opus, 2026-11-30: R1, R2 and R3 pass: the audit's worst 25 re-ranked with a fix each in `docs/research/screen-audit.md` and the kit's missing pieces built; R3, the maintainer approved the kit and ranks 1–3 and delegated ranks 4–25 to the coordinating session (270410ef9); the RC critique PENDING for the walk batch (D-137); GAPS A5–A7 open for a baseline round: docs/qa/evidence/AJ-E3618/manifest.md) | Priority P0 | Effort M | Depends: AJ-E3601
**Goal**: Every wizard, create or edit page and setup flow is classed and ranked, so the worst are fixed first, with 0.4.6's pool-wizard kit as the one design language.
**User story**: As someone adding an account or an app, I see a screen that looks as considered as the rest of the product, not a bare form.
**UI**: yes
**Usability reasoning** (Opus, 2026-11-30, written before building the kit; re-checked against the kit page's captures in the manifest's R2; AJ-E3619 re-checks it per rebuilt screen):
(1) Someone adding an account or an app, changing a setting or going through a wizard, and AJ-E3619's builders. From the screens' names (Add an app, Notifications, Switch) they expect a guided screen: each choice with its tool's logo, the chosen one marked, where they are in the steps, and what will happen before they press the primary. The kit adds no screen and no new name; the kit page (`?kit`, the design preview in a plain browser only) is for builders and reviewers and never exists in the app.
(2) A newcomer meets: choices as cards with a logo or icon, a title and one line saying what happens, at most one accent "Recommended" tag, preselected; settings rows with an icon chip, a title, one help line saying the consequence and the switch or tick at the right; a live preview beside the form saying in plain words what will be made ("Its own folder, apart from work"), the line for the field being edited lit; a "What happens" panel of fact rows (icon, quiet label, value); for a copy, two short lists, "Copied" and "Never copied"; step marks naming each step, the current one in the accent. Nothing to download; every term is one the app already uses.
(3) Value: one look for choosing, previewing and confirming on every making screen, so AJ-E3619 rebuilds the worst 25 by putting kit pieces together instead of drawing each by hand. The new pieces are promoted from where they already work (the switch's summary panel and step marks, the pool wizard's step heading) or are the one missing piece (a preview card for flows without a diagram), so nothing is duplicated; the audit puts the worst screens first.
(4) A card that can't be chosen now is faded with its reason, or hidden when the user can't clear it (D-127, RC-6); a preview with nothing chosen yet shows the values to come in quieter ink, never a blank box; an empty fact panel or carry list isn't drawn; the kit page isn't there with a live backend.
(5) None: the pieces only draw. A screen that uses them around a permission says its prompt in its own task (PAT-OSP).
(6) Watch for: accent on a making screen beside calm Home reading as a swing to colour (D-126, clarified): the accent goes only on the chosen card, the current step, the lit preview line, the accent tag and the one primary, and status colours keep their meanings. A preview that disagrees with the form misleads (WIZ-8): it takes the values the form holds, never a copy of them. "Recommended" on two cards confuses: one per group.
**Requirements**:
1. Every screen SHALL be audited and classed as monitoring (calm, D-117) or making and editing (rich, D-126), and the worst 25 listed with a reason each, in `docs/research/screen-audit.md`. (The audit's list was asked for by D-126's widened scope on 2026-11-16 and is not in the repository at 2026-11-18; this requirement produces it.)
2. Recurring problems SHALL be fixed once at the token and component level, reusing the 0.4.6 kit (FlowSteps, choice cards with previews, tinted surfaces, a live summary), before any screen is touched.
3. Mock-ups in both themes SHALL go to the maintainer before building (D-126 point 3).
**UI/UX reasoning**: one design language, with scarce status colour on monitoring screens and the accent used for selection, progress and previews on making and editing screens (D-126's clarification).
**Performance budget**: unchanged.
**Quality gates**: verify-static; the design-quality critique; ui-consistency.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E3618/manifest.md`, R1 to R3; the audit file.
**Visual testing**: the mock-ups, both themes.
**Files to touch**: `docs/research/screen-audit.md`, `ui/src/components/` (the kit), `ui/src/lib/`.
**Research basis**: D-126; 0.4.6's pool wizard.
**Handover note**: read the wireframes and the UX spec first (read-specs rule). Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: R3 passed 2026-11-30 (`270410ef9`): the maintainer approved the kit and ranks 1–3 and delegated ranks 4–25 to the coordinating session, which checks each batch of mock-ups (the fit's Q6, answered).
**Rescoped by D-142 (2026-11-21)**: the standard is now `docs/design/DESIGN-SYSTEM.md`, checked by `docs/design/VALIDATION.md`, with today's gaps ranked in `docs/design/GAPS.md`. 0.5.0 ships GAPS A1 and A2 (one dialog frame for every dialog, sticky header and footer), check N1, the Move or Copy dialog (DESIGN-SYSTEM §8) and B1's light `muted` token. The rest of GAPS Part A and checks N2–N20 come after 0.5.0, here and in AJ-E3619, in VALIDATION's rollout order.

### AJ-E3619 Making and editing screens, rich: the worst 25 rebuilt, starting with Notifications, Add app and Add account (D-126) | Status: IN-PROGRESS (2026-12-01, 0.5.5: every rank 1–25 is built to its approved mock-up and passes R1.1–R1.25, ranks 10–25 in 92a8f21d3 with R3's gate runs and a11y for them; R2 (the list's items outside the 25) and R4 (a newcomer walking the first three screens) PENDING for the walk batch: docs/qa/evidence/AJ-E3619/manifest.md) | Priority P0 | Effort XL | Depends: AJ-E3618
**Goal**: The screens where a user creates or edits things look great and read easily, as D-126 asks, in 0.5.
**User story**: As a newcomer, adding my first account or app feels guided and polished, with a preview of what I'm about to do.
**UI**: yes
**Usability reasoning** (Opus, 2026-11-30, written before building ranks 1–3; re-checked against their captures in the manifest's R1 and R3; each later batch adds its screens' answers):
(1) Someone choosing what reaches them outside the app (Settings › Notifications), adding an App for a tool they use (Add an app's chooser, then Add a fresh app), and the newcomer persona of R4. From the names they expect: a list of switches they can scan, each saying when it fires, and how the notification will look; the tools on this computer with their own logos, one already chosen, and one button that goes on; a short form saying what is about to be made, with a preview of it.
(2) Notifications: the pane's title and one line, "Tell me outside AI Juggler" with "n of 11 on", eleven switches in four named groups (Sessions, Accounts, This Mac, Watches and the digest), and beside them "Looks like this", the notification the row in hand sends, in the backend's own words, with Send a test and one line on the system's permission; then Quiet hours (a switch, its two hours and a bar of the day), When to tell me, and the digest with the Apps in it. Add an app: two columns of cards, each the tool's logo read at run time, its name and "Installed · CLI", the first chosen, "More tools" only when something is behind it, the footer's "AI Juggler never sees your password" and "Continue with <tool>". Add a fresh app: the header's step marks "Name it · Sign in", "Step 1 of 2 · A fresh <tool> app", the tool's card with Change tool where another tool is there, the name, "Start with the same settings as <App>" with Copied · Never copied, and the preview of the App with what comes next; Cancel, the other ways in, "Add, sign in later" and "Create and sign in" in the foot. Every term is one the app already uses; nothing to download.
(3) Value: the three screens a newcomer meets first stop reading as bare forms beside a calm Home (D-126): the choice is visible (logos, the chosen card, the lit line), the result is previewed before it is made (WIZ-8), and each view has one primary (BTN-1). The kit pieces are reused (Section, RowList, ToggleRow, RadioCards, FlowLayout, FlowHead, StepMarks, FlowPreview, CarryList, Alert); the first run's own step marks retire into the kit's.
(4) Notifications before its switches are read shows its heading and nothing else; no Apps shows "No apps yet"; quiet hours off hide the hours. The chooser while it reads the tools says "Checking this Mac…"; a tool whose install couldn't be checked is a faded card with why and Check again (RC-6); a tool not installed is never a choice, only under More tools with its install page; with nothing behind More tools there is no card (D-127). Add a fresh app with no App of the same tool shows no settings row and no settings line in the preview; a copy that partly failed says so before sign-in.
(5) The system's own notification permission is asked by the system the first time AI Juggler sends one (Send a test included); the pane says "None showing? Allow AI Juggler in System Settings › Notifications." (docs/design/os-prompts.md's notifications row; nothing new is asked here).
(6) Watch for: the preview disagreeing with the form (it takes the form's values, never a copy; the notification's words are the backend's shapes); two primaries (the chooser's Continue is the only one, Add a fresh app's Create and sign in the only one); accent beyond selection, progress, the lit preview line and the primary; the providers' terms shown open (PAT-SER-7: they stay closed, against the mock); "account" where an App is meant (the chooser keeps "Add an app", against the mock's "Add an account": what it makes is an App).
**Requirements**:
1. Notifications, Add app and Add account SHALL be rebuilt first, then the rest of AJ-E3618's list, each with the app's accent and tinted surfaces, icons and logos on every choice, choice cards with previews instead of bare checkboxes, clear step progress, a live summary and short copy with depth behind "Learn more".
2. Every other wizard, create or edit page and setup flow in AJ-E3618's list SHALL follow, none left on the plain look.
3. Each rebuilt screen SHALL pass the a11y gate and the design-quality critique, with before and after captures that say what changed.
4. A newcomer persona SHALL walk the three first screens by hand (Sonnet, verified by Opus).
**UI/UX reasoning**: D-126: calm never means plain; a wizard next to Home must read as the same product.
**Performance budget**: each screen opens in under 150 ms from cache; no loops at idle.
**Quality gates**: verify-static; the a11y gate; the attention-budget test; baselines once per round.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E3619/manifest.md`, R1 to R4.
**Visual testing**: each screen, both themes, narrow and wide.
**Files to touch**: `ui/src/screens/`, `ui/src/components/`, `ui/src/lib/`.
**Research basis**: D-126; the screen audit (AJ-E3618).
**Handover note**: 0.4.6 has the pool wizard; 0.5 covers everything else. Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: ranks 10–25 are left.
**Rescoped by D-142 (2026-11-21)**: after 0.5.0, the screens follow GAPS A3's order, each scored on VALIDATION §5 by Opus at 4 or more on every line before its baselines; N3–N20 land warn-first with shrink-only allowlists.

<!-- captures: a6c10b470677 -->
# 99-desktop-connector: desktop apps in a pool through AI Juggler's connector (AJ-E3013)

Design critique (D-57, AJ-E2814) against 99-pool-selection (the canvas and inspector around it), 92-agent-tools (the team tools card, the same card shape) and the calm UI round 2 rules. The Checkout team pool with a Claude app profile as an App member (no connector), a Claude app session connected, another Watched, and a ChatGPT (Codex app) thread; dark and light, 1280×800. Fixtures only: nothing is written or run.

## Checklist

| Check | Finding |
|---|---|
| Grid | The consent card sits in the inspector's 340 px column on its 16 px gutter, the same card as the team tools question (surface-2, 12 px radius, card shadow); in New pool it sits under "In this pool" in the side column. |
| Hierarchy | Card title (14 px semibold, ink) → consequence and example (ink-2) → the guide's link (accent) → Add (the card's one filled button) and "Add it yourself instead" (ghost). The preview's file lines are ink, their text folds behind "Its text". |
| Spacing | 8 px inside the card, 12 px between the inspector's sections; the canvas column keeps its 12 px between cards. |
| Icons | None added: the file lines are words ("Creates ~/…"), the fold uses the app's chevron. |
| Shared controls | One ConnectorCard (inspector, New pool, the switch's set-up list); the guide is the switch's own Show me how, now with the command's Copy; Remove's confirm is the danger button. |
| Disabled reasons | The ChatGPT thread has no Add: its line says why ("Its app can't take AI Juggler's connector yet; it can't be woken"). |
| Plain words | "Watched: its app has no AI Juggler connector", "Reads messages on its next turn", "Creates ~/Profiles/Work/claude-code/skills/ai-juggler/.claude-plugin/plugin.json", "Add to Claude app · Work Max", "Watching for it while these steps are open." No "MCP", "plugin dir" or "attested" on screen. |
| Type sizes | 12 px floor (the file text in the fold, the card's chips). |
| Both themes | Checked dark and light: Add's fill, the accent Add on the canvas cards and the file text's surface read in both. |
| 1280×800 | The canvas column scrolls (the ChatGPT card is below the fold); the preview's confirm stays in view with the text folded. |

## Captures

- members: the column: Claude app · Work Max (App, Member), "Watched: its app has no AI Juggler connector" with Add under it; Plan the trip notes app (Reviewer), "Claude app · Reads messages on its next turn", no Watched chip; Migrate the billing webhooks, Watched with why and Add; the ChatGPT thread below the fold. The old "can't reply" and the card's "Continue in AI Juggler" are gone. Pass.
- card: the App selected: its inspector says Watched and why, then the consent card: "Add AI Juggler's connector to Claude app · Work Max so its sessions can talk in this pool", what it writes and what it never touches, the example, "How desktop apps join a pool ↗", Add and "Add it yourself instead". Pass.
- preview: "What AI Juggler writes into Claude app · Work Max", "Only these files…", the two files ("Creates …/plugin.json", "Creates …/SKILL.md"), each with "Its text", then "Add to Claude app · Work Max" and Cancel. preview-text: the manifest's text open (the bridge's path and socket, the two hooks; no secret). Pass.
- guide: "Add AI Juggler's connector to Claude app · Work Max yourself": the four steps, the command with Copy, what shows it's done, and "Watching for it while these steps are open." Pass.
- connected: the connected session selected: "Session · Claude app · Reviewer", its pill "Reads messages on its next turn", "It talks in this pool through AI Juggler's connector.", and "AI Juggler's connector is in this app. Remove". Pass.
- new-pool: Who's in with Claude app · Work Max ticked: the side shows who's in, then the same consent card. Pass.

## Weak

- The App card's Add sits under the card (like Start one now), so the column grows by a row per Watched App.
- At 1280×800 the column holds three desktop cards before it scrolls; the ChatGPT thread's card is below the fold in every capture.
- New pool's desktop candidates all read "with AI Juggler's connector in it (added with your OK) its sessions talk in the pool; without it they're Watched", ChatGPT too, which can't take it yet; its card says so once it's in.
- The guide's "Show me how" button keeps the switch list's plain outlined style, a step down from the card's buttons.

## Round 5 (Casey's PC1 walk)

- card: under its title, what the connector is ("AI Juggler's connector is a small helper AI Juggler adds to an app so its sessions can read and send the pool's messages, notes and tasks."); "Show me how to add it by hand" in place of "Add it yourself instead". The inspector's Watched sentence says the same meaning. Pass.
- preview: opens with "This adds a small helper to your Claude app (Work Max) so its sessions can talk in this pool: 2 new files in its own settings folder; nothing of yours changes.", then "Nothing is written until you add it.", the files under a closed "Show the files", and Add to Claude app · Work Max with Cancel, all in view. preview-text: "Show the files" open, the manifest's text open. Pass.
- guide: "Add AI Juggler's connector to Claude app · Work Max by hand". Pass.
- All: the inspector is 380 px.

## The aij-test proof's follow-ups

- guide: the card's step now opens in view in the panel (the list scrolls to it), its Cancel focused; so do the preview and Remove, and the pool's delete and seal confirmations (a browser test at 1761×1348, 1280×800 and 1024×768). Pass.
- After Remove, a member's words follow the connector: Watched with the reason, never "Wakes on new messages" (unit-tested; no capture).

## The backend's round (desktop sessions, Remove anyway, reason codes, D-119)

Checked by eye, dark and light:

- sessions (new): the Claude app · Work Max App with the connector, its two sessions in the pool drawn under its card on a hairline: "Tidy the checkout tests" (a green dot: active lately) and "Fix the coupon rounding" (a grey dot: quiet lately), each name at the row's width, then "Member · reads messages on its next turn" / "Reviewer · …". The App card reads "1 open now" (never "No session open yet" over its own sessions). Pass.
- recipients (new): New message's To list has each desktop session by name and place, "Tidy the checkout tests · Claude app · Work Max" under Open now and "Fix the coupon rounding · Claude app · Work Max" under All. Pass.
- remove-anyway (new): a file in the Work App's connector changed: its card says Watched with "Fix" (as a session's card says it, was Add); its inspector's Remove step lists what it deletes, the changed SKILL.md in the warning colour, then "SKILL.md changed since AI Juggler added it, so Remove takes nothing out. Remove anyway takes the connector out whole, deleting that file too.", the danger button "Remove anyway (also deletes SKILL.md)" and Cancel, focused. The danger tint is lighter on this card so its red clears AA (4.87:1 in dark). Pass.
- connected: the connected session's line adds "A message you send with Deliver wakes it, whatever the pool's level." (D-119 5); Messages' Deliver says the same. Pass.
- members: the pool's checklist stays open with "Can't work yet" (the Claude app App has no connector yet), never "This pool is ready" (round 6 #2). Pass.
- Every reason a connector can't be added is worded (missing, unsafe location with its folder, not offered, unknown app, no folder, no connector); never the backend's own text (unit-tested; the ChatGPT card's line is unchanged).
- Weak: the danger button and Cancel don't fit one row in the 380 px inspector, so Cancel wraps under it.
- Weak: a desktop session's node isn't selectable on its own; its App's card is its door (role and level are the App's).

## Section titles fixed (2026-11-16)

Section titles re-rendered (6db085536): a colour token named like a type size (`--color-section` beside `--text-section`) had Tailwind build `.text-section` as a colour only, so every section title in the captures from 56f98a514 on was about 13 px regular grey. Re-captured and checked by eye against the earlier captures:

- Every capture: the inspector's title, the card titles ("Set up this pool", the consent card's) and New pool's "Who's in" are semibold ink again; remove-anyway's danger button has the lighter tint everywhere now (the Button's own, d26547319; the card's override is gone). Wording, controls and states are unchanged. Pass.

## Round 7 (AJ-E3011: Casey's worst moment, the round-6 done-gate)

Checked by eye, dark and light:

- new-pool: Who's in with Claude app · Work Max ticked: its own row says "Watched: can't talk in the pool yet." (warning colour), then what's missing in words, "AI Juggler's connector (a small helper AI Juggler adds to an app so its sessions can read and send the pool's messages, notes and tasks) isn't in it.", with Add and "Show me how to add it by hand", before Next. The card beside the list is gone: the row is where the eye already is. Review keeps its warning as the backstop. Pass.
- new-pool-added (new): after Add (the consent card's own preview, then "Add to Claude app · Work Max"), the row holds "AI Juggler's connector is in Claude app · Work Max", "Added. A running session picks it up at its next start." and when its sessions pick it up. Pass.
- preview-text: "Show the files" and "Its text" are buttons with aria-expanded (the aij-test driver's accessibility press did nothing on the old `<summary>`); the fold's text sits 2 px further from its chevron. Pass.
- Weak (unchanged): the ChatGPT row's note still says "with AI Juggler's connector in it … its sessions talk in the pool", though the Codex app can't take it yet; ticked, its row says why.
- The other captures re-rendered with under 60 px of noise and were left as committed.

## Round 7, items 6–9 (aij-test run 3)

Checked by eye, dark and light:

- new-pool, new-pool-added: Who's in says once, under its kind line, "Sessions in a desktop app talk in the pool once AI Juggler's connector (a small helper, added with your OK) is in their app; until then they're Watched: shown and counted, without the pool's tools."; each unticked desktop row says only where it stands, "Watched" (amber: ChatGPT) or "Can talk" (green: Claude app · Personal), beside "new ones join". The ticked row keeps its own consent line and Add. Pass.
- add-a-session (new): Add a session's More: Apps 4 has the same sentence once over the list; the ChatGPT row says "Watched" beside its Add, no row repeats the paragraph. Pass.
- remove-anyway: the refusal is titled "Nothing was taken out of Claude app · Work Max", then "SKILL.md changed since AI Juggler added it, so Remove leaves the connector as it is.", then "Remove anyway would delete:" with both files (the changed one in amber, said so), Remove anyway and Cancel. No "Deletes …" line says Remove will. Pass.
- desktop-line (new): Planner and the Work App's "Tidy the checkout tests" messaged each other; two lines run from the session's row to Planner's node, each way, with "2 messages" and "1 message" on labels kept apart. Pass.
- desktop-line-selected (new): the "2 messages" line selected (accent): the inspector reads "Planner → Tidy the checkout tests", its Talk rule set to Ask first, "This line has its own rule; the role pair Member → Member says Allowed…", and the label reads "2 messages · Ask first here" (wrapped in two lines between the node and the row). Pass.
- The pool page following sessions live (round 7 #6) has no capture: a unit test drives a session's start and end events with no navigation.
- Weak: at 33 % the line from Planner's node runs close to the "1 waiting" chip; the labels sit on the lines' straight middle.

## The inspector's scroll edge (2026-11-16)

- guide, preview, preview-text, remove-anyway (both themes): the inspector's body is scrolled to the step, so a hairline with a soft shadow now runs under the title, kind and status pill (the app's scroll edge, as the rail's list has). The section sliding under it reads as more above, not as a clipped line. Nothing else moved. Pass.

## 0.5.1 design critique (2026-11-24, Opus, VALIDATION §5)

Opened at full size: new-pool (dark) and card (light) from the 0.5.1 shoot, and new-pool and new-pool-added again after the guide-link fix, beside the D-126 who mock (`d126-rich-ui/who-*`) and the calm reference. What 0.5.1 changed: calm surfaces (the inspector, member cards and the consent card separated by tone, the consent card on the raised tone with a soft shadow), the rail's rows, and the New pool steps' foot.

- **card (light):** the selected member card has the canvas's accent ring (selection); the inspector reads "Claude app · Work Max", "App · Member", "None open now", the Watched line, then the consent card "Add AI Juggler's connector to Claude app · Work Max so its sessions can talk in this pool" with what it writes, an example, "How desktop apps join a pool ↗", Add and "Show me how to add it by hand". It holds.
- **new-pool (dark), before the fix:** "Read the 2-minute guide" wrapped into two centred lines with its ↗ floating at the column's right edge (the mock has it on one line, left-aligned, at 1440). **Fixed** (7e858e860, d7f2693cd): the guide link wraps left-aligned, "Read the 2-minute / guide ↗", the arrow kept beside its last word. Re-rendered and checked by eye.

| # | Line | Score | Note |
|---|---|---|---|
| 1 | Job | 5 | Add the connector with consent, see what it writes, remove exactly that. |
| 2 | Prominence | 4 | The consent card is the inspector's main block when the app needs it. |
| 3 | Default | 4 | Nothing is added without the user's Add; Preview and add first. |
| 4 | Mode | 4 | Rich wizard and canvas, calm inspector. |
| 5 | Mock-up | 4 | As the who mock; the selected app cards' accent ring is ~2 px with a dark gap, heavier than the mock's 1 px line (98-pool-setup's note). |
| 6 | Areas | 4 | Steps, form, preview; canvas, cards, inspector. |
| 7 | Colour | 4 | Amber only for Watched; accent for selection and Preview and add. |
| 8 | Type | 4 | Card title semibold ink, body ink-2. |
| 9 | Actions | 4 | Next names its step; Make pool now secondary; the consent card's Add the inspector's one filled button. |
| 10 | Serious | 5 | What it writes, an example, the guide, Remove takes out exactly what it wrote; Remove anyway lists the files. |
| 11 | Doors | 4 | The guide opens; "Show me how to add it by hand". |
| 12 | Words | 4 | The inspector says what the connector is twice, in the Watched line's brackets and again in the card's first sentence one line below (desktop-members.test pins the bracket since Casey's PC1 walk, where it is first named); the ChatGPT row's note still says its sessions talk once the connector is in, though the Codex app can't take it yet. |
| 13 | States | 4 | Watched, added, connected, refused (Remove anyway) all captured. |
| 14 | Consistency | 4 | Card, chips, scroll edge from the kit. |
| 15 | Accessibility | 4 | Folds are buttons with aria-expanded (round 7). Not re-walked this round. |
| 16 | Hand walk | 4 | aij-test runs 1–3 (round 7); not re-walked here. |
| 17 | System prompts | 5 | Writing into the app's own folder raises none; nothing in the background. |
| 18 | Usability | 4 | AJ-E1548 R11: no providers' terms here. AJ-E1547: no system dialog from this flow. Match. |

Lowest: 4.

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: The lens switch's chosen segment is a solid fill. Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** The pool header says "5 running" (was "5 open"); the member card says "No sessions yet" and "No sessions here now" (was "No session open yet", "None open here now"). The connector card's words are unchanged.

Scores stand.

## 0.5.8 round (2026-12-10)

Re-captured on release/0.5.8 in 0.5.8's capture round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; a Sonnet checker opened old and new for the family's most-changed captures, and Opus checks every flag.

**What changed.** A few rows differ in the blurred backdrop or the rail (cause 1 or 8); the recipients dropdown and sessions list are unchanged.

Scores stand.

## 0.5.10: a CLI App in a pool (AJ-E3015, D-198, 2026-12-14, Opus)

New captures, cli-app and cli-new-pool (both themes), opened at full size beside members, card and new-pool. A Claude Code CLI App ("Claude Code CLI · Side projects", its own folder) is an App member. Its card looks exactly like the Claude app profile's below it: the App and Member chips, "No sessions yet · new ones in any project join", "Watched: its app has no AI Juggler connector", and Add under it. Selected, its inspector shows the same Watched paragraph and the same consent card, named "Add AI Juggler's connector to Claude Code CLI · Side projects so its sessions can talk in this pool". In Who's in, the ticked CLI App's card gets the same connector line with Preview and add, in the same place and tone as the Claude app's (new-pool). Nothing on these screens differs by kind except the kind's own name ("Claude Code CLI · Terminal", "Claude app · Desktop app"). Alignment, spacing, type and both themes match the family; the words are plain and say the same thing for both kinds.

**What changed in the existing captures.** card: the example reads "a session in Claude Code · Work reads…" (it was "a Code session in Claude · Work"), so it fits every kind of app. add-a-session: the list's note reads "Sessions in an app talk in the pool…" (it was "in a desktop app"). Nothing else moved.

**Found and fixed while shooting:** the inspector named a CLI App "its app", because the pool's inspector read Apps without the folders. It now reads every App.

Scores stand.

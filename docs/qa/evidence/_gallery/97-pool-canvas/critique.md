<!-- captures: debd81fadec8 -->
# 97-pool-canvas: the Pools screen and a pool's canvas

Design critique (D-57, AJ-E2814) against the reference screens: the row menus (77-menus), the rail's order menu, Usage and Processes. The baseline note says what changed on purpose; this says whether it is good.

## Checklist

| Check | Finding |
|---|---|
| Grid | Header, canvas and inspector share the page card's edges; nodes sit on the automatic layout's rows (lead on top). |
| Hierarchy | Pool name, then its facts line; on the canvas the member's name leads, its state second; the inspector uses the app's section titles. |
| Spacing | The inspector's rows keep the 8 px rhythm; the palette's folded line is the one header in letter-spaced capitals. |
| Icons | The canvas toolbar (zoom, fit, Tidy up) and the header's Tasks and Messages carry the app's icons. |
| Shared controls | Canvas · List is the shared Segmented; Agents is the shared Picker. |
| Disabled reasons | Removing a member a pool needs says why on the palette while you drag. |
| Plain words | "1 message waiting", "Paused at the hop limit", "Let it continue", "Don't deliver". |
| Type sizes | Fixed in this branch: below 100 % the nodes draw at true size (12 px and up); full cards from 100 %. |
| Both themes | Checked dark and light; the waiting glow reads in both. |
| 1280×800 and 1024×700 | 1280 opens on the canvas at fit; under 1100 px a pool now opens in the List view unless you chose one. |

## Good

- Nodes, edges and asks read as a diagram; the inspector's sections (This pool, Live) use the app's section titles.
- The inspector on a member or an edge answers in place (Allow once · Deny, Deliver); the List view shows the same members as rows with who talks to whom.
- Tasks and Messages take the page's width; the Pools screen's cards have a live mini-map.

## Weak

- At fit the node text was about 9–10 px, under the 12 px floor, and edge labels ("Paused at the hop limit") were tiny (fixed in this branch, below).
- The palette's "ADD A SESSION" in letter-spaced capitals is the only such header on the page.
- The new pool's centred hint card floats in a large empty canvas.
- The badge's panel and the edge's panel are a card inside a card (the ask's own bordered box in the panel); in canvas-badge-open and canvas-edge-badge-open (both widths) the open panel covers Tax rules research's name until it closes, and at 1024 the "Paused" panel also cuts "Spike: payment sandbox" to "Spike: payme".
- canvas-full (both widths): the ADD A SESSION palette sits over Planner's card, the 1024 zoom bar lies over the bottom row's text, and the side nodes are cut at the board's left edge ("cart totals", "ayment san…").
- inspect-member (both widths): the selected node's ⋯ button covers the end of "Checkout copy pass".
- list-1280x800, list-default-1024x700: the members' times ("2 min ago", "just now") are in the monospace face.

## Fixed

- Re-render: Tasks and Messages over the canvas take the page's width (they sat beside the inspector, a column a few words wide); the Live feed's times stay on one line; "View as list" says "the List view".
- Polish (0.3, this branch): semantic zoom. Below 100 % the nodes keep their places but draw their words at screen size: the name at 13–14 px, the state dot and word at 12 px, the account line where the node has room, and the waiting count as a badge you click to answer its asks in place. What waits on an edge becomes a small badge ("1 waiting", "Paused") that opens Deliver, or Let it continue and Don't deliver. Full cards, with the ask answered on the card, from 100 % up. The switch fades only with reduced motion off; remembered places, the automatic first layout, Tidy up and Fit work in both forms.
- Polish (0.3, this branch): under 1100 px a pool opens in the List view unless you chose a view for it; the choice is kept per pool.
- Second re-render (seen by eye): an agent's ask on an edge (answered on its sender's node, so the edge has no label) no longer takes a label's room. It had pushed the other way's "1 waiting" badge (Planner → Fix the cart totals) about 80 px off its line into empty canvas; the badge now sits on its dashed edge. Vitest: "an ask's edge takes no label's room".
- Second re-render (seen by eye): in a narrow box at fit (1024 px, 56 %, about 130 px wide) a two-line name is 12 px, so "Spike: payment sandbox" reads whole instead of "Spike: payment…"; at 1280 (69 %) names stay 13 px. Vitest: "a narrow box at fit draws a two-line name at 12 px".

- Edge routing: an edge between two members of one row that aren't neighbours (Fix the cart totals → Review the checkout steps, paused at the hop limit) ran straight behind the member between them. It read as two short edges through Checkout copy pass, and its "Paused" badge, pushed off that node, read as Checkout copy pass → Tax rules research. An edge that would cross a node now bends round it, on the side where its label has room and, where it can, no other edge runs. Its badge sits on its own line. At fit it arcs under Checkout copy pass with "Paused" on the arc; at 100 % it arcs over, so the full chip doesn't cover that node's ask. Vitest: "an edge never runs behind a node".
- One count: the header said "1 asks you" (only agents' asks), while the Pools card said "4 need you" and the node badges added up to 4. Both now count the same things in one place (asks, held deliveries, agents' questions, tasks waiting on you, and sessions whose state needs you), and the header says "4 need you". Vitest: "the pool's header says what its Pools card says".

## Captures

| Capture | What is on it | What changed in 0.3 |
|---|---|---|
| pools-screen-1280x800, -1024x700 | Every pool as a card with its canvas in small; Checkout team says "6 sessions · 4 need you · 2 tasks moving" (0.4.1 rc33: was "6 members"); two project pools labelled. | New screen (AJ-E2808). |
| canvas-1280x800 | Checkout team at fit (69 %): Planner (lead) on top, five members under it, each compact — a state dot, its name (on two lines when long), "Lead · Working" or its state word, all 12 px and up; amber count badges on Checkout copy pass (1), Review the checkout steps (2) and Tax rules research (1); "1 waiting" on Planner → Fix the cart totals' dashed edge, and "Paused" on Fix the cart totals → Review the checkout steps, whose dashed edge arcs under Checkout copy pass; the header's "4 need you"; the inspector's Live feed. | New. This branch: compact nodes at fit (the cards' words were 9–10 px), edge waits as badges. |
| canvas-1024x700 | The same pool at 1024 (56 %), opened on the canvas from the List view: the same compact nodes, names wrapping to two lines at 12 px, "Spike: payment sandbox" whole. | New. This branch: compact nodes; the window starts in the List view, the canvas chosen. |
| canvas-badge-open-1280x800, -1024x700 | Checkout copy pass's badge pressed: a small panel under the node with "Checkout copy pass wants to message Planner" and Allow once · Deny, focus on Allow once. | New state (this branch). |
| canvas-edge-badge-open-1280x800, -1024x700 | The "Paused" badge of Fix the cart totals → Review the checkout steps pressed (on its arc under Checkout copy pass): "Paused at the hop limit" with Let it continue · Don't deliver. | New state (this branch). |
| canvas-full-1280x800, -1024x700 | At 100 % (the zoom button): full cards — tool, name, account · tool, state · task — the ask answered on Checkout copy pass's card, "1 message waiting · Deliver" and "Paused at the hop limit · Let it continue · Don't deliver" on their edges (the paused one arcs over Checkout copy pass, clear of its ask). | New state (this branch). |
| list-default-1024x700 | Checkout team opened at 1024 with no view chosen: the List view (six member rows, who talks to whom), List lit in the switch. | New state (this branch). |
| inspect-member-1280x800, -1024x700 | Checkout copy pass in the inspector: its ask with its answers, who it talks to ("To Planner"), its tasks and usage. | New. |
| inspect-edge-1280x800 | Planner → Fix the cart totals: the three messages between them. | New. |
| inspect-pool-1280x800 | The pool's settings in the inspector: what agents may do, the rule "Take a task", delivery and the hop limit of 5. | New. |
| list-1280x800 | The List view: six member rows and seven lines of who talks to whom. | New. |
| messages-panel-1280x800 | Messages over the canvas, the page's width. | New; re-render fix. |
| new-pool-1280x800 | A new, empty pool: its name field focused ("New pool"), "No one in this pool yet". | New. |
| list-names-1280x800, -1024x700 | The List view beside the inspector, both themes: six member rows, each name whole or cut with an ellipsis after at least its first 8 characters (the whole name on hover), its state word whole, the tool's mark, the time and the role menu in one column each. | New in 0.5.5 (H44, 38f4b0305); the test measures each row. |

## 0.3.2

The canvas gains the most from the 0.3.2 surfaces: in dark the dotted board, the nodes and the inspector are three distinct steps, so Planner's violet frame and the amber "needs you" frames on Checkout copy pass, Review the checkout steps and Tax rules research read at a glance in canvas and pools-screen; in light the white nodes and Pools cards sit on a grey ground. The design fixes show in dark only: the lighter accent on the header's New session, the logo mark, Planner's frame and the violet edges, the new pool's focused name field, Change what agents may do… and inspect-member's "1 Allow once", the one filled button beside a quiet "2 Deny"; light changes only by a pixel in the This Mac line. The top bar stays one row, with "This Mac · Plenty of room" at 1280 and "7 to clean up" whole at 1024 (the list folded, no This Mac line). New session and New pool are the solid violet primaries, New message leads messages-panel, and the inspector's section labels (THIS POOL, LIVE, WAITING ON YOU) sit dimmer than their values, which makes inspect-pool's long settings column easy to scan. The old overlaps are all still there: in canvas-badge-open and canvas-edge-badge-open the open panel covers Tax rules research's name, and at 1024 the "Paused" panel cuts "Spike: payment sandbox" to "Spike: payme" (canvas-badge-open-1024, whose panel sits higher, leaves Spike whole); in canvas-full the ADD A SESSION palette sits over Planner's card, the 1024 zoom bar lies over the bottom row's text, and side nodes are cut at the board's left edge; in inspect-member the selected node's ⋯ button covers the end of "Checkout copy pass". The List view's times ("2 min ago") are in the monospace face, as before.

## 0.4.1 re-score (2026-11-07, AJ-E3305)

The whole family was retaken on release/0.4.1 for the 14-line re-score (AJ-E3305, `docs/qa/0.4-walks/design.md`) and opened on contact sheets, both themes, 1280 and 1024. Shared with every screen since the last shoot: the header's New session is tinted (one filled button per view), the Floor button is a split control with its own menu, This Mac's line is its dot below 1120 px, and the rail's App headers put the profile first.

A pool you made shows its scope as a chip ("Scope every project") and sealed when kept apart (9b6b9c96b). The New pool wizard (new-pool-*) is in the family: the Build Mac template says "in a later release", not "(0.5)" (9d96ccd06). At 1024 a node's name cuts at 45 % zoom (design.md, under 4, item 3).

## 0.4.1 rc33 (2026-11-11): sessions, said as sessions

The rc33 P5 walk read "0 members" on a pool whose Account member was there: the card counted sessions under the word for member rows. pools-screen (both widths, both themes) now says "6 sessions · 4 need you · 2 tasks moving", "1 session · quiet" on docs-site and storefront, the word the pool's header uses ("5 open in AI Juggler · 6 in all"). canvas, canvas-badge-open, canvas-edge-badge-open and canvas-full: the inspector's This pool row reads "Sessions 6 · lead Planner" (was "Members"). Only these 20 were retaken, in the pinned container; nothing else on them moved. The overlaps listed under Weak are unchanged.

## 0.4.6 (AJ-E3011, AJ-E3012): the setup in order, one selection, the inspector titled by it

new-pool-* (both widths, both themes) now walks eight steps instead of four: How to start (Start from scratch is the first, full card; the small "Set up by hand" link is gone), Where, Who's in, Who leads, Everyone else, Who may message whom, On their own, Review — each with a heading and a why-line, the order ticked down the side, and the foot saying what the rest is filled in with from Who's in on. new-pool-roles-* belongs to the old four-step wizard and new-pool-1280x800-* to the removed "by hand" path; both stay as the earlier evidence their manifests cite. canvas and inspect-*: the nodes stand off the board by surface, no hairline and no amber glow (a need is its word, dot and badge, L2); the inspector leads with the selection's own title, its kind and App, and a status pill, its title edge in the accent; the selected node has the one ring (2 px accent, 2 px offset) on 0.5's raised `--color-selected`; the header's picker says "On their own: Work together". inspect-pool opens the pool's own setup above its settings (who leads, how everyone else joins with the role cards, who may message whom as a line per role, what they may do on their own) and the custom actions only when Custom is chosen.

- Weak, new: the node's ⋯ on a selected card still overlaps a long name at 100 %; with four broad members the canvas fits smaller and compact names break mid-word (the compact form's `break-words`).
- Fixed (the coordinator's check): compact names break only between words, and a word wider than its room makes the name one line with an ellipsis ("Fix the c…", "Checko…"); the Lead's state line ends in an ellipsis too ("Lead · Worki" was cut mid-letter at 45 %). inspect-member-* drops the pool's "Setup 2 of 6" line: it shows only on the pool. new-pool-talk-* and new-pool-review-*: the feature-team template's Observer row reads Blocked, calm, and the review says "an Observer only reads".

## 0.4.6 round 2 (AJ-E3011)

canvas, inspect-* and new-pool-* (both widths and themes): the header's switch reads **Diagram | List** (the walks read "Canvas" as a drawing area); broad cards say "No session open yet · new ones in any project join"; new-pool-* carry the round 2 words (the chips, Who's in in words, the labelled pickers, On their own's radios, Review's Team tools line; see 98-pool-setup).

## 0.4.6 round 4 (AJ-E3011)

- canvas, canvas-badge-open, canvas-edge-badge-open, canvas-full (1280×800), list: the pool is ready, so the inspector shows "This pool is ready" and "What happens next: Planner leads; their messages show here." in place of the setup checklist; inspect-pool's compact setup line reads Ready. Checked dark and light. Pass.
- new-pool-lead (both sizes): an App's next session "takes charge as soon as one of its sessions starts in storefront". new-pool-review: Team tools as one line, then "What happens next: Open a session in storefront: it joins; their messages show here." Pass.
- Delete on a node (and the inspector's Take out of the pool) is held like Stop: a toast with Undo; letting it run takes it out (the keyboard test checks Undo keeps it and nothing is sent).
- The 1024×700 captures re-rendered with under 50 px of noise and were left as committed.

## 0.4.6 round 5 (AJ-E3011, under D-55)

- Every capture with the inspector: 380 px at first (was 340), resizable 360-420 from its left edge; the canvas gives up the 40 px.
- An empty pool's page opens in its guided setup (98-pool-setup/empty-pool-setup); these captures' pools have members, so they stay on the diagram.
- Adding from the palette keeps the added row in place, marked Added, so the next Add doesn't move (a browser test measures it).

## 0.4.6 round 6 (AJ-E3011)

Checked by eye, dark and light:

- canvas, canvas-badge-open, canvas-edge-badge-open, canvas-full (1280×800), list: the ready box ends with the first prompt to give and a Copy link: "Then tell Planner: “Plan the work in every project, hand out tasks.” Copy" (round 6 #10). Pass.
- new-pool-everyone (both sizes): the member's name takes its row's width, its Role and On its own pickers on the line under it (round 6 #8); the hint reads "Its role, and On its own: what this member may do without asking, if different from the pool." (#9). Pass.
- The 1024×700 canvas captures, inspect-member, inspect-pool and messages-panel re-rendered with under 50 px of noise and were left as committed.
- Weak: "in every project" makes the prompt read long for an every-project pool ("Plan the work in every project").

## Section titles fixed (2026-11-16)

Section titles re-rendered (6db085536): a colour token named like a type size (`--color-section` beside `--text-section`) had Tailwind build `.text-section` as a colour only, so every section title in the captures from 56f98a514 on was about 13 px regular grey. Re-captured and checked by eye against the earlier captures:

- Every capture (both widths and themes; pools-screen at 1024 unchanged): the inspector's title ("Checkout team", the selected member's or line's name), List's "Members" and "Who talks to whom", Messages' title, New pool's step titles ("How to start", "Where", "Who's in", "Who leads", "Everyone else", "Who may message whom", "What they may do on their own", "Review") and the rail's wordmark are 15 px semibold ink again, as Hierarchy above says; what's under them sits 1-4 px higher. Wording, controls and states are unchanged. Pass.

## Round 7 (AJ-E3011)

Checked by eye, dark and light:

- new-pool-* (both widths): the side list's step 5 reads "Who builds, who checks" (was "Everyone else", Sam missed that the checker is picked there); new-pool-everyone has it as its title with "Each member's role, and how new sessions join."; new-pool-lead's footer reads "Next: Who builds, who checks"; new-pool-review's row says it too, on two lines in its label column like "Who may message whom". Pass.
- new-pool-template (both widths): the closed "What a pool is" no longer keeps an empty 8 px gap under it (the app's Disclosure is a button with aria-expanded now, so an accessibility press opens it), so How to start sits 8 px higher. Pass.
- inspect-edge (both themes): the line's conversation is drawn, on the panel's gutter (the selection-line fix). Pass.
- The other captures re-rendered with under 60 px of noise and were left as committed.

## 0.4.6 rc3: D-126 and the calm running view (2026-11-18)

Checked side by side with the mock-ups (`d126-rich-ui` running and canvas, calm round 2) in both themes. The coordinator approved rounds 2 and 3.

- **canvas-*, canvas-full-*, inspect-member-*: the running pool is calm** (0f61081b4, dfb1eab7a).
  - Logos are muted at rest, and full colour on a node that needs you or is selected.
  - A node's need is one amber word on the node ("Asks you +1"). The corner number badges are gone.
  - Lines say nothing at rest.
  - A pair that wrote both ways is one line with an arrowhead at each end.
  - The default fit is about 64 % (was 53 %), so every title reads whole.
  - A pool never laid out opens tidy.
  - Pass.
- **inspect-edge-*: a chosen line.** It is lit and dashed while a message waits on it ("2 messages · 1 waiting"). Its inspector offers "The other way: B → A · n", one click. Pass.
- **canvas-edge-badge-open-*: a paused line opened on its node.** The capture keeps its old name; it shows a paused line opened on the node it was going to. Pass.
- **canvas-setup-* (new): the setting-up canvas, the planned team.**
  - "Your team is drawn. No one has joined yet." shows only where it clears the cards and the zoom bar (49f802c69, 1a6de6b10). At 1280 × 800 it is hidden; at 1440 × 900 it shows (the gallery's check).
  - "Setting up · 6 of 7" is in the header. Pass.
- **new-pool-* (the setup's steps):**
  - Who's in has no Apps/Sessions/More switch. It follows the mock: Your apps as logo cards, then Sessions open now, then "More ways to add" as a fold.
  - App cards lead with the App's short name ("Work Max"), with "Claude Code CLI · Terminal" under it (5340bf42f).
  - A step's text breaks where its name does (63a1f9cb3).
  - Pass.
- **Kept deviations from the mock:**
  - The fixture's six-member pool draws compact cards (the mock shows three full ones).
  - "4 need you" sits beside the pool's title.
  - The rail and the page header are pre-calm (app-wide calm is 0.5).
- **Known, not fixed:** at 1024 × 700 and 100 %, the bottom-left full card's More button sits under the zoom bar. The 100 % view is centred; panning reaches it.

## 0.5.1

Re-captured on 0.5.1; only the shared chrome changed in these screens. The rail's head now starts past the traffic lights, its rows hold a fixed dot column (tools on hover), cards and panels separate by tone instead of a border, a chosen item is a fill, and the top bar's bottom line is calmer. The diagram, the new-pool wizard and the pools list are unchanged.

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: The diagram is unchanged; the lens switch's chosen segment is a solid fill; the waiting-on-you card is a tone card. Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.5 baseline round: the List view's names (H44)

list-names-1280x800 and -1024x700, dark and light, opened by eye (2026-12-04). The row is its own container since 38f4b0305: under 40rem the tool is its mark alone and the gaps close, so a name keeps about 95–140 px at 1024.

- Good: no name is cut to a letter any more (was "Pl…", "F"). At 1280 four of six names read whole and the two long ones keep most of their words ("Review the checkou…", "Spike: payment sandb…"). Every state word reads whole, in its colour ("Asks you" amber). The tool's mark, the time and the role menu each line up in one column, and the role column holds Reviewer and Observer as well as the shown Lead and Member. Nothing spills off a row. Both themes read the same.
- Weak: at 1024 five of six names are cut ("Fix the cart t…", "Checkout co…", "Review the …", "Tax rules rese…", "Spike: payme…"), so telling members apart takes the hover or the second line. Where a name is cut, its "· State" keeps a gap after the ellipsis ("Spike: payme…  · Ended"), which reads as a separate column. The times ("just now", "2 min ago", "5 h ago") are still in the monospace face, as in list-1280x800.
- Score: works; the H44 fix holds. Pass, with the Weak items above for a later polish (a name could take the role menu's room on a narrow row, the role shown as its icon).

**0.5.5: retired captures removed.** new-pool-1280x800-* (the removed "by hand" path) and new-pool-roles-* (the old four-step wizard) are gone: no spec writes them. The wizard's steps are new-pool-<step>-*. AJ-E2807's manifest cites new-pool-1280x800 at its commit, and git history keeps them.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** New pool at 1024: the live diagram preview no longer squeezes in; a one-line summary strip of the pool sits on top instead ("storefront team · Claude Code CLI, and every new session in storefront · No lead yet", the FlowLayout fold rule), so the four role cards read in full and each member row shows Member · Reviewer · Observer on one line. The List view's names are the section above (H44).

Scores stand; line 6 gains at 1024.

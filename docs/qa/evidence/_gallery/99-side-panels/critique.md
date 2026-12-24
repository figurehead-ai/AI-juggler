# 99-side-panels: collapsible side panels

<!-- captures: 8d56cdd3f9d1 -->

Design critique (D-57) of the shared side-panel behaviour (maintainer's "side panels collapsible" rule, e6725ebd9): every side panel has the shared toggle (⌥⌘B) and a slim edge when hidden, against PAT-SURF, the design system and the critique checklist (VALIDATION §5). New family, 21 frames: light and dark of each state below.

**What the family shows.**
- `home-narrow-1120`: Home at 1120 px; the right column (Your apps and runway) has collapsed to a slim vertical edge labelled "Apps and runway" with its toggle on top and the running apps' marks (red cross, amber dot) under it. `home-narrow-floated-1120`: that edge opened as a floating panel over Home, titled "Apps and runway" with the one Your apps card (runway in each App's row, an "Out · resets 4:13 AM" chip) and a close mark.
- `session-bot-docked-1440`: a session page with Bot docked on the right (it shows "Set up Bot" and "Checking what this Mac can do…"), the session's inspector folded to a slim "About this session" edge. `session-bot-docked-floated-1440`: that edge opened as a floating "About this session" panel (Where it runs, Runway, Apps that can take it over) over the conversation.
- `session-bot-floating-1280` and `session-bot-floating-1024`: Bot floating over the page, with its "Pin to keep Bot beside the page." hint; at 1024 the rail is the compact icon column. `session-bot-pinned-1280` and `-1024`: Bot pinned beside the page, the page narrowing to make room and the inspector edge sitting between them.
- `session-hidden-1440`: Bot hidden, the inspector folded to its edge, the conversation taking the full width. `session-nobot-1024`: no Bot panel; the inspector open as a column (Where it runs, Runway) beside the conversation. `session-edge-zoom200`: a 200 percent crop of the inspector's slim edge.

**Judged.** Dark and light side by side at 1024, 1120, 1280 and 1440. The slim edges are the same pill everywhere (toggle on top, vertical label under it), so one learned gesture opens any panel; the floated versions keep the page readable behind them and carry their own close mark. Tone and soft shadow separate the panels, no bright borders. Nothing is clipped except where noted below.

| # | Line | Score | Note |
|---|---|---|---|
| 1 | Hierarchy | 4 | The page stays first; a hidden panel costs one slim edge, an opened one floats above without moving the page. |
| 2 | Prominence and prime space | 4 | Panels give their width back to the page when hidden (hidden-1440 reads edge to edge). |
| 4 | Mode | 4 | Calm monitoring surface: tone, no outlines, one filled primary (Go to it) per page. |
| 6 | Areas | 4 | Floating panels separate by a soft shadow and tone, not a bright border. |
| 7 | Colour | 4 | Accent only on the primary and links; amber and red only for what needs you. |
| 11 | Plain words | 4 | "Apps and runway", "About this session", "Pin to keep Bot beside the page."; no internal word. |
| 14 | Consistency | 4 | The same edge, toggle and close mark for the right column, the inspector and Bot. |
| 15 | Both themes | 4 | Dark and light checked; the edge's label and toggle read in both. |
| 19 | Rich-mode colour | n/a | Monitoring surface, not a rich-mode form. |

**Weak.**

- Every Bot capture shows the "Set up Bot / Checking what this Mac can do…" state, so the family never shows Bot's real content docked, floating or pinned; a user judging the panels sees an empty-looking one.
- `session-edge-zoom200`: the slim edge's label is cut ("About this sess…") in a 62 px crop, so it proves little; capture the whole edge.
- The left rail's own collapsed state (slim edge, ⌥⌘B) appears only as the compact icon column at 1024; no frame shows the rail hidden to its edge at a wider size.
- In `session-bot-pinned-1024` the inspector's edge sits against the conversation card's right side, so the card looks cut by the pill; a few pixels of gap would read better.

**Opus check (2026-12-10).** the Bot panel shows its setup state (“Checking what this Mac can do…”) because the gallery has no engine; Bot's answers are covered by 99-bot-breakdown. The 200 % zoom edge label ends in an ellipsis by design.

## The reply area without "Continue here…" (2026-12-24)

The maintainer on Nightly 0.5.15: beside Go to it, "Continue here…" read as a way to answer, and it switched accounts, which the page's own Switch account… already does. It is gone from under the conversation. What is left is one sentence and, where the session is open, Go to it. Every re-captured picture was compared with its last one, the change outlined, and opened by eye in every theme it has: Go to it stands alone at the right of its sentence, nothing moved over anything else, and no picture says "Continue here…" any more.

Scores stand.

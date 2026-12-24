<!-- captures: 2e4c8481ab00 -->
<!-- captures: pending -->
# 99-resume: an ended session's Resume

Design critique (D-57) against the session page header (92-session-pages). New family (AJ-E2908).

## Checklist

| Check | Finding |
|---|---|
| Grid | The header's actions: Continue in another app…, Resume (primary), Relaunch. |
| Hierarchy | Resume is the one primary action on an ended session. |
| Spacing | The header's button rhythm. |
| Icons | None. |
| Shared controls | The shared Button. |
| Disabled reasons | When it can't resume, the button says why (unit-tested; not in this preview). |
| Plain words | "Resume", "Relaunch". |
| Type sizes | The header's. |
| Both themes | Checked dark and light. |
| 1280×800 and 1024×700 | Both. |

## Good

- The ended page leads with picking up where it left off.

## Weak

- Resume and Relaunch sit side by side; the difference (same conversation vs a fresh start) is only in their tooltips.

## Fixed

- Nothing on first render.

## 0.4.1 re-score (2026-11-07, AJ-E3305)

The whole family was retaken on release/0.4.1 for the 14-line re-score (AJ-E3305, `docs/qa/0.4-walks/design.md`) and opened on contact sheets, both themes, 1280 and 1024. Shared with every screen since the last shoot: the header's New session is tinted (one filled button per view), the Floor button is a split control with its own menu, This Mac's line is its dot below 1120 px, and the rail's App headers put the profile first.

Unchanged in design: Relaunch then Resume, each with its line under it, "Ended 2:03 AM" once, This Mac on the facts line (a session's door to This Mac since 9b6b9c96b).

## 0.5.1 design critique (2026-11-24, Opus, VALIDATION §5, batch B3)

Re-captured (release-04-screens' Resume, 1280×800 and 1024×700, both themes); opened at full size: ended-page-1280x800-light. Only the rail's lens moved (F53). The ended page leads with Resume, the one filled button, with "Same conversation" under it and "Fresh conversation" under Relaunch, "Ended 2:03 AM" once in the chip, the conversation drawn as the Claude app draws it, Where it runs and Apps that can take it over beside.

- **Closed since 0.4.1:** Resume and Relaunch differ in words under each, not only in their tooltips.
- **Weak, kept:** Run in AI Juggler sits beside Resume as a fourth header action; it is rare and could live in ⋯.

| # | Line | Score | Note |
|---|---|---|---|
| 1 | Job | 4 | Pick an ended session up where it left off. |
| 2 | Prominence | 4 | Resume is the most prominent thing on the page. |
| 3 | Default | 4 | Resume is the default, Return. |
| 4 | Mode | 4 | Calm. |
| 5 | Mock-up | 4 | Matches 92-session-pages' header. |
| 6 | Areas | 4 | Header, conversation, side cards by tone. |
| 7 | Colour | 4 | Violet only on Resume. |
| 8 | Type | 4 | Captions under Relaunch and Resume in muted 12 px. |
| 9 | Actions | 4 | One filled primary named by its outcome. |
| 10 | Serious | 4 | Relaunch says it starts fresh. |
| 11 | Doors | 4 | Account, Folder, Project are doors. |
| 12 | Words | 4 | "Same conversation", "Fresh conversation". |
| 13 | States | 4 | "Its terminal output wasn't kept, so this is its conversation." said once. |
| 14 | Consistency | 4 | The session page's kit. |
| 15 | Accessibility | 4 | axe clean in the capture runs (no serious or critical); keyboard and zoom not re-walked this round. |
| 16 | Hand walk | 4 | Not re-walked by hand here; captured from the fixtures, both themes. |
| 17 | System prompts | 5 | Causes no system prompt. |
| 18 | Usability | 4 | AJ-E2908's intent (Resume first on an ended session) holds. Match. |

Lowest: 4 (every line 4 or 5).

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** The ended page's conversation opens on its last turns (J20) with a find icon; under it "It ended, and its tool can't go on with it from here." with Continue here… and What does this mean?; the header's pane toggle; the account chip shows the account only ("Work Max").

**Weak.** The reply area is taller than its line needs (J32, open).

| # | Line | Score | Note |
|---|---|---|---|
| 6 | Areas | 3 | Was 4: the reply area takes room from the conversation (J32). |
| 12 | Words | 4 | "It ended, and its tool can't go on with it from here": plain. |

The other lines are as the sections above scored them.

## 0.5.5 fix round (2026-12-04)

Re-captured on HEAD 2ae5e8010 after the fix round for J32 to J39 (gate 354 passed). Every changed capture was diffed against the last round's and classified by cause; the coordinator checked each one by eye, and Opus opened old and new side by side for the family's most-changed captures.

**What changed.** Under the conversation, the reply area is one compact row: the sentence, then Go to it or Continue here… beside it, and What does this mean? under it (J32). The conversation keeps its room.

| # | Line | Score | Note |
|---|---|---|---|
| 6 | Areas | 4 | Was 3: one compact reply row (J32 fixed). |

The other lines are as the sections above scored them.

## The reply area without "Continue here…" (2026-12-24)

The maintainer on Nightly 0.5.15: beside Go to it, "Continue here…" read as a way to answer, and it switched accounts, which the page's own Switch account… already does. It is gone from under the conversation. What is left is one sentence and, where the session is open, Go to it. Every re-captured picture was compared with its last one, the change outlined, and opened by eye in every theme it has: Go to it stands alone at the right of its sentence (an ended session has the sentence and What does this mean? only), nothing moved over anything else, and no picture says "Continue here…" any more.

Scores stand.

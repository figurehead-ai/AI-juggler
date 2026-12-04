<!-- captures: 760b49ab0035 -->
<!-- captures: pending -->
# 99-account-quality: how an Account's sessions went

Design critique (D-57) against the Account page (99-account-page) and a session's signals (92-session-pages). New family (AJ-E2903).

## Checklist

| Check | Finding |
|---|---|
| Grid | A section under Limits; each signal a row: its name in a left column, the figure and its source on the right. |
| Hierarchy | The figure bold, its source muted under it; a figure that isn't reported is plain, not bold. |
| Spacing | The section's row rhythm; the pending note under the rows. |
| Icons | The gauge icon Limits uses. |
| Shared controls | Section. |
| Disabled reasons | "Codex doesn't record errors in its files", "Not reported by Codex" in place of numbers. |
| Plain words | "9 errors or retries / 300 turns" (never a bare percentage), "2 times probably stuck", "1 session just ended: its figures come in a moment." |
| Type sizes | 14 px figures, 12 px sources. |
| Both themes | Checked. |
| 1280×800 and 1024×700 | Both; the two columns stack below 560 px of content. |

## Good

- Each figure says where it comes from, as a session's signals do, and there's no overall score.
- A tool without the data says so in its own name rather than showing zeros.

## Weak

- "Not once" for stuck episodes is plain where a reader might want reassurance; it's honest but quiet.
- The section shows no comparison with the account's own earlier weeks.

## Fixed

- Nothing on first render.

## 0.4.1 re-score (2026-11-07, AJ-E3305)

The whole family was retaken on release/0.4.1 for the 14-line re-score (AJ-E3305, `docs/qa/0.4-walks/design.md`) and opened on contact sheets, both themes, 1280 and 1024. Shared with every screen since the last shoot: the header's New session is tinted (one filled button per view), the Floor button is a split control with its own menu, This Mac's line is its dot below 1120 px, and the rail's App headers put the profile first.

Unchanged in design: the measured week ("9 in 300 turns", "2 times", "71% on average") and Codex's "doesn't record errors or context" line. Its figures still don't open their sessions (design.md, under 4, item 1).

## 0.5.1

Re-captured on 0.5.1; only the shared chrome changed in these screens. The rail's head now starts past the traffic lights, its rows hold a fixed dot column (tools on hover), cards and panels separate by tone instead of a border, a chosen item is a fill, and the top bar's bottom line is calmer. Content is unchanged; wording reads How it's measured and Codex CLI.

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: The renewal chip is the neutral chip with amber words (F76); the lens switch's chosen segment is a solid fill. Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** The account header's "Renews in 6 days" is a neutral chip with a calendar mark (it was amber, which read as a warning it isn't); "2 open" is "2 sessions". How its sessions went is unchanged.

Scores stand; the neutral chip is a small gain for line 7 (amber now only where something needs you).

<!-- captures: addae6869cfb -->
<!-- captures: pending -->
# 99-floor-menu: the Floor button's menu

Design critique (D-57) against the approved wireframes (D-78) and the user menu (99-user-menu). New family (AJ-E3511).

## Checklist

| Check | Finding |
|---|---|
| Grid | A split button beside the user menu: the Floor icon opens the Floor, the small arrow opens the menu under it. |
| Hierarchy | Three rows, the first with its key at the end. |
| Spacing | RowMenu's row height and padding. |
| Icons | The Floor, a page, the gear — the same icon-label-hint row as the user menu (MenuLine, shared). |
| Shared controls | RowMenu, MenuItem, MenuLine. |
| Disabled reasons | None needed: each row always works; where the Floor can't run, the toast says why. |
| Plain words | "Open the Floor", "The Floor list", "Floor settings…". |
| Type sizes | 14 px rows, 12 px key. |
| Both themes | Checked. |
| 1280×800 and 1024×700 | Both. |

## Good

- The list and the settings are one click from the button that opens the Floor, so neither needs its own header entry.
- The key text comes from the shortcut registry, as every other control's does.

## Weak

- The arrow is a small glyph; its target is 24 × 36 px, but the arrow itself reads small beside the 18 px Floor icon.

## Fixed

- The arrow's target was 16 px wide, under the 24 px minimum (WCAG 2.5.8); now 24 px.

- Rows had no icons; they now use the user menu's MenuLine, moved into RowMenu so both menus share it.

## 0.4.1 re-score (2026-11-07, AJ-E3305)

The whole family was retaken on release/0.4.1 for the 14-line re-score (AJ-E3305, `docs/qa/0.4-walks/design.md`) and opened on contact sheets, both themes, 1280 and 1024. Shared with every screen since the last shoot: the header's New session is tinted (one filled button per view), the Floor button is a split control with its own menu, This Mac's line is its dot below 1120 px, and the rail's App headers put the profile first.

Unchanged in design: Open the Floor ⌘⇧M, The Floor list, Floor settings…, each with its icon.

## 0.5.1

Re-captured on 0.5.1; only the shared chrome changed in these screens. The rail's head now starts past the traffic lights, its rows hold a fixed dot column (tools on hover), cards and panels separate by tone instead of a border, a chosen item is a fill, and the top bar's bottom line is calmer. The Floor menu is unchanged.

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: The lens switch's chosen segment is a solid fill. Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** The Floor menu is unchanged. Home behind it is in its 0.5.5 style: Needs you sits flat on the reading column with no tinted cards (D-169), the header counts sessions ("6 sessions", was "6 open"), the lens row reads All · Needs you · Sessions · Tasks · Pools · More with Running, Finished and Failed chips, Your apps' rows say Go to (was Open) over "N sessions · M working", and feed rows are narrated with the app's mark.

Only the backdrop changed; the family's own screen did not. Scores stand.

## 0.5.5 fix round (2026-12-04)

Re-captured on HEAD 2ae5e8010 after the fix round for J32 to J39 (gate 354 passed). Every changed capture was diffed against the last round's and classified by cause; the coordinator checked each one by eye, and Opus opened old and new side by side for the family's most-changed captures.

**What changed.** The Floor menu is unchanged. Home's reading column now runs edge to edge up to the right column, with its title and "N sessions" inside the column (J33), and Home looks the same behind dialogs.

Only the backdrop changed. Scores stand.

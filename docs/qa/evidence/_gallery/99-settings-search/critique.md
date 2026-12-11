<!-- captures: 1a888f3e6200 -->
<!-- captures: pending -->
# 99-settings-search: Settings' search

Design critique (D-57) against the rail's search field and Settings' sidebar (65-settings-sections). New family (AJ-E2905).

## Checklist

| Check | Finding |
|---|---|
| Grid | The field heads the sidebar at the panes' width; results open under it, on the sidebar's column. |
| Hierarchy | Each result: its pane small and muted over the setting's name. |
| Spacing | Results on the menu rhythm; the panes below keep their places, dimmed. |
| Icons | The rail search field's ⌕, so both searches look alike. |
| Shared controls | The rail's search field styling; the listbox is the combobox pattern (↑↓ ↩). |
| Disabled reasons | n/a: panes without a match dim but stay clickable. |
| Plain words | "No setting matches “nothing like this”." |
| Type sizes | 13 px field and names, 12 px pane labels. |
| Both themes | Checked; the dimmed panes are still legible in light. |
| 1280×800 and 1024×700 | Both; at 1024 the "no match" line wraps inside the sidebar without cutting. |

## Good

- Picking a result opens the pane at the section and moves focus to its title (opened captures show the focus ring on "Alerts and the digest").
- The index finds settings by other words ("mute" finds Notifications › Muted).

## Weak

- One result shows as a single short card; with many results the list has no count.
- The focused section title's ring spans the whole row width, heavier than the other focus rings.

## Fixed

- Axe (aria-required-children, listitem): "No setting matches" was a plain item inside the listbox. It is now a status line under the field, and the combobox points at a list only while there are results.

## 0.4.1 re-score (2026-11-07, AJ-E3305)

The whole family was retaken on release/0.4.1 for the 14-line re-score (AJ-E3305, `docs/qa/0.4-walks/design.md`) and opened on contact sheets, both themes, 1280 and 1024. Shared with every screen since the last shoot: the header's New session is tinted (one filled button per view), the Floor button is a split control with its own menu, This Mac's line is its dot below 1120 px, and the rail's App headers put the profile first.

Unchanged in design: no match says so under the field and dims the panes.

## 0.5.1

Re-captured on 0.5.1; only the shared chrome changed in these screens. The rail's head now starts past the traffic lights, its rows hold a fixed dot column (tools on hover), cards and panels separate by tone instead of a border, a chosen item is a fill, and the top bar's bottom line is calmer. Search and its results are unchanged.

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: The lens switch's chosen segment is a solid fill. Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.2 (2026-11-25, AJ-E1558, Opus side-by-side, both themes)

Re-captured on the host from a clean export of HEAD (the shared tree held another agent's unbuilt Bot work), both themes, every changed capture diffed (changed-pixel count and box) and looked at old beside new in contact sheets; the ones named below also opened at full size. Mock-ups: `d126-rich-ui/kit-dark.png` and `notif-dark.png` (rich mode), `calm-ui/mock-r2-*.png` (the rail). Captures: opened, results and none at 1024×700 and 1280×800, both themes.

**What changed.** The panes and rows the search lands on wear the rich rows (chips, the kit's switch); the sidebar tiles are the accent's soft step and the dimmed ones still fade their tile.

**Judged.** Dark and light side by side: in dark the chips and the accent's soft step read clearly against the cards; in light the soft step is paler but the lit chip's violet glyph, the switch's accent fill and the chosen fill still mark what is on (two cues each, never colour alone). No outline came back (PAT-SURF): separation is the card's tone and spacing. Text keeps the type roles (14 px titles, 13 px help), AA in both themes (the gate's contrast spec). Kit rows.

| # | Line | Score | Note |
|---|---|---|---|
| 4 | Mode | 4 | Rich, the kit's dials: icons on every row and choice, the accent for on and chosen. |
| 6 | Areas | 4 | Tone, not outlines; no box in a box. |
| 7 | Colour | 4 | The accent means on, chosen, recommended or navigation; status keeps its hue (amber words on neutral, never a fill). |
| 14 | Consistency | 4 | The kit's own pieces (RowChip, the switch, ChoiceOption cards, SELECTED_FILL, Modal's icon tile). |
| 19 | Rich-mode colour | 4 | Before (42aab7661): 2, monochrome rows, bare checkboxes, a dot or a ✓ alone for chosen. Now every row and choice its icon, on and chosen in the accent's soft step, chosen a fill. |

The other lines are as the 0.5.1 critique scored them (unchanged by this work; lowest 4).

## 0.5.2 G52 (2026-11-27, Opus, both themes)

Re-captured from the worktree at HEAD (ea6bda3e2) with the family's own spec; each frame compared pixel by pixel with the one before, and every changed frame opened by eye, light and dark side by side. Only the four `opened-*` frames changed ("quiet" opened on Notifications with More unfolded); `results-*` and `none-*` are unchanged.

**What changed.** More's line read "quiet hours 22:00–07:00" and the From/to pickers "22:00" and "07:00". They now read "quiet hours 10:00 PM–7:00 AM" and "10:00 PM" / "7:00 AM", by the system's clock (G52, ea6bda3e2); the pickers' options are written the same way. The Agent digest row's help line under it is longer than in the last frames ("…and a minute after one finishes or needs you…", from earlier 0.5.2 work), so it wraps to three lines at 1280.

**Judged.** The wider picker values fit their pills and the row; the quiet-hours card keeps its soft accent fill and moon chip; nothing clips at 1024.

| # | Line | Score | Note |
|---|---|---|---|
| 11 | Plain words | 4 | The times read as the system writes them. |
| 14 | Consistency | 4 | Same time rule as the Watches form, Bot's cards and the bell. |
| 19 | Rich-mode colour | 4 | Unchanged: the quiet-hours row in the accent's soft step with its icon chip, rows with icons, checkboxes in the accent; no bright edge. |

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** The search lands on Settings › Notifications in its new layout: Quiet hours as "Hold notifications at night" with a switch and the From/to range, When to tell me rows (waits longer than 5 minutes; warn when an account has used 80 % and again at 95 %), Send a test above.

| # | Line | Score | Note |
|---|---|---|---|
| 19 | Rich-mode colour | 4 | The landed-on page's rich rows. |

The other lines are as the sections above scored them.

## 0.5.8 round (2026-12-10)

Re-captured on release/0.5.8 in 0.5.8's capture round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; a Sonnet checker opened old and new for the family's most-changed captures, and Opus checks every flag.

**What changed.** Opened on Notifications: the switch hints are longer (cause 3), quiet hours says "Notifications are held and arrive together when quiet hours end, if they still apply. No Bot report is written until then."

Scores stand, with one flag: here the hints name switches unquoted ("Only with A session waits for you on.", "With A session finishes its work also on"), while the 65 and 84 captures quote them; either this capture predates the cause 7 quoting or the quoting missed these hints.

| # | Line | Score | Note |
|---|---|---|---|
| 19 | Rich-mode colour | 4 | The landed-on page's rich rows. |

The other lines are as the sections above scored them.

**Opus check (2026-12-10).** hints that name another switch quote it; the final render shows the quoted form.

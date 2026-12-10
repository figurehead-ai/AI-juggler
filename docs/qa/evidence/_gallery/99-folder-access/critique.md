<!-- captures: 84c7f21785dd -->
# 99-folder-access: Settings › Privacy › Folders and disks, and the note where projects are listed

Design critique (D-57, AJ-E2814). First critique of this family, 0.5.8 RC (2026-12-10, Opus), written from its six captures opened at full size: rows (dark, light), the note on Home asking (dark, light), the note on Projects after a no (dark, light).

## 0.5.8 RC

**Why it exists.** Projects on an external disk (the maintainer's `~/Dev`), a network volume or in Documents, Desktop or Downloads are read only once their explanation is primed. Setup's Permissions step offered that to new users only. Anyone past setup, or anyone who upgrades, had no way to allow it, so branches, changes and icons stayed missing with nothing said. This family is that way: one place in Settings with every entry always listed (D-127), and a calm note where the missing branches show.

**Rows.** Each row: its icon tile (folder; a disk for another disk), the registry's title and why (the disk's name and macOS through their seams), its state in ink beside one quiet action. Allowed carries the ✓ in the success tone beside ink words, as setup's cards do (PAT-SURF), not green words. Not asked yet offers Read them…, which goes through the gate as the entry's setting (the explanation sheet, then macOS's dialog). With no project there, Read them… is greyed and the reason sits under the row in muted words (D-127: never hidden). Not allowed offers Open System Settings, with the fix line under the row naming the exact pane. The section footer says when macOS asks and where the answer lives.

**Note.** One calm line on the surface tone (no colour, no border: calm-surfaces), a disk icon, the plain consequence ("Projects on Dev show without their branch, changes or icon.") and Read them…. After a no it starts with "Not allowed." and offers the System Settings fix, so it never just disappears. On Home it sits under Your apps (setup below what needs you, D-117); on Projects above the list. ⌘K finds the same action ("Read projects on Dev").

## Weak

- note-home-dark.png, note-home-light.png: in Home's narrow column the ghost Read them… wraps under the words and starts at the card's edge, not under the text. A ghost button's own padding brings its label close, so this is kept.
- rows-dark.png, rows-light.png: the Downloads row (Not allowed) runs to three lines plus its fix line; it reads well but is the longest row in Settings › Privacy.

| # | Line | Score | Note |
|---|---|---|---|
| 1 | Job | 5 | Every guarded folder and disk, its state, the one way forward; the note puts the cost where it shows. |
| 2 | Prominence | 4 | Under What AI Juggler reads; the note under Your apps and above the projects list, never above what needs you. |
| 3 | Default | 5 | Each state chosen by the system's answer; Read them… greyed with why when nothing is there. |
| 4 | Mode | 4 | Calm rows; the note calm (surface tone, ink-2 words). |
| 5 | Mock-up | 4 | No mock; Settings' row pattern and setup's Allowed mark. |
| 6 | Areas | 4 | One card of rows; the note one surface. |
| 7 | Colour | 4 | Accent soft only on the Allowed tile; the ✓ success; everything else ink tones. |
| 8 | Type | 4 | Title medium, why and states in meta; footer ink-2. |
| 9 | Alignment | 4 | States and actions on one right edge; the fix line under the words (above). |
| 10 | Density | 4 | Four rows; the longest is three lines. |
| 11 | Doors | 5 | Read them… (sheet, then macOS), Open System Settings (Files and Folders), ⌘K. |
| 12 | Words | 5 | The registry's words; "Not asked yet", "Not allowed", "No project of yours is there."; the disk named. |
| 13 | States | 5 | Allowed, Not asked yet, greyed, Not allowed in one capture; the note asking and after a no. |
| 14 | Consistency | 4 | Settings rows; setup's Allowed mark; the note like Home's other calm cards. |
| 15 | Accessibility | 4 | axe clean on all three states; each action names its entry for screen readers; the greyed reason is on screen, not only in a tooltip. |
| 16 | Hand walk | 4 | Checked in the browser preview by hand; the watched Dev run walks the upgrade path. |
| 17 | System prompts | 5 | The whole point: no macOS dialog without the explanation first (PAT-OSP). |
| 18 | Usability | 4 | Six answers below. |
| 19 | Rich-mode colour | 4 | A settings family: tiles and the ✓ carry the colour, quietly. |

**Usability (PAT-USE).** Who: anyone past setup, and the upgrading user with projects on another disk. What it solves: missing branches, changes and icons with no explanation and no fix. Where they meet it: the note where those projects show; Settings for the full list; ⌘K by name. What it costs: one calm line until answered. What a no means: said plainly, with the exact place to change it. What it never does: ask macOS without the explanation first.

Lowest: 4.

## 0.5.8 RC: the disk row's words (2026-12-10)

rows-dark and rows-light re-captured (Opus opened both). The other-disk row now reads like its three siblings and names the disk: "Reads each project's branch, changes and icon for your projects on Dev. Nothing is changed or sent." It no longer repeats "macOS will ask once", which the footer says for all four. The explanation sheet keeps the registry's whole why. Scores stand.

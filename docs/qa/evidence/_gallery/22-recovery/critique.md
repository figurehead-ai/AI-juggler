<!-- captures: c0ff6b13d118 -->
# 22-recovery: after AI Juggler restarts: the summary of what kept running, a session picked up again, and the Processes list with the picked-up processes

Design critique (D-57, AJ-E2814). First critique of this family, written at the 0.3.2 re-render from its captures as they are now; updated after the 0.3.2 design passes.

## 0.3.2

summary-dialog-* say what happened in one bold line ("2 sessions picked up again, 1 helper left behind, 1 process could not be checked and was left alone.") followed by a grey paragraph and "Got it"; it is readable, though the paragraph is long and small for a dialog that greets the user after a crash. cleanup-readopted-* mark the picked-up rows with a violet "Picked up after restart" state and keep the Automatic cleanup card underneath, all well aligned; in dark the Work Max toggle that is on now shows the lighter accent. adopted-panel-* are framed on their subject again: under the "Running — picked up after restart" notice the Processes tab lists the session's tree (claude "Picked up after restart", node (mcp-server-filesystem), npm, node (vite) on :5180, esbuild, node (tsc)) with Stop… buttons and sparklines, so the header's "picked up after restart" chip is backed by rows. Two things still jar: the notice says "Stop it with Stop… on its row below", but the claude row itself has only a "…" menu and no Stop… button, and the header's "CPU 4% · 172 MB · 2 more processes" does not match the table's "6 processes · 1.4 GB · 8 %". The second pass re-spaced the Processes table at 1440: Process takes more width, and State, CPU, Memory, Ports and Age move right. That lets the node (vite) owner line show more ("probably started by subagent 'Run the f… · probably a dev server", only the subagent name still cut), and a later fix widened State to 11rem, so in cleanup-readopted "Left behind while closed" and "Picked up after restart" end with a clear gap before "0.2 %" / "0.7 %", and in adopted-panel before "5 %". Memory and Ports headers sit close together, and in cleanup-readopted the Clean up (4)… and Go to session buttons stick out right of the Stop… column. All captures were re-rendered.

## Weak

- adopted-panel-1440x900-*: the notice points to "Stop… on its row below", but the claude row has no Stop… button.
- adopted-panel-1440x900-*: header "172 MB · 2 more processes" vs the table's "6 processes · 1.4 GB"; the node (vite) owner line still cuts the subagent's name ("subagent 'Run the f…").
- cleanup-readopted-1440x900-*: the row actions don't line up: Clean up (4)… and Go to session end further right than the Stop… buttons.
- summary-dialog-*: a long small grey paragraph in the first dialog after a restart.

## 0.5.1

Re-captured on 0.5.1; only the shared chrome changed in these screens. The rail's head now starts past the traffic lights, its rows hold a fixed dot column (tools on hover), cards and panels separate by tone instead of a border, a chosen item is a fill, and the top bar's bottom line is calmer. The Processes page and the restart dialog read the same; the session header behind gained Watch…

## 0.5.1 final round (2026-11-24)

Re-captured once on the release HEAD after the last fixes. What changed: Behind the dialog the rail and Needs you are in their 0.5.1 style; the dialog itself is unchanged. Every state was compared with its last capture (the sweep's pixel diff, a Sonnet checker opening base, head and diff; Opus checked each suspect: none broken). Scores unchanged.

## 0.5.5 round (2026-12-04)

Re-captured on HEAD 2dc2fab4d in 0.5.5's baseline round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; the coordinator checked each one by eye, and Opus opened old, new and diff side by side for its most-changed captures.

**What changed.** The recovery dialog is unchanged. Home behind it is in its 0.5.5 style: Needs you sits flat on the reading column with no tinted cards (D-169), the header counts sessions ("6 sessions", was "6 open"), the lens row reads All · Needs you · Sessions · Tasks · Pools · More with Running, Finished and Failed chips, Your apps' rows say Go to (was Open) over "N sessions · M working", and feed rows are narrated with the app's mark.

Only the backdrop changed; the family's own screen did not. Scores stand.

## 0.5.5 fix round (2026-12-04)

Re-captured on HEAD 2ae5e8010 after the fix round for J32 to J39 (gate 354 passed). Every changed capture was diffed against the last round's and classified by cause; the coordinator checked each one by eye, and Opus opened old and new side by side for the family's most-changed captures.

**What changed.** The recovery dialog is unchanged. Home's reading column now runs edge to edge up to the right column, with its title and "N sessions" inside the column (J33), and Home looks the same behind dialogs.

Only the backdrop changed. Scores stand.

## 0.5.8 round (2026-12-10)

Re-captured on release/0.5.8 in 0.5.8's capture round (gate 354 passed). Every changed capture was diffed against its HEAD image and classified by cause; a Sonnet checker opened old and new for the family's most-changed captures, and Opus checks every flag.

**What changed.** The restart summary dialog ("AI Juggler restarted — here is what kept running") is unchanged; only Home behind it differs (the Your apps card, D-192). The Processes page behind the cleanup-readopted capture has Automatic cleanup in plain sentences: "Only dev servers and watchers AI Juggler can verify, after their session ended" and a hint on each switch saying what on does (causes 3 and 5).

Scores stand.

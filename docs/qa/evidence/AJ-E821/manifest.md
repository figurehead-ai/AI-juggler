# Evidence manifest: AJ-E821 (the walkers' captures and macOS's own dialogs)

Built 2026-12-11 on release/0.5.9 (Opus). Found on 0.5.8's upgrade-path walk: the first
`floor_drive main shot` raised "“Claude” is requesting to bypass the system private window picker
and directly access your screen and audio." in the same second, and it was left for the
maintainer (`docs/qa/evidence/os-prompts/0.5.8.md`, row 3's note).

R1: PASS (the fallback) — the route the earlier walks used is the same one: `screencapture -l
<window id>` under the app the walker runs in. It never ran without a prompt; it ran between
macOS's re-asks. Since macOS 15, macOS asks an app that captures through the older capture route
to reconfirm, about monthly (weekly in the betas), and on newer releases also after restarts and
updates. The capturing app changed version that day (the Claude app, 19.9903.1). No route captures
another app's window without that ask. ScreenCaptureKit's picker needs the user's click on every
capture. AI Juggler capturing its own window needs no permission, but it isn't built and wouldn't
cover the Claude app's window. Sources: Apple developer forums thread 765103, the reports on 15.1's
monthly cadence (TidBITS 2024-08-19, MacRumors 2024-10-07), and a MacRumors forum thread on newer
releases asking repeatedly. So the brief says so first: `docs/qa/claude-app-drive.md` § "Captures
and macOS's own dialogs" names the dialog and says the maintainer answers it. `app_drive dialogs`
(read-only) shows whether Screen Recording is allowed and what is on screen before a walk. A
capture without Screen Recording refuses (exit 4) and asks for nothing. A dialog a capture raised
holds every later capture until it is gone from the screen (answered).

R2: PASS — every capture in both walkers goes through `guardedCapture`. It lists macOS's own dialog
windows (by owner: UserNotificationCenter, SecurityAgent and the like; titles are never read)
before and after the capture. An explicit shot looks once more 100 ms later; the pictures a verb
compares while timing a change look once, so its timings stay the window's. A dialog that is new
afterwards is reported as the walker's own (exit 4, the window id and owner, kept in
`.capture-held`); one already on screen before the capture, such as an AI Juggler prompt the walk
is there to see, never stops it. The same block is in both scripts (each is compiled on its own),
marked to change both.

R3: PASS — `docs/qa/claude-app-drive.md` (the `shot` and `dialogs` rows, the captures section) and
`docs/qa/floor/persona-walk.md` (the driver section) say which route captures and what it needs
from the Mac (Screen Recording for the app the walker runs under, and the reconfirmation it brings).

Checks: `swiftc -typecheck` on both scripts. `app_drive --selftest`: ok, with 7 new cases (no
access refuses and never asks; a held dialog still on screen holds; once gone the hold clears; a new
dialog is the capture's; an earlier one isn't; the consent owner is watched). `app_drive dialogs`
on this Mac: "screen recording: allowed …", "system dialogs: none on screen" (read-only; nothing
asked). `docs_links_check.py` OK.

Not run here: a live capture under a window watcher. On the maintainer's Mac it could raise the very
prompt this task is about, unannounced. It runs at the next walk, with its brief's notice, and its
watcher log goes beside this manifest.

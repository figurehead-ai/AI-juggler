# Evidence manifest: AJ-E3875 (Bot's Accounts are the Accounts screen's)

Built 2026-12-11 on release/0.5.9 (Opus). The maintainer was told "You have 13 accounts" on 0.5.8:
Bot's Account rows were the folders (`accounts`, one per app or profile), while the Accounts screen
groups them by Account (D-62). Moved into 0.5.9 by the coordinator; the same seam usage freshness
needs.

R1: PASS — `bot/accounts.rs`: the rows are the Accounts screen's own read (`list_with_apps_impl`,
one with a folder or an app), in its order, each by its Account's key; a folder it missed stands
alone. `open_targets_tests::bot_counts_the_accounts_the_accounts_screen_shows`: on all five persona
worlds, the same count, the same names, the same keys and folders as the screen.

R2: PASS — one with no Account of its own is named by its one folder (must 7 on Priya's world still
names "Alder · Claude (old)", signed out); several keep the screen's heading, their folders named.

R3: PASS — `two_folders_of_one_account_are_one_account`: Maya's two Claude Accounts made one: one row,
two folders, both named, the context line "signed in through …", its room the fuller of two fresh
readings. The sign-in mark is the Account's only when none of its folders can run.

R4: PASS — an Account's row names its apps when there are several (`rowPlace`, `bot-open.test.tsx`).

R5: PASS — kept under a folder, still found: a watch is drafted on the Account's first folder; a
session at its limit finds its Account by folder; a past turn's Account row kept by a folder's id
reads as that Account now (`talked::live`).

R6: must-pass 54 and 55, in 0.5.9's gate (step 6), on the Mac's own model.

Tests: Bot, AI, reports, learning, quota and watches lib tests; UI 1319 passed; tsc and ui-lint clean.

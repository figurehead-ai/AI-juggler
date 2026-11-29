# AJ-E2330 R6: the move with released worktrees in the source (lab, PL1)

Walked 2026-11-29 by a Sonnet walker on AI Juggler Dev (release build of f8a8c6338; f94709d7f, the branch's head then, differs only in the debt baseline), lab /tmp/aij-lab-pl1. Verdict checked by Opus the same day: the move screen and the result captures opened, the `show` readings compared (work's file byte for byte the same after Undo).

Setup: `lab_scenario.sh setup PL1`; `lab_seed_worktrees.py seed` and `released` (each `--dry-run` first, every path inside the lab). `released` planted `lab-wt-pooled` and `lab-wt-unclean` in work's worktree file with `leasedBy: null`, `leaseCleared: true` (pooled: `pooledAt`; unclean: `uncleanSince`).

## `show` before the move (structure only)
- worktree lab-wt-1: exists true, HEAD lab/wt-1
- work: file_sha256 4d2f138c8ab422a1, lease {leasedBy local_eff9194c-…, branch lab/wt-1}, holds_record true, record_branch lab/wt-1, sighted false
- personal, personal-2, client: no worktree file, no lease, holds_record false
- work's file keys: lab-wt-1 (leased), lab-wt-pooled and lab-wt-unclean (leasedBy None, leaseCleared True)

## The move
Session "Tidy the checkout page in its own worktree" (work, web, lab-wt-1) › Switch account… › Claude app · personal › Move (Recommended).
- Move screen: no refusal and no "a format AI Juggler doesn't know yet". It reads "Continue on Claude app · personal", "Move Recommended: The same conversation continues on personal. work no longer lists it.", "Both Apps restart. …", "Also moves: Its worktree lab-wt-1 (branch lab/wt-1): Claude app · personal owns it after the move; its files stay where they are." The released worktrees are not mentioned. Capture `R6-move-screen-dark.jpg`.
- "Move to personal" pressed 22:00:37 UTC. Dev's own priming sheet "Open a session in its desktop app" then showed (`R6-after-move-dark.jpg`); I pressed its Not now, then its Done, and answered no system dialog.
- Result: "Moved to personal. On personal now. Send a message there to check it answers.", Its history "Every byte of 1 conversation is in personal, checked before and after it opened.", The app's list "Claude app · personal lists the conversation and its family as they were nested.", Opened "Not opened for you: AI Juggler may not send links to apps yet. …". Capture `R6-moved-result-dark.jpg`.
- PASS.

## `show` after the move
- personal: file_sha256 523135747022190a, lease {leasedBy local_eff9194c-…, branch lab/wt-1}, holds_record true, record_branch lab/wt-1
- work: file_sha256 d8184be199b8a082, lease none, holds_record false
- worktree: exists true, HEAD lab/wt-1
- work's file after the move: lab-wt-pooled and lab-wt-unclean still there, unchanged (leasedBy None, leaseCleared True, pooledAt 1795988978167, uncleanSince 1795988678167); lab-wt-1 no longer in it. personal's file holds only lab-wt-1. The released entries never moved with the conversation. PASS.

## Undo
Settings › Desktop apps › Moves: "1 move backup kept until Dec 6", button "Undo the move of “Tidy the checkout page in its own worktree” from Claude app · work to Claude app · personal". Confirm sheet: "It goes back to Claude app · work, as it was on Nov 29.", "Kept aside, never deleted", "Quits and starts again" (`R6-undo-confirm-dark.jpg`). Undo pressed; Dev's priming sheet again (Not now, Done).
- Moves row after: "Nov 29 · Undone: Undone: the conversation is back where it was, but AI Juggler couldn't see it open in Claude app · work. Open it from Claude app · work. Anything done since the move is kept aside; Copy details says where.", "No backups kept" (`R6-after-undo-dark.jpg`, light: `R6-moves-undone-light.jpg`).
- `show` after the undo: work file_sha256 4d2f138c8ab422a1 (the same as before the move, byte for byte), lease {local_eff9194c-…, lab/wt-1}, holds_record true, record_branch lab/wt-1; personal file_sha256 4f8b8733a54cafbe (file present, no lease, holds_record false); worktree exists true, HEAD lab/wt-1. work's file holds lab-wt-1 (leased), lab-wt-pooled, lab-wt-unclean. PASS.

## Notes
- Claude app lab windows: the move and the undo restarted work (pid 93131 at the end) and personal (pid 87308); both quit with `lab_scenario.sh stop-apps PL1`; `lab_apps.py list` then shows only "Codex app: not running". Dev (pid 83648) quit through its own Quit.
- The "Undone … couldn't see it open in Claude app · work" line is worth a look: nothing was open there (lab profiles unsigned).
- No sign-in, no system dialog answered, nothing downloaded. Captures are dark except `R6-moves-undone-light.jpg`.

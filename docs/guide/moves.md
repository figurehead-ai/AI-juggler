# Moves

<!-- asks: Where did my conversation go after a move? | How do I undo a move? | Can I see a list of every move? -->

A move carries a conversation to another app, with its whole history, as
[Switch account](switching.md) describes. AI Juggler keeps a list of every
move, so you can see where a conversation went and put it back.

## Make a move

<!-- asks: How do I add a move? | How do I make a move? -->

To make a move, open the conversation's session, choose **Switch
account…** (⌘⇧H) and pick the app to carry it to. Between two Claude
accounts, choose **Move to account**; [Switch account](switching.md#start-a-switch)
has the steps. Each move then joins the lists below.

## Where to find your moves

- **On a conversation's page:** **Moves** lists that conversation's moves.
- **In Settings › Desktop apps › Moves:** every move AI Juggler knows of.
  The section shows only once there is a move.

Each row says what moved, from which app to which, and when: "“Fix the
parser” · Claude app · A → Claude app · B".

## Undo a move

**Undo…** on a row puts the conversation back where it was. Its sheet says
first what happens:

- **It goes back** to the app it came from, as it was on the day it moved.
- **Kept aside, never deleted:** anything done in it since the move.
  **Copy details** says where it's kept.
- **Quits and starts again:** the apps involved, if they're open.

To go back *and* keep what you did after the move, move it back instead:
a move from the other app's side carries everything with it.

## A move that stopped part way

If AI Juggler stopped during a move (a crash, the Mac shutting down), the
move is settled the next time AI Juggler opens, before anything reopens.
Its row says how it stands:

- **Interrupted: nothing moved.** The conversation is where it was.
- **Interrupted: undo puts it back.**
- **Interrupted: finish or undo.** It passed its checks before the apps
  reopened: **Finish** completes it, **Undo…** puts it back.
- **Interrupted, then finished.**

A move stopped part way is never hidden, and keeps its backup until you
finish or undo it.

## Backups and how long they're kept

Undo works from a backup AI Juggler makes before each move. Each row says
until when it's kept ("Backup kept until Nov 30").

- **Keep move backups for** (Settings › Desktop apps › Moves): **1 day**,
  **7 days** (the default), **30 days** or **Until you delete them**.
- **Delete backup…** on a row frees its space now. The conversation stays
  where it moved; you can no longer undo that move.
- When the disk is nearly full, the section offers to clear backups older
  than a day. Newer backups, and moves stopped part way, are kept.

## Repair

A conversation that an older move left half in two apps shows as a row
under Settings › Desktop apps › **Moving conversations**, with
**Repair…**:

- **Its worktree still belongs to the app it left:** Repair gives it to
  the app the conversation is in now. The worktree's files are never
  touched.
- **It still watches the other account's Artifacts:** Repair stops that,
  by adding one line at the end of its history.

The sheet names the apps that quit and start again. A repair shows in the
Moves list ("Repaired ownership", "Repaired Artifact replies") with its
own **Undo…**.

The same section lists the apps whose conversations move, with their
version. When Move and Repair wait for an AI Juggler update that works
with a new version of an app, it says so, and Copy still works.

**Copy details** on any row copies its timeline, for a bug report.

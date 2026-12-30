# Your first run

<!-- asks: What happens the first time I open the app? | How do I bring in my existing Claude and Codex setups? | Should I use my folder where it is or make a copy? | Why is the app asking for Accessibility access? | Do I need an account to use it? | The list is empty after I opened it, what now? -->

## Bring in your apps

On first launch, choose **Find my apps**. AI Juggler looks for your
Claude Code and Codex setups: `~/.claude`, `~/.codex`, other `~/.claude*` and
`~/.codex*` folders, the folders named by `CLAUDE_CONFIG_DIR` or `CODEX_HOME`
in your shell's startup files, and folders made by other account managers.
It only reads; nothing is changed by looking.

Each setup it finds becomes an **app**: the tool on that folder, such as
"Claude Code · Work". The **account** is the subscription an app is signed
in to. Two apps signed in to the same account are normal, and share that
account's limits. [Accounts and apps](accounts.md) says more.

## Use it where it is, or make a copy

For each setup it finds, you choose:

- **Use it where it is.** AI Juggler works with the folder you already
  have. Your existing sign-in, settings and history stay exactly where they
  are, and AI Juggler adds nothing to the folder unless you turn on an
  option that says so first.
- **Make a separate copy.** AI Juggler copies the setup into its own data
  folder and uses the copy. Your original is never changed. The copy doesn't
  include the sign-in, so you sign in once inside the copy.

Then choose **Bring in 1 app** (or however many you picked).

You can change your mind later: add or remove apps from the Accounts
page.

## Signing in

When an app needs a sign-in, AI Juggler opens that tool's own sign-in,
in a terminal. You sign in exactly as you would by hand. AI Juggler never
sees your password or your tokens.

## What you'll see

- **The list on the left** shows what's open right now, grouped by app:
  the app each session runs in, such as "Claude app · Work" or "Claude Code
  · Work".
  What needs you is on top. Click a session, or press Enter, to open its
  page here. Its **↗** (or ⌘Enter) brings its app forward. See
  [What's open, and getting to it](whats-open.md).
- **Home** shows what needs you, the apps you have open, and how much room
  each account has left. Until your first session, its **Next steps** list
  what setup left: a tool it found that you didn't bring in ("Codex is
  installed: sign in to add it", with **Add**), and **Measure its limits**
  for each account whose limits aren't measured yet.
- **Since you last looked** on Home sums up what changed since you last
  marked it seen, with the time you did. Before you ever have, it covers
  the last 12 hours and says so.
- **Accounts**, while empty, offers **Find my apps**: the same look as
  first run, any time you come back to it.
- **New session** starts the tool you choose, in the app you choose, in
  the folder you choose.

## An empty list right after setup

When none of your apps is running, no session is open and none needs you,
the list says so: "No sessions yet", or "No sessions running" when some
ran earlier. Grouped by app, the default, the rest of the list still
shows: apps found running that you haven't added, under **Running, not
added**, and your apps with nothing open, under **Inactive apps**. The
"Also:" line counts sessions that ended today. Start a session with **New
session**, or open one in your apps, and it shows there. Every ended
session is in [History](history.md). If something is still missing:

- An app that's running but not added is listed under **Running, not
  added**. Choose **Add**, and its sessions show.
- Settings › Desktop apps › **Show sessions from** has a switch for each
  app; one that's off hides that app's sessions.
- A search, or a **View** choice, can hide sessions. **View**'s button
  has a dot when anything differs from the defaults; **Reset**, at the
  top of its menu, goes back to them.

## Optional permissions

AI Juggler works without any special permission. These are optional:

- **Accessibility**, to bring a session's exact window to the front.
- **Automation**, to select a session's terminal tab.
- **Local Network**, only if you pair your other Macs.

Turn on the first two in Settings › Desktop apps › **Going to a session**.
Going to a session never asks for a permission by itself. macOS asks for
Local Network when you first pair a Mac.

## A Figurehead account (optional)

First run doesn't ask about an account: it ends after computer access. You
can do everything in AI Juggler without one. A free Figurehead account adds
Cloud features you choose to turn on, like encrypted backups you can restore
on another Mac. Your sign-ins to Claude, Codex and other tools never leave this Mac.

To connect one, open Settings › Advanced › **Figurehead & Cloud** (or
**Connect a Figurehead account** in the menu under your name). **Connect
account** opens figurehead.ai in your browser to approve this Mac, then asks
which Cloud features to turn on. Nothing reminds you if you never do.

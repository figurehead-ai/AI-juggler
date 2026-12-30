# Projects

<!-- asks: How do I add a project? | Where do I see all the sessions in one folder? | I moved my project folder, how do I point the app at it? | How do I choose which app new sessions use in a project? | How do I remove a project from the list? | Can I rename a project? -->

Each folder you work in with an AI tool is a project. A project appears by
itself once a session runs in its folder, in any of your Desktop or CLI
apps, so there is nothing to set up.

## The Projects page

**Projects** in the header (⌘⇧P) lists every project: what needs you
there, its sessions (all of them, then the open ones), its tasks, and its
tokens this week. **Search projects** finds one by name or folder. **Pin to
top** keeps a project first.

To see the list on the left by project instead of by app, choose
**Project** in the switch under its search box. See
[What's open](whats-open.md#view).

## Start a new project

**New project** (⌘⇧N) asks only where it lives: pick a recent folder, or
**Another project…** to choose one. Its folder is used as it is: nothing is
moved or copied. **New session** then opens on that folder and picks the
app, as it always does. The project shows in Projects once its first
session starts.

## A project's page

Click a project's name anywhere to open its page. Its tabs:

- **Overview:** which app new sessions here start with, the apps used here,
  the checkout (whether everything is committed and up to date with its
  upstream), whether its tools' rules files agree (**Show rules**), how the
  work travelled between apps and accounts (with every move), and who did
  the work, day by day.
- **Sessions:** every session in this folder, in every App, what needs
  you first.
- **Apps**, **Tasks**, **Pools**, **Subagents**, **Usage** (tokens by app
  and by day) and **History** (its ended sessions).

When two sessions work in the same checkout, the page warns that their
edits can collide, and suggests giving the next one its own worktree.

On **Overview**, **The checkout** counts what isn't committed, such as
"3 files not committed" and "2 changed, 1 new", but doesn't list the
files or show what changed in them. **Open in editor** (or **Copy its
path**) takes you there to look. What one turn changed is on its post in
[Home's feed](home-feed.md#what-a-post-shows).

## Projects on another disk

For each project, AI Juggler reads its branch, its changes and its icon.
When a project lives on an external, removable or network disk, macOS
asks before an app reads it, so AI Juggler explains first: **Read your
projects on another disk** names the disk, and macOS then asks once.
Until you say go, nothing on that disk is read, and if you decline, those
projects show without their branch, changes or icon. The explanation is
offered again where your projects are listed, and any time from
Settings › Privacy › Folders and disks. Documents, Desktop and Downloads
are explained the same way.

## Its own pool

Every project has a pool of its own, so its sessions can work as a team
and share tasks. **New pool for …** sets up another one, step by step. See
[Pools](pools.md).

## A project's menu

On its row or its page:

- **New session here**, **Open in Finder**, **Copy path**.
- **Set its app…:** the app new sessions here start with. Without one,
  they use your default app, then the one used last here.
- **Rename…** and **Change its mark…**: its name and mark in AI Juggler
  only; the folder keeps its name.
- **Compare rules and servers…:** see
  [Rules and MCP servers](rules-and-servers.md).
- **Keep it apart…:** see
  [Keep a project apart](pools.md#keep-a-project-apart).
- **Relocate…:** point AI Juggler at the folder after you moved it.
- **Forget…:** it leaves the list and New session until a session runs
  there again. Nothing in the folder changes, and its sessions stay in
  History.

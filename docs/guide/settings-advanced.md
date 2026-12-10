# Settings › Advanced: backups, data and Debug mode

Settings › **Advanced** holds what you rarely need: cleanup defaults, how
long AI Juggler keeps its records, backups, the local cache, diagnostics,
scheduled work, Debug mode, the optional Figurehead account and Cloud,
and getting ready to uninstall.

## Cleanup

What happens to processes a session leaves behind. Nothing is stopped by
itself unless you turn that on. **Default for new apps** sets what new apps
start with, and **Pause automatic cleanup** stops it for every app. See
[Processes](processes.md#automatic-cleanup).

## Data: storage and retention

How long AI Juggler keeps its own records of your sessions on this Mac,
for each app: **Keep forever** (the default) or a number of days. It also
shows how much room your tools' own transcripts take; AI Juggler never
deletes those.

A retention choice never deletes on its own. **Review cleanup…** first
lists every session it would remove and every one it keeps, and why;
only that list is applied, when you confirm.

## Data: backup and restore

A backup is one file of AI Juggler's records, launch settings and history.
It never holds your sign-ins, and it stays on your disk.

- **Back up now** writes the file, showing its progress, and ends by
  saying what it wrote and what it left out.
- **Restore from a backup** checks every file in it first, then shows what
  it brings back and what it replaces. Nothing changes until **Restore
  it**.
- Use it to keep a copy, or to bring your setup to another Mac. A backup
  from another Mac brings its data, never that Mac's identity in
  [Fleet](fleet.md).
- Questions you cleared from Bot and memories you made Bot forget are left
  out of every backup made after that. A backup file you exported before
  still holds them until you delete that file.

AI Juggler also keeps its own copy before an update, so you can go back to
an earlier version. See
[Install and updates](install-and-updates.md#going-back-to-an-earlier-version).

## Cloud backup

Cloud backup needs a Figurehead account, which is optional: everything
else in AI Juggler works without one. Turn it on under **Figurehead &
Cloud**.

- **Encrypted on this Mac before it's sent.** Figurehead stores the file
  but can't read it.
- **Save your recovery code** when you turn it on. Another Mac needs it to
  restore your backups.
- **Schedule:** off, daily or weekly, and **Back up now**. The panel says
  when the last backup ran, or why it didn't finish.
- **Restore from Cloud…** lists your backups. You confirm a restore exactly
  as you confirm one from a file.

What Bot learned from what you do never goes in a Cloud backup.
<!-- 0.5.5: lands with ADR-0042 -->

Each Cloud feature says what it sends before you turn it on. Only
**Cloud backup** and **Sync usage stats to my dashboard** are offered for
now; features that aren't ready yet aren't shown and are never turned on.

## Local cache

What AI Juggler keeps on this Mac to open pages quickly. Its line says
what it uses and its limit: **Automatic** (from your free disk) or a size
you set. **Clear cache…** says first what gets slower until it fills
again; it never removes an AI model. Everything in it can be rebuilt from
your tools' files, except Bot's conversation, which is your own words.

## Diagnostics

**Export diagnostics** makes a zip of versions, settings and AI Juggler's
own logs, scrubbed on this Mac, never with transcripts, terminal output or
sign-ins. You see every file before it's saved, and attach it to a report
yourself. **Report a bug** fills in GitHub's bug form with what you choose,
after you've read it.

## Scheduled work

What AI Juggler does on its own, and when. See
[Reminders › Scheduled work](reminders.md#scheduled-work).

## Debug mode

**Keep a detailed log** writes down each step of every switch, launch,
hand-over and pool change, and each report an agent sends: sizes, timings
and the tools' own errors, never what's in a conversation.

- Off by default. On, it turns itself off after seven days.
- The log is on this Mac only, readable by you only. It goes with a bug
  report only when you choose to send it.
- **The debug log** shows its newest steps; clearing it is one click.

## Before you uninstall

What AI Juggler can take out of your tools' setups first, and what's left
for you to remove. See [Uninstall](uninstall.md).

# Settings › Advanced: backups, data and Debug mode

<!-- asks: How do I back up my data? | How do I restore from a backup? | Can I back up to the cloud? | How long does the app keep its records? | What is Debug mode? | What is the Bot debug log? | How do I clear the cache? -->

Settings › **Advanced** holds what you rarely need: cleanup defaults, how
long AI Juggler keeps its records, backups, the local cache, diagnostics,
scheduled work, Debug mode, the Bot debug log, the optional Figurehead account and Cloud,
and getting ready to uninstall.

## Cleanup

Programs a session leaves running after it ends, like dev servers. Nothing
is stopped by itself unless you turn it on for an app:

- **Automatically tidy left-behind dev servers:** when a session of that
  app ends normally, the dev servers and file watchers it left running stop
  1 minute later.
- **Tidy after a session crashes:** 5 minutes after a crash you get one
  notice; its dev servers and file watchers stop 30 seconds later, unless
  you choose **Undo** or **Keep**.

Shells, MCP servers and databases are never stopped by themselves, and
every stop is recorded. **Default for new apps** sets the first switch for
apps you add from now on (tidying after a crash always starts off), and
**Pause automatic cleanup** stops it for every app. See
[Processes](processes.md#automatic-cleanup).

## Data: storage and retention

AI Juggler's own records of each app's sessions on this Mac: how many
sessions, status changes and search-index lines. It also shows how much
room your tools' own transcripts take; AI Juggler never removes those.
Its own records are counted here, not measured: no screen gives their
total size. Some parts show their own: the local cache under
[Local cache](#local-cache), the index of **Search the words of every
session** in Settings › Privacy, and the debug logs below; **Back up
now** says how big its file is.

**Keep records for** is **Forever** (the default) or a number of days.
Nothing is removed by time: picking a time removes nothing by itself.
**Review old records…** lists every session inactive for longer that it
would remove, and every one it keeps, and why; only that list is applied,
when you confirm.

## Data: backup and restore

A backup is one file with AI Juggler's records, launch settings, history,
and Bot's memory and conversations, saved where you choose. It isn't
encrypted, and it never holds your sign-ins or secret values.

- **Back up now** writes the file, showing its progress, and ends by
  saying what it wrote and what it left out.
- **Restore from a backup** checks the file first, then shows what it
  brings back. Stop running sessions first, and restart AI Juggler after.
  Nothing changes until **Replace with backup**.
- A copy of what was here before is kept for 24 hours, without Bot's
  memory and conversations, then deleted.
- Use it to keep a copy, or to bring your setup to another Mac. A backup
  from another Mac brings its records, but not its pairing in
  [Your Macs](fleet.md): pair the new Mac again, and sign in to each App
  there. A restore on the same Mac leaves your sign-ins as they are.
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
you set. Everything in it can be rebuilt from your tools' files, except
Bot's conversation, which is your own words.

- **Clear cache…** says first what gets slower until it fills again. It
  also deletes Bot's conversation for good, and says so; it never removes
  an AI model.
- Turning the cache off removes its files, except the ones with their own
  switch: Bot's conversation and the search index stay.

## Diagnostics

**Export diagnostics** makes a zip of versions, settings, crash reports and
AI Juggler's logs, with your name, paths and keys removed on this Mac,
never with transcripts, terminal output or sign-ins. You see every file
before it's saved, and attach it to a report yourself. **Report a bug**
opens a public GitHub issue, filled with only the parts you pick and read
first.

## Scheduled work

What AI Juggler does on its own, and when. See
[Reminders › Scheduled work](reminders.md#scheduled-work).

## Debug mode

**Keep a detailed log** is for bug reports: it records each step of
switches, launches, handovers and pool changes, with sizes, timings and the
tools' errors, never what's in a conversation.

- Off by default. On, it turns itself off after seven days.
- The log is on this Mac only, readable by you only. It goes with a bug
  report only when you choose to send it.
- **The debug log** shows its newest steps; clearing it is one click.

## Bot debug log

**Bot debug log** is for finding out why Bot gave the answer it did. On,
for every question you ask Bot, it saves what Bot was given (instructions,
conversation, context and memory, with why each part came in and what was
left out), the tools it used, every draft and check, and the answer you saw.

- Off by default. It stays on until you turn it off.
- The file is on this Mac only, readable by you only. It never goes with a
  bug report or diagnostics, and nothing sends it anywhere.
- At most 20 MB: the oldest questions go first. **Show in Finder** opens its
  folder; **Clear** deletes it.

## Before you uninstall

What AI Juggler can take out of your tools' setups first, and what's left
for you to remove. See [Uninstall](uninstall.md).

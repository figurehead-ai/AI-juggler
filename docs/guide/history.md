# History

<!-- asks: Where can I find a session that ended? | How do I search what I said in an old session? | Can I replay an old session? | How do I archive a finished session? | Where did my old chats go? -->

**History** in the header (⌘⇧Y) lists every session that has ended, in AI
Juggler and in your other apps, by day. Each is named by what it was
about: its title, or else the first thing asked. Click one to open its
page.

## Search History

One search box finds a session by its title, project, app, tool, model,
branch, date (as `2026-11-30`) or what was said in it. The words around a
match show under the session.

- **What was said** is searched in every session once **Search the
  words of every session** is on in Settings › Privacy. See
  [Searching what was said](sessions-and-the-terminal.md#searching-what-was-said).
- **Project**, **App** and **Tool** narrow the list to one of each.
- From ⌘K, **See all results →** opens History searched for what you
  typed. See [Search (⌘K)](search.md).

## Ended and Archived

History has two lists:

- **Ended:** every session that has ended.
- **Archived:** the ones you archived, to tidy the list on the left.
  Nothing is deleted, and **Unarchive** brings one back.

A session from another app that you archived in AI Juggler is hidden here
but still listed in its own app; its mark says so. One archived in its own
app says **Archived in its app**.

## A session's menu

The **⋯** on a row (or a right-click) has what you can do with it:

- **Replay:** the session read-only: its conversation, what happened to it
  (started, resumed, ended), the switches it took part in, and its
  processes.
- **Archive** or **Unarchive**.
- **Switch account…:** carry the conversation to another app. See
  [Switch account](switching.md).
- **Delete…:** asks first, and says what it deletes and what it keeps.
  **Archive instead** is offered there: archived, it leaves the list and
  can come back.

**What Delete removes:** only AI Juggler's own records of the session:
its record (account, project, status, model, usage numbers), its history
of events, its lines in the search index, and its account checks if it
has any. **Delete permanently** can't be undone.

**What stays:** the tool's own transcript file, which AI Juggler never
deletes; the record of the processes it ran and what was stopped; and its
usage in your usage totals.

A session that is still running can't be deleted (stop it first), nor
one that is part of a switch's history (archive it instead). **Delete…**
is only on sessions AI Juggler keeps a record of its own for, such as one
whose terminal ran inside AI Juggler. A session it reads only from its
app's own files has **Archive** instead.

On Home, **E** archives an ended row. How long AI Juggler keeps its own
records of ended sessions is set in Settings › Advanced › **Data: storage
& retention** (see
[Settings › Advanced](settings-advanced.md#data-storage-and-retention)).
Your tools' own files are never deleted by it.

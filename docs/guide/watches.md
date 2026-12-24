# Watches

<!-- asks: Can AI Juggler tell me when a session finishes? | How do I follow a session? | Can I get alerted when an agent gets stuck? | How do I stop following something? -->

A watch tells you when something you picked happens: a session finishes
its turn, asks you something, gets stuck or fails; an app, a project, a
pool or an account does something you chose. A watch only tells you. It
never sends, stops or approves anything.

Watches are kept on this Mac. Their alerts arrive the way AI Juggler tells
you everything else: in the feed, the notification centre and, if you
turned it on, a macOS notification. See [Notifications](notifications.md).

## Open the Watches page

From **Watches** at the head of the notification centre (⌥⌘N), **Manage
watches** in Settings › Notifications, **Edit watch** on any watch alert,
**Watched** on a session's page, or by searching "Watches" in
[⌘K](search.md).

## Make a watch

- **On the Watches page:** choose **New watch**. With no watches yet, the page
  offers a few to start from, from what's open now; each opens the form
  filled in.
- **On a session:** **Watch…** on its page or in its menu.
- **On a Home post:** **Follow** watches what the post is about.
- **By asking Bot:** "tell me when api finishes". See
  [Ask Bot for a watch](#ask-bot-for-a-watch).

Nothing starts watching until you press **Watch**.

## The Watches form

1. **Watch what:** up to 4 sessions, apps, projects, pools or accounts,
   or **Any session** for every session on this Mac. The ones open now and
   the recent ones come first; type to search the rest.
2. **For what:** only what the things you picked can report. Something an
   app can't report isn't offered. Every session is watched the same way,
   whichever Desktop or CLI app it's in: a session that's a pool member or
   holds tasks reports its pool messages and task moves like any other.
   The choices:
   - **Its turn ends:** its turn ends and it waits for you.
   - **Asks you:** a question, or an OK to go on.
   - **Looks stuck:** working, but nothing moves.
   - **Fails:** a turn or the session stops with an error.
   - **Ends:** the session closes, however it ended.
   - **Is idle:** open, but nothing happens, for the minutes you pick. The
     minutes don't count while a command it started still runs in the
     background.
   - **Hits a usage limit**, **Runs low** (its room drops below a share
     you pick) and **Has room again**.
   - **Leaves processes running:** it ends with processes still running.
   - **Restarts after a crash:** Keep alive starts it again.
   - **Gets a message** (a pool), **A task moves** to a state you pick,
     **Starts a session**. A project's commits can't be watched yet.

   With several picked, choose **For each one** or **When all have**.
3. **Until:** how long it watches (below).
4. **Quiet hours:** **Even during quiet hours** lets this watch tell you
   during your quiet hours. Off, its alerts wait and arrive together when
   they end.

**Looks like this,** beside the form, shows word for word what AI Juggler
will watch and how you'll be told.

## Once, or until you stop it

- **Once:** tells you once, then ends.
- **Until it ends** (sessions only): ends by itself once the session
  ends.
- **Today:** ends at midnight tonight.
- **Until…:** ends on the day and time you pick.
- **Always:** keeps watching until you remove it.

The form suggests one for what you watch for ("Suggested for “Asks
you”").
A session that isn't running now is told once it's resumed.

## Ask Bot for a watch

Say what you want told, in your own words: "tell me when api finishes",
"tell me if web gets stuck today". Bot opens the Watches form filled in
from your words, with **Filled in by Bot** at the top saying what it read
and what is left for you. When it read every part, it may show a card in
the conversation instead, with the watch in plain words and **Watch**,
**Change…** (opens the form) and **Cancel**.

Bot never saves a watch by itself: only your **Watch** does.

## Edit, pause or remove a watch

Each watch on the page says what it watches, how many times it has told
you and when it last did. Its menu has:

- **Edit:** the same form. Changes apply at once; its history stays.
- **Pause** keeps it but tells you nothing; **Resume** tells you again
  from now.
- **Even during quiet hours:** on or off for this watch.
- **Go to** what it watches, or **Watch something similar…**.
- **Remove:** stops it at once. **Undo** brings it back for a few
  seconds.

With many watches, **Search watches**, **Show** (All, Told you today,
Never told, Paused) and **Sort** help you find one.

## When a watch ends

An ended watch moves under **Ended** and is kept there for 30 days, saying
why it ended: it told you once, its session closed, its day or time
passed, or what it watched was removed or no longer reports that. Each has
a way back: **Renew**, **Renew for today**, **Pick a new target…** or
**Watch … instead…**.

## How many watches

At most 50 at once. Near the limit the page says how many you have; at
it, remove one or let one end first. A watch that has never told you
anything is the first to look at.

All watch alerts can be turned off at once with **Watches you set** in
Settings › Notifications.

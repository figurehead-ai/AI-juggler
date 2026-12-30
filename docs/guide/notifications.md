# Notifications

<!-- asks: Where do I see what needs me? | How do I turn off the alerts? | Can I mute notifications at night? | Why did I get a notification? | How do I get told when something finishes? -->

AI Juggler keeps one list of what needs you and what happened, and shows
it in a few places — always with the same count:

- **The bell** at the top right of the window. Its number is your
  **Needs you** count on Home.
- **The Dock icon** carries the same number.
- **The menu-bar item** shows the same number beside AI Juggler's icon.
  Click it for what needs you and what's open now; a line opens it in AI
  Juggler. Open AI Juggler and New session… are there too.
- **A macOS notification**, only for the kinds you choose (below).

Nothing in any of them acts by itself: every action is your click.

## The notification centre

Click the bell, or press ⌥⌘N.

- **Needs you** is your Needs you list: sessions that ask you or may be
  stuck, a usage limit reached, finished work to review, a sign-in, an
  account almost out of room, an agent's message or task. Each line says
  what happened and offers its action (Open, Review, Continue in another
  app…, Sign in…).
- **Latest** shows the last few things that happened: an account with room
  again, a session that finished, a crash AI Juggler restarted, an update.
  **See all on Home** opens Home's feed, which keeps them for 30 days.
- **⋯** on an item: **Snooze 1 h**, **Snooze until tomorrow**, **Mute this
  project** or **Mute this kind**. Both stop interrupting you — no dot, no
  banner, no notification. A **snoozed** item also leaves the Needs you
  count until its snooze ends (it says when: "Snoozed · back at 9:00
  tomorrow"), then comes back into every count by itself, even with the
  window closed; **Back into Needs you now** wakes it sooner. A snooze from
  the rail (Snooze for an hour, Mute this session) is the same snooze. A
  snoozed session keeps its word, such as **Asks you**, in grey. A
  **muted** item is still counted. Settings › Notifications › **Muted**
  lists what you muted, with Unmute.
- **Mark all read** clears every dot (the count stays: it's what still
  needs you).
- At the foot: today in one line ("Today: 4 finished · 1 restarted · Work
  Max resets 9:09 PM") and **Notification settings**.

In your quiet hours the centre says so: "Muted until 09:00 — Needs you
still tracks 2."

## Banners

When an account is almost out of room, a banner says so above the screen,
with how much is left and when it resets, and its actions: **Continue in
another app…** (the session's switch to another app; **Open its app** when
no session can move), **Queue for the reset** (you'll
be offered to carry on when it resets; nothing restarts by itself),
**Snooze 1 h**, or close it. A closed banner stays in the centre. On Home
it's an item in Needs you instead.

If AI Juggler's own service stops answering, the window keeps showing the
last state it knew, says since when, pauses what would start something,
and offers **Retry**.

## Choose what reaches you outside AI Juggler

Open Settings › Notifications › **Tell me outside AI Juggler** and turn on
the ones you want:

- **A session waits for you:** it asked you a question or wants your
  approval, and has waited as long as you set under **When to tell me**
  (5 minutes unless you change it).
- **A session looks stuck:** it's in the middle of a task but has shown no
  output, with little processor use, for the time set in Settings ›
  Sessions › **Stuck after** (5 minutes unless you change it).
- **A session hits its usage limit:** its account ran out until the limit
  resets.
- **A session finishes its work:** it finished replying and went idle, or
  ended on its own (not when you stop it). With **A Bot report is ready**
  also on, finishes come in the report instead, unless you're away. The
  short turn in which an agent answers Bot's progress note is never told
  as a finish.
- **A session leaves something running:** it ended and left processes
  running, such as a dev server.
- **An account is running low:** it reached your first warning level under
  **When to tell me**, or will run out within about 45 minutes. One
  notification until it's under half used again. Only measured usage
  counts; an estimate never triggers it, and the second warning updates
  the first in Needs you and the bell instead of sending another.
- **A session crashes or stops with an error:** a session that stopped
  with an error, or crashed and was restarted (only with **Restart
  sessions that crash** on, in Settings › Sessions). A crash that AI Juggler restarts is told
  once, as the restart. When something broke, the notification plays
  the system's sound; every other notification is silent.
- **An account has room again:** an account that was running low is under
  half used again, usually because its 5-hour or weekly limit reset.
- **This Mac is running short:** low on memory or disk space (under 20 GB
  free), the processor busy for a minute, heavy swapping, or slowing down
  to cool off. At most every 30 minutes.

To turn notifications off, turn these off; watch alerts have their own
switch, **Watches you set** (below). The bell and the notification centre
still keep count inside AI Juggler.

Beside the switches, **Looks like this** shows what the one you're on
would say, and **Send a test** sends one now.

The first time, macOS may ask whether AI Juggler can notify you. If none
appear, allow AI Juggler in System Settings › Notifications.

## What a notification says

The session's name (its conversation's title, or else its folder), what
happened, and its app, for example "Waiting for your reply · Work Max".
An account's says how much is left: "Work Max is almost out of room · 7% of
its 5-hour window left". Click it to bring AI Juggler forward on what it's
about: that session, its account, This Mac, Home's feed, or the bell for
several at once.

## When you're told

- **Once for each state:** a session that drops out of a state and comes
  back to it within 5 minutes isn't told again (30 minutes for This Mac and
  for an account almost out of room).
- **Never while AI Juggler is in front:** it's already showing you, so the
  notification is dropped, not saved for later.
- **Not in your quiet hours:** **Quiet hours** hold notifications, and no
  Bot report is written in them. When they end, what still applies arrives
  together, and the first report covers the night; anything that stopped
  being true meanwhile is never sent. A watch set to come even in quiet
  hours still does.
  <!-- 0.5.5: lands with ADR-0042 -->
- **Only for the apps you choose:** an app turned off under **Apps that
  notify you** sends no notifications. Bot reports still include it.
- **Not what you snoozed or muted** in the notification centre.

## "While you were away" and Bot reports

<!-- 0.5.5: lands with ADR-0042 -->

Home's feed has two summaries, and they are not the same thing:

- **While you were away** is the card at the top of Home when you come
  back: what happened since you last looked, counted by kind, with the few
  that matter most. **Mark all seen** moves its line to now.
- **Bot reports** replace the digest. A report is one post across every
  account, app and project, written when something important happens, at
  your times (9:00 AM, 1:00 PM and 6:00 PM by default), or after enough
  progress, whichever comes first. **Write Bot reports** turns them on or
  off. Its notification is off by default: turn on **A Bot report is
  ready** under **Tell me outside AI Juggler**. It says only
  counts and names: "Bot report · 3 finished · 1 needs you". See
  [Bot reports](home-feed.md#bot-reports).
- **Without AI on this Mac,** AI Juggler posts its own summary under All at
  the same moments, in its own words, never tagged Bot or AI.

## Watches you set

A watch tells you when something you picked happens: a session finishes,
asks you, looks stuck or fails; an app, a project, a pool or an account
does something you chose. A watch only tells you. It never sends, stops
or approves anything.
[Watches](watches.md) says more, and [Reminders](reminders.md) covers
being told at a time you pick.

- **Make one** on the **Watches** page (**New watch**), from **Watch…** on
  a session, or by asking Bot ("tell me when api finishes"); Bot shows the
  watch in plain words and makes it only when you press **Watch**.
- **Only what can be told:** the choices are what the apps you picked can
  report. Something an app can't report isn't offered for it.
- **How long:** **Once**, **Until it ends** (sessions only), **Today**,
  **Until** a time, or **Always**. Ended watches stay under **Ended** for 30
  days, each saying why it ended, with a way to renew it.
- **Quiet hours** hold watch alerts too, unless you turn on **Even during
  quiet hours** for that watch.
- **At most 50** watches at once. Pause one to keep it without being told;
  remove one, and **Undo** brings it back for a few seconds.
- **Watches you set** in Settings › Notifications turns all watch alerts
  on or off, and links to the page. Every watch alert has **Edit watch**,
  and the notification centre links to **Watches** at its head.

## Your menu

Your avatar, at the top right, holds what isn't daily work: **Settings**
(⌘,), This Mac, Processes, your other Macs, **Privacy**, **Appearance**
(Light, Dark or Auto), **Keyboard shortcuts**, **Help and guides**,
**Report a problem…** and **About and updates**. Without a Figurehead
account it shows your name from this Mac and one quiet **Connect a
Figurehead account (optional)**; with one, your Cloud backup and your Macs.

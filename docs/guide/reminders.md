# Reminders

<!-- asks: How do I set a reminder? | Can Bot remind me about something at 4? | How do I change or pause a reminder? | Where do I see my reminders? | How do I remind myself about a post later? -->

A reminder tells you about something later, at a time you pick: "look at
this post again in an hour", "check the api tests at 4". It arrives the
way AI Juggler tells you everything else, and opens what it's about.

## Remind me on a post

On a Home post, choose **Remind me** (the clock), then **In 30 minutes**,
**In 1 hour**, **In 3 hours** or **Tomorrow at 9 AM**. AI Juggler says
"Reminder set for 3:30 PM", with **Open reminder**.

## Ask Bot to remind you

Say it in your own words: "remind me at 4 to check the api tests",
"remind me tomorrow morning about web". Bot shows a card with the words,
what it's about and when. **Change time** offers other times; nothing is
set until you press **Set reminder**. See [Bot](bot.md).

The first time, macOS may ask whether AI Juggler can notify you, so a
reminder can reach you while you're in another app.

## Your reminders

Every reminder is listed under **Reminders** on the
[Watches](watches.md) page: what it's about and when it's due ("In 2 h").
On each one:

- **Change time:** move it to another time.
- **Pause** holds it; **Resume** brings it back. A paused reminder whose
  time has passed tells you when you resume it.
- **Remove:** deletes it, with **Undo** for a few seconds.

**Pause all** and **Resume all** do it for every reminder at once. A
reminder tells you once, then shows when it did ("Told 7:45 PM").

## Scheduled work

Settings › Advanced › **Scheduled work** lists what AI Juggler does on its
own, and when: backups, tidying and other upkeep, with when each runs next
and when it last ran. It's for reading; your own reminders change on the
Watches page (**Open reminders**).

Its upkeep keeps two timers. **Tidy what Bot remembers** comes due an hour
after it last ran, then waits until no AI job is running or waiting and
the Mac is neither in Low Power Mode nor low on battery; if that doesn't
happen within another hour, it runs anyway. **Check whether a cloud backup
is due** runs every hour, and backs up only when Cloud backup is on and
your schedule says one is due.

<!-- 0.5.5: lands with ADR-0042 -->
Your [Bot report](home-feed.md#bot-reports) times are listed there too, as
"Bot report".

Nothing scheduled runs while AI Juggler is closed. What fell due then runs
once when it opens again.

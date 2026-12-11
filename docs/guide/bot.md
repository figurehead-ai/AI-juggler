# Bot

Bot is your AI assistant for everything AI Juggler sees. Ask it about
your work in plain words: what needs you, what finished, what's running,
how much room an account has. It answers from AI Juggler's own records,
links to each thing it names, and says plainly when it doesn't know.

Bot runs on this Mac's AI: Apple's on-device model when Apple
Intelligence is on, or a model you download. Your questions stay on this
Mac. Without AI on this Mac, the Bot panel shows how to set it up; see
[AI models](ai-models.md). To find something yourself instead, use
[Search (⌘K)](search.md).

## Open Bot

Click the Bot icon at the top right, or press **⌘J** (again to close it).
Bot sits beside the page while there's room and floats over it when there
isn't. The pin (**Keep Bot beside the page**) keeps it docked; **Float Bot
over the page** undoes that. **Expand to the Bot page** gives it the whole
window, with **What Bot remembers** as a second tab. Beside the
conversation, the Bot page shows a few things Bot remembers and the watches
it set; its side panel button (at the right end of the header) or **⌥⌘B**
hides them, and the slim edge on the right brings them back. The memory
map's details about the chosen node hide and come back the same way.

**Ask Bot** on a Home post or a page opens Bot about that one thing: the
**About:** chip shows what it's about, and **Ask about everything** widens
it again.

## What you can ask Bot

- **Sessions:** "What needs me?", "What finished today?", "What's working
  in shop?", "Is api stuck?"
- **Tasks and pools:** "What's blocked?", "What's in review in the
  release pool?", "How many pools are there?"
- **Accounts and usage:** "Which accounts are out?", "How much room does
  Work Max have?", "When does Personal reset?"
- **This Mac:** "Is my Mac short of memory?", "How busy is this Mac?"
- **The time:** "What time is it?", "What's the date?" Bot knows your time
  zone.
- **Counts:** "How many apps do I have?" counts accounts, sessions, tasks,
  apps, projects, pools, watches, reminders, moves, processes, your paired
  Macs, running subagents, ports your sessions use, apps to sign in,
  notifications, monthly caps and pull requests. "Which apps need a
  sign-in?" and "List my monthly caps" name them too. A count comes from
  AI Juggler's records, never from the model, and says as of when. For
  sign-ins Bot says only which app; never anything of the sign-in itself.
  <!-- 0.5.5: lands with J16, J21 and J22 -->
- **Cost and caps:** "How much have I spent on AI this month?", "Am I near
  my monthly cap?" The figure is the estimate Usage shows.
- **The Floor:** "What's on the Floor?", "How full is the Floor?"
- **Cleanup:** "Is anything left behind to clean up?", "Is cleanup
  paused?"
- **What shipped:** "What did agents ship this week?", "Which pull
  requests were merged?"
- **Alerts and notifications:** "Any alerts right now?", "Which
  notifications are unread?"
- **Moves:** "How much room do my move backups take?"
- **Models:** "Which model writes my summaries?", "Which AI features are
  on?"
- **How to do something in AI Juggler:** "How do I pair another Mac?",
  "Where do I turn off notifications?" Bot answers from this guide, the
  one for the version you run, and links to the section.
  <!-- 0.5.5: lands with J22 -->
- **Watches and reminders:** "Tell me when api finishes", "Remind me at 4
  to check the tests". Bot fills these in for you to confirm (below).
- **What Bot remembers:** "Remember: call web the api agent".

Bot answers questions about AI Juggler. For coding, ask your agent.

Bot reads; it doesn't act yet. Ask it to stop a session, clean up, sign
in, switch an account or turn something off, and it says it can't do that
in this version and where in AI Juggler you can do it yourself. Acting for
you, after you confirm each step, comes in a later version.

## How an answer shows

<!-- 0.5.5: lands with J23 -->

An answer has at most three rows:

1. **The answer.** Each session, task, pool or account it names is a link
   to its page.
2. **One status line,** small, such as "✓ checked · looked at 4 pools ·
   1.8 s". Click it for the details: which model wrote the answer, the
   records it checked, the steps Bot took, and **This is wrong**. While
   Bot works, its steps show here as they happen, then fold away.
3. **Actions,** only when there's something to do: **Open**, **Switch
   account…**, **Watch…**, or a card to confirm.

Press **Esc** (or **Stop the answer**) to stop an answer while Bot works.
Nothing from a stopped answer is kept.

## When Bot doesn't know

- **"I don't know"** means AI Juggler has no record of it. Bot says why
  (AI Juggler doesn't record test times, for example) and shows the
  nearest record it found.
- **An answer that doesn't match your records is never shown.** Every
  name, number and state in an answer must be found in the records it
  checked. When a sentence isn't, Bot rewrites it; if it still can't
  check it, Bot shows only the sentences that check, or says "Here's
  what I found:" with the records it read.
- **A question you asked before** is answered as things stand now: "You
  asked this yesterday. Here's how it stands now."

## "This is wrong"

Open an answer's status line and choose **This is wrong**. Bot stops using
that answer in this conversation, and **Undo** takes it back. **Ask
again** asks the same question, saying the last answer was wrong. Your
marks are kept on this Mac only.

## Topics, Find and Clear

- **New topic** starts follow-ups fresh: Bot stops using what came before.
  Nothing above it is deleted.
- **Search the conversation** (⌘F, in Bot's **More** menu) finds words in
  your questions and Bot's answers.
- **Clear the conversation…** deletes every question and answer from this
  Mac. It can't be undone. What Bot remembers and your watches stay.
- **Bot's AI** in the same menu turns Bot's answers off and on.

## What Bot remembers

Tell Bot something to keep, and it uses it from then on:

- **A name:** "Remember: call web the api agent". Then "is the api agent
  done?" means web.
- **What matters most:** "Remember: shop matters most".
- **A note:** "Remember: I review pull requests in the morning".

**Remember this…** in the **＋** menu does the same. Right after, Bot
shows what it kept, with **Edit** and **Undo**. Something that looks like a
key or a password is never kept.

**What Bot remembers** (in Bot's **More** menu, or the Bot page's second
tab) lists everything, grouped as **Names you use**, **What matters to
you** and **Your notes**, each with when you said it, **Edit** and
**Forget**. It also links to your watches, which aren't part of Bot's
memory. Everything in it is on this Mac only: never synced, never sent.

## Forget something

**Forget** on an item deletes it, including from every earlier answer it
was used in. Backups made after that leave it out. A backup file you
exported before still holds it until you delete that file.

<!-- 0.5.5: lands with ADR-0042 -->
**Forget what Bot learned** deletes everything Bot learned from what you
do (below), at once and for good.

## How Bot reports

<!-- 0.5.5: lands with ADR-0042 -->

Bot writes [Bot reports](home-feed.md#bot-reports) on Home. Tell it how
you want them, in your own words:

- "Only about web-app", "Leave docs out of reports"
- "Keep them short", "More on failures", "Less about usage"
- "A report at 8 and at 5 on weekdays", "No reports before 9"
- "Only when something important happens", "At most 4 a day"

Bot shows a card with what it understood, for example "Bot reports: only
about web-app", with **Save**, **Change** and **Cancel**. Nothing changes
until you press **Save**. Your choices show under **How Bot reports** in
What Bot remembers, where you can edit or forget them.

## Bot learns from what you do

<!-- 0.5.5: lands with ADR-0042 -->

Like an assistant who watches and adjusts, Bot notices what you open, pin,
skip and mark wrong, and which reports you find useful. It learns what you
follow, for example "You read failure reports closely" or "You follow
web-app", and puts that first in its reports and answers. Do the same thing
three times in a day and Bot notices it as an early sign; seen again on
three different days, it lasts. One that doesn't come up again fades.

- **On by default.** Turn it off at the top of What Bot remembers, **Learn
  from how you use AI Juggler**. Off stops it at once; the sheet offers
  **Also forget what Bot learned**.
- **What Bot noticed,** in What Bot remembers, lists each thing it
  learned, with why ("You pinned 4 and opened 11 failure reports about
  web-app in the last 3 weeks") and how sure it is: **Clear pattern** or
  **Early sign**. **Make it a rule** turns one into a report choice you
  save; **Forget** removes it, and Bot won't learn it again for 90 days.
- **What you say always wins** over what Bot noticed.
- **Only what you did, never your words.** Bot records which things you
  opened or pinned, not what you or your agents wrote. It stays on this
  Mac: never in a cloud backup, never sent.
- **What it learns only changes order and emphasis.** It never changes a
  setting, a watch, a reminder or anything else you set.

## What Bot never does

- **It never acts on its own.** Bot doesn't talk to your agents, send
  anything, stop a session or change a setting.
- **What it can set, it sets only after you confirm.** A watch, a reminder
  or a report choice comes as a card with what it will do; nothing happens
  until you press its button (**Watch**, **Set reminder**, **Save**).
  "Bot acts only through a card like this, after you confirm."
- **It never sends your questions anywhere.** They stay on this Mac.

See [Watches](watches.md) and [Reminders](reminders.md) for what those
cards set, and [What AI Juggler touches](trust.md) for everything AI
Juggler reads and keeps.

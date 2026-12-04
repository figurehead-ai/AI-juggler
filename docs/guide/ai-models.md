# AI models

<!-- 0.5.5: lands with ADR-0042 -->
AI Juggler can answer your questions in Bot, sum up an agent's finished
turn in the feed, write a short review of it, write
[Bot reports](home-feed.md#bot-reports) across all your work, and fill in
a watch from what you ask Bot. These are **on by
default** wherever a model can run them, and each can be switched off on
its own. Everything runs on this Mac: nothing you write is sent anywhere.

Bot and the summaries are AI, so their words carry no extra label; the
model that wrote them is named in their details. If a line is wrong, mark
it with **This is wrong** beside it. Your marks stay on this Mac; they never leave
it.

Open **Settings › AI › Models** to see which model AI Juggler recommends
for your Mac, the other models you can download, what is installed and
how much disk it uses, and which model each job uses.

## Which model you get

- **With Apple Intelligence on,** AI Juggler uses Apple's on-device model.
  It is part of macOS: nothing to download, no disk used.
- **Without it,** AI Juggler recommends one model to download: the
  smallest one on the list that fits your Mac. Today that is
  Qwen3 1.7B, a 1.8 GB download.
- **One downloaded model is enough.** It covers every job it does. A
  second one is never downloaded unless you say yes to it, and you are
  asked each time.
- **A model your Mac can't run isn't shown.** A model that only needs more
  free disk is shown, with how much it needs.

### Disk and memory

- A download starts only when your Mac has the model's size **plus 10 GB**
  free, so the rest of your work keeps its room. If free disk drops below
  that while it downloads, it stops and keeps nothing.
- Each model shows the **smallest Mac we list it for**, by its memory (for
  example "8 GB Mac or more"): twice the most memory the model uses at
  its usual context size, to leave room for AI Juggler, macOS and your
  agents, rounded up to the next common Mac size (8, 16, 18, 24, 32 GB …).
  When the result comes within 10 % of a size, we go one size up, to be
  safe. Longer contexts may need more. Apple's model needs what macOS
  itself requires for Apple Intelligence.
- **Clear cache never removes a model.** Remove it in **Installed**: the
  size it frees is shown before you confirm.

## What the figures mean

Each job's note on the Models screen compares the model's version with the
plain one AI Juggler shows without any AI (a line written from the facts,
a list of what it found).

- **"Preferred in 89 % of blind checks"** means that, side by side and
  without knowing which was which, the model's version was picked as the
  better one 89 times in 100.
- **"About 1 line in 5 got something wrong"** means about one in five of
  the model's lines stated something the facts didn't support (an agent
  says it pushed when it didn't, for example). These figures are rounded
  against us, never in our favour. AI Juggler's own checks stop a claim
  it can't trace to the facts, and then you see the agent's own words or
  the plain version instead.
- **Speed** ("Quick", "Moderate") varies by Mac: yours may be faster or
  slower.

### What each verdict means

- **Works well:** passed, and on by default.
- **Works:** on by default, with how often it was wrong in its note.
  Switch it off in **Each job uses** if you'd rather have the plain
  version.
- **Not yet:** not on that model yet, or the plain version is still
  better. That job keeps its plain version.

Attention hints need no model at all: they are built from the facts.

### When a model changes

The list of models can change without an app update. A model we
stop listing keeps working on your Mac until you remove it, with a note
saying so.

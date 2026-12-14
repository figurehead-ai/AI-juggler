# AI models

<!-- asks: Which AI model does the app use on my Mac? | Do I need to download a model? | How much disk space does a model take? | Can I remove a model I don't use? | What does "about 1 line in 5 has something wrong" mean? | Why isn't a bigger model shown for my Mac? -->

<!-- 0.5.5: lands with ADR-0042 -->
AI Juggler can answer your questions in Bot, sum up an agent's finished
turn in the feed, write a short review of it, write
[Bot reports](home-feed.md#bot-reports) across all your work, and fill in
a watch from what you ask Bot. These are **on by
default** wherever a model can run them, and each can be switched off on
its own. Everything runs on this Mac: your questions and sessions never
leave it. Turn reviews and feed summaries need **Last messages** on
(Settings › Desktop apps), and some tools are covered only in their CLI
apps.

Without a model, Bot can't answer; the feed, turn reviews and Bot reports
use AI Juggler's own lines instead.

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
- **One model is enough** for every job it can do. Another one is never
  downloaded unless you say yes to it, and AI Juggler asks before every
  extra model.
- **A model your Mac can't run isn't shown.** A model that only needs more
  free disk is shown, with how much it needs.

### Disk and memory

- A download starts only when your Mac has the model's size **plus 10 GB**
  free, so the rest of your work keeps its room. If free disk drops below
  that while it downloads, it stops and keeps nothing.
- Each model shows the **smallest Mac we list it for**, by its memory (for
  example "8 GB or more"): twice the most memory the model uses at
  its usual context size, to leave room for AI Juggler, macOS and your
  agents, rounded up to the next common Mac size (8, 16, 18, 24, 32 GB …).
  When the result comes within 10 % of a size, we go one size up, to be
  safe. Longer contexts may need more. Apple's on-device model needs what macOS
  itself requires for Apple Intelligence.
- **Clear cache never removes a model.** Remove it in **Installed**: the
  size it frees is shown before you confirm.

## What the figures mean

Each job's note on the Models screen compares the model's version with the
plain one AI Juggler shows without any AI (a line written from the facts,
a list of what it found).

- **"Usually better than the plain review"** means the model's version is
  the better one most of the time; **"often better"**, more often than
  not.
- **"About 1 line in 5 has something wrong"** means about one in five of
  the model's lines states something the facts don't support (an agent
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
  better. That job uses AI Juggler's own lines without AI; Bot has none,
  so it can't answer until a model can run it.

Attention hints work without a model.

### When a model changes

The list of models can change without an app update: AI Juggler reads
it once a day while **Check for configuration updates** is on in
Settings › Privacy. A model we stop listing keeps working on your Mac
until you remove it, with a note saying so.

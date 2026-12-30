# Usage and limits

<!-- asks: How much room is left on my plan? | When does my limit reset? | What did I spend this week? | Why does it say I'm nearly out? | How long will my limit last at this pace? | Is my account about to run out? | Why did work run out so fast? | Will I get charged more if I go over? -->

AI Juggler shows two kinds of numbers, and it never mixes them up.

Limits and money belong to an **account**, the subscription you pay for.
Sessions run in an **app**, one app in one of its profiles, such as
"Claude Code · Work Max". Several apps signed in to one account share its
limits. See [Accounts and apps](accounts.md).

## Usage: what you've spent

Tokens and cost per session, per app, per account and per project,
counted from the tools' own records on your Mac: Claude Code's transcripts
and Codex's session logs. It doesn't ask any AI provider for anything.

- **New tokens** are what each call sent or made for the first time:
  input, cache writes, output and reasoning. What was re-read from the
  cache is shown apart. Claude sends nearly all new input as cache
  writes, so counting only input and output would make it look far
  smaller than it is.
- A conversation that was resumed counts its earlier messages once, under
  the session where they first happened.
- A subagent's work and Codex's automatic code reviews count under the
  conversation that started them, not as sessions of their own.
- Costs use the AI providers' published prices, each call at the rate it
  is billed at: a long prompt's higher rate (Codex over 272K tokens of
  input, Claude Haiku 5.5 over 100,000), Claude's 1-hour cache writes, fast
  mode and US-only inference. A model without a published price says "No
  list price" instead of $0.

### Prices and details

**Usage** › **Prices and details** shows what your use would cost at the
AI providers' API list prices.

- At the top: the total at list prices, what you pay (when you've set
  your plan's fee), and the models with no list price. Those models are
  named and left out of the total, never counted as $0.
- Below, one row per session and day: the session's title and project,
  its model, the estimate in US dollars, and its new tokens. A
  session that used several models that day shows the main one and
  "+1" (or more); click it to see each model's part. "≥ $0.42" means one
  of those models has no list price, so the real figure is at least that.
- The total stays under the table as you scroll. **Export CSV** writes
  every session, model and day, with the session's id.
- The dollar figures are estimates at list prices, not your subscription
  fee. Credits, where a tool counts in credits, get their own column and
  are never converted to dollars.

### Monthly caps

If you work for clients, or keep an eye on what an API key costs, set a
monthly cap: open **Usage** and choose **Set a monthly cap**. Give it a
name, an amount in US dollars, and what it counts: **One app**, or **A
group of projects, in any app**.

- **Needs you** on Home tells you when this month reaches 80 % of the cap,
  and again at 100 %. **Got it** hides the warning until the next one, or
  next month.
- **Nothing is ever stopped.** A cap only tells you; your sessions keep
  running.
- The month is your calendar month, and the amounts are the estimates
  above, at the AI providers' published prices. Usage without a price isn't
  counted, and the cap says so.
- On a subscription, the estimate is what your use would cost by the
  token, not what you pay, so a cap there measures how much of the plan's
  value you use.

## Limits: how much room is left

Your plan's 5-hour and weekly limits, as the tool itself reports them.

- **"Not measured yet"** means the tool hasn't reported this limit to AI
  Juggler. AI Juggler never guesses a percentage. It shows the tokens you've
  used instead.
- **"As of 12 min ago"** says when the limit was last measured. The
  percentage is that reading, exactly as the tool reported it.
- **"Estimated 30% left now"** appears when you've worked since the
  reading: AI Juggler's estimate from your use since then, shown apart
  from the reading.
- **A reading over an hour old never reads as current.** Its figure says
  how old it is: "29% left 1 day ago, from the Claude app". If you've
  worked since, and the estimate is lower, the estimate comes first and
  sets the colour and the meter: "About 0% left now (estimated) · last
  reading 29% left, from the Claude app, 1 day ago".
- **"Not measured since the reset"** means the limit has reset and nothing
  newer has been measured.
- A reset time is shown only when the tool reported one.

### Codex

Codex records its limits in its session logs, so AI Juggler can show them
for every Codex session, wherever you started it, along with your credit
balance. It shows only the limits Codex reports for your plan. When a
signed-in Codex account has no reading from the last 15 minutes, AI
Juggler also asks Codex's own app-server for it, while no Codex has its app's
folder open (its CLI app's page, Settings,
turns it off; see [What AI Juggler
touches](trust.md#what-it-reads-on-your-mac-only)).

### Claude Code

AI Juggler reads Claude's limits from Claude's own records on your Mac,
with nothing to set up:

- **The Claude app's meter.** The Claude app records the 5-hour and
  weekly use each time it checks its usage. A reading shows where it came
  from and how old it is: "60% left · from the Claude app, 12 min ago".
  The app checks in the background only if you've opened its menu-bar
  icon in the last day, so its meter can go quiet for days while you work.
- **Limit hits.** When Claude Code hits a limit, it records which limit it
  was and when it resets: "Hit its limit at 2:02 PM · resets 7:00 PM".
- **Claude Code's last `/usage`.** When you run `/usage`, Claude Code
  keeps its answer, with both windows and their resets, and any weekly
  limit on one model only. When an app's account has no reading from the
  last 15 minutes, AI Juggler runs Claude Code's `/usage` there itself,
  in the background or just before Bot answers a question (its CLI app's
  page, Settings: **Ask Claude Code for its limits**). It says how the
  last ask went: a newer reading came in, nothing newer came in, or
  Claude Code's own sign-in there has ended. A Claude Code sign-in lasts
  about a month, and a profile you only use through the Claude app keeps
  one that ends (the app signs its own sessions in, so they still work).
  **Sign in again…** there fixes it. Until then, for a Claude app
  profile, AI Juggler may open the profile for up to 30 seconds while
  you're away so the app reads its own usage, and quits it if it shows up
  later (Settings › Accounts ›
  Usage readings › **Open a closed Claude app profile to read its
  usage**; see [What AI Juggler
  touches](trust.md#what-it-reads-on-your-mac-only)).

A 5-hour reading older than five hours says nothing about now, so it shows
as history: "Last reading 13 h ago: 40% used; that window has reset since".

**A week on one model.** Some plans limit one model by the week, on its
own: a team plan may have only that, with no weekly limit for all models.
It shows as its own line, "This week · Fable only: 100% left · resets
Thu", beside the 5-hour window and, when your plan has one, the week for
all models. It limits only that model, so it doesn't change how much room
the account has for other work; when it's running low, the account's line
says so ("Fable: 8% left this week"). The Claude app's meter shows only the
all-models windows, so until Claude Code's `/usage` has run, the week says
that the meter shows no all-models week and when the rest will show.

A CLI session reports its limits through Claude Code's status line. AI
Juggler adds it to the session's process when it opens one with **New
session** or **Open**; for every other CLI session there's an option per
app, off by default. The Claude app never runs a status line, so its
sessions don't need it:

1. On the Accounts page, open the app's menu.
2. Choose **Measure its limits…**, then **Also measure terminal sessions…**.
3. Review the change it shows you: one setting, `statusLine`, in that
   app's `settings.json`. Your own status line keeps working; AI
   Juggler only reads its limits and passes the rest through.
4. Confirm.

Turning it off restores the file exactly as it was. If you've edited the
file since, it removes only AI Juggler's part.

Because a limit belongs to the account, one measured session counts for
every app signed in to that account.

### Sessions driven without a terminal

A session driven without a terminal (Codex, and Claude Code without a
terminal, a Beta) tells AI Juggler its account's limits as it works. Each
new reading counts for the account at once, so the account's runway, its
Out mark and its notices show it, named by where it came from: "64% left
· from Claude Code's run in AI Juggler, 1 min ago". Only the account's
5-hour and weekly windows count; a week on one model shows on the
session's own page.

### Pool messages and your limits

A pool's messages reach a session through its app's connector, one route
for each kind of app ([Apps in a pool](pools.md#apps-in-a-pool)). A session
answers between your turns only when it can be woken, which depends on its
app's kind, and only when the pool's waking rule allows it. Its card in the
pool says which ("Reads messages on its next turn", or "Can't be woken: it
reads messages when you next use it"). Each wake counts against that
account's limits like any turn; a message read on your next turn spends
nothing extra.

## When an account runs out

<!-- asks: What happens when I hit my usage cap? | What if I hit my limit? | Why did Claude stop talking to me? | Do I lose my work when the limit is reached? -->

When an account reaches its 5-hour or weekly limit, its sessions stop
until that window resets. Nothing is lost: each conversation stays as it
is and can carry on after the reset. AI Juggler never switches accounts or
restarts work by itself. Home shows the account as **Out** with its reset
time ("Out · resets 7:00 AM tomorrow"). To keep going now, choose **Switch
account…**; to wait, choose **Wait**.

- **Limit reached.** When the tool records the hit, the session says
  **Limit reached** in the list, and Home's **Needs you** names its
  account, for example "Work Max hit its limit". Claude Code records it, in a terminal or in the Claude app,
  and so do Kimi Code, Z Code and sessions driven without a terminal.
  Codex in a terminal reports only its readings: its account shows
  **Out**, and its sessions aren't marked.
- **Switch account…** carries the conversation to an account with room.
  It's the main button on the session's page while its account is out or
  low, and **Apps that can take it over** opens by itself when it's out.
  See [Switch account](switching.md).
- **Wait** parks the session until the reset. Then its page offers
  **Resume**: the same conversation, on the same account. Nothing resumes
  by itself.
- After the reset, the session says **Room again** instead of **Limit
  reached**.
- A session that ended at its limit is never restarted, even with
  **Restart sessions that crash** on. See [Keep work going](keep-work-going.md).
- To be told, turn on **A session hits its usage limit**, **An account is
  running low** or **An account has room again** in
  [Notifications](notifications.md). They're off until you do.

## Each app's room, on Home

Every app runs on an account, so Home's **Your apps** shows each app with
its account's room left, under the app's own line: a thin bar and one
line. Apps that share an account each show the same room.

- **The line** names the account (its colour dot and name; click the name
  to open its page), the room left in the tighter of its windows and when
  it resets: "Work · 31% left · resets Fri 7:00 AM". **Low** means 25% or
  less is left: "Low · 12% left".
- **Out** shows a full red bar and "Out · resets 7:00 AM tomorrow".
- **An old reading says how old**: "29% left · resets Thu 9:00 AM · as of
  1 day ago". When you've worked since and the estimate is lower, the
  line shows the estimate, "About 0% left (estimated)"; point at the line
  for the last reading.
- **On credits** means its window is used up and its credits carry the
  work on.
- **Limits not measured yet**, with **Measure its limits ›** or **How
  it's measured ›**, means the tool hasn't reported this account's limits.
  AI Juggler never guesses a percentage. A tool that doesn't report limits
  says so: "Grok Build doesn't report its limits to AI Juggler yet".
- **Sign-in not known yet** means AI Juggler can't tell which account the
  app is on yet. For a CLI app, **Sign in again ›** fixes it; a desktop
  app's account shows once it has run a session. **Not signed in** comes
  with **Sign in ›**.

Accounts with no app aren't on Home; the Accounts page lists every
account, and sums them up in one line, such as "Best for new work:
Personal, 62% left." **New session** ranks apps by the same room; see
[Sessions and the terminal](sessions-and-the-terminal.md).

## How long a limit will last

Each account's card on the **Usage** page shows, for its 5-hour window and
its week:

- **Sessions left:** for example "About 6 usual sessions left (each about
  10%)". A usual session is the median of your past sessions on that
  account, so it appears after a few of them. Until then it says when it
  will show.
- **A burn-down chart:** what's been used so far, a dashed line for where
  the current pace leads, and the reset at the right edge. The projection
  turns amber, and ends at a "runs out" line, when the limit would run out
  before the reset.
- **A line under the chart:** "At this pace it runs out about 3:40 PM,
  before the reset at 5:00 PM", or "At this pace it lasts past the reset".

These are worked out from the tool's own readings of the window and from
your past sessions, never guessed. With too little to go on, the card says
so instead of showing a number.

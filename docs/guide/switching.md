# Switch account

<!-- asks: How do switches work? | How do I carry a conversation to another account? | My account is out of room, how do I keep going? | Can I continue this chat in Codex? | Does AI Juggler switch accounts for me? | How do I switch back to the first account? | What goes along when I switch? | When one account runs out, can it keep going on another? | Can it auto-switch when I hit the limit? | Will my work move to my other account automatically? | Keep this going on my personal account | Can I keep going with ChatGPT instead? -->

You choose each switch, one conversation at a time, with **Switch
account…**. AI Juggler never switches for you: work never moves to your
other account automatically, even when one runs out. When an account runs
out of room, or you'd rather use another tool, you carry a conversation
over and keep working. The conversation comes along: whole between two
apps of the same tool, and as the story so far to another tool.

## Start a switch

Open the session, then do one of these:

- Choose **Switch account…**, the first thing in the column on the right
  of every session's page, or press ⌘⇧H. When the session's account is out
  of room or almost out, it is the page's main button.
- Open the session's menu in the list and choose **Switch account…**.
- In the panel on the right, open **Apps that can take it over** (it opens
  by itself when the account is out of room). It lists
  every app you can go to, ranked by how much room its account has left,
  read the same way as Home's **Your apps**: the most room first,
  then accounts not measured yet, then low ones, then any out of room. The
  app with the most room (over 25% left) is marked **Suggested**, the one
  Home calls "Best for new work". Each account says its room ("75% left
  this week", when it resets).

A finished conversation in your history can be continued the same way.

You pick an app to go to, listed under its account. An app signed in to
the same account as the one you're on "shares this account, so it gives no
new room": apps on one account share its limits, so moving there doesn't
help when you've run out.

Each app is a row of its own, with its own sign-in. A Claude app profile
and Claude Code in a terminal on the same folder are two rows, for example
**Claude app · Work** and **Claude Code CLI · Work**, side by side under
their account, the signed-in one first. The row you pick is where the
conversation continues: a Claude app profile's row continues in that
profile, a terminal's row in a terminal. An app that isn't signed in says
**Not signed in**, shows no room and is never suggested; a terminal that
signs in only through its Claude app profile is greyed and says to
continue in the profile instead.

### An account with little or no room

An account out of room stays in the list, last, with when it has room
again: "Out of room until Thu 08:00". You can still pick it: the
conversation starts there, but its first message stops at that account's
limit and waits for the reset. An account with 25% or less left says so
too ("has only 12% left: the conversation may stop at its limit soon").

The switch screen says the same on every step, and its last button reads
**Switch anyway** instead of **Switch now**. To keep working at once, pick
the app marked **Suggested** instead.

## Two kinds of switch

What carries over depends on where you're going. The switch screen says
which kind it is before you confirm.

- **Same conversation, another account.** Between two apps of the same tool,
  for example two Claude Code folders signed in to different accounts. The
  conversation's files are copied to the other app, which resumes the
  conversation. The task list
  is rebuilt from the conversation.
- **Full story, fresh start.** Between two tools, for example Claude Code to
  Codex. The other tool starts a new session and reads a handover that AI
  Juggler writes into its own folder, readable only by you. The handover
  holds the story so far:
  - the newest turns that fit, word for word;
  - each tool call, in one line (such as "Edit calc.py");
  - the earlier turns, listed by what was asked;
  - the task list as it was last set;
  - which files aren't committed yet. They're already in your project, so
    the new session works on them where they are;
  - the project's rules files, and a request to read the other tool's
    (`CLAUDE.md` or `AGENTS.md`).

  A very long last turn is shortened to fit. Claude Code is allowed to read
  the handover's folder, so it doesn't stop to ask.

A switch continues in a desktop app only in a Claude app profile, and
only for a Claude Code conversation. The ChatGPT app, which AI Juggler
shows as **Codex app**, can't be picked as where a switch continues: to
carry a conversation to Codex, pick a Codex CLI app, such as **Codex ·
Work**, and it continues there in a terminal.

A conversation that was compacted loses nothing in a switch. Between two
apps of the same tool, the whole session file moves, every message from
the start, and the new app picks it up exactly as the tool itself would
(its summary and recent turns in mind, the full history kept). Between two
tools, the other tool reads the newest turns that fit, word for word, and
the earlier ones by what was asked, compacted or not.

### Move or copy (Claude to Claude)

The switch screen always shows **How it continues**, with both choices:

- **Move** (the default when it can, marked **Recommended**): between two
  profiles of the Claude app, or between two Claude Code folders used in a
  terminal, on two accounts. The same conversation moves to the other
  account: every message, the sessions it started (archived ones too, still
  archived), the agents it ran, and its rewind points. Nothing is copied,
  so it takes no extra disk space, and the original account won't list it
  any more. Both Claude app profiles quit and start again, so anything
  running in them stops, other conversations' work included: start it
  again after the move. The conversation then opens in the other account's
  App, signed in as that account. **Undo** puts it back.
- **Copy**: makes a copy on the other account, and the original stays where
  it is, untouched. The screen says how much disk space the copy uses.

Move shows what it carries before you confirm:
- how many conversations move, and any the other account already had that
  are now linked to this one;
- a version the other account already had of this conversation: it's kept
  aside, never joined to the moved one, and **Undo** brings it back;
- tool output folders that stay on the original account, because old
  messages point to them by their full path. Cleanup keeps them.
- when the two accounts keep different notes for this project, a box to use
  this conversation's notes on the other account. They're shared by every
  conversation of the project there, so it's off unless you tick it.
- under **Stays**, the Artifacts the conversation watches for comments, when
  the other account isn't the one that published them (see
  [Artifacts stay with their account](#artifacts-stay-with-their-account)).

When a move can't run, **Move** stays on the screen, greyed out, and says
why in plain words, and **Copy** is picked:
- something you can clear, with the step: a session working in either
  profile (a move would stop it; **Check again** looks once it's done), or
  something this setup is missing;
- a move that doesn't exist between the two: to another tool ("Moving works
  only between accounts of the same app. Codex gets a copy."), or between
  the Claude app and a terminal;
- something about this Mac: the two apps' folders on two disks;
- the check itself failed: "Couldn't check whether this can move", with
  **Check again**.

AI Juggler checks that the Claude app still keeps its conversations the way
a move knows: at every start, after every update of the app, when Settings ›
Desktop apps opens, and before each move. A new version whose formats still
fit moves with nothing for you to do. Settings › Desktop apps › Moving
conversations shows the app's version and when its formats were last
checked.

When it's done, the screen shows four things separately:
- **Its history**: every original byte is in the other account, checked
  before and after the app opened it.
- **The app's list**: the app lists the conversation and its sessions, nested
  as they were.
- **Opened**: in which App.
- **A reply**: yours to check. AI Juggler never sends a message to find out:
  send one, and the answer comes from the other account.

**Undo the move** puts both accounts back exactly as they were. Anything
done after the move isn't thrown away: it's kept in AI Juggler's data
folder (`moves/`), and Undo says where. To go back *and* keep what you did,
move it back instead: a move from the other account's side carries
everything with it.

### Artifacts stay with their account

An Artifact belongs to the claude.ai account (and organization) that
published it. When Claude watches one for comments, it answers them by
itself from that account. Another account can't do that for it.

So when a conversation that watches Artifacts moves to a different account,
the switch screen says how many stay behind, under **Stays**. The move then
turns their automatic replies off in the moved conversation. Without that,
the other account would try to restart each one every time the conversation
opens, and show a notice for each ("Artifact comment monitor for … didn't
resume").

- The Artifacts themselves don't change: their pages, comments and links
  stay with the account that published them.
- To get comments answered on the other account, ask Claude there to
  publish the page as a new Artifact: that one is the other account's own.
- Between two Claude app profiles signed in to the **same** account nothing
  stays behind. The replies keep working after the move, and the
  conversation still lists what it published.
- Moving it back to the account that published them brings their automatic
  replies back, as they were; the switch screen says so under **Also moves**.
  Artifacts you or Claude stopped watching stay stopped, and so do those of
  any third account.
- **Undo** puts the conversation back exactly as it was, replies included.

### Beta

Every pair of apps says **Beta · Not proven yet** until every part of
that pair has been checked live. A pair that has been reads **Proven**, and
a new version of the tool puts it back to Beta. AI Juggler never calls a
switch lossless.

These switches have been run live on real accounts, in small test projects,
with Claude Code 2.1.302 and Codex 0.163.0:
- Claude Code app A → app B (on another account) → Codex → back to A;
- Codex → Claude Code, and back again;
- a switch in a git worktree, where the work stayed in the worktree;
- a project with a rules file and a subagent.

At every step, the new session knew what had been decided before it, the
open tasks and the project's rules. A switch from one Codex app to
another hasn't been run live yet.

## The switch screen

When the move is proven on your tools, keeps the conversation, leaves
nothing behind and the other app's account has room, it takes one screen:
what moves, what happens to the original, and **Switch now** (or Enter).
Otherwise it has three short steps: **Target**, **What's carried** and
**Confirm**. Switching to an app that isn't the one you usually use here
is never a warning: that's the point of a switch.

Every step has **Cancel** (or Esc) and a close button. While the copy runs,
the screen stays until it's done ("Finishing copy…"): the original is safe
the whole time. If the switch doesn't complete, nothing was changed, and
**Retry** runs it again.

### What goes along

The **What's carried** step lists what goes along, in plain words. Hover
over, or tab to, an item for a line on what it means; **What does this
mean?** lists them all.

- **The whole conversation:** every message from the start. Another tool
  reads it, newest first as much as fits.
- **Project rules:** the rule files in the project folder (such as
  `CLAUDE.md` or `AGENTS.md`). They stay where they are and are read again.
- **Your uncommitted changes:** they stay in the folder, and the new session
  works in the same folder. A switch to another tool also hands it a summary
  of them.
- **Connected tools (MCP servers)**, **Skills and commands**, **Model
  choice** and **Subagents' work**.
- **Recreated on …:** the task list, on the app you switch to, from its
  latest version.
- **This project's notes:** what the tool noted for itself about the
  project. When the other app lacks some, they're under **Not on …
  yet**, and the last step asks whether to copy them; for a tool that
  keeps no such notes, it asks whether to include them in the handover,
  and until you tick that they're under **Stays behind**. See [This
  project's notes](#this-projects-notes).
- **Stays behind:** the new session starts without it. This is the only part
  shown as a warning.

### Keep or stop the original

A conversation can't be copied while it's still being written, so the
original stops first. Either way it stays, and you can switch back to it any
time.

- **Let it finish its reply, then switch** (recommended). For example, if
  it's writing a test, the test is finished first.
- **Stop it now and switch.** An unfinished reply is marked as cut off, so
  the new session knows to pick it up again.

A session in the Claude app or another terminal can't be stopped from here:
it keeps going there if it's still open, and the switch starts a separate
continuation. The screen says so.

### Keys and passwords in this conversation

A switch between two apps of the same tool copies the conversation as it
is, on this Mac, so it never asks about keys. When the conversation's words go
somewhere new (another tool, and the company behind it, reads them to pick up
the work), the switch says what it found (an API key, a sign-in token, a
private key; only a masked preview such as `s•••a91f`, never the value) and
who will read it, and asks:

- **Hide them** (recommended): the other tool sees `OPENAI_API_KEY=•••`
  instead of the key. If it needs a key, it will ask you. You can still show
  one of them anyway, for this switch only.
- **Leave them in:** the other tool and the company behind it see the keys
  exactly as written. Use this only if the work needs them.

Nothing is chosen for you. Tick **Remember my choice** to use it next time;
unticked, AI Juggler asks on every switch like this one. Change it any time
in Settings › Switching › Handovers and keys. When nothing was found, the
switch says so and doesn't ask.

<a id="things-the-other-account-doesnt-have"></a>

### Things the other app doesn't have

The **Confirm** step opens with **Ready to switch to …** and three lines:
what moves, what happens to the original, and whether anything needs you.
**Before you switch** appears only when something does; everything that's
fine is under **Details**.

It lists what your current app has set up and the other one lacks: MCP
servers, skills, commands, subagents, rules, plugins and [this project's
notes](#this-projects-notes). None of them stops
the switch. What this conversation used comes first, marked **Used here**.
The rest waits under one closed line, **Also on Work Max, not on Personal (3,
not used in this conversation)**: open it to see them. When a tool's
history doesn't say what was used, its lines stay in the main list, never
marked as unused.

Each line says what will happen, and whether the switch waits for it:

- **Set up as it is when you switch:** copied exactly. You can undo it
  after.
- **Set up as … when you switch:** translated into the other tool's form,
  for example a Codex prompt set up as a Claude Code command.
- **You can switch now, then finish it:** something only you can do, such
  as providing a token or installing a plugin with the tool's own command.
- **You can switch now. Personal won't have … until you turn it on:**
  it comes with the account, so the other account turns it on itself. See
  [What comes with the account](#what-comes-with-the-account).
- **You can switch now. Personal won't have it:** the other tool has no
  place for it, with the reason.

Lines that can be set up, as they are or translated, and that this
conversation used, start ticked. Lines that need you, or that weren't used
here, don't. Nothing is set up until you confirm, and only what's ticked.
Each line has **What does this mean?**, with an example and a link here.

A secret is never copied:

- A server with a secret in its environment or headers is set up to read
  it from a named variable instead, and the line names it. It starts
  unticked, as **Needs you**, with the steps to give the other app its
  own copy of the value (see below).
- A server with a secret in its address or arguments can't be set up.

#### A server that needs its token

For example, a GitHub MCP server that needs `GITHUB_TOKEN`. The line says
"You can switch now, then finish it: it needs your GITHUB_TOKEN, and AI
Juggler never copies a secret." Tick it to set the server up in the other
app without the value. To give that app its own copy of the value, follow
the steps on the line. They come from the other app's tool, and the
command already names that app's folder.

**Claude Code.** Claude Code keeps a server and its environment in each
app's own settings
([Claude Code: MCP](https://code.claude.com/docs/en/mcp), "Add MCP servers
from JSON configuration" and "MCP installation scopes").

1. Open Terminal.
2. Paste the command from the line. Put your own value in place of
   `<your GITHUB_TOKEN>` (keep the quotes around it), then press Return.
   For example:

   ```sh
   CLAUDE_CONFIG_DIR="$HOME/.claude-personal" claude mcp remove github --scope user
   CLAUDE_CONFIG_DIR="$HOME/.claude-personal" claude mcp add-json --scope user github '{"args":["-y","@modelcontextprotocol/server-github"],"command":"npx","env":{"GITHUB_TOKEN":"<your GITHUB_TOKEN>"},"type":"stdio"}'
   ```

   The first line takes away a server set up without the value. If there
   isn't one, it says so, and that's fine. **Copy** on the line copies the
   command for you.
3. Come back and choose **Check again**. The line goes once the app has
   the server.

**Codex.** Codex keeps its servers in each app's `config.toml`
([Codex: MCP](https://learn.chatgpt.com/docs/extend/mcp?surface=cli), and
[the sample configuration](https://learn.chatgpt.com/docs/config-file/config-sample)).

- If the server is a program on this Mac, the steps give two commands:
  `codex mcp remove`, then `codex mcp add … --env GITHUB_TOKEN=<your
  GITHUB_TOKEN> -- …`, both for that app's folder.
- If the server reads other values from your environment, the steps say
  which lines to add under `[mcp_servers.github.env]` in that app's
  `config.toml`, for example `GITHUB_TOKEN = "<your GITHUB_TOKEN>"`.
- If the server is reached over the web, Codex reads its token from your
  environment, so it can't be given to one app alone. The steps give
  the line for your shell's startup file (for zsh, `~/.zshrc`), for example
  `export GITHUB_TOKEN="<your GITHUB_TOKEN>"`. Every app on this Mac
  gets it.

AI Juggler never sees, keeps or writes the value. You type it into the
other tool's own settings yourself.

A sign-in never moves: you sign in to the other app with that tool's
own sign-in.

#### What comes with the account

Some things come with an account, not with your computer: claude.ai syncs
the skills and plugins turned on for an account into Claude Code when one
of that account's sessions starts, and OpenAI's plugins come with Codex
and your ChatGPT workspace. AI Juggler doesn't copy them to another
account. A copy wouldn't update when the original does, the account
decides who may have them, and Anthropic's own skills come with a license
that doesn't allow copies. The other account turns them on itself, and the
switch shows how: **Show me how** lists the steps, the button beside it
opens the right settings page, and **Check again** looks at the other
app again once you've done it.

You can switch straight away. The other app just won't have the item
until you turn it on.

**A skill from Anthropic** (the line says "From Anthropic"):

1. Sign in to claude.ai as the account you're switching to.
2. In Settings > Capabilities, turn on **Code execution and file
   creation** (it may be called **Create and edit files**). Skills need it.
3. In Customize > Skills, find the skill under **From Anthropic &
   Partners** and turn it on.
4. Start a session in an app on that account so it syncs. It arrives when
   the session starts, or within about 10 minutes in one that's already
   running. Then choose **Check again**.

Some skills also need a plan, an owner or another product. The line says
which:

- **computer-use:** a Pro or Max plan (computer use isn't offered on Team
  or Enterprise), and computer use turned on in the Claude desktop app.
- **chrome-browser:** a paid plan, and the Claude in Chrome extension,
  installed and connected.
- **built-in-browser:** Cowork in the Claude desktop app. On Team and
  Enterprise, an owner may have turned it off.
- **deep-research:** a paid plan, and web search turned on.
- On a Team or Enterprise plan, your organization's owner may need to
  allow Skills first.

**A skill from your claude.ai account** (the line says "From Work Max's
account: yours, your organization's or shared with you"): AI Juggler can't
tell from your computer whether you made it, your organization provides
it or someone shared it. In Customize > Skills, look for it under **From
your organization** or **Shared with you** and turn it on. If you made it,
you can upload it there (**+** > **Create skill** > **Upload a skill**, a
ZIP of its folder), or tick **Copy … to Personal now instead (only if you
made it)**: AI Juggler copies it as new files, with an **Undo**.

**A plugin from claude.ai:** in Customize > Plugins, choose **Discover**,
find it and add it. Then start a new session in an app on that account,
or type `/reload-plugins` in one that's running.

**A Codex plugin from OpenAI:** in Codex, in the app you're switching
to, type `/plugins`, find it and install it (one that comes with the Codex
app may only need turning on there). If it connects an app, sign in to it
when Codex asks. On an Enterprise or Edu workspace, your admin may have to
allow it first.

After the switch, whatever this conversation used and the other account
still has to turn on stays in Settings › Switching › Handovers and keys ›
**Set up by AI Juggler**, under **Still to turn on**, with the
same steps and **Check again**. Each one leaves the list once the account
has it, or when you choose **Stop reminding me**.

### This project's notes

Claude Code keeps notes it writes for itself about each project: what it
learned, and what you asked it to remember, such as the project's
codename or how to run its tests. It keeps them in each app's own
folder, one file per note with a list of them
([Claude Code: memory](https://code.claude.com/docs/en/memory)), so an
app you switch to starts without the first app's notes.

When the other app lacks some of this project's notes, the switch
asks, for example: **Work Max's notes for this project (3) aren't on
Personal: copy them?** It's never ticked for you; nothing is copied
unless you tick it.

- **Ticked:** AI Juggler copies the notes Personal doesn't have, as new
  files only you can read, and adds a line for each to Personal's list of
  notes. A line it already has isn't added twice.
- **A note Personal has with other words** is kept as it is, and Work
  Max's isn't copied. The line says which, for example "Personal has its
  own project-codename.md with other words: it stays as it is".
- **Undo:** the result has **Undo**, and so does Settings › Switching ›
  Handovers and keys › **Set up by AI Juggler**. It takes out the notes it
  copied and their lines in the list. If a copied note has changed since,
  nothing is taken out; **Forget** leaves everything as it is.

Only plain note files are copied: nothing outside the notes folder, and no
links or hidden files.

Switching to a tool that keeps no notes like these (Codex), there's
nothing to copy them into. The switch asks instead, for example: **Work
Max's notes for this project (2): include them in the handover?** It's
never ticked for you.

- **Ticked:** their text goes in the handover, the file the new session
  reads first, under its own heading ("This project's notes from Work
  Max"), each note quoted. It's for this switch only: nothing is written
  to Codex's own files, so there's nothing to undo.
- **Keys and passwords:** each note goes through the same check as the
  conversation's words. A note that looks like it holds a key, a token or
  a password is left out whole, and the line says which, for example
  "deploy.md looks like it holds a key or password, so it's left out".
- **Not ticked:** **What's carried** lists this project's notes under
  **Stays behind**: they stay with the first app.

## After the switch

The result says which app is picking up the conversation. The original
stops, and you can switch back to it at any time.

- **Undo the switch:** a one-click switch that set nothing up offers
  **Undo** for 10 seconds. It stops the new session and resumes the
  original.
- **Undo a set-up:** each set-up is listed with its own **Undo**. Later, find
  them in Settings › Switching › Handovers and keys › **Set up by AI
  Juggler**. An
  undo removes only what AI Juggler added, and only while it's unchanged.
- **Usage:** the new app counts only what was done there, not the
  history it carried.
- **What the other tool was told:** after a switch to another tool, the
  result says in one line what was hidden from it and what was left out,
  for example "Hidden from Codex: 2 API keys · Left out: 12 earlier
  turns, 1 note". **Open the handover** shows it, read-only: where it came
  from, what it carries and doesn't, what was withheld, and the handover
  itself. Keys you chose to send as they were are listed as sent, never
  as hidden. Later, the same is one click away in the project's
  **Overview**, under **How this work travelled**: click the arrow of
  that switch. A switch on the same tool copies the whole session, so it
  has no handover and shows nothing of the kind.

## Switch back

When the original account has room again, the session's panel offers
**Resume the original conversation ▸**. Under **Go back to**, pick the
previous app or the one where the work started.

The original is told what happened while it was away, in every app the
work passed through: their new turns, the changes and the task list.

## Start from a saved handover

A saved handover is a conversation's story saved as a folder, the same thing
a switch hands over. Save one from the session's page, under **Continue in
another app**, or from a project's **Overview**, under **How this work
travelled**: choose a step, then **Save handover…**. Keys and passwords in
it are handled by your choice in Settings › Switching › Handovers and keys.
When it's saved, AI Juggler says where it went and what was hidden, with
**Open the handover** and **Reveal in Finder**. Only you can open its
folder.

To pick the work up later, in any tool, choose **New session** › **Start
from a saved handover…** and pick its folder. AI Juggler checks it, then
shows what it is: where it came from, what it continues as, what it carries,
what it doesn't carry, and what was withheld. Choose the app and folder
(its own project is picked for you when it's on this Mac), then **Launch**.

A handover that was edited by hand, holds something that looks like a key,
points outside itself, or comes from a newer AI Juggler is refused, with a
one-line reason, and nothing starts.

## What a switch changes

- **In the app you switch to:** the conversation's files, added beside
  that app's own and never over them, and the set-ups you ticked.
- **In the original app:** nothing, apart from stopping its session if
  you chose to.
- **Your project:** nothing. Its own rules files and `.mcp.json` are shared
  by both sides already.

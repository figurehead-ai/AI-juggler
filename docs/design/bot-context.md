# What each AI request carries (Bot and the digest)

> **Working on Bot? Read [How we make Bot better](bot-strategy.md) first (D-203, D-204).** We recognize what the question is about, search memory, the world model, reasoning questions, guidelines and data by meaning and through the graph, and give the model tools that can do the same. The rest is up to the model. No code ever decides, checks, blocks or changes what Bot answers. Where this page says otherwise, that page wins.

AJ-E3829, D-160 (2026-11-30, 0.5.4). An inventory of exactly what every AI request AI Juggler makes for Bot and the digest puts in front of the model, what is hidden or masked first, and for which engine. It also lists the gaps found and what was done about each.

Every engine in this build runs on the Mac: Apple's built-in model and a local GGUF model (`ai/engines/`). The `Server` engine is a stub that never gets a card. `ai::run::generate_on` passes one `Request` to whichever engine is routed, with no per-engine filtering. **D-160's rule:** an on-device engine may see the names that identify the user's things (Accounts, Apps and profiles, projects, pools, sessions, tasks, the Mac's name). No engine ever sees sign-in tokens, API keys, passwords, cookies or any process's environment.

## Shared by every Bot route

- **The question** is masked with the D-14 secret detector (`RedactionSecrets.mask`, `bot::commands::ask_turn`) before anything else reads it.
- **Record names** pass through `bot::world::guarded_into` as the records are read (`world::gather`). This covers session, task, project, pool and Account names, App labels, holders and branches:
  - cut to 300 characters;
  - **a secret in the name is masked** (new in D-160: a key pasted into a first prompt could become a session's title);
  - an order in the name is removed (`guard::guard_name`). If the whole name was an order, the row is `name_hidden` and its name is never sent.
- **Framing:** text from records is framed as data. `written::neutral` makes quotes straight and turns format and control characters into spaces, so no record can close the frame.
- **No agent words.** Bot never sends a transcript or an agent's message (`BotRowInfo::quote` is never filled for Bot).
- **Output checks:** a reply holding a secret is refused (`written::decide_with`, `answer::uncited`).
- **New: the facts of now and this computer** (`bot::environment`) go with every request on every Bot route:
  - the local date and time with the weekday (12- and 24-hour);
  - the time zone's name and its UTC offset;
  - the region, from the locale (`NSLocale` on macOS) and the zone table's country. No location permission, no network;
  - the computer's model identifier, chip, memory and system version (`juggler_platform::computer`, read once);
  - AI Juggler's version;
  - the live CPU share, memory in use, memory pressure, the room summary and the disks' free space, all from AI Juggler's own monitor (`machine_health_impl`; no other process is read, D-37).

  A reply that states a time, weekday, month, date, year, memory size, percentage, chip, system version, UTC offset or pressure level is shown only when `environment::check` finds it in these facts (three minutes' slack for the clock, about 1.5 GB for live memory, 3 points for live CPU). A number the question itself says passes.

## The functions behind the facts (D-162: the harness's tools)

Each fact source is a plain function with a typed result, callable on its own. Today's routes call them; D-162's agent harness will call them as tools.

| Function | Result |
|---|---|
| `bot::environment::clock_env(now_ms: i64) -> ClockEnv` | Now in the local zone; the locale, region and the zone's country; the computer's model, chip, memory and system (`juggler_platform::computer`, read once); AI Juggler's version. |
| `bot::environment::machine_status(state: &Arc<AppState>) -> MachineStatus` | CPU %, memory in use, memory pressure, the room summary and the disks in use, from AI Juggler's own monitor. Empty before its first sample. |
| `bot::usage::account_usage(usage: Usage, lang: BotLang, accounts: &[BotRowInfo], clock: &ClockEnv) -> Verdict` | The rows that answer (out / near / resets / most room) and the sentences citing them. |
| `bot::environment::check(text, env, question, also) -> Result<(), Wrong>` and `bot::usage::check(parts, verdict, env, question)` | The checks a reply stating those facts must pass. |

`Environment { clock, machine }` is what one request carries (`Environment::gather`), and `Environment::block(lang)` is the text the model reads.

## Route 1: the general answer (`bot::general`, `answer::answer`)

For a question with no record in it ("3+5", "what time is it", "how busy is my Mac").

| Part | Content |
|---|---|
| Instructions | `INSTRUCTIONS_EN/DE`: short plain reply, no claims about the user's work, answer the time, date and computer from the facts. The engine's own name and version (`general::facts`). The facts block. |
| Prompt | The topic's last exchanges (only for a follow-up, `question::refers_back`). The user's memory used this turn. The world model's section (`ai::world::assemble`, rebuilt each turn). The question. |
| Checks | `general::guard`: no record names, counts or states. `general::plain`: no links, markup, hidden characters or echoes. `general::names_itself` for "which model". **New:** `environment::check`; a made-up fact is "I couldn't check", rerouted `fact`. |

Questions about now or this computer (`Reading::environment`) take this route even when they say "my" ("how busy is my Mac"). Their words never become a search subject.

## Route 2: the grounded answer (`bot::written`, `answer::grounded`)

For a question about the user's work.

| Part | Content |
|---|---|
| Instructions | `INSTRUCTIONS_EN/DE` with an example made from the records sent. **New:** the facts block, and leave to state those facts in a sentence citing no record. |
| Prompt | History (follow-ups only), memory, world section. The records frame: per row its kind, name, state, project, pool, holder, branch, files changed, and an Account's used %. The note (nearest records, an empty store, what isn't recorded). The question. Ask again's note when an answer was marked wrong. |
| Checks | `check::check_with`: every name, number, state and time is in the cited records, failing closed. **New:** a sentence citing nothing that states only checked facts of now or this computer is taken out first (`answer::decide_with_facts`) and put back in its place. |

## Route 2a: Account usage (`bot::usage`, `answer::usage_answer`)

This route is new. It takes an Accounts question about being out of usage, at or near the limit, a reset time, or the most room.

- **Code decides** from every tracked window of each Account (`BotRowInfo::windows`, which is also new; see gap 2). It writes the answer as sentences citing the rows. A window at 100 % is out of usage, one at 80 % or more is near its limit, and reset times are said in the local zone.
- **What the model gets:** the Account rows, the code's sentences as a note to say and nothing else, and the facts block.
- **The check** (`usage::check`): every name must be a decided row. Every word, number and claim ("out of", "near", "most room") must be in what code decided for each row the sentence names. Times are checked against the decided reset times. If the first reply fails, Bot asks once more; if that fails too, the answer is "I couldn't check".
- **A subject that names no Account is dropped:** an Accounts-only question whose leftover words name no Account is asked of every Account (`lookup::look_up`), never "Nothing matches".

## Route 3: the watch draft (`bot::watch_draft` → `watches::draft`, `watches::labels`)

| Call | Content |
|---|---|
| Target pick (`watches/draft.rs` `call1`) | `TARGET_INSTRUCTIONS`. Up to 24 newest sessions as candidates (name, App label, project), the Apps and projects from them, and every Account's name. Rows that are gone or `name_hidden` are left out. The request (already masked). The output is limited to one candidate ref or "none". |
| Word labels (`watches/labels.rs`) | `LABEL_INSTRUCTIONS`. The request's numbered words and the request. The output is one label per word. |

- **Masked:** the question (in `ask_turn`, before the draft) and every name (`guarded_into`, so a secret in a name is masked here too).
- **Not carried:** the facts block. The draft never states a fact; times in a watch ("at 5 pm", "tomorrow") are read by code against the records' clock (`now_ms`, `midnight_ms`).

## Route 4: the digest (`digest::lines` → `feed::pick`)

The digest builds no request of its own. Each calm line goes through `feed::pick::line`, whose request (`feed/pick.rs`) carries:

- `pick::INSTRUCTIONS`;
- FACTS from AI Juggler (outcome, level, tests, and fixed "unknown" fields);
- the agent's last-turn MESSAGE, datamarked and fenced, at most 3000 characters, after `bot::guard::guard` and `feed::line::clean`;
- numbered CHOICES cut from that message.

It carries no names, no times and no machine facts. The model only picks snippets; code writes the line. Nothing is added for D-160: a note-taker over one turn's words needs neither the clock nor the computer.

## Gaps found, and what was done

1. **No date, time or computer facts on any Bot route.** This is why 0.5.3 got "what time is it" wrong and refused the memory question. *Fixed:* `bot::environment` adds the facts to every Bot route, checked by `environment::check`.
2. **Account rows carried one window** (the five-hour window first). An Account out on its weekly window read as having room. *Fixed:* `BotRowInfo::windows` carries every tracked window, kept server-side only (it is not sent to the window and not stored with a turn).
3. **Usage questions were left to the model and the subject search.** "out" was taken for a name; the frame has no reset times. *Fixed:* `question::Usage` and `bot::usage`. Code decides, the model says it, and the check holds the model to it. "out" and "their" are stop words; "of" already was.
4. **A secret in a record's name reached the model.** The guard removed orders but not keys. *Fixed:* `guarded_into` masks secrets before the guard. This covers Bot and the watch draft.
5. **Time and computer questions read as greetings or work.** "what time is it" was all stop words (help); "how busy is my Mac" was a question about running sessions. *Fixed:* `Reading::environment`.
6. **No per-engine filter exists.** Every engine is local today, so D-160 needs no filter now. *Proposal (not built):* if a non-local engine is ever added, `ai::run::generate_on` gets one filter, keyed by the routed card's locality, that applies the existing redaction to every request. The routing types already know each card's engine. This touches the AI core's routing and is recorded here for discussion, not built.
7. **The grounded frame doesn't say which window an Account's used % is of, or when it resets.** *Left:* the usage route carries both for usage questions. Adding them to every frame would put words in front of the fail-closed check that no other route can back.

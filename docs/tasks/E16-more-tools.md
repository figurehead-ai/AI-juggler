# E16 — More tools: OpenCode, Kimi, Grok, ZCode, Kiro, Hermes, Muse, Cursor and the desktop apps

> Source: the maintainer's list of 2026-10-21 (Kiro, Antigravity, Cursor,
> Grok, OpenCode, Kimi, Muse Code, Hermes; "both desktops and CLI for each,
> first research which of these are possible"), plus ZCode (SPEC §4.3) and
> tool update tracking (SPEC §10, EPICS M5-3).
>
> The research is in `docs/research/` (`opencode.md`, `kimi.md`,
> `grok.md`, `kiro.md`, `hermes.md`, `muse-code.md`, `cursor.md`,
> `antigravity.md`, `zcode.md`), labelled per the evidence standard and
> accessed 2026-10-21. Nothing was run live. Every adapter's final proof
> includes a short live run in a separate lab profile on the maintainer's
> existing accounts (D-107, AJ-E1612): agents drive it, the maintainer only
> signs each lab profile in.
>
> **Law for every task here:**
> - **Pass the conformance kit (AJ-E1521)** before merging: isolation, no
>   credential copies, pinned env, sessions, and honest usage.
> - **Never hold vendor sign-ins.** Sign-in happens in the tool's own
>   flow. The one exception is an account through another service
>   (AJ-E1601): its key is kept in the macOS Keychain and handed only to
>   that account's sessions (D-34).
> - **Respect each tool's terms.** Where a vendor bans wrappers or
>   automation, the tool is track-only, or the restriction is documented,
>   with the maintainer's ruling recorded.
> - **Never touch another tool's folders.** Grok reads `~/.claude`: set
>   `GROK_CLAUDE_*_ENABLED=0`. Hermes can import `~/.codex`: keep it away
>   from managed Codex homes.
> - **Detect by path and version,** never by binary name alone (`grok` is
>   also an unofficial CLI's name).

### AJ-E1601 Accounts on a compatible endpoint: OpenCode Go and Kimi on Claude Code and Codex | Status: DONE-EVIDENCED (live check pending, AJ-E1612) | Priority P0 | Effort S | Depends: AJ-E1521
**Goal**: Subscriptions that speak Claude Code's or Codex's protocol run through the adapters we already have.
**User story**: As a user with OpenCode Go and a Kimi membership, I add each as an account on Claude Code or Codex and juggle them like the rest.
**Requirements**:
1. An account kind, "Through another service", for Claude Code (`ANTHROPIC_BASE_URL`, plus the model) and for Codex (a `model_providers` block). Presets for OpenCode Go and Kimi follow their published guides.
2. The key SHALL be pasted once in Add account and kept in the macOS Keychain (D-34); AI Juggler hands it only to that account's sessions, as the environment variable the tool expects, and never writes it to argv, a file, a log, the index or a backup, never shows it again, and removes it with the account. The Privacy page's "no-proxy" line is reworded as D-34 says.
3. Usage: OpenCode Go is labelled an estimate, from dollar shares per 5 hours and per week. Kimi reads its windows when the source allows; otherwise the usage is unknown.
**UI/UX reasoning**: One more choice in Add account's More, with the service's mark.
**Performance budget**: n/a.
**Quality gates**: the conformance kit; a guardrail that no key reaches AI Juggler's storage or logs.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E1601/manifest.md`.
**Visual testing**: Add account's new choice and the account card.
**Files to touch**: `crates/juggler-adapters/src/claude_code.rs`, `codex.rs`, `FirstRun.tsx`.
**Research basis**: `opencode.md` §subscriptions; `kimi.md` §8.
**Handover note**: D-34 ruled the Keychain (2026-10-24).

### AJ-E1602 OpenCode CLI | Status: DONE-EVIDENCED (live check pending, AJ-E1612) | Priority P0 | Effort M | Depends: AJ-E1521
**Goal**: OpenCode runs as a first-class tool with separate accounts.
**User story**: As an OpenCode user with several providers, I run its sessions beside Claude and Codex.
**Requirements**:
1. Discover `opencode` (v1 and v2, by version output) and existing data folders.
2. Isolate each account through the XDG folders (`XDG_DATA_HOME`, `XDG_CONFIG_HOME`) and `OPENCODE_CONFIG_DIR`, pinned after overrides.
3. Read sessions and their cost and tokens from `opencode.db`, read-only. Resume and continue them.
4. Use `opencode serve` (OpenAPI and events) only where it gives what the files don't. Always on 127.0.0.1, with a port per session.
5. Rules (`AGENTS.md`) and MCP join the sync (AJ-E1507).
**UI/UX reasoning**: The same as Codex: a tool card, accounts and sessions.
**Performance budget**: the session index within the Codex budget.
**Quality gates**: the conformance kit; fixtures for v1 and v2.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E1602/manifest.md`.
**Visual testing**: the tool view, Add account and the session row.
**Files to touch**: `crates/juggler-adapters/src/opencode*.rs`, `state.rs` registry.
**Research basis**: `opencode.md`.
**Handover note**: The maintainer chooses v1, v2 or both; default both.

### AJ-E1603 Kimi Code CLI | Status: IN-PROGRESS (R1, R2 and R4 evidenced; R3 built 2026-11-13 under D-106 and evidenced on fixtures — limit hits keyless, the windows from `kimi web` attached or started briefly, labelled experimental; the month shown as its own limit 2026-11-28; the month's code share left for the walk batch, the website's privacy line for the website's repo; live check pending, AJ-E1612) | Priority P0 | Effort M | Depends: AJ-E1521
**Goal**: Kimi Code runs with separate accounts and real quota windows.
**User story**: As a Kimi member, I see my 5-hour, 7-day and monthly windows and juggle Kimi accounts.
**Requirements**:
1. Discover `kimi`, and isolate each account with `KIMI_CODE_HOME`. Never set `KIMI_CODE_IDENTITY_*`.
2. Sessions come from the documented layout and `session_index.jsonl`.
3. Usage on by default (D-106): from an undocumented source that needs no key if the research pass finds one (sourced, fixture-tested, format-guarded), else `kimi web`'s usage endpoint on 127.0.0.1 with the home's `server.token`, read for that request only and never stored, logged, copied or sent elsewhere; labelled experimental; the Privacy page names the exception.
4. Interactive use only on subscription accounts: no headless runs and no auto-restart, as the guidelines require.
**UI/UX reasoning**: Like Codex.
**Performance budget**: as Codex.
**Quality gates**: the conformance kit; a guardrail that headless use is refused on subscriptions.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E1603/manifest.md`.
**Visual testing**: the tool view and usage.
**Files to touch**: `crates/juggler-adapters/src/kimi*.rs`.
**Research basis**: `kimi.md`.
**Handover note**: The device quota per home is unknown; the live check finds out. Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: the live check is the sign-in sitting (AJ-E1612); its turns are AJ-E1617, now in 0.5's scope.

### AJ-E1604 Grok Build CLI | Status: IN-PROGRESS (Req.1–3 evidenced, R3's `-c` on 2026-11-28; Req.4's token reading awaits the live check of signals.json; live check pending, AJ-E1612) | Priority P1 | Effort M | Depends: AJ-E1521
**Goal**: Grok Build runs with separate accounts and never touches the user's Claude setup.
**User story**: As an X Subscription user, I run Grok sessions beside the rest.
**Requirements**:
1. Discover the official `grok` by path and version (not the unofficial CLI). Isolate with `GROK_HOME`.
2. Set `GROK_CLAUDE_*_ENABLED=0` (and the Cursor equivalents), so the user's Claude hooks and MCP servers don't run inside Grok.
3. Sessions from `~/.grok/sessions/<cwd>/<id>/` (`summary.json`, `signals.json`); resume with `--resume` and `-c`.
4. Usage: tokens are measured; the weekly pool is unknown. A 402 means the pool is exhausted.
**UI/UX reasoning**: Like Codex; the X Subscription note says the pool is shared with Cursor.
**Performance budget**: as Codex.
**Quality gates**: the conformance kit; the Claude-isolation guardrail.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E1604/manifest.md`.
**Visual testing**: the tool view.
**Files to touch**: `crates/juggler-adapters/src/grok*.rs`.
**Research basis**: `grok.md`.
**Handover note**: Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: R4's token reading needs a live `signals.json`, from the sitting; its turns are AJ-E1618, now in 0.5's scope.

### AJ-E1605 ZCode | Status: IN-PROGRESS (rounds 1–3 built 2026-11-13: ZCode.app ships no terminal UI, so round 3 runs it driven over its engine's own app-server on the app's own runtime; R1–R7 on fixtures and a stand-in app-server, limit hits from its store, a pack into ZCode by its own import proven live with no sign-in; sending a turn, the provider-headers reply and the reset's zone UNPROVEN until AJ-E1612; 2026-11-28: the launch check wired into the driven start, the screens with ZCode captured and its App page no longer saying it runs in a terminal) | Priority P1 | Effort L | Depends: AJ-E1521
**Goal**: ZCode, promised in the README and SPEC, ships.
**User story**: As a GLM subscriber, I juggle ZCode with my other tools.
**Requirements** (SPEC §4.3; numbered 2026-11-13 after re-checking the research on the installed app, desktop 3.15.3 / engine 0.16.9):
1. Discover ZCode by its app bundle (`ZCode.app`, `dev.zcode.app`, in `/Applications` or `~/Applications`): its engine `Contents/Resources/glm/zcode.cjs`, run by a Node.js the engine accepts (`zcode doctor`); the version from `zcode version`, never claimed verified.
2. Isolate each account in its own `.zcode` tree without moving `HOME` (a moved `HOME` would take the user's git identity and SSH keys away from ZCode's own shell tools): `ZCODE_STORAGE_DIR=<account>/.zcode` and `ZCODE_DATA_BASE_DIR=<account>` (its sign-in then lives at `<account>/.zcode/v2/credentials.json`). The default `~/.zcode` runs with both unset. Both variables are the engine's own (the beta build uses the first), not documented: a launch check confirms the engine wrote inside the account's tree, and the adapter refuses the account otherwise. The sign-in probe sees whether that file exists, never its contents.
3. Sessions from `<tree>/cli/db/db.sqlite`, read-only and never written beside (the write-ahead log joined while ZCode runs, the file opened `immutable` when it doesn't): `session` rows that are interactive, not archived and not a sub-agent's (`parent_id` empty), with title, folder and times; resumed with `--resume <sess_…>`, the folder's latest with `-c`; a running engine recognised by its own command line.
4. Usage **Computed**: `model_usage` tokens × the published credit formula (per-model multipliers, peak and off-peak), per session and account; the 5-hour and weekly pools are the plan's caps the user sets, never claimed read (no public endpoint).
5. Rules, skills and MCP join the sync (`AGENTS.md`, `skills/`, `cli/config.json` `mcp.servers`); bring-in uses a tree in place or makes a copy that never takes `v2/credentials.json`, the database, logs or rollouts.
6. Packs both ways with Claude Code and Codex through the handover engine. Until the live check (AJ-E1612) proves a route, it is not offered by default: it appears only for a user who turned it on in Settings › Beta, labelled there in plain words, and the switch sheet never shows "Not proven yet" on an offered route. (rewritten 2026-11-28: D-127's extension of 2026-11-18; was "marked unvalidated until the live check")
7. ADR-0019: ZCode is data (its spec, its terms in AJ-E1518's register, its letter mark); no tool id outside its adapter; it passes the conformance kit (AJ-E1521); it shows in Add account, first run and its page.
**UI/UX reasoning**: Like Codex.
**Performance budget**: SQLite reads within the session budget.
**Quality gates**: the conformance kit; credit-formula fixtures; a fixture database without a write-ahead log opens and is left byte-for-byte unchanged.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E1605/manifest.md`.
**Visual testing**: the tool view and usage.
**Files to touch**: `crates/juggler-adapters/src/zcode*.rs`.
**Research basis**: `zcode.md`; SPEC §4.3.
**Handover note**: Re-verify the research (it is from Stage 1) before building. Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: sending a turn and the reset's zone are proven only live (the sitting).

### AJ-E1606 Kiro CLI | Status: TODO (ruled, D-105) | Priority P1 | Effort M | Depends: AJ-E1521
**Goal**: Kiro CLI runs with separate profiles, within Kiro's terms.
**User story**: As a Kiro Pro user with work and personal profiles, I juggle both.
**Requirements**:
1. Ruled (D-105, 2026-11-13): full support on every plan; the vendor's wording on "third-party automation harnesses" is kept in `kiro.md` § Terms. Build against Kiro CLI V3 (`kiro-cli`; V2 behind `--v2`).
2. Isolate with `KIRO_HOME`, the documented way to keep work and personal apart. Sessions come through `kiro-cli acp` (list, load, fork), read-only. Usage is the monthly credit pool, with per-turn metering.
3. The adapter SHALL fill today's adapter seams, with no per-tool branch outside `crates/juggler-adapters/src/kiro*.rs` (added 2026-11-30, the task fit):
   - its `ToolSpec` (`crates/juggler-adapter/src/spec.rs`): `release_feed` (read by `scripts/tool_versions.py`), `version_probes` (read by `scripts/gate_watch.py`), its terms and sign-in words (AJ-E1615);
   - sessions and turns through the seam (`ToolTranscripts`, the `TurnStore` as AJ-E1616 uses it, conformance check 16), so the feed, the turn review and the summary read them; excerpts declared only for what it reads (AJ-E3708, check 17);
   - usage through `ToolQuota`, labelled honestly (an estimate, or unknown);
   - replies: AJ-E3403's composer declares the driven route (`kiro-cli acp`) once a lab shows it, and AJ-E3404's choice covers sessions it can't answer;
   - pools: AI Juggler's agent tools only where a lab like AJ-E3002 R3 shows the tool loads them per launch with no prompt; otherwise its sessions join on the shell, as Kimi Code's do;
   - switching: its fidelity register cells start undecided, so a switch stays hidden until a recorded lab run (D-127, D-128);
   - Kiro IDE is already a row in AJ-E1610's `desktop_apps.json`; nothing is added there.
**Rewritten 2026-11-30 (the 0.5.4 task fit, verified by the coordinator)**: R3 added: the adapter seams built since this task was written (`ToolSpec.release_feed` and `version_probes`, the `TurnStore` seam and check 16, excerpts and check 17, AJ-E3403's reply routes, AJ-E1610's `desktop_apps.json`, the fidelity register, D-127). Nothing covers Kiro itself; a builder working from the old text would duplicate them. R1 and R2 stand. Held on the maintainer's yes to install it (the fit's Q5).
**UI/UX reasoning**: Like Codex.
**Performance budget**: as Codex.
**Quality gates**: the conformance kit.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E1606/manifest.md`.
**Visual testing**: the tool view.
**Files to touch**: `crates/juggler-adapters/src/kiro*.rs`.
**Research basis**: `kiro.md`.
**Handover note**: Old Kiro CLI builds stop connecting on 2026-11-09; support V3 only. Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): REWRITTEN (R3 added), see the note above. HELD: the maintainer's answer to Q5 (installing Kiro CLI on this Mac for its live check).

### AJ-E1607 Hermes Agent | Status: IN-PROGRESS (built 2026-11-13 from its MIT source at 422ad186: a HERMES_HOME and gateway lock folder per account, the guard through Hermes' own policy layer, sessions from state.db, `hermes usage --json`, an owned gateway ended by its process group; nothing run live until AJ-E1612; an owned gateway tied to the App's sessions through the adapter contract's session host, 2026-11-28) | Priority P2 | Effort M | Depends: AJ-E1521
**Goal**: Hermes Agent runs with its own profiles, kept away from managed Codex and Claude homes.
**User story**: As a Nous Portal user, I juggle Hermes profiles.
**Requirements**:
1. Nous Research's Hermes Agent is the one meant (D-74, 2026-11-04).
2. Isolate with `HERMES_HOME` and profiles; usage from `hermes usage --json`; manage its gateway process.
3. Never let Hermes import or edit a managed `~/.codex` or Claude home (guardrail).
**UI/UX reasoning**: Like Codex.
**Performance budget**: as Codex.
**Quality gates**: the conformance kit; the cross-tool guardrail.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E1607/manifest.md`.
**Visual testing**: the tool view.
**Files to touch**: `crates/juggler-adapters/src/hermes*.rs`.
**Research basis**: `hermes.md`.
**Handover note**: The Nous Portal allows one account per person (§5.1). Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: built; live after the install and the sitting; its turns are AJ-E1619, now in 0.5's scope.

### AJ-E1608 Muse (Meta) CLI | Status: IN-PROGRESS (built 2026-11-13: R1–R3 on fixtures, the MIT SDK's transcripts and a live `muse serve --provider echo`; API-key accounts for every account but the user's own, whose Keychain sign-in is one per Mac; separate subscription sign-ins wired behind a flag that stays off; a real turn, real usage and two subscription accounts apart UNPROVEN until AJ-E1612, D-107; the usage read on the App's own sign-in backend (ad1bd25ae) built and tested 2026-11-28) | Priority P2 | Effort M | Depends: AJ-E1521
**Goal**: Meta's `muse` CLI runs, API-key accounts first.
**User story**: As a Muse user, I see its 5-hour and weekly windows beside my other tools.
**Requirements**:
1. Meta's `muse` CLI is the one meant (D-74, 2026-11-04).
2. The goal is subscription accounts ($5–$200 plans), as for Claude Code and Codex. API-key accounts ship first; subscription accounts follow once a Keychain test shows sign-ins can be kept apart per account.
3. Sessions and usage through `muse serve` (JSON-RPC, MIT SDK) and `usage/read`.
**UI/UX reasoning**: Like Codex.
**Performance budget**: as Codex.
**Quality gates**: the conformance kit.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E1608/manifest.md`.
**Visual testing**: the tool view.
**Files to touch**: `crates/juggler-adapters/src/muse*.rs`.
**Research basis**: `muse-code.md`.
**Handover note**: Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: a real turn and subscription separation are proven only live; its turns are AJ-E1616 (built).

### AJ-E1609 Cursor CLI | Status: TODO (ruled, D-105) | Priority P2 | Effort L | Depends: AJ-E1521
**Goal**: Cursor's CLI runs where accounts can be kept apart and the terms allow it.
**User story**: As a Cursor user, I run Cursor agent sessions beside the rest.
**Requirements**:
1. Ruled (D-105, 2026-11-13): full support on every plan, subscription and key accounts alike; the Acceptable Use Policy's wording is kept in `cursor.md` § Terms.
2. The goal is subscription accounts (the plans Cursor sells now, under the X Subscription since 2026-10-12, and the legacy ones). Per-account isolation goes through a per-account `HOME`, or `CURSOR_API_KEY` for key accounts, chosen after a live test. Sessions and resume through `agent` with `--resume` and `stream-json`. Usage is unknown for individuals.
3. The adapter SHALL fill today's adapter seams, with no per-tool branch outside `crates/juggler-adapters/src/cursor*.rs` (added 2026-11-30, the task fit):
   - its `ToolSpec` (`crates/juggler-adapter/src/spec.rs`): `release_feed` (read by `scripts/tool_versions.py`), `version_probes` (read by `scripts/gate_watch.py`), its terms and sign-in words (AJ-E1615);
   - sessions and turns through the seam (`ToolTranscripts`, the `TurnStore` as AJ-E1616 uses it, conformance check 16), so the feed, the turn review and the summary read them; excerpts declared only for what it reads (AJ-E3708, check 17);
   - usage through `ToolQuota`, labelled honestly (an estimate, or unknown);
   - replies: AJ-E3403's composer declares the driven route (`agent --resume` with `stream-json`) once a lab shows it, and AJ-E3404's choice covers sessions it can't answer;
   - pools: AI Juggler's agent tools only where a lab like AJ-E3002 R3 shows the tool loads them per launch with no prompt; otherwise its sessions join on the shell, as Kimi Code's do;
   - switching: its fidelity register cells start undecided, so a switch stays hidden until a recorded lab run (D-127, D-128);
   - Cursor is already a row in AJ-E1610's `desktop_apps.json`; nothing is added there.
**Rewritten 2026-11-30 (the 0.5.4 task fit, verified by the coordinator)**: R3 added, as AJ-E1606's: the adapter seams built since this task was written, so a builder working from the old text builds no parallel ones. R1 and R2 stand. Held on the maintainer's yes to install it (the fit's Q5).
**UI/UX reasoning**: Like Codex; a note on the X Subscription pool shared with Grok.
**Performance budget**: as Codex.
**Quality gates**: the conformance kit.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E1609/manifest.md`.
**Visual testing**: the tool view.
**Files to touch**: `crates/juggler-adapters/src/cursor*.rs`.
**Research basis**: `cursor.md`.
**Handover note**: D-105 ruled full support; no track-only fallback. Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): REWRITTEN (R3 added), see the note above. HELD: the maintainer's answer to Q5 (installing Cursor's CLI on this Mac for its live check).

### AJ-E1613 Antigravity | Status: TODO (ruled, D-105) | Priority P2 | Effort L | Depends: AJ-E1521
**Goal**: Antigravity runs as a full tool on every plan: Google AI consumer plans, Workspace and Enterprise (D-105).
**User story**: As a user with an Antigravity work subscription, I juggle it like my other tools.
**Requirements**:
1. Ruled (D-105, 2026-11-13): full support on every plan, consumer ones included; the FAQ's wording is kept in `antigravity.md` § Terms.
2. The plan the account reports is shown, never used to limit it. Usage: `/usage` is an interactive command; a sanctioned non-interactive reading is to be found first (`agy -p /usage --output-format json` wasn't found documented, 2026-11-13).
3. Isolation: no documented variable moves the CLI's home (`~/.gemini/antigravity-cli/`), so a per-account `HOME` is tested live first.
4. Consumer plans (free, Pro, Ultra on a personal Google Account), under Antigravity's own guideline (D-105, 2026-11-15): AI Juggler opens, keeps alive and focuses the user's own Antigravity App or `agy` for the right account, and reads sessions and usage from its own records and screens. A switch the user starts by hand stays. No driven runtime (no `agy -p`, no `agy acp` session driving) and no automatic switching or rotation onto or off such an account.
5. Workspace, Gemini Enterprise and API-key accounts: full support, including the driven runtime over `agy acp` and automatic switching (Workspace needs the admin to provision Antigravity).
6. The plan's terms note in the UI reads plainly and calmly, close to: "Google's consumer plans don't allow other apps to drive Antigravity or rotate accounts automatically. AI Juggler opens and watches your Antigravity instead. Workspace and API-key accounts get full support." It links to [the vendors' terms](../guide/trust.md#your-accounts-and-the-vendors-terms).
7. The adapter SHALL fill today's adapter seams, with no per-tool branch outside `crates/juggler-adapters/src/antigravity*.rs` (added 2026-11-30, the task fit):
   - its `ToolSpec` (`crates/juggler-adapter/src/spec.rs`): `release_feed` (read by `scripts/tool_versions.py`), `version_probes` (read by `scripts/gate_watch.py`), its terms and sign-in words (AJ-E1615);
   - sessions and turns through the seam (`ToolTranscripts`, the `TurnStore` as AJ-E1616 uses it, conformance check 16), so the feed, the turn review and the summary read them; excerpts declared only for what it reads (AJ-E3708, check 17);
   - usage through `ToolQuota`, labelled honestly (an estimate, or unknown);
   - replies: AJ-E3403's composer declares the driven route (`agy acp`, for Workspace, Enterprise and API-key accounts only) once a lab shows it, and AJ-E3404's choice covers sessions it can't answer;
   - pools: AI Juggler's agent tools only where a lab like AJ-E3002 R3 shows the tool loads them per launch with no prompt; otherwise its sessions join on the shell, as Kimi Code's do;
   - switching: its fidelity register cells start undecided, so a switch stays hidden until a recorded lab run (D-127, D-128);
   - Antigravity and Antigravity IDE are already a row in AJ-E1610's `desktop_apps.json`; nothing is added there;
   - on a consumer-plan account, no automatic switch or pool waking ever targets it (requirement 4).
**Rewritten 2026-11-30 (the 0.5.4 task fit, verified by the coordinator)**: R7 added, as AJ-E1606's R3: the adapter seams built since this task was written, keeping requirement 4's consumer-plan limits. R1–R6 stand. Held on the maintainer's yes to install it (the fit's Q5).
**UI/UX reasoning**: Like Codex.
**Performance budget**: as Codex.
**Quality gates**: the conformance kit; a guardrail that no Antigravity token or session credential is ever read, copied or reused (the vendor's own concern, D-105); a test that the consumer-plan path never starts `agy -p` or `agy acp` and never schedules an automatic switch.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E1613/manifest.md`.
**Visual testing**: the tool view.
**Files to touch**: `crates/juggler-adapters/src/antigravity*.rs`.
**Research basis**: `antigravity.md`.
**Handover note**: The maintainer pointed out (2026-10-21) that Muse, Cursor, Antigravity and Kiro all have subscriptions; the aim is subscription accounts wherever terms and isolation allow. Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): REWRITTEN (R7 added), see the note above. HELD: the maintainer's answer to Q5 (installing Antigravity on this Mac for its live check).

### AJ-E1614 Spot a running tool by more than its file name | Status: TODO (finding, 2026-11-16, AJ-E1612 sitting 2's build) | Priority P2 | Effort S | Depends: AJ-E1602, AJ-E1604
**Goal**: A running process is called a tool's session only when something the tool alone has says so, not just its executable's file name.
**User story**: As a user who renamed a tool's binary, or who runs another program that happens to share a tool's name, I still see the right sessions and no wrong ones.
**Finding**: The OpenCode and Grok Build adapters tell a running process is theirs by its executable's file name (`opencode`, `grok`). A renamed binary is missed, and a different tool named the same way is mistaken for it.
**Requirements**:
1. Each adapter's process match (`session_process`) also checks something the tool alone has: its resolved install path, or its bundle or package location.
2. Fixtures with a renamed binary and a same-named impostor, per adapter.
3. No other adapter is changed unless it uses the same name-only match. By reading `crates/juggler-adapters/src/` (2026-11-16), the file-name-only matchers are OpenCode (`opencode.rs`, also accepts an `opencode-ai` argument) and Grok Build (`grok_build.rs`, name only); Kimi Code (`kimi_code.rs`, `kimi`, or the `@moonshot-ai/kimi-code` argument), Codex (`codex_conversations.rs`, `codex`, or `@openai/codex`), Hermes (`hermes.rs`, `hermes` or `hermes_cli.main`) and Muse (`muse.rs`, `muse` or `muse-bin-*`) match the same way with a package or module word as a second route, so they are checked in this task and changed only if the impostor fixture fails. Claude Code (`claude_code.rs` `is_cli_process`) also checks its versioned install path; ZCode matches its engine file by name plus its runner.
**Note**: Not fixed in 0.5's sitting unless the dry run trips on it (coordinating session, 2026-11-16).
**Quality gates**: the fixtures above; the conformance kit.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E1614/manifest.md`.
**Files to touch**: `crates/juggler-adapters/src/opencode.rs`, `grok_build.rs`.
**Handover note**: —

### AJ-E1615 The sign-in surface: each App's own accessible name, the right provider, a fresh state on exit | Status: DONE-EVIDENCED (found 2026-11-16 by the AJ-E1612 sitting-2 dry run, `docs/qa/evidence/AJ-E1612/dry-run.md`; the three fixes built on release/0.5 in 11f3df7b3, 67266d82f, b1f51a136 and 045c97acb, with tests; the a11y gate on the Sign in terminal page run 2026-11-28, `ui/tests/visual/sign-in-a11y.spec.ts`, [manifest](../qa/evidence/AJ-E1615/manifest.md)) | Priority P1 | Effort S | Depends: AJ-E1612
**Goal**: The sign-in row, its button and its terminal belong to one App, name the right provider, and leave Home correct when the sign-in ends.
**User story**: As a user with two Apps of the same label, or an assistive-tech user, I start the sign-in of the App I mean, and Home stops asking once I have signed in.
**Findings**:
1. Home's Needs-you sign-in row is titled `<App label> needs its sign-in`, and its Sign in button's accessible name repeats it. Two Apps with the same label (the lab's "lab A" in every tool; a user's two "Personal") give identical names. The buttons also sit outside their rows' groups in the accessibility tree. An assistive-tech user, or a driver matching by name, can start the wrong App's sign-in (the dry run started Kimi's instead of OpenCode's). A pointer click hits the right row.
2. The sign-in terminal's footer says "Complete Anthropic's sign-in above…" for every tool (`ui/src/screens/WorkPanels.tsx`).
3. After a sign-in finished, Home still listed the App as needing its sign-in. Its state isn't re-read when the sign-in terminal exits.
**Requirements**:
1. Each sign-in row SHALL be one group or list item whose accessible name includes the App's tool, and its Sign in button SHALL be inside it, with an accessible name unique per App.
2. The sign-in terminal's footer SHALL name the App's own provider, taken from its adapter, for every tool.
3. When a Sign in terminal's process exits, that App's sign-in state SHALL be re-read at once through the existing event path, and Home and the rail SHALL update.
4. Role-query tests SHALL cover each of the above, and the a11y gate SHALL run on the touched screens.
**UI/UX reasoning**: Visible text stays short and calm (D-117); the unique name is for assistive tech and drivers, not extra words on screen.
**Quality gates**: the role-query tests above; the a11y gate on Home and the sign-in terminal.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E1615/manifest.md`.
**Files to touch**: `ui/src/screens/WorkPanels.tsx`, Home's Needs-you row, the sign-in terminal's exit event path.
**Handover note**: —

### AJ-E1610 Desktop apps: open, keep alive, focus, and reply where a route exists | Status: IN-PROGRESS (built 2026-11-15 on fixtures: one table of the AI desktop apps in `juggler-adapters` (`desktop_apps.json`), each found by its bundle or bundle id (Kimi Code by its own folder), offered when seen running, opened, kept alive and focused as every App; only documented or live-checked links are sent, the Claude app's `code/continue` and `needs-input` declared unverified; replies only through Hermes' gateway; each track-only part says why on the App page; Antigravity's consumer plans never driven; What works from here captured in both themes 2026-11-28; every live part pending AJ-E1612) | Priority P1 | Effort M | Depends: AJ-E413, AJ-E414
**Goal**: Every AI desktop app on the Mac shows up in AI Juggler as an App, opens, stays alive and comes into focus like every other App, and takes replies and shows its sessions wherever a sanctioned route exists (D-105, D-66, D-106).
**User story**: As a user with the Claude app, Cursor, Kiro IDE and Antigravity open, I see them in This Mac and the rail, open or keep each one running, jump to the right window, and answer their sessions from AI Juggler where the app allows it.
**Requirements** (rewritten 2026-11-13 against D-105, D-66 and D-106; "track-only" was the old default):
1. Detect, by bundle id: the Claude app, Cursor, Kiro IDE, Antigravity and Antigravity IDE, OpenCode desktop, Kimi Code desktop and Hermes; each is an App (offered when seen running, added only by the user, D-84).
2. Open, Keep alive and focus, as every App (D-105: opening, reopening and focusing are using the app, not wrapping it): the existing desktop contract (AJ-E413–E415) and Keep alive; a profile per account only where the app itself supports one (an Electron app's `--user-data-dir`, for example), found by requirement 3's pass; the sign-in is never read, copied or touched. Kiro, Cursor and Antigravity's apps get the same full support as their CLIs (D-105).
3. Before anything is called track-only, an undocumented-route research pass per app (D-106's standing order), sourced in the research notes: where its sessions are stored, and any reply or read route — a local server, a URL scheme or deep link, IPC, an app-server or agent-server mode (as ZCode's engine has), an MCP or extension surface.
4. Sessions read, and replies offered, through every route requirement 3 finds sound (D-66: any sanctioned way to reply into a desktop app's sessions, through its adapter, re-checked every release); where none is found, the app is track-only for that part, and its page says why in one line.
**UI/UX reasoning**: The desktop path finally reaches users (ADR-0007's promise).
**Performance budget**: within This Mac's tick budget.
**Quality gates**: bundle-id fixtures; the read-only guardrail.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E1610/manifest.md`.
**Visual testing**: This Mac and the rail with desktop apps.
**Files to touch**: `crates/juggler-adapters/src/desktop_*.rs`, `machine_health.rs`.
**Research basis**: all the research files above, desktop sections.
**Handover note**: Grok Bot runs in the cloud and is out of scope. Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: any route its research finds reaches the user through AJ-E3403's `replyCaps`, never a separate reply screen (AJ-E3404 as rewritten).

### AJ-E1611 Tool update checks | Status: DONE-EVIDENCED (the first live request is on the maintainer's checklist) | Priority P1 | Effort S | Depends: —
**Goal**: The user knows when a tool has a new version, and whether AI Juggler has verified it.
**User story**: As a user, I see "Claude Code 2.x is available; not yet verified with AI Juggler".
**Requirements**:
1. Record each tool's version. Check its release channel once a day and show the result on the tool's view.
2. Never update a tool. Show the user's update command instead (guardrail).
**UI/UX reasoning**: Calm: a line on the tool view, never a popup.
**Performance budget**: one request per tool per day.
**Quality gates**: fixtures per tool; the no-update guardrail.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E1611/manifest.md`.
**Visual testing**: the tool view.
**Files to touch**: `crates/juggler-adapters/`, `commands.rs`.
**Research basis**: SPEC §10; EPICS M5-3.
**Handover note**: —

### AJ-E1612 Live checks in separate lab profiles | Status: IN-PROGRESS (staged 2026-11-14: scenario T16 seeds two fresh Apps per installed tool in a throwaway lab, the lab's Muse switch and its 1.4.13 gate are built, the run sheet `docs/qa/0.5-walks/AJ-E1612.md` and the maintainer's page beside it are written. Sitting 1 (2026-11-16) proved step 1 only, separate sign-in, for five tools; steps 2-6 not run. Dry run 1 on stand-ins was BLOCKED (Dev never frontmost; it found the wrong-row Sign in pick and the footer naming Anthropic) and dry run 2 was PARTIAL (the fixes AJ-E1615 passed for OpenCode, Kimi Code and Grok Build; it stopped after ZCode's sign-in when Dev's window left the screen); no per-tool session, resume, usage or lab-B result yet; Hermes and the desktop apps skipped; sitting 2 pending; the 2^53 guard it found is AJ-E2024. Status rewritten 2026-11-28: steps 2–6 were then run on Dev's own Apps, 2026-11-20: ccd3fb89c on the 0.4.6 build and 8582cf04c on the 0.5 build (`dev-046-steps.md`, `dev-05-steps.md`). OpenCode passed steps 2–4 (session, stop and resume, usage) on both; quota exhaustion wasn't seen and lab B had no App. Grok Build's steps 2–6 were skipped, its App needing a fresh sign-in, the maintainer's step) | Priority P0 | Effort M | Depends: AJ-E1601..AJ-E1610, AJ-E1613
**Goal**: Each new tool is proven live once, on the maintainer's existing accounts in separate lab profiles (D-107).
**User story**: As the maintainer, I sign each tool's lab profile in once, all tools in one sitting; agents run the checklists and the evidence records what really happened.
**Requirements**: For each tool, a checklist covering: sign-in stays separate across two homes, a session starts and resumes, usage is read, and quota exhaustion is seen. The captures go to `docs/qa/evidence/AJ-E1612/`.
**UI/UX reasoning**: n/a.
**Performance budget**: n/a.
**Quality gates**: the evidence standard (live, never with real users' secrets).
**Evidence/validation proof**: one capture per tool.
**Visual testing**: n/a.
**Files to touch**: `docs/qa/evidence/AJ-E1612/`, `docs/internal/MAINTAINER-STEPS.md`.
**Research basis**: the evidence standard, rule 3.
**Handover note**: D-107: agents set up a separate profile or home per tool (`KIMI_CODE_HOME`, `ZCODE_*`, `KIRO_HOME`, a per-account `HOME`…) under a throwaway lab project in AI Juggler Dev, never the tool's real home; the maintainer signs them in, in one sitting; agents drive every step with guarded keystrokes, 1–2 tools at a time, reap every process. A tool not installed is listed with what installing it needs; installing waits for the maintainer's yes. Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: Depends corrected to AJ-E1601…AJ-E1610 and AJ-E1613: the desktop apps (its own status says they were skipped) and Antigravity (D-105) were left out.

### AJ-E1616 Muse Code's turns from its session logs, for the feed, the review and the summary | Status: IN-PROGRESS (built 2026-11-30: `muse_turns.rs` behind the seam's `TurnStore`, R1 and R3 on fixtures and on Muse 1.4.25's own echo log, the feed's facts, review and summary on a lab-format log; R2's exit shape PENDING, so no Muse command is called failed and a test run reads unknown; the live check and the capture wait on AJ-E1612, [manifest](../qa/evidence/AJ-E1616/manifest.md)) | Priority P1 | Effort M | Depends: AJ-E3705
**Goal**: A Muse Code session's posts on Home say what each turn was (the request, the agent's words, its calls, its commands and whether they failed, its edits' lines), as ZCode's and OpenCode's do since 0.5.3, instead of the fallback.
**User story**: As someone who left Muse Code working, the feed tells me what each of its turns did.
**Requirements**:
1. Read `~/.local/share/muse/sessions/YYYY/MM/DD/<uuid>/session.jsonl` and the files beside it, read-only, from the end: requests (`runtime.user_intent.accepted`), replies (`assistant_message_committed`), calls (`assistant_tool_calls_committed`) joined to their results (`tool_result_batch_committed`) by id, edits' lines (`tool_output_ref.output_ref.patch_summary`), and turn ends (`terminal`). Gate on `schema_version` and `payload_schema_version`; refuse any other shape whole.
2. Settle a command's exit status before claiming "failed": it is inside the result's free text, not a field. 523 of 1,363 results begin with a JSON object; read that object's keys on lab copies only. Until it is settled, no command is called failed.
3. Give the turns through the seam (a transcript line format the turn builder reads, or `stored_turns`), and declare the turn ends only for what it reads; the conformance kit's check 16 and a fixture of each record kind.
**UI/UX reasoning**: the same posts as every other tool's; nothing new on screen.
**Performance budget**: as AJ-E3705 R6 (a read from the end, kept by the file's stamp, 250 ms a page).
**Quality gates**: verify-static; the fixture tests; the conformance kit.
**Evidence/validation proof**: `docs/research/tool-turn-history.md` § Muse Code; a lab session's posts.
**Visual testing**: the feed with a Muse post, both themes.
**Files to touch**: `crates/juggler-adapters/src/muse*.rs`, the seam if needed.
**Research basis**: `docs/research/tool-turn-history.md` § Muse Code (113 logs on this Mac, key names and counts only).
**Handover note**: Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: built (R1 and R3 PASS on fixtures and Muse 1.4.25's own echo log); R2's exit shape, the live check and the capture wait on the sitting (AJ-E1612). In 0.5's scope since 2026-11-30, as one of AJ-E3705 Part C's readers, so the feed's stand-up covers every app (read-unless-impossible, D-154).

### AJ-E1617 Kimi Code's turns from its wire log | Status: IN-PROGRESS (built 2026-12-01 on fixtures from Kimi Code's own source, e2ad1dcf's wire manifest: `kimi_sessions/turns.rs` behind the seam's `TurnStore`, its record `state.json` with the main agent's `wire.jsonl` beside it; R1, R3 and R4 PASS; R2's lab session waits on the sign-in sitting, AJ-E1612, [manifest](../qa/evidence/AJ-E1617/manifest.md)) | Priority P2 | Effort M | Depends: AJ-E3705, AJ-E1612
**Goal**: A Kimi Code session's posts say what each turn was, read from `agents/<agent>/wire.jsonl`.
**User story**: As someone using Kimi Code beside other tools, the feed tells me what its turns did.
**Requirements**:
1. Name the wire records for tool calls, their results, shell exits and file edits from Kimi Code's source (`packages/agent-core-v2/docs/wire-manifest.d.ts`, protocol 1.5).
2. Confirm them on one tool-using lab session.
3. Give the turns through the seam AJ-E1616 used: `stored_turns`, a `TurnStore` entry in `crates/juggler-adapters/src/stored_turns.rs` beside ZCode's, OpenCode's and Muse Code's, with `Capabilities::STORED_TURNS` declared only for the record shapes it reads (a session's `wire.jsonl` has no index, so the adapter defines its link, as Muse Code's `<index>#<id>`); the fixture tests and conformance check 16. A command is called failed only from a field that says so (as AJ-E1616 R2); until then its outcome is unknown. (rewritten 2026-11-30, the task fit: was "extend `kimi_sessions/wire.rs` to give turns through the seam", written before the seam took a log per session (Muse Code's))
4. Its excerpts SHALL be declared in `excerpt_sources` only for what it reads, each held by conformance check 17: `HISTORY` with its turns; `TASK_LIST` only if its plan or to-do call is read; `SHIPPED` only when its commands' output is in what it reads, so the one shared parser (`common/shipped.rs`) answers. (added 2026-11-30, the task fit: AJ-E3708's and AJ-E3706's declarations were built after this task was filed)
**Rewritten 2026-11-30 (the 0.5.4 task fit, verified by the coordinator)**: R3 rewritten and R4 added: since this task was filed, the seam takes a log per session (Muse Code's, AJ-E1616), and every adapter declares its excerpt sources, held by check 17 (AJ-E3708), with `SHIPPED` read by one shared parser (AJ-E3706). R1 and R2 stand; R2's lab session is the sitting's (AJ-E1612).
**UI/UX reasoning**: as AJ-E1616.
**Performance budget**: as AJ-E3705 R6.
**Quality gates**: verify-static; the fixture tests; the conformance kit.
**Evidence/validation proof**: the lab capture's record shapes (key names only), in `docs/research/tool-turn-history.md`.
**Visual testing**: n/a beyond AJ-E1616's.
**Files to touch**: `crates/juggler-adapters/src/kimi_sessions/`.
**Research basis**: `docs/research/tool-turn-history.md` § Kimi Code; `docs/research/capabilities/kimi-grok.md` § 4. Not installed with data on this Mac (binary only).
**Handover note**: Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): REWRITTEN (R3 rewritten, R4 added), see the note above. In 0.5's scope since 2026-11-30 (AJ-E3705 Part C's readers, D-154); queued after AJ-E3706.

### AJ-E1618 Grok Build's turns from its session updates | Status: IN-PROGRESS (built 2026-12-01 on fixtures from Grok Build's own source and ACP's tool calls: `grok_turns.rs` behind the seam's `TurnStore`, failed by status or the shell's `exit_code`; R1, R3 and R4 PASS, `SHIPPED` since its updates carry a command's output; R2's lab session waits on the sign-in sitting, AJ-E1612, [manifest](../qa/evidence/AJ-E1618/manifest.md)) | Priority P2 | Effort M | Depends: AJ-E3705, AJ-E1612
**Goal**: A Grok Build session's posts say what each turn was, read from `~/.grok/sessions/<cwd>/<id>/updates.jsonl` (the vendor's guide: "the authoritative conversation log").
**User story**: As someone using Grok Build, the feed tells me what its turns did.
**Requirements**:
1. Read the ACP updates that make up a turn (`user_message_chunk`, `agent_message_chunk`, `tool_call`, `tool_call_update` with their status and content, `turn_completed`).
2. Confirm their fields on one tool-using lab session (status values, how a diff and a command's exit show).
3. Give the turns through the seam AJ-E1616 used: `stored_turns`, a `TurnStore` entry in `crates/juggler-adapters/src/stored_turns.rs` beside ZCode's, OpenCode's and Muse Code's, with `Capabilities::STORED_TURNS` declared only for the record shapes it reads (a session's `updates.jsonl` has no index, so the adapter defines its link, as Muse Code's `<index>#<id>`); the fixture tests and conformance check 16. A command is called failed only from a field that says so (as AJ-E1616 R2); until then its outcome is unknown. (rewritten 2026-11-30, the task fit: was "give the turns through the seam", written before the seam took a log per session (Muse Code's))
4. Its excerpts SHALL be declared in `excerpt_sources` only for what it reads, each held by conformance check 17: `HISTORY` with its turns; `TASK_LIST` only if its plan or to-do call is read; `SHIPPED` only when its commands' output is in what it reads, so the one shared parser (`common/shipped.rs`) answers. (added 2026-11-30, the task fit: AJ-E3708's and AJ-E3706's declarations were built after this task was filed)
**Rewritten 2026-11-30 (the 0.5.4 task fit, verified by the coordinator)**: R3 rewritten and R4 added, as AJ-E1617's: the seam takes a log per session (AJ-E1616), and excerpt sources are declared and held by check 17 (AJ-E3708, AJ-E3706). R1 and R2 stand; R2's lab session is the sitting's (AJ-E1612).
**UI/UX reasoning**: as AJ-E1616.
**Performance budget**: as AJ-E3705 R6.
**Quality gates**: verify-static; the fixture tests; the conformance kit.
**Evidence/validation proof**: the lab capture's field names, in `docs/research/tool-turn-history.md`.
**Visual testing**: n/a beyond AJ-E1616's.
**Files to touch**: `crates/juggler-adapters/src/grok_sessions.rs`.
**Research basis**: `docs/research/tool-turn-history.md` § Grok Build; `~/.grok/docs/user-guide/17-sessions.md`. No session on this Mac (binary only).
**Handover note**: Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): REWRITTEN (R3 rewritten, R4 added), see the note above. In 0.5's scope since 2026-11-30 (AJ-E3705 Part C's readers, D-154); queued after AJ-E3706.

### AJ-E1619 Hermes Agent's turns from its store | Status: IN-PROGRESS (built 2026-12-01 on a fixture store in its MIT source's schema 33: `hermes_turns.rs` behind the seam's `TurnStore`; R2 from the source, R3 and R4 PASS; R1's install and lab session wait on Q1 and the sign-in sitting, AJ-E1612, [manifest](../qa/evidence/AJ-E1619/manifest.md)) | Priority P2 | Effort M | Depends: AJ-E3705, AJ-E1612
**Goal**: A Hermes Agent session's posts say what each turn was, read from `$HERMES_HOME/state.db`'s `messages`.
**User story**: As someone using Hermes, the feed tells me what its turns did.
**Requirements**:
1. Install Hermes in a lab profile and run one tool-using session.
2. Read the `messages` structure (columns, the `tool_calls` JSON's keys, where a result and an exit show) and pin the schema version (33 in the adapter, 31 in one note).
3. Give the turns through the seam AJ-E1616 used: `stored_turns`, a `TurnStore` entry in `crates/juggler-adapters/src/stored_turns.rs` beside ZCode's, OpenCode's and Muse Code's, with `Capabilities::STORED_TURNS` declared only for the record shapes it reads, or `common/store_turns.rs` if `state.db`'s rows fit the OpenCode family's reader; the fixture tests and conformance check 16. A command is called failed only from a field that says so (as AJ-E1616 R2); until then its outcome is unknown. (rewritten 2026-11-30, the task fit: was "through `stored_turns` (a new store family)"; the `TurnStore` seam is that family's place)
4. Its excerpts SHALL be declared in `excerpt_sources` only for what it reads, each held by conformance check 17: `HISTORY` with its turns; `TASK_LIST` only if its plan or to-do call is read; `SHIPPED` only when its commands' output is in what it reads, so the one shared parser (`common/shipped.rs`) answers. (added 2026-11-30, the task fit: AJ-E3708's and AJ-E3706's declarations were built after this task was filed)
**Rewritten 2026-11-30 (the 0.5.4 task fit, verified by the coordinator)**: R3 rewritten and R4 added, as AJ-E1617's: the `TurnStore` seam is where a new store family goes (AJ-E1616), and excerpt sources are declared and held by check 17 (AJ-E3708, AJ-E3706). R1 and R2 stand; the install and lab session wait on the sitting (AJ-E1612).
**UI/UX reasoning**: as AJ-E1616.
**Performance budget**: as AJ-E3705 R6.
**Quality gates**: verify-static; the fixture tests; the conformance kit.
**Evidence/validation proof**: the lab store's structure, in `docs/research/tool-turn-history.md`.
**Visual testing**: n/a beyond AJ-E1616's.
**Files to touch**: `crates/juggler-adapters/src/hermes_sessions.rs`, `common/store_turns.rs`.
**Research basis**: `docs/research/tool-turn-history.md` § Hermes Agent; `docs/research/hermes.md` § 4 and § 10.3.
**Handover note**: Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): REWRITTEN (R3 rewritten, R4 added), see the note above. In 0.5's scope since 2026-11-30 (AJ-E3705 Part C's readers, D-154); queued after AJ-E3706.

### AJ-E1620 A store's conversation page follows along, and OpenCode 2.x's turns | Status: IN-PROGRESS (built 2026-12-01: R1, the followed page reads a store's link through `stored_turns` and follows it by `TurnStore::stamp`, find on it searching its turns; R2, OpenCode 2.x's `session_message` read from its source at f993a89d, on fixtures (1.19.5 installed); only the ZCode page's capture is left, for the overnight walk, [manifest](../qa/evidence/AJ-E1620/manifest.md)) | Priority P2 | Effort S | Depends: AJ-E3705
**Goal**: A ZCode or OpenCode conversation's own page follows the session as it works, as a transcript's does, and an OpenCode 2.x store's turns are read too.
**User story**: As someone opening an OpenCode session in AI Juggler, I see its turns grow; on OpenCode 2.x as on 1.x.
**Requirements**:
1. The followed feed (ADR-0024's `Feed`, `scan_back` on a file) opens a store's link through `stored_turns` and follows it by its stamp. Today a store's page is the one-shot read (`last_messages`).
2. Read 2.x's `session_message` turns from OpenCode's source and a lab store, and add them to the OpenCode family's reader. Today a 2.x-only store is refused and its posts are the fallback.
**UI/UX reasoning**: the page as for every other tool.
**Performance budget**: as ADR-0024's.
**Quality gates**: verify-static; the fixture tests; the conformance kit.
**Evidence/validation proof**: the lab store's structure for 2.x.
**Visual testing**: the conversation page of a ZCode session, both themes.
**Files to touch**: `crates/juggler-app/src/features/conversations/feed/`, `crates/juggler-adapters/src/common/store_turns.rs`.
**Research basis**: `docs/research/tool-turn-history.md`; ADR-0024's amendment.
**Handover note**: Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: R1 reads through `stored_turns`, so it covers every `TurnStore` (ZCode, OpenCode, Muse Code, and Hermes once AJ-E1619 adds it) and follows by `TurnStore::stamp`; R2's 2.x reader keeps OpenCode's declared `HISTORY` and `SHIPPED` true on a 2.x fixture (checks 16 and 17). In 0.5's scope since 2026-11-30 (AJ-E3705 Part C's readers, D-154); queued after AJ-E3706.

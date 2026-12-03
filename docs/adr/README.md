# Architecture Decision Records

ADRs capture the *why* behind non-obvious decisions: context, decision, alternatives, consequences. They are immutable once accepted (superseded by a new ADR, never edited in place).

| # | Decision | Status |
|---|---|---|
| [0001](./0001-tauri-2-desktop-framework.md) | Desktop framework: Tauri 2 | Accepted |
| [0002](./0002-harness-adapter-architecture.md) | Harness integration via adapter trait + capabilities | Accepted |
| [0003](./0003-automation-policy-compliance-guardrails.md) | Automation policy & compliance guardrails | Accepted |
| [0004](./0004-fleet-transport-grpc-mtls.md) | Fleet transport: gRPC over mTLS + mDNS pairing | Accepted |
| [0005](./0005-mit-license.md) | License: MIT | Accepted |
| [0006 — Smart onboarding: environment scan and config import](0006-smart-onboarding-scan-and-import.md) | Accepted (§2 as the only mode superseded by 0018) |
| [0007 — Instance-centric information architecture](0007-instance-centric-information-architecture.md) | Accepted |
| [0008](./0008-terminology-charter.md) | Terminology charter: Providers/Accounts/Instances; Profile demoted | Accepted |
| [0009](./0009-portable-context-pack-v2.md) | Portable context pack v2; user-owned redaction policy | Accepted |
| [0010](./0010-spawn-ledger-and-process-ownership.md) | Spawn ledger; verified ownership; cleanup tiers (D-08 amendment) | Accepted |
| [0011](./0011-switch-graph-and-lineage.md) | Switch Graph; hybrid door; switch-back resume+delta | Accepted |
| [0012](./0012-two-clock-quota-model.md) | Two-clock quota model; user-entered expiry | Accepted |
| [0013](./0013-fleet-at-launch.md) | Fleet at launch (beta); per-machine permissions | Accepted |
| [0014](./0014-optional-figurehead-account.md) | Optional Figurehead account and cloud services (two paths) | Accepted |
| [0015](./0015-usage-statistics.md) | Opt-in usage statistics: on-device counters, weekly identifier-free reports, a closed schema | Accepted |
| [0016](./0016-backup-archive-format.md) | Backup archive format v1: allowlisted, scrubbed, verified before restore | Accepted |
| [0017](./0017-encrypted-cloud-backup-container.md) | Encrypted Cloud backup container (FHB1): vault key, recovery code, XChaCha20-Poly1305 | Accepted |
| [0018](./0018-use-setups-where-they-are.md) | Use setups where they are (in-place accounts); partial bring-in is the user's call | Accepted |
| [0019](./0019-extension-architecture.md) | Extension architecture: tools as data (`ToolSpec`), features as modules, a tool-literal lint | Accepted |
| [0020](./0020-agent-bridge.md) | The agent bridge: `juggler-agent`, a per-edition socket, a per-epoch key (live spike pending) | Accepted |
| [0021](./0021-hand-built-svg-chart-kit.md) | A hand-built SVG chart kit, no charting library | Accepted |
| [0022](./0022-session-runtime.md) | How AI Juggler runs the sessions it starts: a runtime per tool (D-40) | Accepted |
| [0023](./0023-local-cache.md) | One local cache system: sized by the machine, invalidated by stamp, the user's to clear (D-58) | Accepted |
| [0024](./0024-conversation-feed.md) | The conversation feed: append-only turns by byte offset, followed while shown, changes on the page's channel | Accepted |
| [0025](./0025-heavy-gates-on-github-runners.md) | The heavy gates on GitHub's standard runners, split across jobs; a fast, low-load local preflight | Accepted |
| [0026](./0026-the-floor-native-renderer.md) | The Floor: a native wgpu window inside the app, fed by the backend; logic in a GPU-free crate, unsafe only in an audited window-events shim | Accepted |
| [0027](./0027-lab-only-bridge-writes.md) | The test bridge writes only on a throwaway lab: its own feature, a checked lab HOME, the window's own commands on a per-command list | Accepted |
| [0028](./0028-switching-moves-whole-families.md) | A switch moves a conversation's whole family, exactly; every adapter answers for it | Accepted |
| [0029](./0029-typed-command-wrappers.md) | Typed command wrappers, generated in-repo from the `app_commands!` registry (tauri-specta 2.0 still a release candidate) | Accepted |
| [0030](./0030-storage-concurrency.md) | Storage concurrency: one writer lock with short holds (one frame); a read pool only when a measured trigger fires | Accepted |
| [0031](./0031-switch-by-move.md) | A switch can move: same-tool accounts on one disk move the whole family, journaled and undoable (D-93) | Accepted |
| [0033](./0033-feed-summary-engines.md) | Feed summary lines: one `SummaryEngine` seam; Apple's model automatic, a local model offered on a click; helpers out of process; one faithfulness gate (D-120) | Superseded in part (ADR-0034, D-131) |
| [0034](./0034-ai-jobs-router.md) | AI jobs through one router: jobs declare needs, engines declare capabilities; Chat v1 read-only with cited look-ups; one downloaded model at most (D-121) | Accepted |
| [0036](./0036-digest-and-watches.md) | The agent digest and watches: a checked cross-agent digest over a non-AI rollup; typed watches that code evaluates and Chat only drafts (D-132) | Accepted |
| [0037](./0037-memory-and-context.md) | One memory and context system for Chat and the 0.6 bot: a supersede-only store, live facts over stored ones, one assembler with per-job budgets, an append-only log (D-133) | Proposed |
| [0038](./0038-world-model-engine.md) | Bot's world model: a typed graph kept in memory over SQLite, built as its own open-source crate, `gyrus` (extends ADR-0037; supersedes its "no graph store") | Accepted (2026-11-26) |
| [0039](./0039-one-scheduler.md) | One scheduler: durable, typed, visible triggers for everything time-based (At, Every, Calendar, AfterEvent, WhenIdle) | Accepted (2026-11-26) |
| [0040](./0040-bot-agent-harness.md) | Bot as an agent harness: a tool loop over typed read-only tools, typed references instead of pasted text, sub-agents, background jobs on the one scheduler (`bot_jobs`, `bot_job_steps`, V58) (D-162) | Accepted (2026-11-30) |
| [0041](./0041-ai-broker.md) | One AI broker: every model call through one queue with priority lanes, one warm instance per model, an in-process actor shaped to move out later (D-163) | Accepted (2026-11-30) |
| [0042](./0042-bot-reports-and-observed-memory.md) | Bot reports as the feed's calm default (one cross-account post on important, scheduled or progress triggers, built on the digest), report preferences, and observed memory that learns from what the user does (D-169) | Accepted (2026-12-03; V60 pending) |

To add one: copy `0000-template.md`, number sequentially, PR it with the change that implements the decision.

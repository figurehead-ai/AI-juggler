# E20 — Engineering and security foundations

> Source: the maintainer, 2026-10-21: "research best practices for building
> extensive apps like this in this language. Then create patterns, rules and
> guidelines for code written. We don't want bunch of spaghetti code, remember
> this is a public repo… Also research how to create best secure, and hack
> proof systems and guidelines." Research:
> `docs/research/engineering-standards.md` (43 sources) and a security review
> (60+ sources, 2026-10-21). The rules are in
> `docs/engineering/ENGINEERING-GUIDE.md` and
> `docs/engineering/SECURITY-GUIDELINES.md`. The architecture contract is
> ADR-0019.
>
> **Law for every task here:**
> - **No behaviour change** unless the task says otherwise. Refactors are
>   mechanical and tested before and after.
> - **Checks before cleanups.** A check lands with an allowlist of today's
>   sites that may only shrink, so new code can't add to the debt while the
>   old debt is paid down.
> - **Repository settings, secrets, environments and branch protection are
>   the maintainer's to change.** Agents prepare the change and the exact
>   steps, and the maintainer applies them.

## Security

### AJ-E2001 Sign and publish separately from the build | Status: DONE-EVIDENCED (2026-11-06, release/0.4.1) | Priority P0 | Effort L | Depends: —
**Goal**: No build or dependency code ever runs where the signing keys are.
**User story**: As a user, I can trust that an update is what the maintainers built, even if a dependency were compromised.
**Requirements**:
1. A **build** job with no secrets: `permissions: contents: read`, `persist-credentials: false`, exact-pinned tauri-cli (`--locked`) and pnpm. It produces the unsigned `.app` and the updater tarball as an artifact.
2. A **sign** job in a `release` environment (the maintainer moves the secrets there and sets the branch policy to `main`). It imports the certificate into a temporary keychain, then runs codesign, notarization (with an App Store Connect API key), staple, `tauri signer sign` and verify. It runs no third-party build code.
3. A **publish** job alone holds `contents: write`.
4. Nightly, Promote and the release notes keep working end to end. The first nightly after the change is verified like a release.
**UI/UX reasoning**: n/a.
**Performance budget**: the release takes at most +5 minutes.
**Quality gates**: a dry run on a branch with signing skipped; then the real nightly.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2001/manifest.md`.
**Visual testing**: n/a.
**Files to touch**: `.github/workflows/build-macos.yml`, `nightly.yml`, `promote.yml`, `docs/RELEASING.md`.
**Research basis**: the security guidelines, Updater and release; Tauri's signing docs; GitHub environments.
**Handover note**: The maintainer moves the secrets into the environment and creates the API key; give them the exact steps.

### AJ-E2002 Agent bridge security design | Status: DONE-EVIDENCED (2026-11-06, release/0.4.1) | Priority P0 | Effort M | Depends: —
**Goal**: The local socket and MCP bridge are designed secure before any code exists.
**User story**: As a user, no other app on my Mac can talk to AI Juggler's agents, and no agent can make another act without my click.
**Requirements**:
1. Fold the guidelines' agent-bridge rules into ADR-0020 (AJ-E1701):
   - a 0700 directory and a 0600 socket;
   - a peer-uid check plus a per-run token;
   - no token passthrough;
   - messages are data, with provenance;
   - no state change without the user's click;
   - capability-tagged data, a defence against confused deputies.
2. Add its threat-model row and the test list.
**UI/UX reasoning**: n/a.
**Performance budget**: n/a.
**Quality gates**: AJ-E1701 can't merge without it.
**Evidence/validation proof**: the ADR.
**Visual testing**: n/a.
**Files to touch**: `docs/adr/0020-agent-bridge.md`, `docs/engineering/SECURITY-GUIDELINES.md`.
**Research basis**: the MCP spec's security practices; the security guidelines (agent bridge).
**Handover note**: —

### AJ-E2003 Lock down the webview: command allowlist, capabilities, navigation | Status: DONE-EVIDENCED (2026-11-06, release/0.4.1; the hand check waits for the 0.4.1 walk) | Priority P1 | Effort M | Depends: —
**Goal**: Injected script in the webview can do as little as possible.
**User story**: As a user, text from a transcript or another agent can never run commands on my Mac.
**Requirements**:
1. An `AppManifest::commands` allowlist in `build.rs`; commands are granted by capability files, per window.
2. A capability lint that forbids `shell:*`, `fs:*`, `http:*`, `opener:*` and remote URLs.
3. `on_navigation` allows only the app origin; new windows are denied; outside links go through a Rust opener; xterm gets an explicit link handler. (Amended 2026-11-06: the opener allows https for the app's own addresses and http(s) for a link the user clicked; no host list, because the hosts belong to the adapters and the page never supplies an address.)
4. A stricter CSP: `script-src 'self'`, `object-src 'none'`, `base-uri 'none'`, `frame-ancestors 'none'`, `form-action 'none'`.
5. `core:default` is replaced by the subset actually used.
6. Commands take ids, never paths, URLs or programs, unless the user picked one in a native dialog in the same flow.
**UI/UX reasoning**: n/a.
**Performance budget**: n/a.
**Quality gates**: the lint; navigation tests; a grep check on command parameter types.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2003/manifest.md`.
**Visual testing**: n/a.
**Files to touch**: `crates/juggler-app/build.rs`, `capabilities/`, `tauri.conf.json`, `lib.rs`.
**Research basis**: Tauri's capabilities, runtime authority and CSP docs.
**Handover note**: —

### AJ-E2004 Review for sensitive paths | Status: DONE-EVIDENCED (2026-11-06, release/0.4.1) | Priority P1 | Effort S | Depends: —
**Goal**: A change to release, capability, crypto or network code always gets a human look.
**User story**: As the maintainer, nothing touching signing or permissions merges unseen.
**Requirements**:
1. A `CODEOWNERS` file for `.github/**`, capabilities, `tauri.conf*.json`, `build.rs`, `deny.toml`, `crates/juggler-link/**`, `crates/juggler-account/**` and `SECURITY.md`.
2. One required approval on those paths. That's a branch-protection setting, the maintainer's step.
**UI/UX reasoning**: n/a.
**Performance budget**: n/a.
**Quality gates**: n/a.
**Evidence/validation proof**: the settings, recorded in `docs/RELEASING.md`.
**Visual testing**: n/a.
**Files to touch**: `.github/CODEOWNERS`.
**Research basis**: OpenSSF Scorecard (code review, branch protection).
**Handover note**: Agents keep merging the rest after review; only these paths wait for the maintainer.

### AJ-E2005 The Fleet identity key in the Keychain | Status: DONE-EVIDENCED (2026-11-06, release/0.4.1) | Priority P1 | Effort M | Depends: —
**Goal**: The key that proves this Mac to its peers can't be read as a plain file.
**User story**: As a user, a tool running on my Mac can't copy my Fleet identity.
**Requirements**: Migrate the key from its file to the Keychain, then remove the file. Add a test that the Fleet folder holds no private key, and test the migration both ways.
**UI/UX reasoning**: invisible.
**Performance budget**: n/a.
**Quality gates**: migration tests.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2005/manifest.md`.
**Visual testing**: n/a.
**Files to touch**: `crates/juggler-link/src/identity.rs`.
**Research basis**: Apple Keychain services.
**Handover note**: —

### AJ-E2006 Hostile files: restore and import | Status: DONE-EVIDENCED (2026-11-06, release/0.4.1) | Priority P1 | Effort M | Depends: —
**Goal**: A crafted backup or folder can't harm the Mac or pull in what it shouldn't.
**User story**: As a user restoring a backup someone sent me, AI Juggler refuses anything unsafe.
**Requirements**:
1. Restore:
   - caps on total bytes, entry count and entry size;
   - `create_new` staging;
   - the staged database opened with `trusted_schema=OFF` and in defensive mode, then an integrity check and a schema comparison before it's used;
   - a decompression output cap in cloud restore.
2. Import copies only links that resolve inside the source, and lists outside links for the user. Copied files get the redaction scan.
3. Fixtures for hostile archives and symlink escapes.
**UI/UX reasoning**: refusals in plain words.
**Performance budget**: within the restore budget.
**Quality gates**: hostile fixtures.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2006/manifest.md`.
**Visual testing**: n/a.
**Files to touch**: `crates/juggler-app/src/backup.rs`, `crates/juggler-adapters/src/*environment*.rs`.
**Research basis**: the security guidelines (files and paths); SQLite's defensive mode.
**Handover note**: —

### AJ-E2007 Supply chain and release evidence | Status: DONE (2026-11-06, release/0.4.1; R5 confirmed on the next nightly, R6's first zizmor run on the release PR) | Priority P2 | Effort M | Depends: AJ-E2001
**Goal**: Every dependency is reviewed, and every release can be verified.
**User story**: As a user or auditor, I can check where a build came from and what went into it.
**Requirements**:
1. `cargo vet` with imported audits and an exemptions list that only shrinks.
2. `[bans.build]` in `deny.toml`.
3. `pnpm audit --prod` and signature checks, with pnpm's `minimumReleaseAge`, `trustPolicy` and `blockExoticSubdeps`, and a `packageManager` pin.
4. A Dependabot cooldown, and a digest-pinned Playwright image.
5. A CycloneDX SBOM for Rust and JS, build provenance attestations for the DMG, tarball and SBOM, `cargo auditable`, and `gh attestation verify` documented.
6. zizmor and OpenSSF Scorecard on PRs and weekly; a top-level read-only `permissions` in `ci.yml`; `persist-credentials: false` on every checkout.
**UI/UX reasoning**: n/a.
**Performance budget**: CI takes at most +3 minutes.
**Quality gates**: the checks themselves.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2007/manifest.md`.
**Visual testing**: n/a.
**Files to touch**: `.github/workflows/`, `deny.toml`, `supply-chain/`, `ui/.npmrc`, `docs/RELEASING.md`.
**Research basis**: SLSA, Sigstore, OpenSSF Scorecard, cargo-vet.
**Handover note**: —

### AJ-E2008 Fuzzing on a schedule | Status: DONE-EVIDENCED (2026-11-06, release/0.4.1) | Priority P2 | Effort M | Depends: —
**Goal**: Parsers of untrusted input are fuzzed continuously.
**User story**: As a maintainer, crashes in parsers are found before users hit them.
**Requirements**: A nightly, time-boxed fuzz workflow with a cached corpus. New targets: backup archive staging, the cloud backup container, the recovery-code parser, pairing messages and shell quoting. The existing transcript targets join it.
**UI/UX reasoning**: n/a.
**Performance budget**: ≤ 30 minutes a night.
**Quality gates**: the targets build in CI.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2008/manifest.md`.
**Visual testing**: n/a.
**Files to touch**: `fuzz/`, `.github/workflows/fuzz.yml`.
**Research basis**: cargo-fuzz; QUALITY.md's promised fuzz job.
**Handover note**: —

### AJ-E2009 Incident readiness: key-compromise runbook, SECURITY.md, security.txt | Status: DONE-EVIDENCED (2026-11-06, release/0.4.1; the standby key itself is the maintainer's one-time step) | Priority P2 | Effort S | Depends: AJ-E2001
**Goal**: If a key leaks, we know exactly what to do; researchers know how to reach us.
**User story**: As a researcher, I find the policy and a contact, and as a maintainer I have a tested plan.
**Requirements**:
1. A runbook covering: updater key rotation (a runtime list of public keys), Developer ID revocation, a secret rotation calendar, and incident communications.
2. SECURITY.md stating the supported channels and versions, safe harbour, a 90-day disclosure target, CVEs through GitHub advisories, and a fallback email.
3. `security.txt` on figurehead.ai.
**UI/UX reasoning**: n/a.
**Performance budget**: n/a.
**Quality gates**: n/a.
**Evidence/validation proof**: the docs.
**Visual testing**: n/a.
**Files to touch**: `docs/RELEASING.md`, `SECURITY.md`, the website repo.
**Research basis**: CISA secure by design; disclosure norms.
**Handover note**: The website change follows the website repo's rules.

### AJ-E2010 Process, crypto and listener hygiene | Status: DONE-EVIDENCED (2026-11-06, release/0.4.1) | Priority P3 | Effort M | Depends: —
**Goal**: The small hardening rules hold everywhere.
**User story**: As a user, what AI Juggler starts gets only what it needs.
**Requirements**:
1. An environment allowlist for the processes AI Juggler runs for itself (clear the environment, then add only the allowed variables), with tests. (Amended 2026-11-06: the user's own tools — agent sessions, their editor, `gh`, a vendor CLI — keep the user's login environment plus the overlay, since it holds what those tools need; a lint keeps the two apart.)
2. Absolute tool paths (`/usr/bin/security`, `/usr/bin/open`, a resolved git), and `--` before path arguments.
3. AppleScript gets its values through `on run argv`, and an Apple Events usage string is added.
4. Fleet listener: choose the interface, limit the accept rate and concurrency, set keep-alive timeouts.
5. Cloud backup container v2: the header is bound into the AAD; keys and secret strings are `Zeroizing`; a `Redacted<T>` newtype, with a test that `AppError` never prints a secret.
**UI/UX reasoning**: n/a.
**Performance budget**: n/a.
**Quality gates**: tests per item.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2010/manifest.md`.
**Visual testing**: n/a.
**Files to touch**: `crates/juggler-supervisor/`, `crates/juggler-link/`, `crates/juggler-account/`, `crates/juggler-app/src/`.
**Research basis**: the security guidelines (process spawning, crypto, network).
**Handover note**: The PATH resolution from the maintainer's 0.0.11 report (resolved once at startup) lives inside this allowlist.

## Engineering

### AJ-E2011 The cheap checks: stop the debt growing | Status: DONE-EVIDENCED (2026-11-06, release/0.4.1) | Priority P0 | Effort M | Depends: —
**Goal**: Each rule that can be checked is checked, so new code can't add to the debt.
**User story**: As a contributor, CI tells me when I break a rule, before review does.
**Requirements**:
1. **Tool-literal lint** (with AJ-E1525).
2. **A layering check** of `cargo metadata` against `docs/plan/layering.toml`, plus the rule that no adapter imports a sibling adapter.
3. **An IPC audit:**
   - UI command names match the registered commands;
   - uncalled commands are listed;
   - non-async commands need an allowlist or a marker;
   - command bodies are at most 40 lines;
   - command names follow `<feature>_<verb>`.
4. **Freshness of the generated TS types.**
5. **`clippy.toml` and the workspace lint additions:** `expect` with a reason, print and `dbg` lints, `disallowed-methods`.
6. **A size budget** for Rust and TS files.
7. **cargo-machete, knip and jscpd** (`--fail-on-new-clones`).
8. **`[workspace.dependencies]`.**
9. **A truth pass on QUALITY.md and ADR-0002:** add the gates they claim (`cargo-semver-checks`, blocking coverage) or reword them.
Every check starts with an allowlist that may only shrink.
**UI/UX reasoning**: n/a.
**Performance budget**: `just verify` takes at most +2 minutes.
**Quality gates**: each script has a self-test.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2011/manifest.md`.
**Visual testing**: n/a.
**Files to touch**: `scripts/`, `justfile`, `.github/workflows/ci.yml`, `Cargo.toml`, `clippy.toml`, `docs/plan/`.
**Research basis**: the engineering guide's enforcement steps 1–9 and 12.
**Handover note**: —

### AJ-E2012 A UI linter and stricter TypeScript | Status: DONE-EVIDENCED (2026-11-06, release/0.4.1) | Priority P1 | Effort M | Depends: —
**Goal**: The UI gets the same rigour as the Rust code.
**User story**: As a contributor, lint catches hook mistakes, `any` and boundary breaks.
**Requirements**:
1. An ESLint flat config: typescript-eslint `strict-type-checked` (pinned), react-hooks, jsx-a11y, `max-lines`, complexity, and import boundaries (only `lib/ipc` calls the backend). Run it as `pnpm lint` in CI. (Amended 2026-11-06: the UI is on TypeScript 7, which has no JavaScript API, so typescript-eslint can't parse it; oxlint, pinned, runs the same rule families with type-aware rules on TypeScript 7's own checker.)
2. tsconfig: `noUncheckedIndexedAccess`, `noImplicitReturns`, `noImplicitOverride`, `verbatimModuleSyntax`.
3. Overrides for today's big files, which may only shrink.
**UI/UX reasoning**: n/a.
**Performance budget**: lint < 60 s.
**Quality gates**: lint clean in CI.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2012/manifest.md`.
**Visual testing**: n/a.
**Files to touch**: `ui/eslint.config.js`, `ui/tsconfig*.json`, `ui/package.json`.
**Research basis**: the engineering guide, TypeScript and React.
**Handover note**: —

### AJ-E2013 Tracing with redaction | Status: DONE-EVIDENCED (2026-11-06, release/0.4.1) | Priority P1 | Effort M | Depends: —
**Goal**: One structured, redacted log instead of scattered prints.
**User story**: As a maintainer reading a bug report, I see what happened, and never a secret.
**Requirements**: Library crates use `tracing` only. The app installs one subscriber (a rolling file in the data folder, plus a redaction layer). `eprintln!` is replaced, spans are added around commands and long jobs, and the print lints are on.
**UI/UX reasoning**: n/a.
**Performance budget**: n/a.
**Quality gates**: a redaction test over the log output.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2013/manifest.md`.
**Visual testing**: n/a.
**Files to touch**: every crate's `Cargo.toml`; `crates/juggler-app/src/`.
**Research basis**: the engineering guide, logging.
**Handover note**: Export diagnostics (AJ-E1517) reads this log.

### AJ-E2014 Slow commands off the main thread | Status: DONE-EVIDENCED (2026-11-06, release/0.4.1) | Priority P1 | Effort M | Depends: AJ-E2011
**Goal**: The window never freezes while AI Juggler scans, cleans up or switches.
**User story**: As a user, the app stays responsive while it works.
**Requirements**: Every command that touches the filesystem, SQLite, the network or processes is `async`, with its blocking work in `spawn_blocking`, starting with the scans, the cleanup inventory, switch execution and the kill ladder. The IPC audit's allowlist shrinks to pure commands only.
**UI/UX reasoning**: n/a.
**Performance budget**: no main-thread command over 16 ms.
**Quality gates**: the IPC audit.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2014/manifest.md`.
**Visual testing**: n/a.
**Files to touch**: `crates/juggler-app/src/`.
**Research basis**: the engineering guide (threading); Tauri's command docs.
**Handover note**: Do it as part of AJ-E2017's split where possible.

### AJ-E2015 ARCHITECTURE.md | Status: DONE-EVIDENCED (2026-11-06, release/0.4.1) | Priority P1 | Effort S | Depends: —
**Goal**: A newcomer finds their way, and the invariants are written down.
**User story**: As a new contributor, I know where things live and what must never happen.
**Requirements**:
1. A root `ARCHITECTURE.md` in matklad's style: a bird's-eye view, a codemap, invariants stated as absences, boundaries, and cross-cutting concerns.
2. Each crate's `//!` doc gains a "must not know" line.
3. It is revisited at each milestone gate.
**UI/UX reasoning**: n/a.
**Performance budget**: n/a.
**Quality gates**: a staleness date check.
**Evidence/validation proof**: the doc.
**Visual testing**: n/a.
**Files to touch**: `ARCHITECTURE.md`, `crates/*/src/lib.rs`.
**Research basis**: matklad, "ARCHITECTURE.md".
**Handover note**: —

### AJ-E2016 Adapter building blocks and focused traits | Status: DONE-EVIDENCED (2026-11-06, release/0.4.1) | Priority P1 | Effort M | Depends: AJ-E1525
**Goal**: A new tool is data plus a few small impls.
**User story**: As a contributor adding a tool, I compose existing pieces and the conformance kit tells me what's missing.
**Requirements**:
1. Neutral `common/` modules in `juggler-adapters` (layout, probe, home, jsonl, sqlite). Move `Layout` and `installs_from` out of `claude_environment.rs`, and the ZCode credit logic out of `quota_ingest.rs`.
2. Split `HarnessAdapter` into capability traits (discover, launch, transcripts, quota, handover), each with 12 methods or fewer.
**UI/UX reasoning**: n/a.
**Performance budget**: n/a.
**Quality gates**: the conformance kit; `cargo-semver-checks` on `juggler-adapter`.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2016/manifest.md`.
**Visual testing**: n/a.
**Files to touch**: `crates/juggler-adapter/`, `crates/juggler-adapters/`.
**Research basis**: ADR-0019 §2; the engineering guide (architecture).
**Handover note**: Before E16's first adapter.

### AJ-E2017 Features as modules: split commands.rs and AppState | Status: DONE-EVIDENCED (2026-11-06, release/0.4.1) | Priority P1 | Effort L | Depends: AJ-E2011
**Goal**: Each feature lives in its own folder, behind its own service.
**User story**: As a contributor, I change one feature without reading 14,000 lines.
**Requirements**:
1. `features/<x>/{service,repo,commands,dto,events}` with per-feature managed state, moved mechanically with no behaviour change.
2. The typed event enum.
3. A storage-concurrency ADR: per-repository connections or a pool instead of one `Mutex<Storage>`.
**UI/UX reasoning**: n/a.
**Performance budget**: unchanged.
**Quality gates**: the full suite before and after; the layering and IPC checks.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2017/manifest.md`.
**Visual testing**: unchanged.
**Files to touch**: `crates/juggler-app/src/`.
**Research basis**: ADR-0019 §3 and migration step 3.
**Handover note**: One release branch with no other feature work in flight (between 0.1 and E16).

### AJ-E2018 UI: split bridge.ts, keep preview out of production, a shell registry | Status: DONE-EVIDENCED (2026-11-06, release/0.4.1) | Priority P1 | Effort L | Depends: AJ-E2012
**Goal**: The UI grows by adding modules, not by growing App.tsx.
**User story**: As a contributor, a new screen is one registry entry and one folder.
**Requirements**:
1. `lib/ipc/<feature>.ts` holds the only `invoke` calls.
2. `src/preview/` is loaded lazily, outside the production bundle, with typed `PreviewHooks`.
3. A shell registry renders screens, inspector tabs, settings sections and Home cards, so App.tsx drops below 400 lines and its state moves into hooks.
4. A `useResource` hook is the one way screens read backend state.
**UI/UX reasoning**: no visible change.
**Performance budget**: the bundle doesn't grow; preview code is out of production.
**Quality gates**: vitest, Playwright and the visual gate are unchanged.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2018/manifest.md`.
**Visual testing**: unchanged baselines.
**Files to touch**: `ui/src/`.
**Research basis**: the engineering guide (TypeScript and React).
**Handover note**: The same release branch as AJ-E2017.

### AJ-E2019 Typed command wrappers | Status: DONE-EVIDENCED (2026-11-06, release/0.4.1) | Priority P2 | Effort M | Depends: AJ-E2018
**Goal**: Command names and arguments are checked by the compiler on both sides.
**User story**: As a contributor, a renamed command can't break the UI silently.
**Requirements**: An ADR choosing tauri-specta (when 2.0 is stable) or an in-repo generator, then generate the wrappers.
**UI/UX reasoning**: n/a.
**Performance budget**: n/a.
**Quality gates**: the freshness check.
**Evidence/validation proof**: the ADR, and `docs/qa/evidence/AJ-E2019/manifest.md`.
**Visual testing**: n/a.
**Files to touch**: `crates/juggler-app/`, `ui/src/lib/ipc/`.
**Research basis**: the engineering guide (IPC).
**Handover note**: —

### AJ-E2020 Release speed: promote the tested nightly, build CI once, test only what changed | Status: DONE (2026-11-30: R1–R6 PASS, `docs/qa/evidence/AJ-E2020/manifest.md`; R5's day-later check: 9.47 GB of caches, the release cache warm on main; R6 as rewritten to Happo 2026-11-28) | Priority P1 | Effort L | Depends: AJ-E2019
**Goal**: A release is the promotion of a tested build, and a pull request's CI builds once and runs only what its change touches.
**User story**: As the maintainer, I ship a beta without a rebuild or a full re-walk, and a UI-only or Rust-only fix doesn't wait on the other half of CI.
**Requirements**:
1. Beta is a promotion of the tested nightly artifact with no rebuild (D-99 point 1; in force from 0.4.1). `release_scope.py` reports on the release PR and the nightly, and fails both the Beta and the Stable promotion on open scope (D-155, built in a240241df; D-156's Stable-promotion tasks are checked at Stable only); the workflows and RELEASING.md say so. (rewritten 2026-11-28: D-155 amends D-99 point 1; was "reports on … the beta promotion, and fails only the Stable promotion")
2. Change detection: a job with per-crate and per-area outputs (Rust, UI, docs, workflows) filters jobs, never a workflow-level path filter on a required check, and one aggregate job is the required check; a change to the toolchain, `Cargo.lock` or `.github` runs everything.
3. Build once with `cargo nextest archive`; each slice runs from the archive on the same OS and architecture, balanced so juggler-app's tests don't dominate one slice.
4. CI profile environment: `CARGO_PROFILE_DEV_DEBUG=line-tables-only`, `CARGO_INCREMENTAL=0`, and `split-debuginfo=unpacked` on macOS.
5. Cache hygiene: rust-cache `save-if` on main only, shared keys across jobs, a scheduled warm of the release cache; `cancel-in-progress` on pull requests and a timeout on every job. Before and after: per-job timings and the cache hit rate.
6. Visual review on Happo, free under its open-source plan since 2026-11-11, as an advisory check beside the committed PNG baselines, which stay the visual gate; RELEASING.md says what Happo covers and what stays in git. Paid runners are out (D-99). (rewritten 2026-11-28: Happo replaces Argos, a tool choice. Why: D-99 point 6 asked only for a visual review free for open source, and Happo granted its open-source plan to the organisation (2026-11-11), so it meets that bar with OIDC sign-in and no stored secret; it covers Home's states only, so it stays advisory and the PNGs stay in git until it covers the gate's screens)
**UI/UX reasoning**: n/a.
**Performance budget**: median pull-request CI wall-clock down against the measured baseline; no gate loses coverage.
**Quality gates**: the aggregate check fails when any filtered-in job fails and passes when jobs are filtered out; a docs-only, a UI-only and a Rust-only change each run the expected jobs.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2020/manifest.md`, with a line per requirement R1 to R6.
**Visual testing**: n/a.
**Files to touch**: `.github/workflows/`, `scripts/release_scope.py`, `docs/RELEASING.md`, `.config/nextest.toml`.
**Research basis**: [release-speed.md](../research/release-speed.md); D-99 in the [decision log](../review/decision-log.md).
**Handover note**: Planned after 0.4.1 (R2 to R5 each a small PR on main right after the 0.4.1 merge); filed under 0.5 in the roadmap so no 0.4.x check requires it.

### AJ-E2021 Remote configuration, step 1: the signed envelope and its trust rules (ADR-0035, D-129) | Status: DONE-EVIDENCED (2026-11-30, the 0.5.4 remote-config builder, Opus: R1–R6 pass, `docs/qa/evidence/AJ-E2021/manifest.md`. This round: R5's app-level fault-injection test and R6's dry run against the last three releases, in CI (`remote-config-check.yml`, and Publish config before signing). Earlier: the crate and its security review, 892c73813, 832eb3b9e, 2999e19d1, the fixes 1fa860c64, 0e2c06e9c, 24fe4cefd, a7af0b37e, the review 2bf8ad4a9; the key `rc-2026-a` pinned 3fb4a6cb1; hosting and the default, D-129; R4's setting, AJ-E1548 a93bd69bb) | Priority P0 | Effort L | Depends: ADR-0035
**UI**: no (its one visible part, the Settings › Privacy switch, is AJ-E1548's, and AJ-E2023 R3's)
**Goal**: The app can verify and apply one signed configuration file without trusting the network, and works identically with no file.
**User story**: As the maintainer, I can switch a feature off or narrow a tool's versions for everyone without a release, and nobody can forge or roll back that file.
**Requirements**:
1. The crate SHALL verify an ed25519 signature against pinned key ids before it parses anything, and refuse a bad signature, an unknown or revoked key, a lower serial, an expired or future-dated file, the wrong channel and an oversize file (ADR-0035 §3, §7).
2. Trust state (the highest serial, revocations) SHALL be durable, checksummed and written atomically, fail safe to a compiled baseline, and never live in the cache (ADR-0035 §3).
3. Sections SHALL be tolerant: a value an older app can't read drops only that control, and kills and narrowing still apply (ADR-0035 §1, §10; 1fa860c64).
4. The fetch SHALL send no identifying header or query, at most daily, from the Figurehead website's fixed URL per channel (D-129 hosting), with the "Check for configuration updates" setting on by default; the host is on the compiled endpoint allow-list.
5. The app SHALL start and work identically with no file, a truncated file or a down host (fault-injection run, ADR-0035 §10).
6. A golden file per channel and the dry run against old app versions SHALL run in CI.
**UI/UX reasoning**: invisible by design; the one visible part is the Settings switch and its privacy line (Settings › Privacy, AJ-E1548; first planned under AJ-E2023).
**Performance budget**: one request a day; verification under 5 ms; nothing at idle.
**Quality gates**: verify-static; `cargo test -p juggler-remote-config`; the layering check (the crate knows no feature); the security review's findings fixed (security findings block merges).
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2021/manifest.md`, R1 to R6.
**Visual testing**: n/a.
**Files to touch**: `crates/juggler-remote-config/`, `crates/juggler-account/`, `docs/adr/0035-remote-config.md`.
**Research basis**: [ADR-0035](../adr/0035-remote-config.md); D-128 and D-129.
**Handover note**: ADR-0035's order of work: step 1 (this crate and the compat section) and step 2 (flags and notices) are 0.5; steps 3 (params and endpoints) and 4 (the account layer and the server key) come with the features that need them, in later releases (D-129), and have no task yet.

### AJ-E2022 Remote configuration, steps 2–3: the compat section, the app's wiring and the Publish config workflow (ADR-0035, D-128 point 3, D-129) | Status: IN-PROGRESS (2026-12-03, the 0.5.5 builder C, Opus: R1–R4 pass; V1, rewritten by the 0.5.5 fit (J5: no lab-build route, no key or endpoint override in any build), passes as a Rust test through the app's own verify-and-apply pass with a key made in the test (`moving_compat_tests.rs`) and a component test; its gallery state is `28-switch/move-setup` since D-178 (Move shown disabled with its reason, never hidden); no maintainer step is left; `docs/qa/evidence/AJ-E2022/manifest.md`) | Priority P0 | Effort L | Depends: AJ-E2021
**UI**: yes (the switch screen's Move choice, hidden when the file turns it off)
**Usability reasoning** (Opus, before building; re-checked on the built screen):
(1) Someone continuing a session in another Claude profile, who expects the switch screen's "How it continues": Move when it can, else Copy.
(2) When the file turns Move off for their tool's version, they see Copy alone, the switch as it always worked; no word like "compat", "kill switch" or "remote configuration" is ever shown.
(3) The value is the maintainer's: a route a tool update broke is hidden for everyone the day it's found, without a release, and comes back when fixed. The user has nothing to do and nothing to read.
(4) Hidden, never greyed (D-127: the user can't clear it): the Move choice isn't shown. The refusal kept in the offer names the tool and the version in plain words ("Move for Claude Code 2.1.4 is turned off for this version for now while AI Juggler checks it. Copy still works"), for support and diagnostics.
(5) None: hiding an option asks the system for nothing.
(6) A Move that was offered yesterday and isn't today could puzzle someone; Copy still does the switch, and Move returns by itself once the file is fixed, without an update.
**Goal**: A tool's allowed versions, shape-check versions and kill switches can change without a release, and a bad file can't reach people.
**User story**: As the maintainer, when a tool update breaks a switch route I hide just that route for everyone in a day, and it comes back when I fix it.
**Requirements**:
1. A `compat` section module SHALL carry, per tool and feature, allowed version ranges, shape-check versions and kill switches; it can only switch compiled-in features on or off and widen or narrow their ranges (ADR-0035 §2).
2. The switch and move paths SHALL read the section through the registry, and fall back to the compiled-in list on no file (D-128 point 3).
3. A publish workflow SHALL validate the file in CI against old app versions, sign it with the key kept in the release environment (never the repo) and publish it to the website's fixed URL per channel; a change goes through the same review as a release note.
4. A compat entry that hides an option SHALL record which tool and version, in plain words in the option's place (D-127).
**UI/UX reasoning**: D-127: an option the setup can't use is never shown; the user sees nothing broken.
**Performance budget**: reading a compat answer under 1 ms, no I/O.
**Quality gates**: verify-static; tests for each fallback and for a hostile file; the CI dry run against the last three app versions.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2022/manifest.md`, R1 to R4.
**Visual testing**: the switch menu with a route hidden by the file.
**Files to touch**: `crates/juggler-remote-config/`, `crates/juggler-app/src/remote_config.rs`, `.github/workflows/`, `docs/RELEASING.md`.
**Research basis**: ADR-0035; D-128 point 3; D-129 order.
**Handover note**: the signing key stays off the repo; Opus owns the review of the workflow. Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: R1–R4 pass; R3 passed on Publish config run 46343812188, which published nightly serial 5 (recorded in 7ba7f5dcc); V1 is the lab-build route in the walk. No maintainer step is left. **Rewritten 2026-12-01 (`docs/plan/0.5.5-task-fit.md`, J5):** V1 is proven by a Rust test through the app's state (a file signed with a key made in the test, verified and applied by the app's own pass; the switch offer then holds Copy alone with R4's words) and a gallery state of the switch dialog in both themes; no build gains a key or endpoint override.

### AJ-E2023 Remote configuration, step 4: flags (remote: OffOnly, OnOff or Rollout) and notices, with their UI through the D-126 Alert (ADR-0035, D-129) | Status: IN-PROGRESS (2026-11-30, the 0.5.4 remote-config builder, Opus: R1–R4 pass; the notices in the app-wide band, built this round; V1, the captures in both themes, and Q1, the accessibility gate, PENDING the coordinator's visual round; `docs/qa/evidence/AJ-E2023/manifest.md`) | Priority P1 | Effort M | Depends: AJ-E2021
**UI**: yes (a notice in the app-wide band; Settings › Privacy "Check for configuration updates")
**Usability reasoning** (Opus, before building; re-checked on the built screen):
(1) Any user, often running several AI subscriptions. A notice appears in the band above the screen only when there is something everyone, or everyone on one tool version, should know ("Tool A 2.3 changed how sessions resume"). It looks like every other banner, the one D-126 Alert at its level: a note neutral, needs you amber, broken red. People expect a heads-up with a way to read more and to close it. The setting's name, "Check for configuration updates", says what it does.
(2) A newcomer sees a title on one line, a sentence or two under it, at most one link with its words ("Read more" unless the file names it) that opens figurehead.ai in the browser, and a close named "Hide the notice: <title>". "Remote configuration", "flag", "serial" and "rollout" are never shown. In Settings › Privacy the row says what is fetched (one small file a day from config.figurehead.ai), that nothing identifying is sent, and that off means the built-in settings; it is on by default, and recommended, because the same file hides an option a tool update broke.
(3) The value: a known problem reaches people the day it's found, without a release. One place, the app-wide band, for news about the whole app (D-87: never about one account or session), not repeated in the bell. The setting sits only in Settings › Privacy, with the other things that reach the network.
(4) No file, a bad file, checking off, or no notices: nothing at all in the band, no empty state. The notices' own kill switch (`notices_on`) can silence them for an app version. A dismissed notice stays gone on this Mac.
(5) None. The fetch is a plain HTTPS request from the app (no permission dialog, no keychain), and "Read more" opens the default browser, which asks nothing; no entry in the OS-prompt registry.
(6) A notice louder than the facts: prevented, the app caps it (broken only when it names a version this Mac runs). A notice that can't be closed: only one capped at needs you or broken that the file marks so, and the app says it stays until the problem is fixed. A link to an unknown site: dropped by the app, the notice kept. Several at once wait behind "N more notices", the most pressing first.
**Goal**: A feature can be turned on or off for a share of people, and a short message can reach everyone, both without a release.
**User story**: As a user, I see a short notice when something needs my attention (a known problem with a tool update), and I can switch off "Check for configuration updates" in Settings.
**Requirements**:
1. A `flags` section SHALL set a flag only where the flag declares in code that remote may set it (`remote:` mode); user choices win over preferences, never over safety (ADR-0035 §4).
2. A `notices` section SHALL show a calm one-line notice (D-117), dismissible, with plain words from the words file.
3. Settings SHALL have "Check for configuration updates", on by default (D-129), with a privacy line saying what is fetched and that nothing identifying is sent.
4. Rollout buckets SHALL be computed on the Mac; the fetch sends nothing to choose them.
**UI/UX reasoning**: calm, one level; the setting is explained in plain words with a docs link.
**Performance budget**: flags answer from memory; the notice adds no polling.
**Quality gates**: verify-static; component tests (notice shown, dismissed, none); the a11y gate on the notice and the setting; the plain-words lint.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2023/manifest.md`, R1 to R4.
**Visual testing**: a notice, the Settings row on and off; both themes.
**Files to touch**: `crates/juggler-remote-config/`, `crates/juggler-app/src/remote_config.rs`, Settings UI, `ui/src/lib/`.
**Research basis**: ADR-0035 §1, §4, §5; D-129.
**Handover note**: params and endpoints (ADR-0035 order step 3) and the account layer (step 4) are not 0.5. Mapped and verified 2026-11-30 (`docs/plan/0.5.4-task-fit.md`): STANDS: built on D-126's Banner (`74e6cf1de`, after #247's revert); the visual round and the a11y gate are left.
**Progress (2026-11-18, backend and data layer built):**
- The crate's list sections (`juggler-remote-config/src/list.rs`): records whose fields are as closed as a control (plain text, a compiled option, a flag, a time, an `https` link to compiled hosts only), targeted on this Mac, tolerant by record, strict for the publisher.
- `features/flags`: each feature declares a `Flag` (`remote: OffOnly | OnOff | Rollout`) in its own module; `flags::DECLARED` is the one list; `flags::is_on` reads memory. The first flag is `notices_on` (OffOnly), the notices' own kill switch.
- `features/notices`: the `notices` section (level, title, body, link to figurehead.ai only, link label, dismissable, expiry); the level is capped to what the targeting justifies (L3 only for a version this Mac runs, L2 only for this setup, else L1); dismissals kept in the app settings (`remote_notices_dismissed`, the newest 200).
- Commands (named by the IPC audit's `<feature>_<verb>` rule): `remote_config_values(section)`, `remote_config_about`, `notices_list`, `notices_dismiss(id)`; the event `remote-config://changed`.
- UI data layer: `useRemote(section)` (`ui/src/lib/remote.ts`) and `useNotices()` (`ui/src/lib/remote-notices.ts`), cached, lazy, refreshed on the event, no timer; the calls in `ui/src/lib/ipc/remote.ts`.

**Left until the 0.4.6 → 0.5 merge brings D-126's Alert (`ui/src/components/Alert.tsx`; never copied into 0.5):** the notice screens (the Alert for needs-you and broken, a quiet Home banner for info, words from the words file), the Settings › Privacy "Check for configuration updates" row with its privacy line, the Settings › Advanced "About this configuration" view over `remoteAbout()`, their component tests (notice shown, dismissed, none), the a11y gate, both themes' captures, and the evidence manifest R1 to R4.

### AJ-E2024 Numbers the window can't hold: a 64-bit value reaches the UI only below 2^53 | Status: DONE-EVIDENCED (2026-11-18: 2ffdedf4c and 94289f074; the lint runs in `just verify-static` and CI; found by AJ-E1612's dry run 2, fixed first in 045c97acb) | Priority P1 | Effort S | Depends: —
**Goal**: A 64-bit integer that the window reads as a float can never silently lose its low bits again.
**User story**: As a user, the rail and Home agree after a need ends; nothing is stale because a counter or hash rounded to the same number.
**Requirements**:
1. `scripts/js_number_lint.py` SHALL scan every ts-rs type's fields and every Tauri command's arguments and result for `u64`, `i64`, `u128`, `i128`, `usize` and `isize` sent as a number, and the generated TypeScript for `bigint`.
2. Each crossing SHALL be listed in `scripts/js_number.allow` with why it stays exact (a millisecond epoch, bytes, tokens, a rowid, a counter); a left-over entry fails.
3. A value bounded by code SHALL name its function (`[bound: file::fn]`), which must keep masking with a `(1 << 53) - 1` constant.
4. The check SHALL run in `just verify-static` and in CI, with a selftest that fails on a stale entry, an unlisted new 64-bit field, a `bigint` and the pre-fix `version_of`.
**UI/UX reasoning**: n/a (a static gate).
**Performance budget**: n/a.
**Quality gates**: the lint and its selftest; the notices' version masked (045c97acb); `AccountInfo.imported_at` typed as a number (94289f074).
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2024/manifest.md`, R1 to R4.
**Visual testing**: n/a.
**Files to touch**: `scripts/js_number_lint.py`, `scripts/js_number.allow`, `justfile`, `.github/workflows/ci.yml`.
**Research basis**: the dry run 2 finding ([dry-run-2.md](../qa/evidence/AJ-E1612/dry-run-2.md)).
**Handover note**: the inventory was 376 crossings, all judged below 2^53.

### AJ-E2025 0.4.6's deferred architecture findings: Claude's turn-end codes into the adapter, and placing an external-terminal session by its process before indexing | Status: DONE (0.4.7, walked on its nightly; follow-ups in 0.4.8) | Priority P1 | Effort M | Depends: —
**Deferred from 0.4.6's exit RC (rc3h), 2026-11-19 (D-114: the 0.4 line takes blockers only after beta).** The source list, with the walk rows that stay open and their reasons: [docs/research/0.4.6-deferred-to-0.5.md](../research/0.4.6-deferred-to-0.5.md). Work it as one batch (D-137): find, triage, fix together, one build.
**Requirements**:
1. **(rc3h item 16)** Move Claude's turn-end codes (`error_during_execution`, `error_max_turns` …) out of the UI's `turn-words.ts` into the claude_stream adapter, as a neutral turn-end kind on the note (from 2e9887601).
2. **(rc3h item 17)** Place a session AI Juggler runs in an external terminal by its own process before its conversation is indexed. Today the page says where it runs only once the conversation is read (follow-up to 6666e4431).
**Handover note**: Item 16 is the architecture standard (no tool-specific words outside the adapter): the UI reads a neutral turn-end kind from the note; add a lint test that turn-words.ts names no tool code.
**Quality gates**: verify-static; a failing-before test per fixed item; the screens touched walked once by Sonnet and checked by Opus.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2025/manifest.md`, one row per item.

### AJ-E2026 Durable commits on macOS: SQLite's full fsync at checkpoints, and on the critical write paths | Status: DONE (0.5.2) | Priority P1 | Effort S | Depends: —
**Found** (the coordinating session, 2026-11-26, from a durability lesson elsewhere): on macOS a plain `fsync` doesn't flush the drive's cache; only `F_FULLFSYNC` does. Our storage (`juggler-core/src/storage/mod.rs`) opens WAL with `synchronous=NORMAL` and never sets `fullfsync` or `checkpoint_fullfsync`, which the bundled SQLite leaves OFF, so a power loss can lose or corrupt checkpointed data.
**UI**: no
**Requirements**:
1. `PRAGMA checkpoint_fullfsync=ON` on every connection (cheap: checkpoints only).
2. The critical write paths (move journals and manifests, backups, the memory store's forget) commit durably: `fullfsync=ON` for those transactions, or a full-fsync checkpoint right after; the commit cost measured and recorded.
3. The move engine's own file writes (handover backups, journals) call `sync_all()` (F_FULLFSYNC on Apple) before reporting success.
4. A test asserts the pragmas; a note in the storage docs.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2026/manifest.md`.

### AJ-E2027 One scheduler for everything time-based (ADR-0039, D-151) | Status: IN-PROGRESS (built in 0.5.2 with migration V57: R1–R5 PASS, `docs/qa/evidence/AJ-E2027/manifest.md`; R6's walk, its gate baselines and the real-app check (a reminder after a restart and after sleep) are left for the 0.5.4 walk batch and baseline round; status corrected 2026-11-30 by the fit check, `docs/plan/0.5.4-task-fit.md`) | Priority P0 | Effort XL | Depends: ADR-0037, ADR-0036
**Found** by the maintainer (2026-11-26) on the feed's Remind me: build a general scheduled and periodic trigger capability, not a watches-only time condition; six separate timers today.
**UI**: yes (the user's schedules list; Settings › Advanced's read-only list; Remind me's picker)
**Usability reasoning** (Opus, written first for the list and Remind me, PAT-USE): what someone wants to see about "what AI Juggler will do for me later", in plain words, with one place to pause or remove it.
  (1) *Who and what they expect:* someone who asked to be reminded, from a Home post's Remind me or by telling Bot "remind me at 5". "Reminders" with a clock reads as "things AI Juggler will tell me later"; they expect each one's words, what it's about, when it comes, and a way to move, pause or remove it.
  (2) *A newcomer sees:* nothing until they set one (D-127). Then, on the Watches page under the watches, a "Reminders" section: a clock chip, the words ("Look at “api”"), "About api", the time chip, the state column ("Tomorrow 9:00 AM · Once, then done"), Change time, Pause, Remove, and Pause all in the head. No terms beyond "reminder"; no download; the time choices are the same four as Home's picker.
  (3) *Value, one place:* the only place to see and change what is set; Home and Bot only make reminders, the bell and notifications tell them, and Settings › Advanced's Scheduled work lists only the app's own jobs, read-only (no overlap).
  (4) *Unavailable or empty:* no reminders, no section; the scheduler not running (an older backend), no Remind me on Home and Bot drafts no reminder.
  (5) *System prompts:* Notifications, primed through AJ-E1547's gate at creation (Remind me's time choice, Bot's Set reminder), never when it comes due; registered in `docs/design/os-prompts.md`.
  (6) *What could surprise:* a reminder due while AI Juggler was closed or the Mac slept is told once on return, saying so; quiet hours don't hold one (the user picked the time; the Notifications kind says "Watches and reminders"); a paused one whose time passes is told when resumed; Change time moves it, its words stay.
**Requirements** (ADR-0039's Order of work):
1. The pure trigger maths: next due, missed runs, DST (spring gap, autumn overlap), windows, jitter, with property tests; `jiff` as a direct dependency, Cargo.lock unchanged.
2. The `schedules` table (the next migration), the service, the handler registry, run controls, the log stream, and recompute on launch, wake and clock change (the clock seam gains a change observer).
3. The reminder handler: the feed's Remind me and Bot's "remind me at…" through draft and confirm; the Notifications prompt primed at creation; the user's list with Pause all.
4. `WhenIdle` consumers: ADR-0037's maintenance, gyrus `dream`; the digest's window through `At`.
5. Migrations, one per commit, behaviour-unchanged tests: cloud backup, the cleanup sweep, watches' time conditions, the bell; risky ones listed, not forced.
6. Settings › Advanced's read-only list; a Sonnet walk, an Opus critique, and the real-app check: a reminder fires after a restart and after sleep.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2027/manifest.md`.

### AJ-E2028 The DMG step says why hdiutil failed, and retries only the failures known to pass on a second try | Status: DONE (0.5.3: d0ca7d516, R1–R3 PASS in `docs/qa/evidence/AJ-E2028/manifest.md`; the Nightly or rehearsal log is read on the release's push) | Priority P1 | Effort S | Depends: AJ-E2020
**Found**: the 0.5.2 Nightly (2026-11-28): the dispatched run 46100223190 on cf60583a8 stopped in `scripts/sign_macos.sh` right after "updater signature OK", in the DMG section: `hdi create -quiet …` printed nothing and exited non-zero (not 16). The scheduled run on the same commit passed, so it was transient, but `-quiet` and the wrapper's silent `return` hid the cause.
**UI**: no
**Requirements**:
1. The `hdi` wrapper (`scripts/sign_macos.sh`) keeps hdiutil's stderr (no `-quiet` swallowing a failure's reason) and, on **any** failure, prints the command, its exit code and that stderr before it stops, not only on 16.
2. It retries only the exit codes proven transient (16, EBUSY, today), plus any the investigation proves transient from real failed runs' logs, each with its evidence in the script's comment; any other code stops at once, as now.
3. A selftest of the wrapper with a stand-in `hdiutil` (an exit code and stderr given): a transient code is retried and then succeeds, a non-transient one stops at once, and both print the command, the code and the stderr.
**Quality gates**: verify-static; the wrapper's selftest; one Nightly or rehearsal run whose log shows the new failure line if hdiutil fails.
**Evidence/validation proof**: `docs/qa/evidence/AJ-E2028/manifest.md`.

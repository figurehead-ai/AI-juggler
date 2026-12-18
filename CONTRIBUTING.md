# Contributing to AI Juggler

Thanks for helping make AI Juggler better. This guide covers how the
project is organised, how to build and test it, and what a mergeable
change looks like.

## Ground rules

- **Be kind.** Everyone participating follows the [Code of Conduct](./CODE_OF_CONDUCT.md).
- **This repository is public.** Never commit personal data — real
  account names, e-mail addresses, home-directory paths, hostnames,
  screenshots of a real desktop, transcripts, tokens or keys. Use the
  fixtures (`/Users/you/...`, `Work`, `Personal`, `example.com`) for
  every example, test and evidence file. The evidence gate scans for
  secrets, but it can't recognise your name.
- **Final artifacts only.** No chat logs or AI-assistant session dumps
  in commits, issues or PRs. If you explored several designs, the merged
  doc states the chosen one plus a short "alternatives considered".
- **Security problems go through private reporting** — see [SECURITY.md](./SECURITY.md).
- **Follow the engineering guide and the security guidelines.** Read
  [docs/engineering/ENGINEERING-GUIDE.md](./docs/engineering/ENGINEERING-GUIDE.md)
  (patterns, rules, limits, the review checklist) and
  [docs/engineering/SECURITY-GUIDELINES.md](./docs/engineering/SECURITY-GUIDELINES.md)
  (MUST and MUST NOT rules per area, and the threat model) before your
  first PR. The architecture contract is
  [ADR-0019](./docs/adr/0019-extension-architecture.md): tools are data,
  features are modules, and nothing outside an adapter names a tool.

## How the project is organised

| Where | What |
| --- | --- |
| `crates/juggler-core` | Domain model, storage (SQLite), pure engines (ranking, quota, recommendation, funnel). No UI, no OS calls beyond the filesystem. |
| `crates/juggler-adapter` | The `HarnessAdapter` contract every tool implements: capabilities, discovery, launch specs, session watching. |
| `crates/juggler-adapters` | The tool adapters (Claude Code, Codex) and the fake tool the tests use. |
| `crates/juggler-supervisor` | Spawning, PTYs, the spawn ledger, process ownership and This Mac's measurements. |
| `crates/juggler-handover` | Switching: context packs, redaction, fidelity, the switch pipeline. |
| `crates/juggler-link` | Fleet: discovery, pairing and the encrypted link between your Macs. |
| `crates/juggler-account` | The optional Figurehead account client. |
| `crates/juggler-stats` | Opt-in usage statistics, counted on the Mac. |
| `crates/juggler-scap-init` | The audited `unsafe` call the screen-capture path needs (decision D-17). |
| `crates/juggler-login-item` | Open at login: macOS's login-item calls, `unsafe` in their bindings, behind a safe API (decision D-26). |
| `crates/juggler-platform` | The operating-system seams: who the app runs as, owner-only folders and files, local sockets, whether a program is safe to run. One implementation per platform; where a platform has none yet it says "not available", never pretends. |
| `crates/juggler-app` | The Tauri app: the typed commands the UI calls. |
| `ui/` | React + TypeScript webview UI. `ui/src/lib/bridge.ts` is the only place that talks to the backend; it serves deterministic mocks in a plain browser. |
| `docs/` | Proposal, spec, ADRs, decision log, task board, research, QA evidence. |

Product decisions that are settled live in
[docs/review/decision-log.md](./docs/review/decision-log.md) (D-01 …).
Please don't re-open a settled decision in a PR; open a discussion
instead. Architecture decisions are [ADRs](./docs/adr/).

## Development setup

Prerequisites:

- Rust — the version in `rust-toolchain.toml` installs automatically via `rustup`
- Node ≥ 22 and pnpm 10
- [`just`](https://github.com/casey/just)
- The Tauri CLI: `cargo install tauri-cli --version "^2" --locked`
- macOS: Xcode Command Line Tools. Linux: the Tauri system packages
  listed in `.github/workflows/ci.yml` (`build-linux`)

```bash
pnpm --dir ui install
just dev            # run the app as AI Juggler Dev (UI hot-reload + Rust rebuild);
                    # its own data folder, so an installed AI Juggler is never touched
pnpm --dir ui dev   # UI only, in a browser, against the mock bridge
```

On macOS machines with only the Command Line Tools, cargo needs the
Swift runtime shim. `just` sets it for you; for plain `cargo` commands:

```bash
export RUSTFLAGS=$(./scripts/ensure_swift_runtime.sh | tail -1 | sed 's/^RUSTFLAGS=//')
```

## The gates

Every PR must pass the same gates CI runs:

```bash
just verify                              # lints, fmt, clippy -D warnings, docs, cargo-deny, then every test (nextest)
pnpm --dir ui test                       # vitest component tests
pnpm --dir ui build                      # typecheck + production bundle
pnpm --dir ui exec playwright test       # visual states + a11y (for UI changes)
```

CI runs them on every pull request into `main` and again, in full, after
the merge, split across GitHub's runners
([ADR-0025](docs/adr/0025-heavy-gates-on-github-runners.md)); Nightly
builds only a commit CI passed. Each feature or fix is its own branch and
merges into `main` as soon as its pull request is green (D-199). A change
to `.github/` or `config/remote/` also gets actionlint, zizmor and the
configuration's dry run in the local checks. The pre-push hook runs the
static checks on a push to any branch but `main` (minutes; never
skipped), and the merge (`just merge <PR>`) needs that local stamp plus
GitHub's CI green on the pull request's head (main's ruleset itself
requires the `verify` check before any merge); the full local preflight
(`just preflight-full`, hours) is opt-in. To run the tests before a push,
use the fast local check:

```bash
just hooks       # once: the pre-push hook (static checks; main needs preflight-full)
just preflight   # release notes, the static checks, the affected packages' tests, vitest, the UI build
```

`just preflight` checks a snapshot of the commit (`HEAD`, not your
uncommitted edits, which you can keep making while it runs), at low
priority and one at a time. The static checks run first and stop it at a
failure; after them every step runs and the summary names each failure
(`target/preflight/<commit>/summary.txt`). When it passes it stamps the
commit, and the pre-push hook lets that commit through. The visual and
accessibility gates run in CI; `just preflight-full` runs them here too.
Linux clippy runs in CI and, opt-in, with `just linux-clippy`: Linux
checks are advisory until Linux's first release (D-52). `scripts/ci_parity.py` keeps `just verify` in step with
CI's verify jobs.

- **Tests are deterministic.** A test never waits on a timer for
  something it can be told (the fake harness's `--exit-when`), and never
  depends on this machine's disk, memory or load: code that reads them
  takes them from a seam a test can replace (`scripts/machine_state_lint.py`).
  A test that fails once is fixed, or quarantined with an issue; "passes
  alone" is not a fix.

- **Rust:** typed errors, no `unwrap`/`expect`/`panic!` in production
  paths, documented public items, `unsafe` is forbidden (two audited
  exceptions, each its own small crate: D-17 and D-26). Rustdoc runs with warnings as errors —
  don't leave a bare `<X>` in a `///` comment.
- **UI:** follow the design system,
  [docs/design/DESIGN-SYSTEM.md](docs/design/DESIGN-SYSTEM.md) (D-142):
  its rules have IDs a review or test can name. Every changed screen,
  dialog or menu is scored on the screen-review checklist in
  [docs/design/VALIDATION.md](docs/design/VALIDATION.md) §5, at 4 or more
  on every line, before its baselines; [GAPS.md](docs/design/GAPS.md)
  lists where the app doesn't follow it yet. Both themes (Light and Dark) are first-class, colours come only
  from the tokens in `ui/src/styles.css`, and small text uses
  `text-muted` or `text-ink` (`text-faint` fails AA contrast on the
  canvas). Every new state gets a gallery capture in
  `ui/tests/visual/capture.spec.ts` and an axe scan in `a11y.spec.ts`.
  A new or rebuilt screen also gets a full visual sweep
  (`just visual-sweep`, D-21): the whole gallery, your branch against
  `main`, with every changed state listed — see
  [QUALITY.md](docs/plan/QUALITY.md) § Visual checks.
- **Words:** plain words on screen. "Profile" never means an account, and
  "harness" is a code name only; `just terminology` checks both.
- **Platforms:** Windows and Linux builds are coming, so keep what is
  macOS- or Unix-only behind a seam: `crates/juggler-platform` (owner-only
  files, local sockets, who we are, program trust), the supervisor's
  `ProcessControl` (stopping processes), `system_tools.rs` (system tools by
  path), or a per-OS module with an honest "not available here" branch.
  `just platform` (`scripts/platform_lint.py`) fails on a new
  `std::os::unix`, `UnixListener`/`UnixStream`, `/usr/bin/…`,
  `/Applications`, `.app` matching, `rsplit('/')` on a path, or "macOS" /
  "Mac" in text that reaches the screen, outside those seams. Its
  allowlist (`scripts/platform.allow`) holds today's sites and only
  shrinks: moving one behind a seam lowers its line. A check that can't
  be made on a platform refuses; it never passes.
- **Flaky gate?** Don't skip it or loosen its threshold. Open an issue with
  the failure and fix the cause (the flake log is
  `docs/qa/evidence/AJ-E806/manifest.md`).

## Picking up work

Issues labelled [`good first issue`](https://github.com/figurehead-ai/AI-juggler/labels/good%20first%20issue)
are a good place to start. The [task board](./docs/tasks/) lists every epic
and task (`AJ-E101` …) with its requirements, quality gates and status. A task is
**DONE-EVIDENCED** only when its evidence manifest exists under
`docs/qa/evidence/<task-id>/` and passes at the stated threshold. If you
want to take a task, comment on its issue (or open one) first so work
isn't duplicated. Smaller fixes and docs improvements can go straight to
a PR.

## Commits and pull requests

- **Commits:** [Conventional Commits](https://www.conventionalcommits.org/)
  (`feat:`, `fix:`, `docs:`, `test:`, `refactor:`, `chore:`), optionally
  scoped with the epic and task, e.g. `feat(e3/AJ-E309): …`.
- **PRs:** small and focused, described by the user-facing change. Link
  the issue or task. Fill in the PR template's Definition of Done.
- **Merging:** one branch per feature or fix, merged into `main` as soon
  as it's done, with `just merge <PR>`: a merge commit pinned to the head
  GitHub's CI passed and the local static checks stamped
  (docs/RELEASING.md). A failed CI job reruns alone (`just merge <PR>
  --rerun-failed`). CI runs on `main` again after the merge, and anything
  red there is fixed at once. `main` must always build. There are no
  release branches: Nightly cuts the next version from `main` each night.
- **AI-assisted contributions** are welcome. You are responsible for
  every line you submit: review it, test it, and make sure it follows
  these rules (especially the no-personal-data rule).

## Releases

Releases are cut by the maintainer: [docs/RELEASING.md](./docs/RELEASING.md)
has the signing setup, the release-notes rules, and the rollback steps.
Contributors only add their change to `CHANGELOG.md` under `[Unreleased]`.

## Licensing and sign-off

By contributing, you agree that your contributions are licensed under
the [MIT License](./LICENSE) that covers this repository. You keep the
copyright to your contribution.

**Sign off every commit** with the
[Developer Certificate of Origin](https://developercertificate.org)
(DCO). It's one line at the end of the commit message:

```
Signed-off-by: Your Name <you@example.com>
```

`git commit -s` adds it for you. The sign-off certifies that you wrote
the change, or otherwise have the right to submit it under the
project's license. Use a name you're known by. Your GitHub `noreply`
address is fine if you'd rather not publish your e-mail. Forgot? Run
`git commit --amend -s` for the last commit, or
`git rebase --signoff main` for a branch.

Contributing doesn't grant rights to the AI Juggler or Figurehead names,
logos or app icon. See [TRADEMARKS.md](./TRADEMARKS.md).

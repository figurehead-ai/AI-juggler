# Releasing AI Juggler

How AI Juggler is built, signed, released on its three channels, and if
needed rolled back (AJ-E1010, decisions D-20 and D-23). Every change
travels **nightly → beta → stable**:

| Channel | Who it's for | How a build gets there |
|---|---|---|
| **Nightly** | People who want the newest code and accept rough edges. Installed as its own app, **AI Juggler Nightly** | `nightly.yml` cuts the next version from `main` at 03:00 every day something that ships has changed and main's CI is green (D-199), or at once when run by hand. No approval |
| **Beta** | Newer features, a little less tested | `promote.yml`, the newest nightly that has had **3+ days of use** on nightly (D-199), with no rebuild, once **no `blocker` issue is open**, with the maintainer's approval (the `beta` environment) |
| **Stable** | Well-tested releases for everyday work | `promote.yml`, a deliberate release: only a version that has been on beta **7+ days** (D-114; a blocker fix on a soaked base: **3+ days** on its own tag) with **no open `blocker`**, once the minor's whole roadmap scope is done or deferred (D-99), with the maintainer's approval (the `stable` environment), which is the release's sign-off and is recorded (D-109) |

**What counts as a blocker** (label the issue `blocker`): data loss, an
Instance running on the wrong account, stopping a process AI Juggler
doesn't own, a crash at launch, or a broken update or rollback. An open
blocker stops every promotion until it's fixed or relabelled. A rule can
be overridden only with a written reason (Promote's `override` input),
which is kept in the channel tag.

macOS is the only OS shipped today. Windows and Linux each get one
dedicated first release (D-52); from then on they are built, signed and
published by this same flow, with the same version and channels: every
nightly carries every shipped OS, and one promote moves them all. Their
packaging and signing sections will be added here with their first
releases (AJ-E2614, AJ-E2713).

There is **one version stream**. A build is made once, by the nightly
workflow, with the next version as Semantic Versioning has it: `MAJOR.MINOR`
from `Cargo.toml` (raised by hand), and a patch that starts at 0 for each new
`MAJOR.MINOR` and goes up by one per build (0.1.0, 0.1.1, …), counted from the
release tags by `scripts/release_version.py`. Promotion points a channel's feed at that same
signed build, so nothing is rebuilt and versions only go up. Three
workflows do the mechanical work:

- **`nightly.yml`** plans the build and calls **`build-macos.yml`**, which
  builds, signs, notarizes and publishes the version as a pre-release, as
  both apps (below); then it moves the nightly feed.
- **`promote.yml`** moves the beta or stable feed to an existing version
  after its checks and the maintainer's approval.

### Where the keys are (AJ-E2001)

No build or dependency code ever runs where the signing keys are.
`build-macos.yml` has four jobs, and `nightly.yml` publishes:

| Job | Holds | Runs |
|---|---|---|
| **preflight** | the `release` environment's secrets | a check that every one is set (nothing is built otherwise); no repository code |
| **compile**, per edition and architecture | no secret; a read-only token | the compile, aarch64 and x86_64 on their own runners at the same time: every crate's build script and `pnpm build` |
| **build**, per edition | no secret; a read-only token | joins the two architectures (lipo) and bundles the app with the compile's configuration; compiles nothing. Uploads the unsigned `.app` |
| **sign**, per edition | the `release` environment's secrets; a read-only token | `scripts/sign_macos.sh` only: Apple's `codesign`, `notarytool`, `stapler`, `hdiutil`, and the pinned prebuilt tauri-cli's `signer sign`. Signs, notarizes and staples the app and its disk image, makes and signs the updater archive, and checks all of it |
| **publish** (`nightly.yml`) | the only token that may write (with the nightly feed job) | the feeds and checksums, then the pre-release; no build code |

The `release` environment only allows `main`, so a branch can never reach
the keys. Tools in the release jobs are pinned to an exact version and
checksum:
- tauri-cli: Tauri's prebuilt binary, checked against its SHA-256 by
  `scripts/install_tauri_cli.sh`;
- pnpm: the exact version and sha512 in `build-macos.yml`, which corepack
  checks.

Before anything is published, the sign job checks:
- the app's signature, hardened runtime and lack of entitlements;
- each helper in `Contents/MacOS`, signed on its own before the app:
  `juggler-agent` with no entitlements, and the Apple model's helper
  `juggler-apple-ai` (AJ-E3802) with exactly its App Sandbox entitlement,
  its identifier, arm64, no Private Cloud Compute symbol and the app's own
  team (`scripts/build_apple_ai_helper.sh check`), and the local model's
  helper `juggler-local-ai` (D-131: llama.cpp, built offline from its own
  workspace `crates/juggler-local-ai`) with exactly its App Sandbox
  entitlements (no network; read-only access to the models' folders), its
  identifier, arm64, no network call imported and the app's own team
  (`scripts/build_local_ai_helper.sh check`). The app checks the same
  signature and team again before it runs either
  (`juggler_platform::code_trust`); a helper that fails is treated as
  missing, and the AI jobs it serves are hidden;
- Gatekeeper, for the app and the disk image;
- both stapled tickets;
- the updater signature, against the public key baked into the app, and
  that it's signed for its own version (`version:` in the trusted comment,
  from `signer sign --app-version`), which the app's updater requires
  (`scripts/updater_sig_check.py`). 0.1.0 was published without it, and
  0.0.x couldn't update to it.

**A dry run** (`release-rehearsal.yml`) builds both editions for real and
rehearses the sign job with an ad-hoc signature and a throwaway updater
key. No secret is passed or read, and nothing is notarized or published.
It runs on any pull request that changes the release workflows or their
scripts, and by hand on any branch (Actions › Release rehearsal › Run
workflow).

## Editions: side by side on one Mac (D-23)

Every version is built as two apps from the same commit, and developers
build a third locally. They install next to each other and share nothing:

| Edition | Bundle id | Data folder (Application Support) | Updates from | Release assets |
|---|---|---|---|---|
| **AI Juggler** | `ai.figurehead.juggler` | `AI Juggler` | Beta or Stable (the user's choice) | `AI-Juggler-X.Y.Z-universal.*`, `latest.json` |
| **AI Juggler Nightly** | `ai.figurehead.juggler.nightly` | `AI Juggler Nightly` | Nightly | `AI-Juggler-Nightly-X.Y.Z-universal.*`, `latest-nightly.json` |
| **AI Juggler Dev** | `ai.figurehead.juggler.dev` | `AI Juggler Dev` | never | built by `just dev` / `just app` |

Every release also carries `AI-Juggler-Claude-Code-plugin-X.Y.Z.zip`, the
optional Claude Code plugin at that version (AJ-E1905, D-73): the nightly's
release job writes it with `scripts/plugin_package.py` (reproducible, in
`SHA256SUMS.txt` and the build provenance). The repository's root
`.claude-plugin/marketplace.json` serves the same folder to
`/plugin marketplace add figurehead-ai/AI-juggler`; the user guide is
[Pools › The Claude Code plugin](guide/pools.md#the-claude-code-plugin).

Each edition also has its own Keychain items, Fleet port (47821, 47822,
47823) and single-instance lock, and the Nightly and Dev icons carry a band
with their name. The edition comes from the bundle identifier
(`crates/juggler-app/tauri.nightly.conf.json` and `tauri.dev.conf.json`
overlay `tauri.conf.json`); a debug build is always Dev. So:

- **Use AI Juggler for real work and AI Juggler Nightly to try what's
  coming**, at the same time. Each edition keeps its own list of accounts:
  it can use a setup where it is (ADR-0018) or make its own copy inside its
  own data folder, and the two editions never share a copy. A copy needs its
  own sign-in, and every edition draws on the same subscription's usage.
  The shortcut that opens AI Juggler from anywhere has no default (⌥Space
  is refused because ChatGPT uses it): give each edition its own in
  Settings › Desktop apps.
- **Developers and agents run only AI Juggler Dev**, which can never open an
  installed edition's data.
- **Promotion is unchanged**: beta and stable point at the AI Juggler build
  of a version (`latest.json`); the nightly feed points at its AI Juggler
  Nightly build (`latest-nightly.json`). Both workflows check they carry the
  right app.

## How users get updates

- **Release builds** carry the updater's public key. They check their
  channel's feed (`releases/download/<channel>-channel/latest.json`) when
  they start, a setting that is on by default and can be turned off. A check
  only reports: the user sees the new version and its notes, and nothing is
  downloaded or installed until they choose **Install**.
- **The channel** is chosen in AI Juggler's Settings › About & updates:
  Stable or Beta. Until the user chooses, an install follows the channel
  it was published to. Promotion doesn't rebuild, so a fresh install
  learns this on its first update check: when the stable feed carries
  this exact version (it was downloaded as a stable release), it follows
  Stable; otherwise (a beta release, or no stable feed yet) Beta. If that
  check can't read the stable feed, it follows Beta until a later check
  can. An install that existed before this rule keeps Beta. The user's
  own choice always wins.
  Nightly builds are the separate AI Juggler Nightly app, which always
  follows the nightly feed. Moving to a
  steadier channel never goes back to an older version: that channel is
  offered once it passes the installed one.
- **Installing** first writes a backup of AI Juggler's data (`backups/` in the
  data folder). It then downloads the package, checks it against the release
  signature, and installs it. If any step fails, the running version is left
  as it was, the user reads why in plain words (the network, a signature that
  doesn't check out, a package signed for another version, the backup), the
  technical reason is behind **Details**, and **Try again** repeats the step.
  An install waits while a switch is in flight.
- **Restarting** into the new version is offered, never forced: **Restart to
  update** (Settings and a prompt on Home) appears only while no session is
  running, no switch is in flight and no bring-in is under way; until then
  Settings says what it is waiting for. Quitting normally also starts the new
  version next time.
- **The prompts are labelled** with the channel: **Beta** on the beta channel
  (D-04/D-11), in About and on every update prompt.
- **Development builds** (anything built without the key, and AI Juggler
  Dev) never check.

## One-time setup (maintainer)

Settings › Environments, then Settings › Secrets and variables › Actions.
Repository settings and secrets are yours to change; no workflow or agent
changes them.

**1. Create the `release` environment** (Settings › Environments › New
environment, name `release`):

- **Deployment branches and tags:** Selected branches and tags → add the
  rule `main`. Only `main` may use the keys; a run from any other branch
  waits and then fails at its preflight.
- **Required reviewers:** none. Nightly runs unattended; beta and stable
  already wait for you in Promote.
- **Allow administrators to bypass:** off, if your plan offers it.

**2. Move the signing secrets into it.** Add each one under the
environment's **Environment secrets**, then delete it from **Repository
secrets**. Until you delete them there, nightly keeps working from the
repository copies, and only the preflight and sign jobs read them.

| Name | Kind | What it is |
|---|---|---|
| `APPLE_CERTIFICATE` | environment secret | The Developer ID Application certificate, exported as `.p12`, base64-encoded |
| `APPLE_CERTIFICATE_PASSWORD` | environment secret | The password of that `.p12` |
| `APPLE_SIGNING_IDENTITY` | environment secret | For example `Developer ID Application: Name (TEAMID)` |
| `APPLE_TEAM_ID` | environment secret | The team id (10 characters) |
| `TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | environment secret | The updater signing key, from `cargo tauri signer generate` |
| `APPLE_API_KEY`, `APPLE_API_KEY_ID`, `APPLE_API_ISSUER` | environment secret | Notarization with an App Store Connect API key (step 3; preferred) |
| `APPLE_ID`, `APPLE_PASSWORD` | environment secret | Notarization with an Apple ID and an app-specific password, if there is no API key |
| `AIJ_UPDATER_PUBKEY` | **repository variable** (stays) | The updater's public key (public; baked into the app) |

**3. Optional, recommended: an App Store Connect API key for
notarization**, instead of the Apple ID and app-specific password:

1. App Store Connect › Users and Access › Integrations › App Store
   Connect API › Team Keys › Generate API Key. Name it
   `AI Juggler notarization`, access **Developer**.
2. Download the `.p8` (it can be downloaded once). Note the **Key ID** and
   the **Issuer ID** shown above the keys list.
3. In the `release` environment, set `APPLE_API_KEY` to the `.p8` file's
   whole text (`-----BEGIN PRIVATE KEY-----` … `-----END PRIVATE KEY-----`),
   `APPLE_API_KEY_ID` to the Key ID and `APPLE_API_ISSUER` to the Issuer ID.
4. Once a nightly has notarized with it (its preflight summary says
   "App Store Connect API key"), delete `APPLE_ID` and `APPLE_PASSWORD`
   and revoke the app-specific password at account.apple.com.

With all three `APPLE_API_*` set, the key is used; with none, the Apple ID.
A partial set stops the preflight.

**4. Check it.** Run **Release rehearsal** on any branch: it must pass,
and touch none of these secrets. Then run **Nightly** by hand with
`force`. Its preflight and sign jobs show **release** as their
environment, and the build jobs show none.

Keep the updater private key outside the repository, with a backup. If it is
lost, installed apps can never verify another update and must be reinstalled
by hand. `build-macos.yml` stops before building if any of these is missing.
If a signing secret may have leaked, rotate it at once: a new `.p12`, a new
API key or app-specific password, or (last resort, see above) a new updater
key.

Windows releases: the updater plugin is built without its `zip` feature
(Windows installer extraction), because the `zip` version it uses has open
advisories. Turn it back on in `crates/juggler-app/Cargo.toml` when Windows
releases start and the plugin ships a fixed `zip`.

The app icon is generated at build time from
`crates/juggler-app/icons/icon.png`. Replace it with a 1024×1024 brand
icon before the first public release.

### Review for sensitive paths (AJ-E2004)

`.github/CODEOWNERS` names the paths a release, a permission, a key or the
network hang on: `.github/`, the capability and permission files,
`tauri.conf*.json`, every `build.rs`, `deny.toml`, `juggler-link`,
`juggler-account` and `SECURITY.md`. GitHub asks the maintainer to review
any pull request touching them.

**The review requests, it doesn't block (D-88, 2026-11-06).** `main`'s
ruleset does not require code-owner review, and stays so for now. Every
pull request here is opened by the maintainer's own GitHub account: the
agents work through the maintainer's `gh` login. GitHub never counts an
author's approval of their own pull request, so **Require review from Code
Owners** would leave every release pull request (most touch `.github/`)
waiting for an approval no one can give. The setting can be turned on
only once agents open pull requests under an identity of their own (a
GitHub App or a bot account) and the maintainer approves the
sensitive-path ones; that was offered and declined for now. Until then
CODEOWNERS asks for the maintainer's review on those paths, and the
review happens in the release pull request.

## From a change to a release (ADR-0025, D-199)

Each feature or fix is its own branch and merges into `main` as soon as
it is done, and Nightly cuts the version from `main` (D-199, the
maintainer's release model, 2026-12-18). No `release/X.Y.Z` branch holds
finished work back. GitHub runs every gate on the pull request and again
on `main`; this Mac, shared with other projects, runs only the static
checks before a push. A change goes like this:

1. **One branch per feature or fix**, from `main` (`feat/…`, `fix/…`,
   `ci/…`), merged as soon as it is done. Bring `main` in by merging it
   (no force-push; a rebased branch is pushed under a new name).
2. **Each push runs the static checks** (once: `just hooks`): the pre-push
   hook runs `scripts/preflight.sh --static` on the commit (notes, fmt,
   lints, copied code; minutes, never skipped) unless a preflight already
   passed it. Its stamp is the local half of the merge's gate.
   **`just preflight`**, below, is the
   fuller check to run when you want the tests before a push. It checks a
   snapshot of `HEAD`, so you can keep editing while it runs, at low
   priority (`nice`, 4 build jobs, 4 test threads), one at a time. In order:
   - the release notes the branch changed, as the nightly checks them;
   - the static checks (`just verify-static`: lints, fmt, clippy ×3,
     rustdoc, cargo-deny). A failure stops it here, within minutes;
   - the tests of the packages the change can affect
     (`scripts/affected_crates.py`; all of them when `Cargo.toml`,
     `Cargo.lock`, the toolchain or the nextest settings changed);
   - vitest and the UI build.

   It writes each step's log and `summary.txt` under
   `target/preflight/<commit>/` and stamps the commit; the pre-push hook lets
   a stamped commit through to any branch, and `just merge` accepts any
   mode's stamp. The visual and a11y
   containers don't run here, and Linux clippy runs only with `--linux` (or
   `just linux-clippy`): Linux checks are advisory until Linux's first
   release (D-52). `just preflight-full` is the old
   whole-of-CI run (hours), opt-in, for when GitHub can't be used; no
   merge needs it (D-199).

   **`just preflight-light`** (2026-11-11: CI is the heavy gate) is lighter
   still, for a Mac short of disk or memory: `just verify-static`, the tests
   of only the packages the change touches itself (`cargo nextest run -p`,
   none when the build as a whole changed), vitest only for the changed UI
   files (`vitest related`), the UI's lint, `tsc` and the debt baseline. No
   UI build, no dependents' tests, no doctests: CI runs them. Its base is the
   branch's upstream (what the push adds) unless `--base` names one. It
   stamps the commit like the other modes, so the pre-push hook accepts it.
3. **Open a pull request into `main`; GitHub's CI runs on it.** Every
   push to it runs `ci.yml` with the jobs its change needs (`plan`,
   `scripts/ci_scope.py`, D-99 point 2) on GitHub's standard runners (free
   for this public repository; larger runners are billed and never used):
   the build and the tests on macOS, what ships; the visual and a11y gates
   in the pinned container; Happo's visual report (`happo.yml`). A newer
   push cancels the older run. Windows and Linux run and report but are
   advisory until each one's first release (D-52). A pull request from a
   fork runs with a read-only token and no secret. Before a push,
   `preflight.sh` runs actionlint and zizmor when `.github/` changed and
   the remote configuration's dry run (`scripts/remote_config_dry_run.sh`)
   when `config/remote/` changed; Release rehearsal and supply-chain
   (zizmor, Scorecard) run on a push to `main`.
4. **Merge with `just merge <PR>`** (`scripts/merge_pr.sh`) once the pull
   request is green. It merges only when GitHub's CI passed the PR's head
   (`scripts/ci_green.py verdict --pr`: `verify`, and Happo's job when it
   ran; Happo's own review status, when it posted one, approved) and a
   local preflight passed that head (`--static` at least; any mode's
   stamp counts, every mode runs the static checks). It marks the PR ready
   and merges it as a merge commit pinned to that head. It never waits: a
   check still running says so and stops. A failed job reruns alone:
   `just merge <PR> --rerun-failed` re-runs only the failed jobs
   (`gh run rerun --failed`), then run it again once they pass. The full
   preflight (`just preflight-full`, hours) is opt-in and never asked for.
   GitHub enforces the CI half itself: main's ruleset ("main protection")
   requires the `verify` check, from GitHub Actions, to pass before any
   pull request merges (it doesn't require the branch to be up to date
   with `main`). `just merge` adds what the ruleset can't see: the local
   static stamp and Happo's review.
5. **Main's CI runs again on the merge, in full.** A push to `main` runs
   every gate (a full run), so Nightly builds only a commit every gate
   passed; a merge whose tree is exactly a full run's pull-request head
   runs nothing again (`plan`'s `tested`). If anything is red, fix it on a
   new branch and merge that:

   | Check | What runs |
   |---|---|
   | `plan` | which UI gates apply; on a push to main, whether its tree was already tested |
   | `static` | release notes, the project lints, fmt, clippy ×3, rustdoc, cargo-deny |
   | `tests (build)`, `tests (1/4)`…`(4/4)` | on macOS, what ships: the test binaries built once (nextest archive); every test in four partitions, no retries |
   | `doctests, dev-bridge`, `coverage` | on macOS: the doctests, the read-only test bridge's tests and its never-ships check; the coverage artifact (Linux, never gating) |
   | `tests (build, Linux)`, `tests (1/6, Linux)`…, `doctests, dev-bridge (Linux)` | the same on Linux, run and reported but advisory until Linux's first release (D-52): they never fail `verify` or hold a Nightly or Beta |
   | **`verify`** | passes only when all of the above passed |
   | **`ui`** | vitest and the UI build |
   | `visual (1/4)`…`(4/4)`, **`visual`** | the visual gate in the pinned x64 container, split by test; `visual` checks the baseline notes and merges the reports |
   | `a11y (1/6)`…`(6/6)`, `a11y` | the accessibility gate, split by test |
   | **`build-macos`**, `build-linux`, `build-windows` | the cross-platform builds; `build-linux` (and `static`'s three Linux clippy steps) and `build-windows` run and report but are advisory until each OS's first release (D-52: Windows in 0.6), so a red one never fails `verify` or holds a Nightly or Beta |
   | `rc-dev-app`, `rc-v49`, `rc-first-open` | the release candidate: AI Juggler Dev, release profile, arm64, unsigned, built by `scripts/build_dev_app.sh` (as `just app`) with its bundle checked (`rc-dev-app`); beside it, the synthetic v49 database and the headless measure of its first open (`rc-v49`, its own release test build); then the first open after an update in a real window on both (`rc-first-open`), which uploads the app as `rc-dev-app-<commit>`. Side by side since AJ-E2020 R5 (one job, the two builds took ~40 min). `verify` needs all three |

   `verify` is the aggregate: it passes only when every gate it needs
   passed.
6. **Nightly cuts the version.** At 03:00, when something that ships
   changed on `main` since the newest release tag
   (`scripts/release_ships.py`) and main's CI passed that commit (its `CI
   passed` job, `scripts/ci_green.py`: `verify` and a full run), the
   nightly works out the next patch version (Semantic Versioning, strictly;
   a new minor only when the maintainer asks for one and `Cargo.toml`'s
   `MAJOR.MINOR` is raised), stamps it into the build in CI
   (`scripts/release_version.py stamp`, never committed: nothing is pushed
   to `main`), publishes it as a pre-release and tags it `vX.Y.Z` with the
   release. A scheduled run on a commit CI hasn't passed builds nothing
   and says why; a day with nothing that ships changed takes no number.
   For an urgent fix, run Nightly by hand (`gh workflow run nightly.yml`;
   `force` rebuilds the very commit of the last nightly). The coordinator
   reviews Happo's report of main's commits (below). The nightly compiles
   each architecture on its own runner at the same time.
7. **Beta after a few days of use; Stable by hand.** Run Promote with
   channel `beta` and no version: it takes the newest nightly that has had
   3+ days of use on nightly and is newer than what Beta serves
   (`scripts/promotion_rules.py pick`, D-199), checks it as below (no open
   `blocker`, its notes, the roadmap scope, usage statistics, the
   accessibility scan, reusing CI's scan of the same tree) and waits for
   the maintainer's approval. Stable is promoted by hand only, after 7+
   days on beta (below).

Measured (2026-11-02):

| Step | Before | After |
|---|---|---|
| Local preflight | about 55 min, every gate, serial | 3–5 min when a static check fails or no package's tests can change; 15–21 min when every package's tests run (a change to the build as a whole), at low priority beside other projects |
| A CI round | 32–38 min (`verify` alone) | about 15 min end to end (the test build about 7.5, then the longest partition); the visual and a11y gates are done in 5 |
| Merge → beta | about 45 min (nightly 32, promote 12) | nightly and promote measured on their next runs |

## Release candidates

Release candidates are built on GitHub, not on the shared Mac (2026-11-11:
local release builds filled its disk and swap). Every CI run builds one in
`rc-dev-app` and, once `rc-first-open` has checked it, uploads it (above).
To walk it:

```sh
scripts/qa/fetch_rc.sh <commit>    # the PR's head commit, once rc-first-open passed
```

It downloads `rc-dev-app-<commit>` into
`AIJuggler-shared-target/rc/rc-<sha12>/` beside the main checkout
(`AIJ_RC_DIR` overrides), removes the quarantine attribute, makes the folder
owner-only (juggler-agent refuses a helper under a folder others can
write), writes `COMMIT`, and prints the launch line
(`open -n --env AIJ_NO_RESTORE=1 ".../AI Juggler Dev.app"`).

What differs from an app built on this Mac with `just app`, for a walk:

| | CI's release candidate | Handled |
|---|---|---|
| Signing | Unsigned bundle; the executables carry only the linker's ad-hoc signature, as `just app`'s did. Privacy grants (Accessibility, Screen Recording, Automation) follow an ad-hoc app's code hash, so each new build asks again, as each local one did | Nothing new: grant again per release candidate |
| Quarantine | A download may carry it: Gatekeeper would block or translocate the unsigned app | `fetch_rc.sh` removes it and checks none is left |
| Edition | AI Juggler Dev (`tauri.dev.conf.json`): its own name, identifier and data folder, never updates | The same script as `just app` (`scripts/build_dev_app.sh`) |
| Build flags | Release profile, default features; the dev and lab bridges can't be in a release build. No `RUSTFLAGS`: the runner has a full Xcode, so none of the Command Line Tools Swift flags (`ensure_swift_runtime.sh`) this Mac needs; Swift loads from `/usr/lib/swift` either way, as in the nightly | Nothing to do |
| Version | Not stamped: it reports the workspace version, as `just app`'s did | `COMMIT` beside the app names the commit |
| Commit | The pull request's head commit itself (not GitHub's merge of it), committed state only | The artifact's `COMMIT` is checked against the one asked for |
| juggler-agent | Built by the same script, arm64, in `Contents/MacOS`; `bundle_check.py` runs in CI and again after the fetch | The owner-only folder and its ancestors are checked for the helper's trust rule |
| juggler-apple-ai | Built by the same script with the runner's Swift compiler, signed ad hoc with its sandbox, in `Contents/MacOS`; `build_apple_ai_helper.sh check` runs on the bundled copy. The app has no team, so it runs the helper on a valid signature with the helper's identifier | The same owner-only rule; a re-signed or changed helper is refused (Apple's model then shows as unavailable) |
| juggler-local-ai | Built by the same script from its own workspace (`build_local_ai_helper.sh`, offline from the fetched crates, arm64), signed ad hoc with its sandbox, in `Contents/MacOS`; its check runs on the bundled copy. The app runs it on a valid signature with its identifier, as for the Apple helper | The same owner-only rule; a re-signed or changed helper is refused (downloaded models then show the helper as missing) |
| Architecture | arm64 only, like a local build; releases are universal | x86_64 is built by `build-macos`'s cross-check and by every nightly |
| Toolchain | The release build's pinned tauri-cli, pnpm and Node (`.github/actions/macos-app-toolchain`), the runner's Xcode SDK | Closer to the release than a local build |
| First open | Checked on the runner in a real window, through System Events (the runner's Accessibility and Automation grants); a probe fails the job with that reason if a runner lacks them | The headless `first_open_measure` runs first either way |

**Dev walks never ask your sessions (D-196).** Bot's progress note ("Ask
each agent for a progress note", on by default) sends one question into
idle sessions before a report. Every AI Juggler Dev build, debug or
release-mode, this release candidate included, is a Dev-identity build
(`aij_dev_identity`, `crates/juggler-app/build_support/dev_identity.rs`):
it asks only the Apps named in `AIJ_NOTE_LAB_APPS`, and with no list asks
nobody. So a walk on the real HOME, beside the installed Nightly, never
puts the question into your own sessions or asks them twice; nobody has to
remember to turn the switch off. Only the progress-note lab sets the list
(the Dev lab CLI App and aij-test). The same holds for opening a closed
Claude app profile to read its usage while you're away (D-197): a Dev build
opens only the profiles named in `AIJ_USAGE_LAB_APPS`, and with no list
none. Nightly, Beta and Stable builds have no such code.

## Each release

**Work in batches (D-137, a standing rule).** Every release, walk and design check:
- find everything in scope first, into one list;
- triage it once (blockers vs the next release);
- fix together, then one build or recapture, then one re-walk;
- name the exit RC in advance.
Never round after round of single fixes. See the decision log for the full rule.

**Back after a night away (AJ-E3870), every release from 0.5.9.** Bot's
reports broke where users meet them first, so a walk on real-shaped data
gates each release, and briefings' UI work runs it too: real writers on a
seeded lab, never hand-made rows. `just night-away walk <app>` sets up NA1
(`docs/qa/scenarios/NA1-back-after-a-night-away.toml`) and opens the
release candidate's app on it: sessions in two Claude Desktop profiles
(one near its limit) and in Claude Code and Codex, worked in through the
night; then `tests/qa_night_away.rs` replays the night through the app's
own report runner on its own clock: the last look 11 h back through
Home's own path, the report times through the report settings' Save, each
event heard as the bus hears it, and five or more Bot reports posted at
their times by the scheduler, the rollup, the briefings, the checks and
the writer (a lab model briefs each project from its call's facts, through
the real checks; one report is drafted by a model that gives nothing, so
code's own lines are walked too; an agent answers its progress note), and
one switch is made through the switch's own path on stand-in tools. Walk Home under every lens
(All, Bot reports, Needs you, Sessions) and the Reports view, light and
dark, a screenshot of each, checked by eye (`docs/qa/0.5-walks/NA1.md`).
It fails on a report missing or shown twice, a row in generic words
("Something changed."), a digest on the Bot reports lens, or a report out
of order. `just night-away teardown` ends the lab.

**The guide Bot answers from (AJ-E3872), every release from 0.5.9.** Bot
answers "how do I…" from `docs/guide`, bundled into the app. Run `just
guide-staleness` and read each page it flags: a Settings path the app no
longer has, or a page whose code changed in later commits than the page.
It is a report and never fails; fix a page that no longer says what the
app does before the release.

**What Bot needs for a release (D-204, 2026-12-30; it wins over the gate
below where they differ).** Everything designed is built, and the debug log
shows, question by question, that the right context, guidelines and tools
reached the model. If answers still aren't perfect after that, Bot is
released, and optimizing comes later. See
[How we make Bot better](design/bot-strategy.md). Testing judges answers by
people or AI models reasoning over them and their logs; code gives no verdict.

**Bot's gate (D-200), every release from 0.5.11 that changes Bot or the
AI.** Every must-pass row (`docs/qa/bot-personas/must-pass.md`, and Bot
memory v2's V1 to V7) is asked on its fixtures and on the long-running
fixture, on this computer's model: `scripts/qa/bot_gate.sh <version>`.
Then `scripts/qa/bot_gate.py blind <version>`; two blind scorers (Sonnet)
each write their run from the sheet; Opus settles a split; `merge` writes
the verdict and seals it. The verdict is the machine's only: a complaint
row's failure, a false claim, "no memory" where the fixture holds some, a
turn over 60 s, or no more rows than the baseline fails it. The baseline
(`docs/qa/evidence/bot-gate/baseline.json`, D-201) is main's own Bot
measured on the tight sheet with each fixture's clock pinned; it names its
rule, and `merge` reads the floor from it. Beta and Stable need every
complaint row to pass. A waiver goes in
`docs/qa/evidence/bot-gate/waivers-<version>.json`, naming the row, the
reason and the day the maintainer was told, before the release. A line
added to the report by hand fails `scripts/release_scope.py check`.

**Every Bot evaluation runs with Bot debug log on (the maintainer's
standing rule, 0.5.11).** No Bot reply counts as evaluated without its log
turn: the gate (`AIJ_BANK_DEBUG_LOG`, set by `scripts/qa/bot_gate.sh` to
`bank-<version>/debug-log.jsonl`), the persona harness and every
question in work. `scripts/qa/bot_debug_page.py <log> --turn <id>` lays a
turn out whole (the question and the conversation first, then every
section in full, what each section cut and what the smart context found
but left out, with its reason and score); it counts, it never judges.
- Each turn is judged by AI reviewers, who read the question, the
  conversation, the turn's full log page and the fixture's or install's
  truth, and reason about it in their own words.
- For the question in work: two fresh Opus reviewers who aren't told the
  fix, and who see the checklist only after their first judgement.
- For gate runs: Sonnet scorers read every reply with its log page; Opus
  reads the complaint rows and every changed reply.
- Code only adds up the verdicts; no hand PASS.
- A right answer whose log shows a missing part (a record it needed left
  out, a section cut, a tool not called while the context lacked the
  fact) is a finding, not a pass.
- Automated checks are for code only: the log changes no request (the
  byte-identical test), the sitting gap, privacy, layout. Never for
  judging a Bot answer or what it used.
- Replies travel with their pages: a reply quoted in a finding names its
  log turn.

**Gate logs: what is kept and where (the reviewer's retention rule,
0.5.11).**
- The full debug logs stay on the Mac that ran the gate and are never
  committed: they are large and the repository is public
  (`debug-log.jsonl` is git-ignored; `BOT_GATE_DEBUG_DIR` puts it outside
  the repository).
- Committed with the evidence: the reviewers' verdicts and reasons for
  every reply; the rendered log page (`scripts/qa/bot_debug_page.py`) of
  each complaint row and of each reply that failed or changed; and the
  full log's size and SHA-256 (the report's `debug log:` line), so every
  verdict ties to the log it was read from.
- Gate logs come from the persona fixtures only, never from a real
  install.
- Before committing pages, run the no-real-names scan on them
  (`scripts/hooks/private_terms.py staged` with the pages staged, and
  `scripts/private_data_lint.py`).
- Keep the full local logs until that release's Beta is out, then delete
  them.

**Nightly** needs nothing from you: every day (03:00 UTC) that something
that ships has changed on `main` since the newest `vX.Y.Z` tag,
`nightly.yml` builds the next version. Its notes are generated from the
commit subjects (`scripts/nightly_notes.py`; only `feat`, `perf` and `fix`
commits, with task IDs and PR numbers removed). To build now, run
**Nightly** by hand (`workflow_dispatch`): it builds whatever changed, and
only the very commit of the last nightly needs `force`.

**A release that adds usage-statistics metrics** (D-183, from 0.5.7):
the stats service refuses a whole weekly report holding a metric its
deployed copy of the schema doesn't list, and Nightly builds by itself
once the change is on `main`. So such a release goes into `main` (and
nothing is dispatched) only after the service accepts the new metrics:
the website's schema change merged and deployed by the maintainer, and the
deploy noted in the release's PR with the metrics it adds. A scripted probe
can't stand in for this: the service's bot protection refuses scripted
clients.

**A security fix** (D-161): run Nightly or Promote by hand with `severity`
set to `security`. The feed then carries `"severity": "security"`, and the
app's update mark at the foot of the rail turns amber with "Security fix:
install soon." It installs nothing and restarts nothing by itself. The value
is only ever set by that input, never guessed from the notes; scheduled
nightlies, and any feed without the field, are `normal`. Promote writes the
channel's own choice, so set it again when promoting a security build.

**What ships**, and so what makes a nightly, is one ordered list:
`RULES` in `scripts/release_ships.py`. A day whose changes are all outside
it (docs, release notes, tests, CI, gates) builds nothing, and the run's
summary says "No nightly today" and why. Twice before this a build identical
to the one before took the number the planned release needed (v0.1.5 changed
only a test, v0.1.7 only release notes), and that release had to be renamed.

| Ships (a change builds) | Why |
|---|---|
| `crates/**`, except the next row | The app: Rust code, build scripts, the Tauri configuration, capabilities, icons, `Info.plist`, entitlements |
| `ui/**`, except the next row | What `pnpm build` bundles, with its packages and lockfile |
| `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` | The version, the exact dependencies, the compiler |
| `.github/workflows/build-macos.yml`, `nightly.yml`, and the scripts they run (`release_version.py`, `release_ships.py`, `sign_macos.sh`, `build_apple_ai_helper.sh`, `build_local_ai_helper.sh`, `install_tauri_cli.sh`, `edition_icon.swift`, `apple_retry.py`, `updater_sig_check.py`, `release_seams_check.sh`, `nightly_notes.py`, `downgrade_note.py`, `release_notes_check.sh`) | How it's built, signed and published, and the notes its feed carries |

| Doesn't ship | Why |
|---|---|
| `crates/*/tests/**`, `examples/**`, `benches/**`, in-source `tests.rs` | Only `cargo test`, `run --example` and `bench` build them |
| `ui/tests/**` (Playwright, visual baselines), `ui/src/**/*.test.ts(x)`, `ui/src/test/**`, the Playwright and Vitest configs | Tests |
| `**/*.md`, `docs/**` (including `docs/releases/`) | Documentation. A version's hand-written notes are picked up by its build |
| `.github/**` (other workflows, templates, Dependabot), the other `scripts/**`, `justfile`, `deny.toml`, `rustfmt.toml`, `fuzz/**`, `stats/**` | CI, gates and tools; the app carries `juggler-stats`' generated copy of the schema |

A file no rule names ships, so an unclassified file builds rather than
being skipped, and `just release-selftest` (in CI) fails until every
tracked file is classified. It also checks the list against the tree: no
shipped Rust file `include_str!`s, and no shipped UI file imports, a file
that doesn't ship; every script the two build workflows run ships; and every
in-source `tests.rs` is declared `#[cfg(test)]`. To see why a file counts:
`python3 scripts/release_ships.py explain <path>`.

Signing talks to Apple's timestamp, notary and ticket services, which can
fail for a few minutes. `scripts/apple_retry.py` wraps those steps: it
retries only Apple's known transient failures (up to four tries, 30 s,
60 s, 120 s apart) and fails at once on anything else. If a run still
fails on one of them, re-run its failed jobs from the run page.

**The AI jobs' accuracy round (D-157), every release.** The AI jobs run
by default wherever an engine runs them (Bot's answers, the feed's
summaries, turn reviews, the digest, Bot's watch card); their accuracy bars (D-130,
D-149) are targets each release moves towards, not ship gates. So every
release, before its Beta promotion, runs one short round per AI job:
1. **Cases:** the job's held-out set, plus new ones from "This is wrong"
   reports. Those stay on the Mac they were made on; on the maintainer's
   and the lab's Macs, export them from a copy of the database
   (`cargo run --offline -p juggler-app --example wrong_cases -- --db
   <copy>/juggler.sqlite --out <scratch>/cases.jsonl`) and turn each into a
   made-up lab turn of the same shape
   (`docs/qa/evidence/AJ-E3709/harness/wrong_cases.py seeds`). The export
   and the seeds never enter the repository; only their counts do
   (`wrong_cases.py counts`).
2. **Measure** each job on each engine it runs on, blind, as the last
   round did (AJ-E3709's harness): preference against the plain version
   and verified wrong details.
3. **Record** in the job's evidence manifest a row for the release: its
   numbers, the count of "This is wrong" reports per job, and **one
   concrete improvement** made from what the round found (or the next one
   chosen, with why).
4. **Update the notes** in `config/remote/models-ledger.json`, the
   built-in list (`features/ai/models/builtin.json`) and the channel's
   `config/remote/<channel>.json` with the new figures, rounded against
   us, never in our favour. A changed channel file is live only after a
   **Publish config** run (Remote configuration, below).
The hard lines are never traded for a default: nothing acted on or saved
without the user's click, the injection guards, and the support check
that refuses an unsupported claim (a refused draft shows the plain words).

**The round's open list** (each round starts here, and strikes what it
measured; first written for 0.5.4 from D-157's gaps):
- **Qwen3 1.7B's feed summary** was measured in v14 with datamarking off;
  the app runs downloaded models with it on (`feed::line::Options::LOCAL`).
  Measure it as it ships.
- **Qwen3 1.7B's and Granite 4.1 3B's feed summaries** predate the facts
  fixes G48–G50 and the piped-test and verify-and-restore fixes after
  v14's re-measure (Apple's model alone was re-measured): measure both
  again on the same held-out turns.
- **Nemotron 3 Nano 4B and Gemma 4 E2B** have never run the current feed
  summary (D-152's design): measure them, or keep their `not_yet` with its
  note.
- **The digest on every downloaded model** has never run map and reduce
  (D-149): measure Qwen3 1.7B and Granite 4.1 3B first.
- **The turn review's figures** are v5 round 3's as run (code-template
  errors included, fixed since); re-measure on a fresh blind set.
- **The digest on Apple's model** rests on 17 pairs (v6): a larger set.
- **The watch card's figures** aren't blind (v13's misses were read
  before the code was written): a fresh blind set.

**When to promote (D-138).** Releases flow continuously: every good batch goes to main and Nightly, at most one planned nightly a day. Promotions are periodic, not per version: at each beta promotion point, about every 3 days, the latest nightly that has been tested long enough goes to beta, and the nightlies in between are skipped. Stable works the same way from beta, at its own, longer cadence, and takes the latest beta with enough soak and testing, whatever its version. Nothing is frozen for a soak.

**Promoting a version to beta:**

1. **Pick the build.** Promote with no version takes the newest `vX.Y.Z`
   nightly with 3+ days of use that is newer than Beta's (D-199); a version
   named must have had those days too (an override with a written reason
   for an urgent fix).
2. **Usage-statistics schema.** Run
   `FH_SITE=<website clone> scripts/stats_schema_diff.sh` at that commit. It
   must report identical, because the server rejects anything its copy
   doesn't list.
3. **Tool runtimes (D-40, ADR-0022).** Two checks, each a line in a
   pull request to `main` before the promotion:
   - **Codex's protocol.** Generate the installed Codex's app-server
     schema offline and record its surface (the commands are at the top
     of `scripts/codex_app_server_surface.py`). A new Codex version gets
     its own `surface-<version>.json` fixture; the adapter's tests then
     say whether every method AI Juggler uses is still there. A version
     that lost one starts in the terminal by itself, with the reason.
   - **Anthropic's terms for "Run without a terminal" (Beta).** Re-read
     the pages ADR-0022 decision 4 names (Claude Code's legal and
     compliance page, the Agent SDK overview, the headless page and the
     Help Center article on `claude -p` and subscription limits) and
     confirm they still allow a user's own installed `claude -p` on their
     own subscription. If they no longer do, the Beta is switched off in
     that release (its gate fails), and the notes say so.
4. **The AI jobs' accuracy round** (D-157, above): each AI job's row for
   this release in its evidence manifest (its numbers, its "This is
   wrong" count, one improvement), and the models' notes updated and
   published if they changed.
5. **Notes for users.** Write `docs/releases/X.Y.Z.md` on `main` (they
   replace the generated nightly notes). The website shows this text as is,
   and `scripts/release_notes_check.sh X.Y.Z` enforces the rules:
   - The first line is one plain sentence on what the release is about.
   - Then only the sections that apply, in this order: `## New`,
     `## Improved`, `## Fixed`, `## Known issues`.
   - One bullet per change, saying what the user can now do or will notice.
     Bold the feature name when it helps scanning.
   - Name the tool when a change only affects one ("Codex: …"). Label beta
     features as beta, and never call switching lossless.
   - No task IDs, PR numbers, internal names or file paths. No raw HTML:
     screenshots are uploaded to the release and linked with Markdown.
6. **The update on a real setup.** Updates are where real data and real
   signing meet, and two updates in a row failed there and nowhere else
   (0.1.0: a signature without its version; 0.1.3: a project name read as
   a key by the backup before the update). On the Mac with the real setup,
   copy AI Juggler's database (it only reads the original) and run the
   update's own backup step on the copy:
   ```sh
   C=$(mktemp -d) && sqlite3 "file:$HOME/Library/Application Support/AI Juggler/juggler.sqlite?mode=ro" ".backup '$C/juggler.sqlite'"
   cargo test -p juggler-app --test qa_real_readonly --no-run
   AIJ_QA_APP_DATA_COPY=$C <the test binary> --ignored --nocapture update_preflight
   rm -rf "$C"
   ```
   It must pass. The signature check (`scripts/updater_sig_check.py`, in the
   sign job) covers the other half.

   And the first open after an update must bring the main window (0.4.1's
   release candidate opened its updating window and then never its main
   one). On the built app, with a database from before the update that
   takes over 300 ms to update (the synthetic v49 one:
   `AIJ_KEEP_V49=<file> cargo test --release -p juggler-app --test
   first_open_measure -- --ignored`):
   ```sh
   just first-open-check <that database> "<the built app>"
   ```
   It runs the app in a throwaway home, and must say `first-open: OK`
   (the updating window, then the main window, then a clean quit). Every
   release candidate runs it.
7. **Run Promote** (`workflow_dispatch`): version `X.Y.Z`, channel `beta`.
   It checks the build, the notes and the D-24 requirements
   (`scripts/promotion_rules.py`: the build exists and no `blocker` is
   open; D-99 moved D-24's days of use from nightly to beta), that usage statistics are collected for the version
   (`scripts/stats_config_check.py`: the stats service's config,
   `https://stats.figurehead.ai/v1/config.json`, has `enabled: true` and
   the version is within `min_app_version` and `max_app_version`, by
   SemVer; it fails, saying why, when the config is off, refuses the
   version, or can't be fetched or read, and nothing overrides it), and
   the accessibility gate (`just a11y-gate`, AJ-E804)
   on the exact commit: a full scan CI already passed on that tree (the
   commit, or the head of the pull request merged as it, with an identical
   tree; every shard passed) counts, otherwise it runs there (ADR-0025).
   Then it waits for your approval in the run. Approving points the beta feed at the build, puts the notes on
   the release and in its feed, and tags it `beta/vX.Y.Z`.
8. **Check it.** Install the `.dmg` on a clean Mac and open it: Gatekeeper
   must not complain. Settings › About & updates shows the version.

**Promoting a version to stable** works the same way, with channel
`stable`, and always runs the accessibility gate again, whatever CI ran. It
also needs:

- the version has been on beta for 7+ days (D-114; counted from the
  annotated `beta/vX.Y.Z` tag's date) and no `blocker` issue is open. A
  blocker fix on a soaked base needs 3+ days on its own beta tag
  instead, with its line's Stable candidate 7+ days on beta: run
  **Promote** with `blocker_fix` (the blocker issues it fixes, each
  closed and labelled `blocker`) and `candidate` (the version it fixes);
- a `## [X.Y.Z]` section in `CHANGELOG.md` for contributors;
- for a minor's first Stable, its whole roadmap scope
  (`docs/plan/ROADMAP.md`, every patch sub-section included) done and
  proven, or deferred by a decision: `python3 scripts/release_scope.py
  check X.Y.Z --channel stable` exits 1 otherwise (D-85, D-199). Beta and a
  later Stable on a minor that already has one are never held by the
  scope (D-199, amending D-155: Beta's bar is real use, 3+ days on
  nightly, and the quality checks, which still fail it). Everywhere else
  the scope is reported, never enforced: Beta, every nightly and preflight
  (when the roadmap or tasks change) print what is still open
  (`release_scope.py report X.Y.Z`) and carry on, so patch releases keep
  shipping to nightly for bugs and design changes.

Approving makes it GitHub's **Latest** release (the website's download
button uses it) and tags it `stable/vX.Y.Z`.

**The approval is the release's sign-off** (D-109, AJ-E807). Once the
channel has moved, Promote's `record` job writes the sign-off record with
`scripts/signoff_record.py`: the version, the commit, who approved and
when, the run, `release_scope.py check X.Y.Z --channel stable`'s result
with every task's state and a link to its evidence manifest, and the
review inputs (the accessibility gate, the visual gallery delta since the
previous Stable, the measured performance table, the unresolved items).
It is attached to the release as `signoff-X.Y.Z.md` and shown in the
run's summary. The repository doesn't let Actions open pull requests (and
one opened with the workflow's token would start no CI), so the record
reaches the repository through a pull request to `main`:
`python3 scripts/signoff_record.py pull X.Y.Z` copies it into
`docs/qa/signoffs/X.Y.Z.md` to commit there. The dry run, which reads a
past Promote run and promotes, uploads and commits nothing:
`python3 scripts/signoff_record.py rehearse --repo OWNER/NAME --run RUN_ID --version X.Y.Z --environment beta --out DIR`.
The old milestone gate files (`docs/qa/gate-*.md`) are history.

**Usage statistics** (only once they are switched on): register `X.Y.Z` as a
known version in Figurehead's usage-statistics configuration when it reaches
beta or stable. Reports from unregistered versions are left out of the
dashboards.

## Happo's visual review (advisory, 0.4.3)

Happo reports every commit on `main` (since 2026-12-14 it doesn't run on
pull requests: CI runs after a merge only), so a release's screens are
compared with the `main` commit before its merge. It is advisory: never a
required check. Its key lives only in the maintainer's Keychain
(item `-a happo -s aij-happo`, `apiKey:apiSecret`), never in GitHub or the
repository, so resolving runs on this Mac, as a step of each release after
the visual baselines are adopted:

1. `scripts/ci/happo_resolve.sh <base-sha> <head-sha>` saves the
   comparison and its diff images (to `$TMPDIR/happo-<head>`, or
   `$HAPPO_OUT`).
2. Look at every image by eye, as for the PNG baselines.
3. `scripts/ci/happo_resolve.sh <base-sha> <head-sha> --resolve success`
   when every diff is intended, `--resolve failure` when one is a real
   regression.

The script reads the key at run time and hands it to curl on standard
input, never on a command line or in a log. With no Keychain item it says
so and does nothing.

## Checking where a build came from (AJ-E2007)

Every nightly publishes, beside the DMG and the updater archive:

- **Build provenance.** A signed SLSA provenance attestation for the DMG,
  the `.app.tar.gz` and each SBOM. It names the workflow, the commit and
  the run that built the file. Anyone can check a download:

  ```bash
  gh attestation verify AI-Juggler-0.4.1-universal.dmg --repo figurehead-ai/AI-juggler
  ```

  A file that was changed after the build, or built anywhere else, fails.
- **SBOMs (CycloneDX 1.5).** `AI-Juggler-<version>-juggler-app.cdx.json`
  and `…-juggler-agentbridge.cdx.json` for the Rust side, as that build
  resolved them, and `…-ui.cdx.json` for the shipped JavaScript
  (`scripts/js_sbom.py`, from pnpm's own list).
- **The dependency list inside the executables.** The app and the agent
  bridge are built with `cargo auditable`, so `cargo audit bin
  "AI Juggler.app/Contents/MacOS/juggler-app"` checks a shipped copy
  against the advisory database with nothing else to hand.

What goes in is checked before it's built:

- `cargo deny check`, with `[bans.build]`: no dependency may ship an
  executable or a script without being named in `deny.toml` with why.
- `cargo vet --locked`: every crate is audited (ours or imported from
  Mozilla, Google, the Bytecode Alliance, ISRG, Embark and Zcash) or
  exempted. `scripts/vet_exemptions.py` keeps the exemption list
  shrinking; a new dependency needs an audit (`cargo vet certify`) or an
  imported one.
- pnpm takes a version only after a day (`minimumReleaseAge`), refuses
  one whose trust evidence weakened (`trustPolicy: no-downgrade`) and any
  git or tarball dependency deep in the tree (`blockExoticSubdeps`), at
  the pinned `packageManager` version. `pnpm audit --prod` runs on every
  pull request.
- Dependabot proposes a version only after it's a week old (a major,
  two).
- `supply-chain.yml` runs zizmor on the workflows and the OpenSSF
  Scorecard on pull requests that touch them and weekly. Every checkout
  sets `persist-credentials: false`, and every workflow starts from
  read-only or empty permissions.

## Remote configuration (ADR-0035, D-128, D-129)

The app reads one signed file per channel from
`https://config.figurehead.ai/v1/<channel>.json` (the only host it allows;
no redirects), at most once a day, only while Settings › Privacy "Check
for configuration updates" is on (the default). A build with no public key
compiled in fetches nothing; since 2026-11-18 builds pin `rc-2026-a`
(`keys.rs`). With no file, or a bad one, it runs on its compiled defaults.

**What it governs today:** four sections, `compat`, `flags`, `notices`
and `models`. In `compat` (D-128), each adapter
declares the features it offers only for some tool versions; for each,
the file can turn it off (`<key>_on: false`), narrow its tool versions or
widen them up to the compiled hard limits (`<key>_versions`), or require a
newer shape check (`<key>_shape`). It can't add behaviour. `flags` turns a feature off (or on, only where
the feature declares `OnOff` or `Rollout` in code), `notices` shows a
calm line in the app's band, and `models` lists the tested AI models
(ADR-0035 §11). `config/remote/schema.json` lists every control (a test
keeps it equal to the app's build).

**Old apps:** every change to `config/remote/` runs **Remote config check**
(`remote-config-check.yml`): each channel's file is dry-run as the last
three released app versions read it, their schemas taken from the release
tags (`scripts/remote_config_released.sh`). It lists what each would set
and leave out (an unknown section or control, a newer schema, a value it
can't read: dropped on its own, by design) and fails when an older app
would read a rule that turns on a switch it declares `OffOnly`; limit such
a rule to the versions that allow it (`"when": {"app": {"min": "…"}}`).
Locally: `scripts/remote_config_released.sh /tmp/released` then
`remote-config-publish dry-run --released /tmp/released --source
config/remote/stable.json --channel stable`.

**A change** is a pull request to `config/remote/<channel>.json`. Then run
**Publish config** (`publish-config.yml`) for the channel: it validates,
dry-runs it against the last three releases again, stamps the next serial
and 14 days, signs, verifies as the app does,
uploads, and checks the public URL. It runs in the `config-publish`
environment and waits for its required reviewer. New or changed content
only ever goes this way.

**Unattended, weekly:** every Monday each live file is re-signed with only
a new serial and dates, in the `config-resign` environment (no reviewer).
`remote-config-publish resign` reads no source and refuses a result whose
canonical content differs from the live file's by a byte; the same check
runs again against the live file just before the upload, then the file is
verified, uploaded and smoke-checked. Every day a job with no secret fails
if a live file is within 3 days of expiry.

**Setup (maintainer):** the two environments exist, the
`figurehead-config` bucket is created, `config.figurehead.ai` is
connected as its custom domain, and Logpush is off. What's left:

1. **The environments' secrets.** Both get the same three:
   `REMOTE_CONFIG_SIGNING_KEY` (step 2), `R2_CONFIG_ACCESS_KEY_ID` and
   `R2_CONFIG_SECRET_ACCESS_KEY` (step 4).
   - `config-publish`: a required reviewer; deployment branches: `main`
     only.
   - `config-resign`: no reviewer; deployment branches: `main` only.

   Not `release`: it has no required reviewer for these jobs.
2. **The `current` key.** On a Mac with the repository, in zsh or bash:
   `cargo run -q -p juggler-remote-config --bin remote-config-publish -- keygen --id rc-2026-a | tee >(gh secret set REMOTE_CONFIG_SIGNING_KEY --env config-publish) | gh secret set REMOTE_CONFIG_SIGNING_KEY --env config-resign`
   The seed passes through memory only, straight into both secrets; it is
   never shown or stored on the Mac. The public line `keygen` prints goes
   into `crates/juggler-remote-config/src/keys.rs`, `COMPILED_KEYS`, as
   `KeyRole::Current`.
3. **The `next` and `emergency` keys: optional, not asked again unless the maintainer offers the public lines** (the coordinating session's ruling, 2026-11-30). They are hardening only: with only `current` pinned, a leaked key is handled by shipping a new build with a new `current`. They block nothing (not AJ-E2022, a release, nor Stable). If they are made (standby, like the updater's): their
   private halves stay offline in your password manager, never as GitHub
   secrets. For each, run `… keygen --id rc-2026-b` with nothing after it:
   the seed is printed once in the terminal. Paste it into a new
   password-manager item, then clear the terminal (⌘K). Printing once is
   the safer of the two ways: a file written and then deleted can't be
   reliably erased from the Mac's disk (copy-on-write, Time Machine,
   Spotlight, synced folders), while terminal text is only in memory. Don't
   copy it through the clipboard either (clipboard history and Universal
   Clipboard keep it). Their public lines go into `COMPILED_KEYS` as
   `KeyRole::Next` and `KeyRole::Emergency`. The same change fills
   `COMPILED_FLOORS` in `state.rs` (a build that pins keys without floors
   doesn't compile): `(Channel::Stable, 0)` and so on before the first
   file. At a rotation, `next`'s seed goes from the password manager into
   the two secrets the same way.
4. **The storage token.** In Cloudflare, an R2 API token with Object Read
   and Write on the `figurehead-config` bucket only. Its access key id and
   secret go into `config-publish` and `config-resign` as
   `R2_CONFIG_ACCESS_KEY_ID` and `R2_CONFIG_SECRET_ACCESS_KEY`.

The workflow needs no zone ID: files are cached for 5 minutes at most
(`max-age=300`), so nothing is purged.

## If a key leaks (AJ-E2009)

Act first, explain after. Each step names who does it. "Maintainer" means
a person with the Apple account and the repository's admin rights.

### The updater key (Tauri's minisign key)

Every install trusts two public keys: the current one
(`AIJ_UPDATER_PUBKEY`) and a standby one (`AIJ_UPDATER_NEXT_PUBKEYS`),
both repository variables baked in at build time. The standby key's
private half never touches CI: it stays offline in the maintainer's
password manager. A package that fails the current key is checked
against the standby key (`updates::trusted_keys`;
`tests/updates_plugin.rs` proves it installs and that an unknown key
still never does). So a rotation needs no new build first.

**One-time setup (maintainer).** Run `cargo tauri signer generate -w
standby.key` on a trusted Mac. Store `standby.key` and its password
offline. Set the repository variable `AIJ_UPDATER_NEXT_PUBKEYS` to the
printed public key. Every build from then on trusts it.

**When the current private key, or its password, may have leaked:**

1. **Stop publishing with it (maintainer, minutes).** Delete the
   `TAURI_SIGNING_PRIVATE_KEY` and `…_PASSWORD` secrets from the `release`
   environment. Pause the nightly schedule (Actions › nightly › Disable).
2. **Pull anything it signed since the leak (maintainer).** Point each
   channel back at the last release you know is good (`promote.yml` with
   that version). Delete any release that may be tampered with.
3. **Promote the standby key (maintainer).** Put the standby key's
   private half and password in the `release` secrets. Set
   `AIJ_UPDATER_PUBKEY` to its public key. Generate a new standby key as
   above and set `AIJ_UPDATER_NEXT_PUBKEYS` to it. The leaked key is now in
   no build's list.
4. **Ship a release signed with the new key.** Every install accepts it,
   because the new key was their standby. From that release on, installs
   no longer trust the leaked key.
5. **Tell people** (below). Until users update, an install still trusts
   the leaked key. Abusing it also needs the release feed (this
   repository's releases over HTTPS), so check the repository's audit log
   for who could write releases.

A planned rotation (every two years, or when someone with access leaves)
is the same without steps 1–2.

### The Developer ID certificate or the notarization credentials

1. **Revoke (maintainer).** Revoke the certificate at
   developer.apple.com › Certificates (Apple can then revoke the
   notarization of what it signed). For the App Store Connect API key:
   revoke it at appstoreconnect.apple.com › Users and Access ›
   Integrations. For an app-specific password: revoke it at
   account.apple.com.
2. **Replace.** Create a new Developer ID Application certificate (and API
   key) and update `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`,
   `APPLE_SIGNING_IDENTITY`, `APPLE_API_KEY*` in the `release` environment.
3. **Re-sign the current release.** Run the nightly by hand. Promote the
   new build to each channel that served one signed with the old
   certificate.
4. Ask Apple Product Security (product-security@apple.com) to block what
   the leaked certificate signed after the leak, and tell people.

### When each secret is rotated

| Secret | Where | Rotated | Next due |
|---|---|---|---|
| Updater key (minisign) | `release` secrets; standby offline | every 2 years, or on any doubt | 2028-10 |
| Developer ID Application certificate | `release` secrets | at expiry (5 years), or on any doubt | at its expiry |
| App Store Connect API key | `release` secrets | yearly | 2027-10 |
| Apple ID app-specific password (if used instead) | `release` secrets | yearly | 2027-10 |
| Repository admins and the `release` environment's reviewers | GitHub settings | reviewed each quarter | 2027-01 |

The maintainer checks this table on each first release of a quarter and
updates "Next due".

### Telling people

1. **Within 24 hours:** a draft GitHub security advisory (Security ›
   Advisories) with what is known, which versions are affected, and what
   users should do. It gets a CVE when one applies. Publish it once
   there's a fixed release, or sooner if users must act now.
2. **The fixed release:** its notes say what happened and what to do,
   and they are what the in-app update prompt shows. Promote it to every
   channel.
3. **The website and the README:** a short notice linking the advisory,
   kept until most installs have updated.
4. **Whoever reported it:** thanks and credit, under SECURITY.md's
   disclosure terms.

## Rollback

A release is never deleted to roll it back. Instead:

1. **Stop offering it.** Point the channel back at the previous good
   version:
   - beta or stable: run **Promote** with that version and channel (it was
     approved before, so its checks pass again);
   - nightly: `gh release download vX.Y.Z --pattern latest-nightly.json` for
     the good version, rename it to `latest.json`, then
     `gh release upload nightly-channel latest.json --clobber`.

   Installs that have not updated are then offered nothing new.
2. **Fix forward** with a new version. Version numbers only go up, and the
   updater refuses a downgrade (`requireSignedVersion`).
3. **For users who already installed it**, the release notes of the bad
   version (Known issues, edited on the release) and of the fix say how to go
   back, as below.

### How a user goes back to the previous version

Two things make it possible:

- **A copy before every database upgrade** (from the release after 0.0.8):
  before AI Juggler upgrades its database it keeps a copy beside it,
  `juggler.sqlite.before-v<N>` (N: the schema it had), the two newest only.
  If the copy can't be written, nothing is upgraded.
- **A backup before every update** installed from inside the app:
  `backups/before-update-<from>-to-<to>-<time>.ajbackup` in the data folder
  (`~/Library/Application Support/AI Juggler`; the Nightly app uses `AI
  Juggler Nightly`).

Then:

- **If the previous version opens the data** (no database change between
  the two): install its `.dmg` from GitHub Releases over the newer one.
- **If it doesn't** (the release notes carry a downgrade note):
  - **In the newer version**: Settings › About & updates › **Go back to an
    earlier version** › **Prepare to go back to \<version\>**. It says what
    is lost (what changed since the update), puts the copy from before the
    upgrade in place, keeps the data as it is now beside it
    (`juggler.sqlite.from-v<N>-<time>`), and quits. Install the earlier
    version and open it. It waits while a switch, a bring-in or a session
    would be cut short.
  - **In the older version**, if it has the newer-data alert (built after
    this change): when it opens on newer data it says "This data is from a
    newer AI Juggler" and offers **Use the data from \<date\>** (the copy) or
    **Use the backup from \<date\>**. The newer data is moved aside
    (`juggler.sqlite.from-newer-<time>`, never deleted) and the app opens on
    the copy or the restored backup.
  - **Going back to 0.0.7** (neither exists there; 0.0.7 quits at once on
    newer data, without a message):
    1. Quit AI Juggler.
    2. In `~/Library/Application Support/AI Juggler`, rename `juggler.sqlite`
       to `juggler.sqlite.from-0.0.8` (and `juggler.sqlite-wal` /
       `juggler.sqlite-shm` the same way, if they are there).
    3. Install 0.0.7 from its `.dmg` and open it. If the welcome screen
       shows, close it.
    4. If there is a `before-update-0.0.7-to-0.0.8-….ajbackup` in the
       `backups` folder (it was updated from inside the app): Settings ›
       Data: backup & retention › **Restore from a backup…**, pick it (⌘⇧G
       and paste the folder path), then **Restore** and restart. Without
       one, 0.0.7 starts empty: bring the Claude setups in again (they
       were never changed).

   To return to the newer version later, quit, put the renamed
   `juggler.sqlite` back, and install the newer version again.

### Rehearse it

Once per release channel, and whenever a release changes the database:
build or install the previous version and the new one as AI Juggler Dev with
a throwaway `HOME`, let the previous one write data and its pre-update
backup, open the data with the new one, then go back as above. Record it in
`docs/qa/evidence/AJ-E1010/` (the first run:
`rollback-rehearsal.md`). On a signed build, do it with the real feed:
update to the second version, point the channel back at the first, install
the first from its `.dmg`, and go back as above.

## Database changes between versions

Migrations only go forward, and an older build refuses data a newer one
saved (it never risks it). So:

- **Every release whose database schema is newer than the version users
  come from ships a downgrade note** in `docs/releases/X.Y.Z.md`: a bullet
  under `## Known issues` that starts with "Going back to" and says how.
  `scripts/release_notes_check.sh` enforces it (`scripts/downgrade_note.py`
  counts the migrations at the release and at the version users come
  from): nightly builds compare with the previous nightly, and their
  generated notes add the line by themselves; **Promote** compares with the
  version the channel serves now. A release can't skip it.
- Storage keeps a copy of the database before every upgrade
  (`juggler.sqlite.before-v<N>`, the two newest), which is what "Go back to
  an earlier version" puts back.
- When a release changes the schema, add it to the table below and to
  `SCHEMA_RELEASES` in `crates/juggler-app/src/newer_data.rs` (it names the
  version in "Prepare to go back to …" and "Install … from the releases
  page", so it's the newest release on that schema: a patch release on
  the newest schema moves that line to itself). A schema no release stays
  on, because it came in with a newer one in the same release, goes in
  `NEVER_SHIPPED_ALONE` beside it instead; `newer_data::tests` fails while
  a migration is in neither list.

| Version | Schema | Opens the previous version's data | The previous version opens its data |
|---|---|---|---|
| 0.0.7 | 27 | yes | — |
| 0.0.8 | 28 (accounts used in place) | yes | **no** — downgrade note in 0.0.8's notes |
| 0.0.9 | 29 (session footprints) | yes | **no** — downgrade note in 0.0.9's notes; 0.0.9 keeps a `before-v28` copy, so "Go back to an earlier version" can return to 0.0.8 |
| 0.0.13 | 30 (account rename, remove and default; account audit) | yes | **no** — downgrade note in 0.0.13's notes; 0.0.13 keeps a `before-v29` copy, so "Go back to an earlier version" can return to 0.0.12 |
| 0.1.0 | 32 (31: session and project names, pins, forgotten projects, AJ-E1502; 32: other managers' worktree homes, AJ-E1519) | yes | **no** — downgrade note in 0.1.0's notes; 0.1.0 keeps a `before-v30` copy, so "Go back to an earlier version" can return to 0.0.17 |
| 0.2.x | 37 (33: pools, AJ-E1702; 34: messages between agents, E18; 35: other apps' processes, D-41; 36: tasks shared by pools, E19; 37: the notification model's history and mutes, AJ-E2501) | yes | **no** — 0.2's notes need the downgrade note ("Going back to 0.1.0 or earlier…"); 0.2 keeps a `before-v32` copy, so "Go back to an earlier version" can return to 0.1.0 |
| 0.3.0 | 38 (the pool canvas: where you put each member on a pool's canvas, and an index for a pool's task events) | yes | **no** — 0.3's notes need the downgrade note ("Going back to 0.2.x or earlier…"); 0.3 keeps a `before-v37` copy, so "Go back to an earlier version" can return to 0.2 |
| 0.3.1–0.3.9 | 39 (launch settings removed, not deleted, D-60) | yes | **no** — 0.3.1's notes need the downgrade note; it keeps a `before-v38` copy, so "Go back to an earlier version" can return to 0.3.0 |
| 0.4.0 | 46 (40–42: the Account and the App stored, with their colours; 43–44: the relation counts; 45: the pools model, D-62, with 0.3's pools moved over; 46: the Floor's areas) | yes | **no** — 0.4's notes carry the downgrade note ("Going back to 0.3 from 0.4"); 0.4 keeps a `before-v39` copy, so "Go back to an earlier version" can return to 0.3.9 |
| 0.4.1–0.4.5 | 52 (47: Apps only the user adds, D-84; 48: pool membership kept in memory; 49: Lead is one session's role, D-92; 50: a held quota reading is one row; 51: the usage holders by number; 52: an Account named as its Apps were imported) | yes | **no** — 0.4.1's notes carry the downgrade note ("Going back to 0.4.0 from 0.4.1"); it keeps a `before-v46` copy, so "Go back to an earlier version" can return to 0.4.0 |
| 0.4.6 | 53 (an App's next session may lead a pool, AJ-E3011) | yes | **no** — 0.4.6's notes carry the downgrade note ("Going back to 0.4.5"); it keeps a `before-v52` copy, so "Go back to an earlier version" can return to 0.4.5 |
| 0.5.0 | 55 (54: the memory store and the AI log, ADR-0037 §1.7; 55: each App's own Account, AJ-E3210, D-135) | yes | **no** — 0.5's notes need the downgrade note ("Going back to 0.4.6"); it keeps a `before-v53` copy, so "Go back to an earlier version" can return to 0.4.6 |

Tests: `cargo test -p juggler-core --test pre_migration_copy` (the copy
holds exactly the rows the database had, two are kept, a fresh database
makes none, no copy means no upgrade) and `cargo test -p juggler-app
--test newer_data` (a newer schema is refused and the copy or backup
offered and restored; the newer build prepares going back; a failed
attempt leaves the data as it was).

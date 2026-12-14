# Evidence manifest — AJ-E2617

Task: `docs/tasks/E26-windows-release.md` AJ-E2617, Windows builds
warning-free with the Unix-only code behind its seam (P2, 0.5.10). The six
warnings were build-windows' on PR 293 (0.5.9, run 49144707268).
Status: **DONE** (2026-12-14, release/0.5.10).

No Windows compile was possible on this Mac: the `x86_64-pc-windows-msvc`
std is installed, but `cargo clippy --target x86_64-pc-windows-msvc` stops in
C dependencies (`ring`, `libsqlite3-sys`, `zstd-sys`: no Windows C headers
here); no `-gnu` target is installed, and none was installed. Each fix was
found by reading: every unused item is used only inside `cfg(unix)` code.
The Windows compile is CI's job **build-windows** (`.github/workflows/ci.yml`,
`runs-on: windows-latest`, "Check every target (tests included)").

| Req | Verdict | Evidence |
|---|---|---|
| R1 | PASS on CI (windows job) | The six, by reading: `juggler-agentbridge/src/client.rs` `Read`, `Write` and `MAX_RESPONSE` are used only by the `#[cfg(unix)]` `talk` (now imported inside it); `juggler-platform/src/user.rs` `link` is used only in its test's `#[cfg(unix)]` block (now made inside it); `juggler-platform/src/room.rs` `written` serves only `#[cfg(unix)]`/macOS tests (now `#[cfg(unix)]`); `juggler-adapters/tests/codex_environment.rs` `snapshot_no_links` serves only the `#[cfg(unix)]` links test (now `#[cfg(unix)]`). Proof: build-windows' "Check every target" step, now with `-D warnings` (R3), green on the release's PR. |
| R2 | PASS | Every fix is `#[cfg(unix)]` on the item or its import, or the item moved inside the Unix-only block; no `#[allow(unused)]`. The socket I/O stays in the agent bridge's own Unix half of `talk` (with `#[cfg(not(unix))]` beside it), the seam it already had. macOS: `cargo clippy -p juggler-agentbridge -p juggler-platform -p juggler-adapters --all-targets -D warnings` clean. |
| R3 | PASS on CI (windows job) | build-windows sets `RUSTFLAGS: -D warnings -A linker-messages` for the job, so its check and build share one set of flags (neither rebuilds the other's crates) and a new warning from our crates fails the PR; dependencies' warnings are capped by Cargo; the linker's own notes aren't our code's. The job's Cargo cache key gains `-dw` so a cache built without the flags isn't restored and rebuilt on every run. `actionlint` adds nothing. |

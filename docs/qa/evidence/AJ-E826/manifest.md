# Evidence manifest — AJ-E826

Task: `docs/tasks/E8-validation-visual-performance-quality.md` AJ-E826, a test
shard never runs on a cut-short nextest archive (P2, 0.5.10). Found on PR
293's run 49150131866: shards 3, 5 and 6 exited 96 with "error extracting
archive … incomplete frame" on an artifact that extracted cleanly in shards
1, 2 and 4.
Status: **DONE** (2026-12-14, release/0.5.10).

| Req | Verdict | Evidence |
|---|---|---|
| R1 | PASS | `.github/workflows/ci.yml`: `tests (build)` takes the archive's sha256 right before it uploads it (step "The archive's digest, for the shards' check", job output `archive_sha256`); every `tests (n/6)` runs "The test archive arrived whole" (`scripts/ci/test_archive.sh <archive> <digest>`) after the download and before nextest. With no digest given the script runs `zstd -t` over the whole file. Selftest cases `whole`, `no-digest`. |
| R2 | PASS | A failed check fetches this run's `nextest-archive` again (`gh run download`, the job gets `actions: read`), up to 3 tries in all counting the download step's; each try prints `try K of 3: <size> bytes, sha256 <digest>`; the last stops with `::error::the test archive arrived incomplete: 3 tries; wanted sha256 <want>, got <got> (<size> bytes)`, before nextest runs. Selftest cases `cut-then-good` (one fetch, then on), `cut-always` (2 fetches, status 1, the stop line, no "extracting"), `missing`. |
| R3 | PASS | The check is its own step before "Tests, partition n of 6"; that step is unchanged, so a nextest failure after a whole archive still fails the shard at once. Only the archive's download is retried. |
| R4 | PASS | `bash scripts/ci/test_archive.sh --selftest` → "test_archive selftest: ok" (a stand-in `gh` on PATH hands out a cut copy, then a good one); run by `just release-selftest` and CI's static job. Mutation checks: `archive_tries=1` and a digest compare forced true each make the selftest fail. |

Quality gates: `shellcheck scripts/ci/test_archive.sh` clean; `actionlint
.github/workflows/ci.yml` adds nothing (its two findings at the
`macos-app-toolchain` lines are older than this change);
`scripts/ci_parity.py` OK (the shard's check is runner-only, its selftest
runs locally). Not run on a real runner yet: the next CI run's shard logs
show `test archive: try 1 of 3: … whole` with the build's digest in every
shard.

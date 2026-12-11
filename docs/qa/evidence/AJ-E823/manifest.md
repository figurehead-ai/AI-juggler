# Evidence manifest: AJ-E823 (the OS-prompt gate's test hook never ships callable)

Built 2026-12-11 on release/0.5.9 (Opus). Asked for by the coordinator's review of 266b4766b (0.5.8):
`set_mounts_for_tests` and the static it sets were public and ungated in production.

R1: PASS — `crates/juggler-platform/src/os_prompt/mod.rs`: `MOUNTS_FOR_TESTS`, `set_mounts_for_tests`
and the read of it in `held_volume` compile only under `#[cfg(any(test, feature = "test-support"))]`.
`crates/juggler-platform/Cargo.toml` gains its first `[features]` table with `test-support = []`.

R2: PASS — `crates/juggler-app/Cargo.toml` turns the feature on in `[dev-dependencies]` only (its own
tests, `src/os_prompts/tests.rs`, set a mount table across crates). The workspace uses resolver 2.
- `cargo tree -p juggler-app -e normal,features -i juggler-platform`: only the "default" feature;
  with `-e normal,dev,features`: "test-support" too.
- `cargo build -p juggler-app --bin juggler-app` (dev profile, every symbol kept), then
  `nm … | grep -c set_mounts_for_tests` → 0, with `held_volume` (control) → 21.
- clippy `-D warnings` clean on both crates, with `--all-targets` and with `--lib` alone (no
  dead code or unused import either way).
- `cargo nextest run -p juggler-platform -p juggler-app -E 'test(os_prompt) | test(held) |
  test(mount) | test(gate)'` → 98 passed, the cross-crate guard test and the Linux-path test
  `a_test_mount_table_holds_on_every_system_and_only_macos_holds_without_one` among them.

R3: PASS — the scan of the gate's code for other test-only hooks (`*_for_tests`, `#[doc(hidden)]`
setters in `juggler-platform/src/os_prompt/` and `juggler-app/src/os_prompts/`) found none besides
this one. Outside the gate, `room.rs` (`FREE_SPACE_FOR_TESTS`) and `transfer.rs`
(`CLONES_FOR_TESTS`) are thread-local stand-ins that don't switch a privacy gate; left as they are,
outside this task's scope.

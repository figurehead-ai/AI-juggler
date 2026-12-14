//! D-196's lab guard, decided at build time (shared by `build.rs` and the
//! runtime guardrails test). A build is a Dev-identity build, and gets the
//! `aij_dev_identity` cfg, unless it is a release-profile build of a
//! shipped edition: CI compiles Main (beta and stable) and Nightly with
//! `AIJ_EDITION` set to `main` or `nightly` (build-macos.yml). Everything
//! else (`cargo tauri dev`, `scripts/build_dev_app.sh` in either mode, a
//! test build) is Dev. Fail-closed both ways: a shipped edition built
//! without `AIJ_EDITION` only gets the guard, which sends nothing without
//! a list.

/// Whether a build of `profile` (Cargo's `PROFILE`) for `edition`
/// (`AIJ_EDITION`) is a Dev-identity build.
#[must_use]
pub fn dev_identity(profile: &str, edition: Option<&str>) -> bool {
    !(profile == "release" && matches!(edition, Some("main" | "nightly")))
}

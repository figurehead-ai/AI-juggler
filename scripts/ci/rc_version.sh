#!/usr/bin/env bash
# The version a release candidate will ship as, stamped into the build
# (semver-strict: every build shows the version it ships as; the 0.4.2 RC
# showed "v0.4.0", the workspace's unstamped version): the next release
# after the tags (release_version.py next), the version the next Nightly
# would cut from main (D-199). Prints the version, and writes
# AIJ_EXPECT_VERSION for bundle_check when GITHUB_ENV is set.
#
#   scripts/ci/rc_version.sh
set -euo pipefail
cd "$(dirname "$0")/../.."
version="$(git ls-remote --tags --refs origin 'v*' | sed 's#.*refs/tags/##' | python3 scripts/release_version.py next)"
python3 scripts/release_version.py stamp "$version"
if [ -n "${GITHUB_ENV:-}" ]; then echo "AIJ_EXPECT_VERSION=$version" >> "$GITHUB_ENV"; fi
echo "$version"

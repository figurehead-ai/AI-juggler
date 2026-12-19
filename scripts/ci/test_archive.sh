#!/usr/bin/env bash
# AJ-E826: a test shard never runs on a cut-short nextest archive.
#
#   scripts/ci/test_archive.sh <archive> <expected sha256 or "">
#   scripts/ci/test_archive.sh --selftest
#
# Checks the archive the shard downloaded before nextest reads it: its
# sha256 against the digest the build job reported for the file it
# uploaded (rust-build's `archive_sha256` output), or, with no digest
# given, `zstd -t` over the whole file. A failed check fetches the
# artifact again (`gh run download`, this run's own `nextest-archive`, or
# AIJ_TEST_ARCHIVE_NAME's: the advisory Linux run's `nextest-archive-linux`),
# up to 3 tries in all counting the download step's; each try prints its
# size and digest. The last failure stops with "the test archive arrived
# incomplete" and both digests, never a nextest extraction error.
#
# Only this is retried (AJ-E825's rule: retry only what a real run
# proved): run 49150131866's shards 3, 5 and 6 read a cut-short copy
# ("error extracting archive … incomplete frame") of an artifact that
# extracted cleanly in shards 1, 2 and 4. A nextest failure after a good
# archive still fails the shard at once: this script runs before it.
set -euo pipefail

archive_name="${AIJ_TEST_ARCHIVE_NAME:-nextest-archive}"
archive_tries=3

digest_of() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d' ' -f1
  else
    shasum -a 256 "$1" | cut -d' ' -f1
  fi
}

# Whether the file is whole: its digest equals the expected one, or with
# none expected, zstd reads every frame. Sets `got` to the file's digest.
archive_whole() {
  local file="$1" want="$2"
  got="(no file)"
  [ -f "$file" ] || return 1
  got="$(digest_of "$file")"
  if [ -n "$want" ]; then
    [ "$got" = "$want" ]
  else
    zstd -q -t "$file" 2>/dev/null
  fi
}

# This run's artifact again, into the archive's own place.
archive_fetch() {
  local file="$1" dir
  dir="$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/test-archive.XXXXXX")"
  if gh run download "${GITHUB_RUN_ID:?}" --repo "${GITHUB_REPOSITORY:?}" \
    --name "$archive_name" --dir "$dir"; then
    mv -f -- "$dir/$(basename -- "$file")" "$file" || true
  fi
  rm -rf -- "$dir"
}

archive_check() {
  local file="$1" want="$2" try=1 size why
  while :; do
    if archive_whole "$file" "$want"; then
      size="$(wc -c <"$file" | tr -d ' ')"
      echo "test archive: try $try of $archive_tries: $size bytes, sha256 $got: whole"
      return 0
    fi
    size="$( [ -f "$file" ] && wc -c <"$file" | tr -d ' ' || echo 0)"
    if [ -n "$want" ]; then why="wanted $want"; else why="zstd -t failed"; fi
    echo "test archive: try $try of $archive_tries: $size bytes, sha256 $got: incomplete ($why)" >&2
    if [ "$try" -ge "$archive_tries" ]; then
      echo "::error::the test archive arrived incomplete: $archive_tries tries; wanted sha256 ${want:-(none given; zstd -t failed)}, got $got ($size bytes)" >&2
      return 1
    fi
    try=$((try + 1))
    sleep $((try * 5))
    archive_fetch "$file"
  done
}

# The selftest: a stand-in `gh` on PATH that hands out, one per call, the
# copies named in GH_COPIES ("good" or "cut"), with no waits.
if [ "${1:-}" = "--selftest" ]; then
  work="$(mktemp -d "${TMPDIR:-/tmp}/test-archive-selftest.XXXXXX")"
  trap 'rm -rf -- "$work"' EXIT
  mkdir -p "$work/bin" "$work/src"
  head -c 300000 /dev/urandom | zstd -q -o "$work/src/good"
  head -c 1000 "$work/src/good" >"$work/src/cut"
  good_digest="$(digest_of "$work/src/good")"
  cat >"$work/bin/gh" <<'STANDIN'
#!/usr/bin/env bash
n=$(( $(cat "$GH_CALLS" 2>/dev/null || echo 0) + 1 ))
echo "$n" >"$GH_CALLS"
read -r -a copies <<<"$GH_COPIES"
dir=""
while [ "$#" -gt 0 ]; do [ "$1" = "--dir" ] && dir="$2"; shift; done
cp "$GH_SRC/${copies[$((n - 1))]:-good}" "$dir/nextest.tar.zst"
STANDIN
  chmod 755 "$work/bin/gh"
  failed=0
  # A case: the first copy (the download step's), the digest given, the
  # copies the stand-in hands out, then what must hold: the status, the
  # fetches, and the text the log must (+) or must not (-) hold.
  check() {
    local name="$1" first="$2" want="$3" copies="$4" want_status="$5" want_calls="$6"
    shift 6
    local log="$work/$name.log" status=0 calls pattern
    rm -f "$work/calls" "$work/nextest.tar.zst"
    [ "$first" = "none" ] || cp "$work/src/$first" "$work/nextest.tar.zst"
    (
      sleep() { :; }
      PATH="$work/bin:$PATH" GH_COPIES="$copies" GH_CALLS="$work/calls" GH_SRC="$work/src" \
        GITHUB_RUN_ID=1 GITHUB_REPOSITORY=owner/repo RUNNER_TEMP="$work" \
        archive_check "$work/nextest.tar.zst" "$want"
    ) >"$log" 2>&1 || status=$?
    calls="$(cat "$work/calls" 2>/dev/null || echo 0)"
    [ "$status" -eq "$want_status" ] || { echo "  $name: status $status, wanted $want_status" >&2; failed=1; }
    [ "$calls" -eq "$want_calls" ] || { echo "  $name: $calls fetches, wanted $want_calls" >&2; failed=1; }
    for pattern in "$@"; do
      case "$pattern" in
        +*) grep -qF -- "${pattern#+}" "$log" || { echo "  $name: the log lacks '${pattern#+}'" >&2; sed 's/^/    | /' "$log" >&2; failed=1; } ;;
        -*) ! grep -qF -- "${pattern#-}" "$log" || { echo "  $name: the log has '${pattern#-}'" >&2; failed=1; } ;;
      esac
    done
  }
  # Whole at once: no fetch, the digest printed.
  check whole good "$good_digest" "" 0 0 "+try 1 of 3: 300" "+sha256 $good_digest: whole" "-incomplete"
  # Cut short (run 49150131866's), then whole: one fetch, then on.
  check cut-then-good cut "$good_digest" "good" 0 1 "+try 1 of 3: 1000 bytes" "+incomplete (wanted $good_digest)" "+try 2 of 3" "+sha256 $good_digest: whole" "-arrived incomplete"
  # Cut short every time: three tries, then the one stop line with both digests.
  check cut-always cut "$good_digest" "cut cut cut" 1 2 "+try 3 of 3" "-try 4" "+the test archive arrived incomplete: 3 tries; wanted sha256 $good_digest, got" "-extracting"
  # No digest given: zstd -t finds the cut copy, the fetch brings a whole one.
  check no-digest cut "" "good" 0 1 "+incomplete (zstd -t failed)" "+try 2 of 3" "+: whole"
  # Missing altogether: fetched.
  check missing none "$good_digest" "good" 0 1 "+try 1 of 3: 0 bytes, sha256 (no file)" "+: whole"
  if [ "$failed" -eq 0 ]; then echo "test_archive selftest: ok"; exit 0; fi
  echo "test_archive selftest: FAILED" >&2; exit 1
fi

[ "$#" -eq 2 ] || { echo "usage: $0 <archive> <expected sha256 or \"\">" >&2; exit 2; }
archive_check "$1" "$2"

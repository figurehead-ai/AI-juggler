#!/usr/bin/env bash
# AJ-E2001: sign, notarize and package one edition of an unsigned build —
# the only place AI Juggler's release keys are used. It runs in the
# `release` environment's sign job, which builds nothing: it runs Apple's
# tools, the pinned prebuilt tauri-cli (`signer sign`) and this
# repository's scripts, never a dependency's code.
#
#   sign_macos.sh UNSIGNED_TAR OUT_DIR
#
# UNSIGNED_TAR: the build job's `app.tar` (one unsigned `<Product>.app`).
# OUT_DIR gets `<PREFIX>-<VERSION>-universal.dmg`, `.app.tar.gz` and
# `.app.tar.gz.sig`.
#
# Environment: VERSION, PREFIX, AIJ_UPDATER_PUBKEY, and either
#   REHEARSAL=1 — ad-hoc signature, no notarization, a throwaway updater
#     key (the dry run on a branch: no secret is needed or read); or
#   APPLE_CERTIFICATE (.p12, base64), APPLE_CERTIFICATE_PASSWORD,
#   APPLE_SIGNING_IDENTITY, APPLE_TEAM_ID, TAURI_SIGNING_PRIVATE_KEY,
#   TAURI_SIGNING_PRIVATE_KEY_PASSWORD, and notarization credentials: an
#   App Store Connect API key (APPLE_API_KEY = the .p8's text,
#   APPLE_API_KEY_ID, APPLE_API_ISSUER; preferred) or APPLE_ID and
#   APPLE_PASSWORD (an app-specific password).
#
# Each credential lives in a file under a private temporary folder only
# while it is used, and the temporary keychain is deleted on exit.
set -euo pipefail
# What users install is world-readable; credentials get 077 where written.
umask 022

here="$(cd "$(dirname "$0")" && pwd)"
retry=(python3 "$here/apple_retry.py" --)
# AJ-E2028: hdiutil runs without -quiet (which closes its stdout and
# stderr, so a failure said nothing: the 0.5.2 Nightly's dispatched run
# 46100223190 stopped on `hdi create -quiet` with exit 1 and no reason).
# Its output is kept in a file; on any failure the command, its exit code
# and its stderr (and stdout, if any) are printed before it stops.
#
# Retried: only the exit codes proven to pass on a second try. 16
# (EBUSY): macOS's disk image helper or Spotlight can still hold an image
# just made or detached, as on the 2026-10-21 rehearsal's Nightly edition.
# None other is proven: run 46100223190's exit 1 passed on the scheduled
# run of the same commit, but with its reason hidden it is not known to
# be transient, and the other failed release runs kept on GitHub
# (rehearsals and Nightlies, 2026-10-29 to 2026-11-28) have no hdiutil
# failure. Add a code here only with a real run's log behind it.
hdi_transient=(16)
# AJ-E825: and one message, whatever the exit code: "Resource temporarily
# unavailable" (EAGAIN). 0.5.8's Nightly run 48699963471 (attempt 1, "sign
# nightly", after notarization was Accepted) stopped on `hdiutil convert
# ... -format UDZO` with exit 1 and that stderr; its re-run passed. Exit 1
# with any other stderr still stops at once. Tried at most 3 times.
hdi_transient_message="Resource temporarily unavailable"
hdi_message_tries=3
# hdiutil once, its stdout and stderr kept in "$hdi_dir"; sets hdi_status.
hdi_run() {
  hdi_dir="${work:?}/hdiutil"
  mkdir -p "$hdi_dir"
  hdi_status=0
  hdiutil "$@" >"$hdi_dir/out" 2>"$hdi_dir/err" || hdi_status=$?
}
# What failed: the command, its exit code, what hdiutil said.
hdi_report() {
  local command
  printf -v command ' %q' "$@"
  echo "::error::hdiutil failed (exit $hdi_status): hdiutil$command" >&2
  if [ -s "$hdi_dir/err" ]; then
    sed 's/^/  stderr: /' "$hdi_dir/err" >&2
  else
    echo "  stderr: (empty)" >&2
  fi
  if [ -s "$hdi_dir/out" ]; then sed 's/^/  stdout: /' "$hdi_dir/out" >&2; fi
}
hdi_is_transient() {
  local code
  for code in "${hdi_transient[@]}"; do [ "$1" -eq "$code" ] && return 0; done
  return 1
}
# How many tries this failure gets in all: 5 for a transient code, 3 for
# the transient message, 1 (stop now) for anything else.
hdi_tries() {
  if hdi_is_transient "$hdi_status"; then
    echo 5
  elif grep -qF -- "$hdi_transient_message" "$hdi_dir/err"; then
    echo "$hdi_message_tries"
  else
    echo 1
  fi
}
hdi() {
  local attempt tries
  for attempt in 1 2 3 4 5; do
    hdi_run "$@"
    [ "$hdi_status" -eq 0 ] && return 0
    tries="$(hdi_tries)"
    if [ "$attempt" -ge "$tries" ]; then
      hdi_report "$@"
      return "$hdi_status"
    fi
    echo "hdiutil $1: exit $hdi_status, retried (try $attempt of $tries): $(head -n 1 "$hdi_dir/err")" >&2
    sleep $((attempt * 3))
  done
}
# Detach a mounted image. A busy detach can still finish on its own a
# moment later, so the next try then fails with "not mounted" (the 0.2.0
# rehearsal's Nightly edition): once the mount point is gone, it's done.
# The last try forces it; if that fails too, what hdiutil said is printed.
detach() {
  local mount attempt
  mount="$(cd "$1" && pwd -P)"
  for attempt in 1 2 3 4 5; do
    if [ "$attempt" -lt 5 ]; then
      hdi_run detach "$mount"
    else
      hdi_run detach -force "$mount"
    fi
    [ "$hdi_status" -eq 0 ] && return 0
    mounted "$mount" || return 0
    echo "hdiutil detach: the image is busy (try $attempt of 5, exit $hdi_status)" >&2
    [ "$attempt" -lt 5 ] && sleep $((attempt * 3))
  done
  hdi_report detach -force "$mount"
  return "$hdi_status"
}
mounted() {
  mount | grep -qF " on $1 ("
}

# AJ-E2028 R3: `sign_macos.sh --selftest` runs `hdi` against a stand-in
# hdiutil on PATH (it exits with the codes given in HDI_CODES, one per
# call, and writes HDI_ERR to stderr), with no waits.
if [ "${1:-}" = "--selftest" ]; then
  work="$(mktemp -d "${TMPDIR:-/tmp}/sign-selftest.XXXXXX")"
  trap 'rm -rf -- "$work"' EXIT
  mkdir -p "$work/bin"
  cat >"$work/bin/hdiutil" <<'STANDIN'
#!/usr/bin/env bash
n=$(( $(cat "$HDI_CALLS" 2>/dev/null || echo 0) + 1 ))
echo "$n" >"$HDI_CALLS"
read -r -a codes <<<"$HDI_CODES"
code="${codes[$((n - 1))]:-0}"
[ "$code" -eq 0 ] || echo "$HDI_ERR" >&2
exit "$code"
STANDIN
  chmod 755 "$work/bin/hdiutil"
  failed=0
  # A case: CODES, then what must hold: the status, the calls, and the
  # text the log must (+) or must not (-) hold.
  check() {
    local name="$1" codes="$2" want_status="$3" want_calls="$4"
    shift 4
    local log="$work/$name.log" status=0 calls pattern
    rm -f "$work/calls"
    (
      sleep() { :; }
      PATH="$work/bin:$PATH" HDI_CODES="$codes" HDI_CALLS="$work/calls" \
        HDI_ERR="hdiutil: create failed - ${case_err:-stand-in reason $name}" \
        hdi create -volname "Some Product" -ov "$work/rw.dmg"
    ) 2>"$log" || status=$?
    calls="$(cat "$work/calls")"
    [ "$status" -eq "$want_status" ] || { echo "  $name: status $status, wanted $want_status" >&2; failed=1; }
    [ "$calls" -eq "$want_calls" ] || { echo "  $name: $calls calls, wanted $want_calls" >&2; failed=1; }
    for pattern in "$@"; do
      case "$pattern" in
        +*) grep -qF -- "${pattern#+}" "$log" || { echo "  $name: the log lacks '${pattern#+}'" >&2; sed 's/^/    | /' "$log" >&2; failed=1; } ;;
        -*) ! grep -qF -- "${pattern#-}" "$log" || { echo "  $name: the log has '${pattern#-}'" >&2; failed=1; } ;;
      esac
    done
  }
  # Busy twice, then made: retried, done, no failure line.
  check transient "16 16 0" 0 3 "+exit 16, retried (try 1 of 5): hdiutil: create failed - stand-in reason transient" "+(try 2 of 5)" "-hdiutil failed"
  # Exit 1 (run 46100223190's): stops at once, says the command, the code
  # and the stderr.
  check other "1 0" 1 1 "+hdiutil failed (exit 1): hdiutil create -volname Some\\ Product -ov $work/rw.dmg" "+  stderr: hdiutil: create failed - stand-in reason other" "-retried"
  # Busy every time: five tries, then the same failure line.
  check busy "16 16 16 16 16 16" 16 5 "+(try 4 of 5)" "-(try 5 of 5)" "+hdiutil failed (exit 16): hdiutil create" "+  stderr: hdiutil: create failed - stand-in reason busy"
  # AJ-E825: exit 1 with "Resource temporarily unavailable" (run
  # 48699963471's): retried, then made.
  case_err="Resource temporarily unavailable"
  check eagain "1 0" 0 2 "+exit 1, retried (try 1 of 3): hdiutil: create failed - Resource temporarily unavailable" "-hdiutil failed"
  # The same every time: three tries, then the failure line.
  check eagain-busy "1 1 1 1" 1 3 "+(try 2 of 3)" "-(try 3 of 3)" "+hdiutil failed (exit 1): hdiutil create" "+  stderr: hdiutil: create failed - Resource temporarily unavailable"
  case_err=""
  # Made at once: nothing printed.
  check ok "0" 0 1 "-hdiutil"
  [ "$(cat "$work/ok.log")" = "" ] || { echo "  ok: printed something" >&2; failed=1; }
  if [ "$failed" -eq 0 ]; then echo "sign_macos selftest: ok"; exit 0; fi
  echo "sign_macos selftest: FAILED" >&2; exit 1
fi

tarball="$1"
out="$2"
rehearsal="${REHEARSAL:-}"
: "${VERSION:?}" "${PREFIX:?}"

work="$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/sign.XXXXXX")"
chmod 700 "$work"
keychain=""
cleanup() {
  if [ -n "$keychain" ]; then security delete-keychain "$keychain" 2>/dev/null || true; fi
  rm -rf -- "$work"
}
trap cleanup EXIT

mkdir -p "$out" "$work/app"
tar -xpf "$tarball" -C "$work/app"
apps=("$work"/app/*.app)
[ ${#apps[@]} -eq 1 ] && [ -d "${apps[0]}" ] || { echo "::error::expected one .app in $tarball"; exit 1; }
app="${apps[0]}"
product="$(basename "$app" .app)"
# Everyone may read and run what is installed; nobody else may write it
# (whatever umask the build ran under). Not part of the signature.
chmod -R u+rwX,go+rX,go-w "$app"

# Nothing is signed with --deep: every piece of code is named here and
# signed on its own. The bundle holds the main executable and the helpers
# listed in `helpers` (AJ-E1704: the agent bridge, `juggler-agent`;
# AJ-E3802: the Apple model's, `juggler-apple-ai`; D-131: the local
# model's, `juggler-local-ai`), each in Contents/MacOS; anything else that
# could carry code stops here.
helpers=(juggler-agent juggler-apple-ai juggler-local-ai)
# A helper's entitlements: none, or its own file. The Apple helper runs in
# the App Sandbox with no network (ADR-0033 §4.1). The local model's has
# none: its sandbox is its own deny-by-default profile, applied by the app
# at every start (ADR-0033 §4.2). The app checks each helper's signature and
# team before it runs it (juggler_platform::code_trust).
helper_entitlements() {
  case "$1" in
    juggler-apple-ai) echo "$here/../crates/juggler-app/helpers/juggler-apple-ai.entitlements" ;;
    *) echo "" ;;
  esac
}
main="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleExecutable' "$app/Contents/Info.plist")"
extra="$(find "$app/Contents" -mindepth 1 -maxdepth 1 ! -name MacOS ! -name Resources ! -name Info.plist)"
unexpected=""
while IFS= read -r file; do
  name="$(basename "$file")"
  [ "$name" = "$main" ] && continue
  case " ${helpers[*]} " in
    *" $name "*) ;;
    *) unexpected="$unexpected $name" ;;
  esac
done < <(find "$app/Contents/MacOS" -type f)
if [ -n "$extra" ] || [ -n "$unexpected" ] || [ ! -f "$app/Contents/MacOS/$main" ]; then
  echo "::error::the bundle has code beyond its executable and its named helpers; sign it explicitly first:"
  find "$app/Contents" -maxdepth 2
  exit 1
fi
for helper in "${helpers[@]}"; do
  [ -f "$app/Contents/MacOS/$helper" ] || { echo "::error::the bundle lacks its helper $helper"; exit 1; }
done

# --- credentials -----------------------------------------------------------
if [ -n "$rehearsal" ]; then
  identity="-"
  # A throwaway updater key, made by the same pinned tauri-cli.
  cargo-tauri signer generate --ci -p rehearsal -w "$work/updater.key" -f >/dev/null
  updater_key="$(cat "$work/updater.key")"
  updater_password=rehearsal
  updater_pubkey="$(cat "$work/updater.key.pub")"
else
  : "${APPLE_CERTIFICATE:?}" "${APPLE_CERTIFICATE_PASSWORD:?}" "${APPLE_SIGNING_IDENTITY:?}" \
    "${APPLE_TEAM_ID:?}" "${TAURI_SIGNING_PRIVATE_KEY:?}" "${TAURI_SIGNING_PRIVATE_KEY_PASSWORD:?}" \
    "${AIJ_UPDATER_PUBKEY:?}"
  identity="$APPLE_SIGNING_IDENTITY"
  updater_key="$TAURI_SIGNING_PRIVATE_KEY"
  updater_password="$TAURI_SIGNING_PRIVATE_KEY_PASSWORD"
  updater_pubkey="$AIJ_UPDATER_PUBKEY"

  keychain="$work/signing.keychain-db"
  keychain_password="$(openssl rand -hex 24)"
  # A derived secret GitHub doesn't know: masked in case anything prints it.
  [ -n "${GITHUB_ACTIONS:-}" ] && echo "::add-mask::$keychain_password"
  security create-keychain -p "$keychain_password" "$keychain"
  security set-keychain-settings -lut 21600 "$keychain"
  security unlock-keychain -p "$keychain_password" "$keychain"
  ( umask 077 && printf '%s' "$APPLE_CERTIFICATE" | base64 --decode > "$work/cert.p12" )
  security import "$work/cert.p12" -k "$keychain" -P "$APPLE_CERTIFICATE_PASSWORD" -T /usr/bin/codesign >/dev/null
  rm -f -- "$work/cert.p12"
  security set-key-partition-list -S apple-tool:,apple:,codesign: -s -k "$keychain_password" "$keychain" >/dev/null
  # codesign looks the identity up in the search list.
  existing=()
  while IFS= read -r line; do existing+=("$(echo "$line" | tr -d ' "')"); done < <(security list-keychains -d user)
  security list-keychains -d user -s "$keychain" "${existing[@]}"

  if [ -n "${APPLE_API_KEY:-}" ]; then
    : "${APPLE_API_KEY_ID:?}" "${APPLE_API_ISSUER:?}"
    ( umask 077 && printf '%s' "$APPLE_API_KEY" > "$work/notary.p8" )
    notary=(--key "$work/notary.p8" --key-id "$APPLE_API_KEY_ID" --issuer "$APPLE_API_ISSUER")
  else
    : "${APPLE_ID:?}" "${APPLE_PASSWORD:?}"
    notary=(--apple-id "$APPLE_ID" --password "$APPLE_PASSWORD" --team-id "$APPLE_TEAM_ID")
  fi
fi

sign() {
  if [ -n "$rehearsal" ]; then
    codesign --force --options runtime --sign - "$@"
  else
    "${retry[@]}" codesign --force --options runtime --timestamp --keychain "$keychain" --sign "$identity" "$@"
  fi
}

notarize() {
  [ -n "$rehearsal" ] && { echo "rehearsal: not notarizing $(basename "$1")"; return; }
  "${retry[@]}" xcrun notarytool submit "$1" "${notary[@]}" --wait --timeout 90m
}

staple() {
  [ -n "$rehearsal" ] && return
  # A fresh ticket can take a moment to reach Apple's CDN.
  "${retry[@]}" xcrun stapler staple "$1"
}

# --- the app ---------------------------------------------------------------
# Inside out: each helper first (hardened runtime, its own entitlements
# or none), then the app, whose signature seals them.
for helper in "${helpers[@]}"; do
  own="$(helper_entitlements "$helper")"
  with=()
  if [ -n "$own" ]; then with=(--entitlements "$own"); fi
  sign ${with[@]+"${with[@]}"} "$app/Contents/MacOS/$helper"
done
sign "$app"
codesign --verify --strict --verbose=2 "$app"
for helper in "${helpers[@]}"; do
  codesign --verify --strict --verbose=2 "$app/Contents/MacOS/$helper"
  # Each model helper's own check: its entitlements exactly (the Apple
  # helper's sandbox; none for the local one), its identifier, arm64, its
  # symbol rule (no Private Cloud Compute; no network call), the app's team.
  case "$helper" in
    juggler-apple-ai) "$here/build_apple_ai_helper.sh" check "$app/Contents/MacOS/$helper" "$app" ;;
    juggler-local-ai) "$here/build_local_ai_helper.sh" check "$app/Contents/MacOS/$helper" "$app" ;;
    *)
      if [ -n "$(codesign -d --entitlements - --xml "$app/Contents/MacOS/$helper" 2>/dev/null || true)" ]; then
        echo "::error::the helper $helper carries entitlements"
        exit 1
      fi
      ;;
  esac
done
# Release builds carry no entitlements: no get-task-allow and no hardened
# runtime exception (SECURITY-GUIDELINES C8).
entitlements="$(codesign -d --entitlements - --xml "$app" 2>/dev/null || true)"
if printf '%s' "$entitlements" | grep -Eq 'get-task-allow|com\.apple\.security\.cs\.'; then
  echo "::error::the app carries a debugging or runtime-exception entitlement"
  exit 1
fi
if [ -z "$rehearsal" ]; then
  for code in "$app" "${helpers[@]/#/$app/Contents/MacOS/}"; do
    codesign -dvv "$code" 2>&1 | grep -q 'flags=.*runtime' || { echo "::error::no hardened runtime: $code"; exit 1; }
  done
fi
ditto -c -k --keepParent "$app" "$work/notarize.zip"
notarize "$work/notarize.zip"
staple "$app"

# --- the updater archive (as tauri-bundler makes it: <Product>.app at the
# root, symlinks kept), from the stapled app, signed with the updater key.
archive="$out/${PREFIX}-${VERSION}-universal.app.tar.gz"
( cd "$(dirname "$app")" && COPYFILE_DISABLE=1 tar --no-mac-metadata --no-xattrs -czf "$archive" "$product.app" )
# --app-version binds the signature to this version: the app's updater
# requires it (requireSignedVersion), as `tauri build` used to add it.
TAURI_SIGNING_PRIVATE_KEY="$updater_key" TAURI_SIGNING_PRIVATE_KEY_PASSWORD="$updater_password" \
  cargo-tauri signer sign --app-version "$VERSION" "$archive" >/dev/null
python3 "$here/updater_sig_check.py" "$archive" "$archive.sig" "$updater_pubkey" --version "$VERSION"

# --- the disk image: the app, a link to Applications, the volume icon -----
stage="$work/dmg"
mkdir -p "$stage"
ditto "$app" "$stage/$product.app"
ln -s /Applications "$stage/Applications"
hdi create -volname "$product" -srcfolder "$stage" -fs HFS+ -format UDRW -ov "$work/rw.dmg"
icon="$(find "$app/Contents/Resources" -name '*.icns' -print -quit)"
if [ -n "$icon" ] && [ -x /usr/bin/SetFile ]; then
  mount="$work/mount"
  mkdir -p "$mount"
  hdi attach -nobrowse -mountpoint "$mount" "$work/rw.dmg"
  cp "$icon" "$mount/.VolumeIcon.icns"
  chmod 644 "$mount/.VolumeIcon.icns"
  /usr/bin/SetFile -a C "$mount"
  detach "$mount"
fi
dmg="$out/${PREFIX}-${VERSION}-universal.dmg"
hdi convert "$work/rw.dmg" -format UDZO -o "$dmg" -ov
sign "$dmg"
notarize "$dmg"
staple "$dmg"

# --- verify what users will get ----------------------------------------------
codesign --verify --deep --strict --verbose=2 "$app"
# No test seam ships (SECURITY-GUIDELINES C8): the variables that silence
# or answer dialogs, or start the crash watchdog in a debug build, are
# compiled into debug builds only.
"$here/release_seams_check.sh" "$app"/Contents/MacOS/*
if [ -z "$rehearsal" ]; then
  "${retry[@]}" spctl --assess --type execute --verbose=4 "$app"
  xcrun stapler validate "$app"
  xcrun stapler validate "$dmg"
  "${retry[@]}" spctl --assess --type open --context context:primary-signature --verbose=4 "$dmg"
fi
ls -l "$out"

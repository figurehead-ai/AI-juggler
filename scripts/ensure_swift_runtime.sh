#!/usr/bin/env bash
# CLT-only macOS dev machines: the screencapturekit v11 Swift bridge
# (AJ-E415) references `@rpath/libswift_Concurrency.dylib`, which ships
# with FULL Xcode toolchains only. CI's macOS test jobs run with full
# Xcode and take the same flags (D-199); build-macos compiles but never
# runs the binary. This
# script makes local `cargo test/run` work without Xcode by (a) linking
# the CLT static compat lib and (b) providing a link-time stub for the
# dylib load command — at RUNTIME the OS's shared-cache copy under
# /usr/lib/swift wins (rpath order below), supplying the real Swift
# Concurrency symbols the bridge calls.
# No-op on non-macOS. With a full Xcode selected, only the runtime rpath
# (2026-12-16: after this Mac moved to full Xcode, the empty output left
# every test binary that links the bridge without /usr/lib/swift on its
# rpath; dyld aborted on `@rpath/libswift_Concurrency.dylib` at start).
set -euo pipefail

if [ "$(uname)" != "Darwin" ]; then
    exit 0
fi
# Any full Xcode: /Applications/Xcode.app here, a versioned
# /Applications/Xcode_16.4.app on GitHub's macOS runners (D-199: CI's
# macOS test jobs take these flags too).
if xcode-select -p 2>/dev/null | grep -qE '/Xcode[^/]*\.app(/|$)'; then
    # Xcode links the bridge itself; at run time the OS's copy in the
    # dyld shared cache answers through this rpath.
    echo "RUSTFLAGS=-C link-arg=-Wl,-rpath,/usr/lib/swift"
    exit 0
fi

CLT_SWIFT="/Library/Developer/CommandLineTools/usr/lib/swift/macosx"
if [ ! -f "$CLT_SWIFT/libswiftCompatibility56.a" ]; then
    echo "ensure_swift_runtime: CLT swift libs missing at $CLT_SWIFT" >&2
    exit 0
fi

# One place per user, never per checkout: the stub's folder is in the
# flags, and flags that differ per worktree make cargo build its own copy
# of every crate for each one in a shared CARGO_TARGET_DIR (2026-10-26:
# 56 GB, and a `target/` in every worktree).
STUB_DIR="${AIJ_SWIFT_STUB_DIR:-$HOME/Library/Caches/AIJuggler-dev/swift-stub}"
mkdir -p "$STUB_DIR"
STUB="$STUB_DIR/libswift_Concurrency.dylib"
if [ ! -f "$STUB" ]; then
    # An empty dylib with the expected install name: the bridge loads
    # it but binds none of its symbols.
    echo "" | clang -dynamiclib -o "$STUB" \
        -install_name @rpath/libswift_Concurrency.dylib -x c -
fi

# rpath ORDER is load-bearing (AJ-E415 real-capture fix): /usr/lib/swift
# comes FIRST — the OS provides libswift_Concurrency.dylib from the dyld
# shared cache even without a file on disk (verified: dlopen +
# swift_task_create resolve). The empty stub stays as a
# LINK-time satisfier only; at runtime the OS runtime wins, so the
# bridge's _swift_task_* calls land on real symbols instead of NULL.
# Exported by callers via $(scripts/ensure_swift_runtime.sh).
echo "RUSTFLAGS=-C link-arg=-L$CLT_SWIFT -C link-arg=-lswiftCompatibility56 -C link-arg=-Wl,-rpath,/usr/lib/swift -C link-arg=-Wl,-rpath,$STUB_DIR"

#!/usr/bin/env bash
# Runs the project's checks, the same way locally and in CI.
#
#   scripts/ci.sh        quick checks: fmt, clippy (player and dev builds),
#                        tests, and a compile check for the web target
#   scripts/ci.sh web    the full size-tuned web build (scripts/build-web.sh)
#
# Stops at the first failing check, names it and exits non-zero. Every build
# uses Cargo.lock as committed (--locked): a stale lockfile fails.
set -euo pipefail

cd "$(dirname "$0")/.."

step() {
    local name=$1
    shift
    echo "==> $name"
    if ! "$@"; then
        echo "FAILED: $name" >&2
        exit 1
    fi
}

web_output_complete() {
    local file missing=0
    for file in index.html mineswept.js mineswept_bg.wasm; do
        if [[ ! -s target/web/$file ]]; then
            echo "missing target/web/$file" >&2
            missing=1
        fi
    done
    return "$missing"
}

case "${1:-check}" in
check)
    step "fmt" cargo fmt --all --check
    step "clippy (player)" cargo clippy --locked --workspace --all-targets -- -D warnings
    step "clippy (dev)" cargo clippy --locked --workspace --all-targets --features mineswept-app/dev -- -D warnings
    step "test" cargo test --locked --workspace --features mineswept-app/dev
    step "wasm check" cargo check --locked --target wasm32-unknown-unknown -p mineswept-app
    ;;
web)
    step "web build" scripts/build-web.sh
    step "web output" web_output_complete
    ;;
*)
    echo "usage: $0 [check|web]" >&2
    exit 2
    ;;
esac

echo "all checks passed"

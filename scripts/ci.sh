#!/usr/bin/env bash
# Runs the project's checks, the same way locally and in CI.
#
#   scripts/ci.sh        every quick check: lint, test, and a compile check
#                        for the web target
#   scripts/ci.sh lint   fmt and clippy (player and dev builds)
#   scripts/ci.sh test   all tests, with the dev feature
#   scripts/ci.sh web    a playable web build with the quick `web-preview`
#                        profile (scripts/build-web.sh web-preview)
#
# CI runs lint, test and web as parallel jobs; the web build covers the
# compile check for the web target. Clippy and tests use the `ci` profile
# (dependencies unoptimised, no debuginfo), which builds far faster than dev.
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

lint() {
    step "fmt" cargo fmt --all --check
    step "clippy (player)" cargo clippy --locked --profile ci --workspace --all-targets -- -D warnings
    step "clippy (dev)" cargo clippy --locked --profile ci --workspace --all-targets --features mineswept-app/dev -- -D warnings
}

tests() {
    step "test" cargo test --locked --profile ci --workspace --features mineswept-app/dev
}

case "${1:-check}" in
check)
    lint
    tests
    step "wasm check" cargo check --locked --profile ci --target wasm32-unknown-unknown -p mineswept-app
    ;;
lint)
    lint
    ;;
test)
    tests
    ;;
web)
    step "web build" scripts/build-web.sh web-preview
    step "web output" web_output_complete
    ;;
*)
    echo "usage: $0 [check|lint|test|web]" >&2
    exit 2
    ;;
esac

echo "all checks passed"

#!/usr/bin/env bash
# Builds the browser version of Mineswept into target/web/.
#
#   scripts/build-web.sh                size-tuned build (`web` profile)
#   scripts/build-web.sh web-preview    quick, larger build, as CI uses
#
# Needs the wasm32 target (`rustup target add wasm32-unknown-unknown`) and
# wasm-bindgen-cli at the same version as the wasm-bindgen crate in Cargo.lock.
# Serve the output with any static file server, for example:
#   python3 -m http.server --directory target/web 8000
set -euo pipefail

cd "$(dirname "$0")/.."
out=target/web
target=wasm32-unknown-unknown
profile=${1:-web}

locked=$(grep -A1 '^name = "wasm-bindgen"$' Cargo.lock | sed -n 's/^version = "\(.*\)"$/\1/p')
installed=$(wasm-bindgen --version 2>/dev/null | awk '{print $2}' || true)
if [[ -z "$installed" ]]; then
    echo "wasm-bindgen not found; install it with: cargo install wasm-bindgen-cli --version $locked" >&2
    exit 1
fi
if [[ "$installed" != "$locked" ]]; then
    echo "wasm-bindgen $installed does not match $locked in Cargo.lock;" >&2
    echo "install it with: cargo install wasm-bindgen-cli --version $locked" >&2
    exit 1
fi

cargo build --locked --profile "$profile" --target "$target" -p mineswept-app

rm -rf "$out"
wasm-bindgen --target web --no-typescript \
    --remove-name-section --remove-producers-section \
    --out-dir "$out" --out-name mineswept \
    "target/$target/$profile/mineswept-app.wasm"

cat > "$out/index.html" <<'HTML'
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <title>Mineswept</title>
  <style>
    /* The canvas fills the page; the game fits the board inside it. */
    html, body { margin: 0; width: 100%; height: 100%; overflow: hidden; background: #171a21; }
    canvas { display: block; width: 100%; height: 100%; outline: none; }
  </style>
</head>
<body>
  <script type="module">
    import init from "./mineswept.js";
    init().catch((error) => {
      // Bevy hands control to the browser's event loop by throwing; that is not a failure.
      if (!String(error).includes("Using exceptions for control flow")) throw error;
    });
  </script>
</body>
</html>
HTML

ls -lh "$out"

#!/usr/bin/env bash
# Builds the wasm and assembles the static site in web/.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/hearthpile.wasm web/
REG="${CARGO_HOME:-$HOME/.cargo}/registry/src"
GL=$(ls -d "$REG"/*/miniquad-0.4.11/js/gl.js | head -1)
SND=$(ls -d "$REG"/*/quad-snd-0.2.*/js/audio.js | sort | tail -1)
{
  cat "$GL"
  echo "(function () {"
  cat "$SND"
  echo "}());"
} > web/mq_js_bundle.js
ls -la web

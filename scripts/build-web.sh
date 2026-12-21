#!/usr/bin/env sh
set -eu
cd "$(dirname "$0")/.."
cargo build --locked --release --target wasm32-unknown-unknown --lib
mkdir -p dist
cp web/index.html web/style.css web/app.js web/audio-worklet.js dist/
cp target/wasm32-unknown-unknown/release/drag_engine.wasm dist/
touch dist/.nojekyll

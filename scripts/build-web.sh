#!/usr/bin/env sh
set -eu
cd "$(dirname "$0")/.."
cargo build --locked --release --target wasm32-unknown-unknown --lib
mkdir -p dist
cp web/index.html web/style.css web/app.js web/audio-worklet.js dist/
cp target/wasm32-unknown-unknown/release/drag_engine.wasm dist/
touch dist/.nojekyll
cp web/f.html web/f-app.js web/f-saves.js web/f-dyno.js web/f-style.css dist/
node scripts/build-civic-kit.mjs
node scripts/build-parts-kit.mjs
node scripts/build-f-offline.mjs

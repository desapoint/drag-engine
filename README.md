# Drag Engine

A standalone Rust game engine for a drag-racing incremental roguelike, plus a small playable browser cockpit. It is separate from DragLab and the live Redline Relay site.

## Play

```sh
rustup target add wasm32-unknown-unknown
sh scripts/build-web.sh
python3 -m http.server 8000 --directory dist
```

Open http://localhost:8000. Enable sound if wanted. Stage, launch on green, and shift in the yellow band with the main button or Space (when focus is outside an interactive control). Choose one reward after a win: a fitted part, extra permanent chips, or an eligible reroll refill. Four districts, 24 rounds, and seeded one-race forks within the same ladder. A loss resets the next run to rival one and removes run-only parts; chips and garage ranks carry over. Browser storage retains the draft and fork checkpoints; reloading a partially driven race restarts that race. Save export/import is explicit and versioned; there is no cloud sync.

## Native engine and audit tools

```sh
cargo test --locked
cargo run --locked -- check
cargo run --locked --release -- bench 48
cargo run --locked -- wav 0 i4-3000.wav
cargo run --locked -- wav 1 v8-1500.wav
```

The library uses only Rust std. Core physics advances at 120 Hz and never reads the device clock. Call `Race::step` with an action for each simulation tick; seed + build + actions reproduce the pass. The browser uses a fixed-step accumulator instead of tying race speed to render rate, and pauses while hidden. Very large foreground stalls pause instead of forcing catch-up. The browser does not yet export exact race replays; pass replay is a core API behavior tested by the bench and unit tests.

Audio is synthesized by Rust from RPM, load, slip, and race events. Crank phase times the impulses; physical firing routes, runner travel delays, and intake/boost change the spectrum without a fixed car-name EQ. The I4 and cross-plane V8 engine modes are exposed in the cockpit. Wankel and 2-stroke are DSP fixtures, not selectable career cars. The matched WAVs both have 100 pulses/s. They are real synthesis, no bundled reference recordings. Timing and spectrum differences are tested; perceptual likeness has not been validated across cars or speakers.

## Hosting and platforms

The browser adapter is static and uses relative URLs, so GitHub Pages can serve it under a project path without a server. Select **Settings → Pages → Source → GitHub Actions**, then run **Web build and Pages** from Actions. This produces a static artifact; only a manual dispatch deploys. The host can be replaced by serving the same `dist/` on any HTTPS static host. WebAssembly and AudioWorklet are served from the same origin.

The native build provides the Rust library and command-line checks/WAVs. The portable CI definition covers Windows, macOS, Linux and Android core compilation. A packaged native graphical cockpit and Android APK are not part of this first slice. No live service, package registry or account is required to play the web build once served.

## Layout

- `src/race.rs`: fixed-step race, timing tree, shift window, opponent pace and timing slip.
- `src/progression.rs`: career data, seeded forks, run-only rewards and portable saves.
- `src/audio.rs`: platform-independent procedural audio and tests.
- `src/bridge.rs`: small number-based Wasm adapter; `web/` is only UI, I/O and rendering.
- `tests/web-smoke.mjs`: tests the compiled Wasm ABI, including save recovery and actual PCM output.

## Local Civic EK quarter-mile and exhaust A/B

```sh
cargo run --locked --release -- civic-ab ./civic-ab-output
```

This runs a repeatable, 120 Hz quarter-mile pass with a scripted reference driver and
an EK-inspired naturally aspirated I4 fixture. The mass/drive approximation, engine
dimensions, and exhaust dimensions are prototype values, not measurements of a
particular real trim. The same RPM, load, gear, and event trace drives both 48 kHz
renders. A is a more damped factory-style exhaust; B is a less damped setup.
Only the exhaust's length, reflection, filtering, and transmission change. It is an
isolated engine/exhaust comparison, not a full race mix or a power-gain claim.

The output contains two separate WAV files, an A-then-B WAV (one-second separator),
and the common telemetry CSV. This native test does not add a Civic to the browser
career or implement a championship, vehicle art, rank thresholds, or final balance.

The first-release F rules are being built separately from the older browser career.
The new Rust controller validates a five- or six-stage tree with two forks, tracks
ordinary defeat vs. a championship setback, and scores one four-driver round robin
with two qualifying places. A genuine unresolved tie is exposed, not silently
decided by driver ID. The vehicle ranking API uses caller-supplied thresholds:
no rank thresholds, parts prices, or UI integration are final in this revision.

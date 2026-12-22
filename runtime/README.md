# Drag Engine: shared Rust runtime, milestone 1

This branch is the migration, not a full playable replacement. Main and the current GitHub Pages game remain intact.

## Architecture
The Rust application owns layout, rendering commands, navigation, save metadata, animation, and connection to the existing Rust simulation. wgpu/winit provide GPU/window backends via eframe; egui is used for GPU paint batching, font rendering, text entry, and input plumbing only. The visual design uses custom Rust scene geometry and timelines, not HTML/CSS widgets. Browser builds compile the same code to WebAssembly; a single canvas and generated wasm-bindgen glue are the only web shell. Native builds are directly executable, without Electron, WebView, browser, or installed Rust. WebGL2 is enabled as a fallback to WebGPU.

The title scene reuses the original car assets (authored panel mask, separate rotating rim/rotor and stationary caliper, no logos), gradient background, fixed hitboxes, eased sweep and entrance. The reference aspect ratio is 1920×1080; the same layout fits other resolutions uniformly. New/load save views support temporary preview slots, seed copy, default name, independent assists, difficulty and explicit deletion. Creating/loading starts the existing Rust core with the selected seed and configuration and displays actual initial garage values.

**Not yet migrated:** full garage/workshop, map, racing, dyno, audio, controller navigation, and run persistence/event history. Preview saves are separate from legacy game saves; they persist initial settings only. No progress claims or gameplay changes. Continue to play the legacy Pages build until parity is complete.

## Build
- Windows/Linux: `cargo run --manifest-path runtime/Cargo.toml --locked --release`.
- Web: build with `--target wasm32-unknown-unknown --lib`, invoke the matching locked wasm-bindgen CLI with `--target no-modules`, then use `runtime/web/bundle.py` to produce a self-contained offline HTML. See branch workflow for exact commands.
- CI: Rust runtime preview workflow produces a native Windows .exe + portable ZIP and browser bundle. Download the artifacts from a successful workflow run; unzip the portable build and double-click the EXE. Open Drag-Engine-Rust-Offline.html for offline web testing.

## Next milestones and acceptance
1. Verify native and WASM menu visuals at 1920×1080, input modes, save creation/reload, screen resize; align the approved menu animation timings. Use fixed logical scene design and transformed hitboxes.
2. Port garage and map using same authoritative core API, save event replay and layered sprite renderer. Test against current v9 exact seeded progression.
3. Port race HUD, staging, finish/runoff, cards/draft, championships, dyno and audio, matching original core telemetry and timing. Add gamepad, remapping and per-platform audio/storage adapters.
4. Regression across desktop and WASM: deterministic fixed-step tick/sequence, saved route, rank, repairs, inventory, card effects, audio parity, frame timing, focus/resize. Test a complete F/E alpha; then switch Pages and Windows builds only when user approves.
5. Finish remaining F–S release milestones from GDD. No premature claim of full port.

Font: Barlow Condensed Bold Italic, SIL Open Font License (included).

## Asset and platform parity requirement

Both targets use the same embedded, licensed font bytes, original car body,
paint mask, separate wheel, rotor and caliper assets, and Rust drawing code.
Future vehicle/UI textures and synthesized audio resources must be packaged
with the build; no system-font dependency or remote resource download.
The Windows and Web preview jobs publish build artifacts independently of
the parity checks (a headless runner can lack usable graphics support).

Visual acceptance is a separate test: the native executable can capture
its own actual GPU framebuffer via `--capture-parity title output.png`
or `--capture-parity create output.png`. The offline Web build accepts
`?parity=title` or `?parity=create`; these run the same Rust fixture with
seed 450, no saved progress, no hover, and settled animation. Test fixtures
do not write player saves. The CI jobs capture each at exactly 1920x1080 and
compare RGB pixels without resizing. Report mean difference, changed pixel
fraction, worst local tile, and diff images; the initial tolerance is for
minor GPU antialiasing only. No claim of platform parity until both real
captures and comparison succeed. Extend this to every migrated screen and
deterministic input/gameplay traces; game logic and seeded results must match
exactly.

# Drag Engine: shared Rust runtime (F/E alpha migration)

This branch migrates the existing playable F/E alpha into one Rust runtime. Main and the current GitHub Pages game remain intact until the final acceptance checks and user approval.

## Architecture
The Rust application owns layout, rendering commands, navigation, save metadata, animation, and connection to the existing Rust simulation. wgpu/winit provide GPU/window backends via eframe; egui is used for GPU paint batching, font rendering, text entry, and input plumbing only. The visual design uses custom Rust scene geometry and timelines, not HTML/CSS widgets. Browser builds compile the same code to WebAssembly; a single canvas and generated wasm-bindgen glue are the only web shell. Native builds are directly executable, without Electron, WebView, browser, or installed Rust. WebGL2 is enabled as a fallback to WebGPU.

The title scene reuses the original car assets (authored panel mask, separate rotating rim/rotor and stationary caliper, no logos), gradient background, fixed hitboxes, eased sweep and entrance. The reference aspect ratio is 1920×1080; the same layout fits other resolutions uniformly. New/load save views support persistent slots, seed copy, default name, independent assists, difficulty and explicit deletion. Creating/loading starts the existing Rust core with the selected seed and configuration or replays the slot’s original event journal. Compatible alpha v9 saves can be imported on Web; incompatible prior rules cannot launch.

**Current scope:** title and save flow, full existing garage/paint/diagnostic/maintenance, map and seeded progression, actual race and cards, dyno, parts/market/deliveries, championship F/E, settings, shared audio, keyboard and controller navigation, and persistent action/tick journals. The original simulation is unchanged. Full F→S release, online services and future GDD-only systems are not part of this migration. The official 25-screen Windows/Web comparison and the fresh F/E offline UI journey passed. The final CI regression and Windows physical audio/controller and user visual review are separate acceptance gates. The live Pages game is still the legacy alpha. See PARITY.md for evidence and remaining gaps.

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

## Migration landmarks (continuing until the existing Alpha scope is complete)

Do not change or optimize physics, simulation, audio DSP, gameplay rules,
ranking, economy, or balancing during this migration. Only the UI/rendering
implementation may be optimized. Port the same existing behavior, rerun
deterministic core parity checks, and keep main/Pages playable.

- M1: title, new/load save, exact input alignment and shared asset embedding.
- M2: garage hub, vehicle selection, real eight-panel paint, inspection and
  maintenance actions, fixed right-hand detail scrolling, seeded map
  visualization and route animation. The preview event journal persists
  successful actions and separate paint state; old preview metadata remains
  readable. The map uses core links and rules, including mystery tiles and
  rank restriction. Race entry was added in M3.
- M3: actual track entry, controls, fixed-rate core tick, existing race HUD,
  cockpit, timing lights, sound adapter, result sheet and rewards, repeatable
  route/championship loop. No replacement of the race simulation.
- M4: remaining garage tabs (dyno, parts), market, championship, settings,
  all existing inventory/maintenance/repair/shift/launch controls and save
  parity. Preserve the approved UI screens as visual reference.
- M5: complete actual F/E loop across native and WASM, gamepad and keyboard
  navigation, versioned build artifacts, 1080p and resize capture tests,
  deterministic state/save/elapsed traces and audio behavior. Only then
  seek user validation for replacing the old frontend.

Rendering-only optimization at M2: decode the body and material mask once
rather than twice at startup, precompute per-pixel light and panel index,
reuse the same material for all eight-panel paints, no texture upload if
the selected palette is unchanged, bound the LRU cache to 16 body textures,
reuse existing rotor/caliper/rim textures, and omit an occluded background
pass on opaque Garage/Map scenes. The prior title/stock pixel algorithm is
compared byte-for-byte in tests. Route snapshots are reused (Arc) until an
authoritative state change. Bench actual timing before claiming speedup;
this is a reduction in work and uploads, not a measured FPS claim.

### M3a: race entry and first playable race presentation

The route selection now invokes the canonical action to begin the pass, after
the route-car animation. The race view uses the actual existing session at
120 Hz, original W/up/digit throttle and E/Space stage/shift controls,
canonical timing and player runoff samples, and the existing rival
presentation-only coast integration. The original cockpit, rim, horizon,
grandstand, start island and asphalt visual assets are embedded and rasterized
once; wheel layers still use the shared sprite renderer. Results, loss/retry
and card selection/ban/reroll call the existing engine. Event replay tests
check an entire pass against the same core after restoration.

This is M3a, not the completed race interface. Remaining M3b: match all
approved track and timing-board details (seven-segment display, tire smoke,
suspension presentation, changing race gaps, paper animation, complete reward
art/preview/stat treatments), native/Web procedural audio adapter and tree cues
using unchanged existing DSP, complete controller and focus/leave/resume
behavior and test a full race-to-next-rival loop. No gameplay changes
or non-rendering optimization. M4 and M5 remain as above.

### M3b: race visuals, timing slip and reward interactions

Shared Rust painter now uses the original race car layers with stationary
calipers, roll angle, visual-only suspension/weight transfer and front-axle
slip smoke for the Civic. The repeated road uses one cached opaque texture
and tinted perspective mesh, and parallax uses repeating UVs rather than
duplicated draw calls. The texture is reconstructed from the existing road,
stone and deterministic aggregate art, not a new racing surface model.
Timing gap display, seven-segment finish board, restored finish presentation,
paper tear variants, timed reveal, both lanes' actual timing slip, fixed
2:3 reward cards, hover/focus scale, upward blocking animation, layout
reflow and full before/after stat sheet are now Rust presentation. A valid
loss displays its timing slip before the loss dialog; foul goes straight
to loss. A browser test restores a real existing-core seed-450 journal,
checks the receipt and draft and confirms block 15 then choose 11 persist
as canonical actions. The existing core tests were unchanged. Both UI-only
suspension and timing-gap interpolation have tests.

Remaining visual parity differences are tracked, not called pixel-identical.
The start light/art, controls and settings, sound output adapter, track
gravel treatment, other game scenes and native framebuffer verification
still need completion. No changes to engine physics, sound generation,
simulation, or gameplay optimization.


### M3c: sound-output transport and remaining race presentation

The original Rust engine/exhaust/tire DSP is unchanged. Web uses the existing
AudioWorklet device adapter with separate compiled core module embedded in
the offline HTML; Rust owns setup, master gain, mix, start cues and live
telemetry. Windows uses CPAL output with the same Rust Audio renderer, stock
or freer-flow constants (public visibility only), same 560/980 Hz tree cue
envelopes and 12 ms gain time constant. The adapter has bit-exact PCM tests
against the original DSP for a fixed telemetry stream. Browser test confirmed
one running worklet, three amber cues + green, nonzero real audio samples,
persisted independent volume sliders, and no processor errors. Windows
target type-check passes; physical playback is not yet verified. Added
canonical shutdown/gravel presentation, seeded rubber marks, fitted lamps
and two-step display, and A1 light visual refinements. No gameplay or DSP
optimization. See PARITY.md for the functional ledger and the user-requested
global visual standardization pass after all features are ported.


### M4a: championship and workshop tuning

Championship F/E entry, standings, heat/resume, post-race return to the
championship, pit time, available tire/fluid pit work, complete repair kit
and rank advance now run through the existing session action codes. No
new scoring/tie-break/eligibility logic. The canonical seed-450 fixture
wins all three F heats, qualifies first with three points, and opens the E
tree (verified with the actual original-core event journal and browser UI).
The maintenance tuning pane exposes the existing 2-step and sound-only
exhaust selection without new gameplay. Remaining live multi-heat,
failure/tie, E and pit action end-to-end tests are tracked in PARITY.md.


### M4b: live dyno and independent display settings

Original fixed-step 240 Hz bench algorithm ported line for line: untouched
third-gear wheel-torque bridge, roller radius/inertia, smooth spin-up
and coast, body suspension, independent driven axle rotation, and
forecast fixed chart maxima. Against existing legacy JS/WASM seed 450:
1246 pull ticks, 157 samples, 123.293984 hp and 142.712193 N·m peak,
3871 coast ticks back to 828 rpm, within floating-point tolerance; tests
also validate tangent geometry and rear/front/AWD axle masks. The actual
WASM preview emitted idle, pull and coast audio (489 telemetry frames),
showed the completed chart/hover, and left the save journal unchanged.
Existing garage backdrop rasterized once; dynamic rig uses actual manifest.
User-approved unit choices are independent, persisted, used in speed/distance,
timing slip, and dyno chart/tooltip; compact gauge placement available.
The original core advertises no optional boost instrument; preference is
retained without fabricated sensor data. Visual standardization remains
for the final global review; no physics/DSP/economy optimizations.


### M4c: market, inventory, confirmation and session continuity

Ported the original market/parts lists, categories, installed/reserve
and compatible/new/used filters, finite listings, deliveries, original
part illustrations, health disclosure, before/after specifications and
transaction confirmation. Actions use the same core opcodes and reject
a changed listing at confirmation. Browser seed 123 bought a 53%-health
brake for 13 credits, fitted ID 5, retained the removed ID 2, and
persisted the event journal; a core-journal test also resold the old brake
and verified all identities after restoring. Original parts artwork is
embedded from the existing WebP assets. Main/local save resume, locked
difficulty/assistance summary and new-run seed/reset control verified in the offline browser (resume preserved action journal, resetting seed reset the journal and retained locked difficulty). Visual
alignment and remaining corner cases are tracked in PARITY.md. No changes
to prices, allocation, part behavior or physics.

### M5: shared input, save rules and actual native framebuffer checks

Keyboard and standard controller navigation now cover enabled visible controls,
including dialog focus, map, garage and reward cards. Web Gamepad and native
Windows XInput share the analog trigger/edge model; the neutral gate prevents
an already-held trigger or button from launching after opening a race. The
browser smoke uses synthetic standard Gamepad events, not a physical device.
Alpha saves carry explicit rules version 9; incompatible saves cannot be
opened but can be explicitly deleted, and modern compatible browser journals
can be loaded without retaining obsolete simulation rules. Garage maintenance
and diagnosis retain symptom-first information, test methods, measured results,
stock and delivery status and inventory access. Shared simulation, DSP, prices
and rules have not been optimized or changed.

`--capture-offscreen SCENE OUTPUT.png` runs the actual native Rust UI and WGPU
renderer without a window. The comparison uses identical 1920×1080 fixtures
(title, save screens, garage/paint/dyno/diagnostic/maintenance/parts, market,
championship, settings, map, race, receipt and card draft). Software rendering
is evidence of native/Web consistency, not evidence of physical Windows hardware
or of visual parity against the previously approved HTML alpha. Those are
separate checks; legacy visual baseline capture is provided by
`runtime/tests/capture-legacy.cjs`.

M5 full F/E fixture: canonical journal replay passed native tests; browser
completed the last E heat with an identical journal and then advanced via
the actual championship results interface. Version isolation/deletion and
the session reset tests passed. All 16 Linux native WGPU / offline WASM
1080p fixtures passed the strict pixel gate before M6 visual changes.

### M6a: presentation-only batching and standardization

Four immutable 192×192 mechanical sprites are packed in a padded 392×392
atlas, without merging body/wheel/caliper motion. Native screenshot
comparisons before/after showed exactly identical race pixels and at most
one 8-bit level on 8–14 pixels in title/garage/dyno; mesh/vertex geometry
did not change. Texture binding transitions dropped from 30 to 20 in the
race fixture; no FPS claim is made. Source and edge texels are unit-tested.
The shared navigation icons, title sweep, Momentum save rows,
embedded widened title font, paint grid and transition layout restore the
already-approved styling with no simulation, DSP, economy or rules changes.
See PARITY.md for the remaining global review.

Windows now explicitly enables WGPU D3D12 in addition to Vulkan. The locked
gpu-allocator dependency must use windows 0.58 (same as wgpu-hal) rather
than CPAL's unrelated 0.54 dependency; the Windows GNU target check verifies
the corrected graph. The official Windows CI build and framebuffer run are
the separate runtime acceptance steps.

### M6b: workshop layout restored

Diagnostic controls occupy the main left area with observed/confirmed
findings on the fixed right. Maintenance has the full parts table and
recovery/tuning visible simultaneously. The browser witness exercises
diagnostic, limiter slider, exhaust, brake measurement and inventory
navigation through actual controls. The original core action journal
is preserved; no new physics or tuning rules. Four changed 1080p
native/WASM captures matched within the existing strict gate.

### M7: race and reward presentation

Both original cockpit layouts, the race staging prompt/HUD, seeded
printed slip and card draft motion now share the Rust renderer. Keyboard
and controller can navigate the reward tools or cards without pointer
movement. The new browser edge smoke covers genuine core journals for
loss/reset, mystery claim, complete pit kit, fluid, and interruption
and resumption. See PARITY.md for measured platform comparisons.

### M8.1/M8.2 review build and M10 fresh journey

Actual Windows/Web 25-scene 1080p parity and a fresh seven-race F/E
UI journey with 29 exact canonical journal groups passed. See PARITY.md
for measurements, reproducible offline test command and scope. The
M8.2 controller smoke change is test-only. Main and Pages are unchanged
until final user approval.

### M18: final approved legacy feature parity

Jason confirmed the compact dashboard was voluntarily removed and requested no reduced-motion accessibility mode. The classic cockpit is the only layout. Auxiliary boost, fuel and coolant gauges appear only when the core advertises a corresponding sensor and provides a finite reading; boost uses its independent display units. No current Civic sensor is invented. The synthetic parity fixture is strictly isolated from actual play.

Audio initialization and output errors show a recoverable status on Settings and Dyno, with start cues retained when the browser's engine worklet alone fails. Save writes now have explicit success/failure feedback: checked localStorage writes on Web, atomic journal replacement in the native application data directory with the existing legacy storage read fallback. No schema or replay changes. An unreadable journal must never be overwritten; a failed write leaves progress in memory with an explicit warning and retry in Settings.

### M19: driver progression (gameplay-dev, alpha rules v10)

The new save has a locked meta-progression choice (off by default). Four independent driver XP totals are earned from accepted driving inputs after a valid finish, regardless of win/loss. Manual launch uses the measured reaction (10/5/0 at 150/300ms); shifts use ±3%/±7% of the current car/gear's model target, averaged per pass rather than multiplied by the number of ratios. An enabled assist awards 5 XP once per valid pass only if it actually operated; fouls award nothing. Throttle and workshop expertise are not yet scored. The existing level-zero assist timing remains unchanged; configurable level thresholds 50/150/300 improve delay/jitter and approach the current model's clean-window shift target. No secret manual correction. The driver tab and post-pass XP feedback show real core progress.

XP is derived from the deterministic action journal on every reload, never awarded a second time by visiting the results. Meta mode snapshots the current earned XP as the next run's initial baseline; no-meta mode resets it. Gameplay timing changes after levels rise, so explicit v9 and older saves remain non-playable and individually deletable; fresh schema-v10 saves start from zero. The old web journal is not replayed under new rules. No permanent currency or upgrade shop is added in this slice. Main remains on the validated Rust F/E alpha while gameplay-dev evolves.

### M20: Phase 1 campaign completion (gameplay-dev, alpha rules v11)

The core now supports all seven ranks, a separately frozen tree per unlocked rank, rank-skipping eligibility, and seed-selected Auto routes (70% highest unlocked rank; remaining draws among lower ranks). The highest rank cannot be forced manually. F/E opponents and the original journal remain valid; the later ranks use centralized provisional parameters in `src/campaign.rs`. Five workshop assemblies extend the existing two starter configurations to D–S without adding a large card pool or claiming OEM-specific powertrains. A package consumes credits and a workshop service interval, preserves wear and independently fitted parts, and is rated by the existing healthy reference pass. These temporary assemblies are not a replacement for the future full parts/vehicle catalogue.

Final admission requires the S championship medal and an S-rated car. The duel has a fixed seed, track and rival at each difficulty, two wins or two losses, no third pass when decided in two. Pits retain the existing short service window. Neither ordinary championships nor routes grant the final win. Local history stores every ended or restarted attempt, the initial skill baseline, seed, rules version, settings, elapsed wall time, full accepted action journal and readable chronological trace. Only successful timed attempts qualify for the selected rules version in the local leaderboard. No server or anti-tamper claim. Deleting a save hides the slot and preserves existing completed records provisionally, pending the owner's final policy. Retry requests use the current save's locked rules and acquired progression after the usual reset confirmation. Fresh v11 save required; v10 remains incompatible.

`profile::phase_one_tests::complete_seeded_campaign_through_final` replays the exact known F/E prefix, uses only accepted gameplay actions to finance, buy, install, service and race the five packages, and wins all seven medals and the 2–0 final. The witness contains 83 races (deliberately conservative lower-rank farming), 10 tree rivals, 623 event groups. It demonstrates reachability, not final economic balance or a real player speedrun time. The four additional parity scenes use this actual journal; the record's elapsed time includes a controlled one-hour clock fixture. Balance, additional vehicles, the wider parts economy, and later roguelite content remain separate milestones.

### Mobile touch racing preview (M58)

The Rust/WASM game detects coarse touch-enabled browsers and uses a wide
landscape cockpit (reference Galaxy S24 Ultra 19.5:9). Hold the accelerator
for full throttle; drag down to modulate; release or cancellation returns
to zero. Drag the right lever along the H, through neutral between ratios
and into the next supported forward gear. The current engine's drag race
supports launch and sequential forward changes through fifth, not reverse
or arbitrary downshifts. Automatic assists are independent. Display
preferences include independent round, barrel and ergonomic knob styles
and floor-mounted/suspended accelerator styles; they have no effect on
vehicle performance. The sprites are authored deterministic cel-shaded
3D poses, with reproducible source in art/mobile-controls. Touch input
enters the same journal as the desktop controls. This preview is a mobile
browser build, not an APK; native Android lifecycle and NDK packaging
remain separate work.

### Native Android preview
The Android application is the same Rust/WGPU runtime, hosted by a minimal
NativeActivity (not a WebView). In a Linux build environment with JDK 17,
Android SDK platform 35 / build-tools 35.0.0 and NDK r28c installed, run
`bash runtime/android/build-apk.sh aarch64-linux-android android-out`.
The output is a signed arm64-v8a APK; x86_64 is only for emulator tests.
The package supports Android 8.0+ (API 26) and 16 KiB-aligned libraries.
It uses native landscape immersive display with the camera cutout excluded,
and stores journals and preferences in app-private storage.
The game requires no network permission. Official/signable builds require all
three permanent signing secrets: ANDROID_PREVIEW_KEYSTORE_B64,
ANDROID_PREVIEW_STOREPASS and ANDROID_PREVIEW_KEYPASS. The built APK must
match the pinned public certificate SHA-256. Partial/missing secrets fail
closed; no official release can fall back to an ephemeral signer.
For disposable local development only, explicitly opt in with
`ANDROID_PREVIEW_ALLOW_EPHEMERAL=true bash runtime/android/build-apk.sh aarch64-linux-android android-out`
when no permanent secrets are supplied. Fork PRs without secrets use this
preview exception but cannot publish an official release. Ephemeral APKs are
not compatible for in-place updating; do not use them for retained saves.

### Explicit starter dealer
New-run setup and starter acquisition are separate responsive Rust scenes. A seed deterministically supplies six existing catalogue offers; preview and comparison are read-only. The player must select one offer and explicitly confirm the purchase; Back retains the setup, changed seed clears the choice, and reset/terminal retries use the same dealer. The reserve is exactly the initial budget less the selected offer cost. A failed save transaction rolls back the pending slot; historical journals still restore their saved model IDs. Current power/couple/mass not measured by the pre-run reference are shown as unavailable; ET preview uses the existing engine, not a fabricated stat. No changes to prices, wear, offer-hash rules or simulation. Native capture fixtures: starter, starter-fiche, starter-compare, starter-confirm. Real entry-point browser test: runtime/tests/m96-starter.cjs (desktop and S24).

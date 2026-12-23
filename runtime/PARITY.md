# Native Rust conversion: parity ledger

Source of truth: existing playable F/E alpha on main (5bd33e3b); Game Design Document. The new branch is not a replacement release until functional coverage and visual parity are reviewed. User decision 2026-12-22: finish implementation and then perform a **global UI standardization and visual parity pass**. Do not silently discard features or change existing gameplay. Optimization is confined to UI/rendering with measured equivalence; do not optimize or alter simulation, physics, DSP, progression, economy or balancing.

## Functional landmarks

| Feature | Status in Rust preview | Remaining acceptance |
|---|---|---|
| Title / new / load | Implemented; M6a restored approved styling | Native/WASM 1080p, menu animation, directional input, save creation/deletion and default seed/name covered; physical Windows input remains. |
| Save / replay | Existing seed+action/tick restore, paint journal | Rules version 9 and incompatible deletion ported; compatible v9 browser slots replay, obsolete ones cannot launch (browser tested). Run restart/resume verified; historical run index is not present in the original alpha. |
| Garage overview, vehicles, paint | Implemented and visually reviewed | Known-only health, actual eight paint masks and two Civic configurations; shared masthead, detail clipping and non-16:9 viewport checked. |
| Diagnostic and maintenance | Implemented M5 | Observed symptoms, test method and results, known-only conclusions and maintenance link; brake temperature/readout, stock/due, inventory links, free kit conditions, limiter and exhaust controls. Broader GDD systems (OBD, expert tools) are not present in original alpha. |
| Seeded map | Implemented | Rank restriction, mystery rewards, 1–4 branches, uncrossed lines, seven steps and chosen car animation; audit hover info, all node types, transitions, next tree and rank generation. |
| Race start, input, fixed-step | Implemented keyboard/manual/assist core | Controller standard Gamepad API/XInput, quantized analog gas, keyboard/pad navigation and neutral gate ported; browser synthetic controller validated. Physical Windows controller remains to check; shift cues, early launch, analog throttle and interruption tested in current alpha. |
| Race visuals | Implemented baseline M3b/M3c | Approved A1 light materials, road/gravel, camera, tire marks/contact smoke, true two-lane car/suspension, scoreboard, HUD, classic cockpit, selectable units and conditional auxiliary instruments. Compact alternative deliberately removed by Jason; no reduced-motion mode. Missing/non-finite sensor readings leave the dashboard unchanged. |
| Audio | Native Windows device adapter + WebAudio worklet; shared original Rust DSP | Actual Windows playback/device handling; dyno idle/pull/coast, source/mixer behavior, sound enabled and both sliders persisted. Compare fixed frame PCM, not perceptual guesses. |
| Race results and rewards | Implemented canonical slip/draft/block/choose | M7 result/card visuals and keyboard/pad/block/reroll/loss/reset tests pass; full fresh UI run is an additional witness. |
| Championships F/E | Implemented M4a | Actual F qualification journal replay and E rank unlock; entry/heat and advance smoke tested. Full F→E canonical journal replay and actual final E heat + qualification/continuation through real UI verified in M5. Failed qualification/re-entry and pit kit/fluids tested; exact tie resolution is an unchanged core test (no artificial tie in UI). |
| Dyno | Implemented M4b | Original 240 Hz fixed-step sweep, real FWD Civic bench and generic synthetic axle fit tests; actual idle/pull/coast, graph hover, retained result and no save mutation tested. Global visual rig/material pass and actual RWD/AWD vehicles remain future scope. |
| Fitted parts/inventory/market | Implemented M4c | Original category IDs and artwork, installed/stock/offers/orders, compatibility, condition, specs, checked buy/install/sell/order confirmation, separate list and details scroll. Tested used brake purchase and fitting, old brake retained, reload and resale. M8 delivery, used clutch, and nominal comparisons covered; incompatible mounting is a separate UI smoke. |
| Settings | Audio sliders, classic cockpit, independently persisted speed/distance/torque/power/boost units | Locked rules/assists summary and run reset now ported; return to race checked; units persisted. Optional boost, fuel and coolant rendering is wired to read-only core sensor capability; alpha core offers no live fitted sensor. Audio initialization and checked save failure feedback now implemented. |
| Final validation | Review build delivered | Official Windows/Web 25-scene parity passed, native EXE/portable ZIP and self-contained Web delivered. Fresh UI F/E complete: seven actual passes, 29 exact journal groups. Final CI smoke and physical Windows audio/controller + user visual review are separate gates. |

## Global UI pass (after feature coverage)

- Single reusable Rust component set: headers and fat vector back button, title animation variants E and Momentum, accessible keyboard/controller focus without browser outlines, buttons, disabled styles, checkbox/radio, sliders, dialogs, tabs, scrollable detail panes, stat rows, cards, warning/rarity colors and icons.
- Standard 1920x1080 layout baseline, adaptive aspect fit and constraints, no unintended scrollbars or browser text selection; embed font and asset licenses. Review screenshot pairs one interface at a time with Jason.
- Reconcile visual details against approved production screens rather than adding generic web-like panels. Restore realistic cel-shaded track, dash, wheel, dyno, part art; preserve exact layer anchors. Prefer render-only caching, shared meshes/textures, batching and atlas opportunities where images are proven equivalent. Record before/after frame timing, GPU memory and pixel comparisons rather than assuming performance gains.
- Complete feature matrix before production replacement; document absent original alpha features vs future GDD roadmap (do not imply D–S/online/etc are already implemented).

### First global source-vs-Rust visual audit (legacy main capture)

Use the same 1080p scene and synthetic save; compare old and new layouts as
well as native vs WASM. A good native/WASM diff does **not** certify old UI
parity. Initial visually observed gaps:

| Interface | Restore or standardize in global pass |
|---|---|
| Title | Legacy wide, slanted type and title placement; small open action rows rather than visibly boxed buttons; preserve approved E sweep, exit motion and title car arrival. |
| New save | Legacy two-line heading; form alignment and density, grouped custom radios/checks, unboxed layout, clear launch/seed controls. |
| Load save | Legacy two-line save rows (difficulty/assists rather than seed), full trash and chevron vector icons, Momentum selection, no redundant new-save row when saves exist; keep incompatible row deletion. |
| All workshop screens | Restore leading nav icons, dark active tab style, text hierarchy and diagonal background where applicable; common header/padding, shared icon vocabulary, no browser chrome. |
| Paint | Original two-column panel grid, five compact square swatches per panel, accurate panel labels; do not alter masks or color data. |
| Diagnostic | Restore full-width left test list and fixed right observed/confirmed findings; no vehicle art consuming test area; preserve tests and measured-only data. |
| Maintenance | Restore wide inventory/repair table with right recovery/tuning controls visible together, not a separate toggle page; no extra scrolling over whole screen. |
| Inventory / market | Restore category-specific icons and hierarchy, row icon art and active dark-green treatment, persistent vehicle details; align list/detail columns and artwork. Keep current separate scroll regions and transaction validation. |
| Championship / settings | Original alpha still had boxed page layouts that Jason disliked. Keep full-screen native layout, but standardize headers, controls, typography and spacing rather than reproducing those boxes. |
| Map | Seeded route geometry matches the legacy fixture. Restore background treatment and exact icon/label/rarity styling, verify travel animation and no crossing/overflow. |

### M6a: measured mechanical sprite batching and first style repairs

Mechanics atlas retains each 192×192 source image, edge-clamp texels and exact
wheel/rotor/caliper geometry. Four mechanical textures are now one 392×392
atlas, 4.2% more texels than the original four textures; no body repaint,
render scale, wheel rotation or static caliper behavior changes.

| Actual 1920×1080 native WGPU fixture | Texture-binding transitions before → after | Pixel comparison (same scene) |
|---|---:|---|
| Title | 10 → 5 | 14 of 2,073,600 pixels differ by at most 1/255 |
| Garage | 11 → 6 | 9 pixels differ by at most 1/255 |
| Race | 30 → 20 | Exactly identical |
| Dyno | 17 → 12 | 8 pixels differ by at most 1/255 |

Vertices/indices remained exactly the same. This confirms less render-state
work; do not claim a frame-rate improvement from single software captures.
The later intentional UI changes are measured separately against native/WASM
and legacy visual references. This changes presentation only.

First style repairs: shared vector icons/navigation and layered button sweeps;
title-only OFL wide face bundled identically across platforms; smooth car
position/tone during title-to-save transition; restored two-line creation and
save metadata rows, Momentum with vector trash/chevron and explicit deletion
dialog. Empty slot view has only the create action; populated view has no
redundant create row. Eight paint panels use the original compact two-column
swatch treatment. Remaining global review: diagnostic and maintenance layouts,
parts/market hierarchy and tab consistency, championship/settings, race HUD,
receipt, reward cards and every approved motion/visual detail.

M6a updated 5 actual menu/workshop fixture pairs (title, create, slots, garage, paint): all 1080p native Linux/WASM pixel checks passed, maximum mean difference under 0.00003/255. Real mouse hover/exit, keyboard focus traversal and return to mouse-neutral verified on the canvas. The Windows M5 executable built successfully; CI runner lacked both hardware and Vulkan software adapters. M6a explicitly enables the native D3D12 backend and attempts real offscreen D3D12/WARP capture before Vulkan fallback; actual result pending.

### M6b: restore diagnostic and maintenance layouts

The workshop now uses the original left-hand test/table layout, with
right-hand known symptoms and conclusions (diagnostic) or recovery,
limiter and exhaust settings (maintenance) always visible. This restores
a prior approved layout, rather than inventing a new gameplay system.
No hidden part condition is shown before measurement; navigation to
inventory is presentation-only, and the original action opcodes remain.
Repair kits, cooling/wait, stock/due, orders and pit fluid access remain.
Paint uses its own compact swatches/footer; car art is not drawn in
diagnostics/maintenance where it obstructed the actual content.

Actual offline browser actions verified diagnostic inspection, 2-step
activation and adjusting the slider, selecting the alternate exhaust,
brake measurement and opening clutch inventory without changing the
event journal. Four changed 1080p native Linux/WASM fixtures
(diagnostic, maintenance, garage, paint) match with maximum mean
difference 0.000008/255 and no >20/255 pixel differences. M6a full
16-scene comparison also passed after the atlas and menu changes.

Next: restore parts/market row icons, active/inactive category/filter
treatment and detail-sheet typography; shared header consistency,
expand screenshot fixtures to vehicles, empty saves, deliveries,
race transition, loss, rare reward and active states.
Review actual race/HUD, result slip and draft against legacy; finish
the functional edge-case matrix; validate real Windows rendering/audio
and portable builds. Do not mark full migration finished from static
pixel comparisons.

### M6c: original inventory and market category/row icons

The existing approved vector symbols are extracted into standalone embedded
SVG assets, shared across native and WASM. The rail and list now show the
actual part-category icon; dark selected and hover treatments distinguish
categories and filters without changing hit areas, data, scrolling or
transactions. Both actual 1080p parts/market native Linux/WASM fixtures
match within one channel level (mean <0.000005/255). Further header,
detail-sheet and delivery review remains open.

### M6d: shared session masthead and expanded actual visual fixtures

- Garage, market, championship and settings use one shared current-page
  navigation, same vector marks, title wordmark, active/focus states, and
  market/garage tab underline. Their previously supported back/return paths
  remain; no race or save is restarted by visiting another view.
- Detail-pane buttons register only visible clipped hit areas, not controls
  hidden by scrolling. Market tab navigation is retained.
- Added eight additional actual screen variants plus failed championship:
  empty save collection, two owned cars (replayed F/E journal), brake delivery
  (actual order), classic and compact in-flight telemetry, true foul/loss,
  reachable mystery dialog, true claimed mystery, and three unqualified
  championship heats. Frozen capture fixtures do not advance wall-clock
  dependent races or mutate player saves. Their state is obtained from the
  original core and real journals, not mocked numerical readouts.
- All 25 actual Linux native WGPU / offline WASM 1080p framebuffer pairs
  passed the existing strict comparison (maximum mean 0.001/255).
- Independently downloaded M6a CI artifact 17591402044 confirms native
  **Windows application window framebuffer** (not an offscreen substitute).
  Compared all 16 PNGs to that revision's actual local offline WASM captures:
  max mean 0.0316/255, max pixel fraction over 20/255 0.0005%, max local 120px
  mean 0.295/255. All 16 passed. This is verified rendering parity, not yet
  proof of real Windows audio or physical controller behavior.

### M7: race presentation and reward input

The original classic instrument face gradients and bezel are cached in a
single texture; the compact alternative uses its original pair of large
gauges and steering wheel instead of a clipped classic cockpit.
The staging dialog, race header, loss dialog, paper-feed animation and
four seeded tear-edge variants, and rounded floating reward cards were
restored from the real legacy screen. Selected cards lift and rotate;
blocking discards and relayouts without replacing the choice. Digits,
Tab/Shift-Tab, direction keys, analogue stick, D-pad and confirm support
the actual draft and tools. No race state or RNG changes are made.

Six actual changed 1920×1080 Linux native and offline WASM captures
(race, active, compact, loss, receipt, draft) pass the strict comparison;
maximum mean 0.000520/255 and worst tile mean 0.035857/255.
27 runtime tests pass. Real offline browser tests confirm digit selection,
keyboard reroll, controller stick and A, loss/reset, reachable mystery
and awarded kit, pit kit/fluids, and interrupted pass save/reload using
the existing journals. The pit kit consumes no game time.
M6a full Windows/Web CI pipeline passed; M6b/c builds and actual Windows
capture succeeded, but earlier browser smoke steps missed a map or
championship click on some runs. Test input now includes a 90 ms
physical-style press and the same journal assertions. Latest native
Windows parity and the full regression pipeline remain required.

### M8: parts sheet, delivery and viewport checks

Restored exact installed-engine redline/wear, gearbox wear and generic
workshop duration rows; tire compound/quantity, nominal rolling and clutch
comparison, and standard/express delivery arrival times from existing
status data. The order sheet returns to the workshop overview. Artwork
and header stay fixed while only the lower specification/action pane
scrolls; the independent list scroll stays bounded as well. Vehicle offer
art uses the correct trim's paint through the same bounded texture cache,
without changing the currently selected car. No part prices, inventories,
physics or availability are recalculated in the UI.

28 native runtime tests and 70 unchanged core tests pass. Three revised
actual Linux native/offline WASM 1080p pairs (parts/market/deliveries)
pass the same strict gate: max mean 0.0000055/255, no pixel >20/255.
Real UI witnesses: seed 123 standard brake order, 2 calendar days,
receipt and installation; seed 9 used 76%-health clutch purchased at
17 credits, fitted, old clutch retained and exact journal after reload.
A combined file:// test once encountered an unexpected reset on reload;
the isolated repeat with a one-time fixture retained the exact journal
both immediately after reload and after the car/inventory view loaded.
Tests use fresh browser contexts per scenario and do not reseed on reload.

The real failed-qualification journal (three no-throttle heats) restores
four ranked drivers, no medal, disabled E entry, and permits a new F entry.
Real browser clicks at 1366×768, 1280×1024 and 2560×1080 correctly follow
the scaled 16:9 viewport, no scrollbar or session mutation. Non-16:9
letterbox is intentional, not a CSS reflow. The underlying core diff is
limited to exposing existing constants/read-only methods; values unchanged.
A real seed-2, 51%-health incompatible brake offer is purchasable for
21 credits, but its installation control is disabled; clicking it
changes neither the fitted part nor the event journal. Isolated final
offline delivery/clutch/incompatible browser tests passed; the layout
smoke also passed. M10 fresh UI F/E journey is being validated separately.

### M8.1/M8.2 and M10: native parity and full fresh F/E journey

The M8.1 review binaries (267abcca63ae4f1ec5baf466c0ec51129100c6dd,
CI 51167211909) were compiled for Windows and Web. The official 25
1920×1080 pairs compare actual native Windows window framebuffers against
actual offline Web canvases, not mockups or reconstructed images. All
25 pass the strict image gate: maximum rounded per-screen mean 0.049/255,
worst 120×120 tile mean 0.449/255. The portable ZIP was extracted and
checked: it contains the identical x86-64 GUI executable, font license
and runtime instructions. The standalone Web bundle opens offline.
M8.1 smoke ran every independent regression: only the original synthetic
controller timing test failed (a missed RB pulse). An earlier M8 run
also missed race entry. M8.2 changes only that test: hold each button
until actual gamepad polls observe both phases, wait for the actual
race-entry journal action, and retain the original assertions for
stage, neutral gate, 73% throttle and RB. On the official M8.1 offline
HTML, the revised test passed with actual persisted journal including
Action [1,1], Ticks [1,1,0], [43,0,73] and [1,2,73]. M8.2 (5dae635a)
official Windows/Web parity passed again; its whole smoke suite is
independent of the image gate.

A separate continuous **fresh** playthrough of the M8.1 official
standalone offline HTML succeeded on 2026-12-22. The browser started
with empty storage. Every action used the existing UI via mouse and
keyboard, not injected save data; it created seed 3 with both assists
and Facile difficulty, completed three F heats, advanced to F route,
completed a regular route pass, took the job, purchased and selected
the modified Civic, entered E and completed all three E heats.
All seven real passes and all 29 journal groups (15 actions and
17,009 fixed simulation ticks) exactly matched the original canonical
fixture. The last receipt was continued and the actual championship
screen displayed F and E validated, first place with 3 points, best
15.869 s, 70 credits and day 3. No script errors. Canonical compact
JSON event-array SHA-256:
`bdce632c105e57035e57bbf24743599008944453dbd94dd34e63f27ee93c16fc`.
This is a gameplay regression test, not a new gameplay rule.

Reproduce this longer acceptance test (separate from the short
CI fixture replay gate) with a Chromium executable and the built
offline HTML:

```sh
CHROMIUM_PATH=/path/to/chromium node runtime/tests/m10-full-play.cjs \
  /path/to/Drag-Engine-Rust-Offline.html screenshots-full-fe
```

Run without the optional interrupted-test resume flag to certify a
fresh playthrough. The test writes a checkpoint and captures the real
receipts and final qualification screen. No changes to core equations,
DSP, progression or balance were made; the original core diff contains
only existing constant visibility and read-only exports. Main and
production Pages remain at the legacy alpha until the user approves.
Remaining hardware acceptance: physical Windows sound/output device
and controller, plus Jason's visual/interaction review of the delivered
native and offline builds. This gate covers the existing F/E alpha,
not unimplemented future F→S features.

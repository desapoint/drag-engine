# Native Rust conversion: parity ledger

Source of truth: existing playable F/E alpha on main (5bd33e3b); Game Design Document. The new branch is not a replacement release until functional coverage and visual parity are reviewed. User decision 2026-12-22: finish implementation and then perform a **global UI standardization and visual parity pass**. Do not silently discard features or change existing gameplay. Optimization is confined to UI/rendering with measured equivalence; do not optimize or alter simulation, physics, DSP, progression, economy or balancing.

## Functional landmarks

| Feature | Status in Rust preview | Remaining acceptance |
|---|---|---|
| Title / new / load | Implemented | Native/WASM 1080p and keyboard/controller parity; confirm title arrival, selected gradient E/Momentum, deletion confirmation, default names, seed copy and assists. |
| Save / replay | Existing seed+action/tick restore, paint journal | Rules incompatibility and separate profile behavior, versioning, run restart and resume ported; history parity and obsolete-save treatment remain; verify interrupted race reload with unchanged core results. |
| Garage overview, vehicles, paint | Implemented | All health/stats including diagnosis-restricted values; actual 8 masks and two Civic configurations; style/layout audit. |
| Diagnostic and maintenance | Partial | Full symptom/test labels, tools, repair kit, work/time and ordering costs, free kit conditions; limiter and exhaust controls implemented M4a (verify interactions and settings styling). |
| Seeded map | Implemented | Rank restriction, mystery rewards, 1–4 branches, uncrossed lines, seven steps and chosen car animation; audit hover info, all node types, transitions, next tree and rank generation. |
| Race start, input, fixed-step | Implemented keyboard/manual/assist core | Controller analog/buttons, focus/leave/resume, race origin, 2-step/shift light, all existing assists and controls. |
| Race visuals | Implemented baseline M3b/M3c | Approved A1 light materials, road/gravel, camera, tire marks/contact smoke, true two-lane car/suspension, scoreboard, HUD, exact dash/compact alternative, boost and selectable units. Preserve details in global pass. |
| Audio | Native Windows device adapter + WebAudio worklet; shared original Rust DSP | Actual Windows playback/device handling; dyno idle/pull/coast, source/mixer behavior, sound enabled and both sliders persisted. Compare fixed frame PCM, not perceptual guesses. |
| Race results and rewards | Implemented canonical slip/draft/block/choose | Correct result messages, championship return and rival/tree completion, all reroll/block/selection paths and quotas, reward art, stats on hover, paper animations and valid loss/retry. |
| Championships F/E | Implemented M4a | Actual F qualification journal replay and E rank unlock; entry/heat and advance smoke tested. Verify live three heats, E, tie/failed qualification, pit actions, leave/reload and global style. |
| Dyno | Implemented M4b | Original 240 Hz fixed-step sweep, real FWD Civic bench and generic synthetic axle fit tests; actual idle/pull/coast, graph hover, retained result and no save mutation tested. Global visual rig/material pass and actual RWD/AWD vehicles remain future scope. |
| Fitted parts/inventory/market | Implemented M4c | Original category IDs and artwork, installed/stock/offers/orders, compatibility, condition, specs, checked buy/install/sell/order confirmation, separate list and details scroll. Tested used brake purchase and fitting, old brake retained, reload and resale. Verify other offers, delivery, used clutch, incompatible fit and UI details. |
| Settings | Audio sliders, compact/civic option, independently persisted speed/distance/torque/power/boost units | Locked rules/assists summary and run reset now ported; return to race, uniform formatting and compare both cockpit layouts globally. Optional boost preference is ready, alpha core offers no live fitted sensor. |
| Final validation | Pending | Real end-to-end F/E run, offline save/reload; complete controller/keyboard; Windows EXE / portable ZIP / self-contained WASM; native/Web 1080p pixels and frame traces. Native CI GPU capture currently blocked; actual Windows app must be tested. |

## Global UI pass (after feature coverage)

- Single reusable Rust component set: headers and fat vector back button, title animation variants E and Momentum, accessible keyboard/controller focus without browser outlines, buttons, disabled styles, checkbox/radio, sliders, dialogs, tabs, scrollable detail panes, stat rows, cards, warning/rarity colors and icons.
- Standard 1920x1080 layout baseline, adaptive aspect fit and constraints, no unintended scrollbars or browser text selection; embed font and asset licenses. Review screenshot pairs one interface at a time with Jason.
- Reconcile visual details against approved production screens rather than adding generic web-like panels. Restore realistic cel-shaded track, dash, wheel, dyno, part art; preserve exact layer anchors. Prefer render-only caching, shared meshes/textures, batching and atlas opportunities where images are proven equivalent. Record before/after frame timing, GPU memory and pixel comparisons rather than assuming performance gains.
- Complete feature matrix before production replacement; document absent original alpha features vs future GDD roadmap (do not imply D–S/online/etc are already implemented).

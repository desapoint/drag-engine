# Responsive Rust UI foundation (M90 independent preview)
 
## Audit and scoped changes
 
* The authoring reference is 1920×1080. It was previously conflated with input
  mode: five session scenes stretch their horizontal data columns at >=1.90
  aspect ratio, but that same condition chose mobile presentation and enabled
  touch scrolling. Therefore a 16:9 touch device had the dense desktop tabs
  and could not pan bounded panes as intended; a 21:9 mouse device got mobile
  tabs. Layout now makes input capability independent of width.
* Session width allocation retains the prior width breakpoint and cap; car
  sprites, fonts and square artwork still use uniform scale. Desktop retains
  its standard masthead/control variants on ultrawide. Touch uses the compact
  masthead, categories, detail tabs, panels and panning regardless of ratio.
* Landscape race HUD and controls use separate top/bottom anchors; the old
  aspect >=1.6 gate hid control art and hitboxes on a 4:3 touch tablet. The
  geometry now applies to all landscape viewports. Existing 16:9/S24 race
  geometry is unchanged. Portrait reflow is **not** implemented.
* Raw touch starts/releases are matched by identity, current clipped geometry
  and viewport signature, avoiding stale control hits across reflow/resize.
  Touch race input is released across changes to logical surface/DPR.
* Browser HTML reserves the browser's safe-area insets (CSS env values), and
  backing pixel size is kept consistent with CSS client size × DPR for both
  input modes. Android host already refuses to draw into the physical cutout;
  its system-managed transient bars and lifecycle reset remain unchanged.
* No reward-specific behavior is changed in this candidate; that is a separate
  mobile-fix workstream.
 
## Reproducible coverage and limits
 
Rust geometry tests include 16:9, 19.5:9, 20:9, 21:9, 4:3 and nonzero viewport
origin, with both input modes; artwork aspect and all race hit bounds checked.
Raw event tests exercise layout moving under a release, resizing during a tap,
and cropped/offscreen control registration. Dedicated preview CI runs the
actual offline compiled WebAssembly runtime on real Chromium with touch and
mouse, DPR 2 / 1.5, resized viewports, artificial canvas insets (not physical
Android cutout), preference writes, contextual Back and no gameplay journal
side effects; existing S24 touch/desktop tests included. The same actual race
smoke additionally runs at 480×360 CSS (960×720 framebuffer), validating
4:3 touch staging, simultaneous launch and released throttle through the real
race journal, with visual captures.
 
This is not yet a full content-driven layout engine. Title/create/load/history,
reward and other fixed authored screens still use their uniform 16:9 canvas.
Data grids have fixed row heights; many small buttons are below recommended
physical touch target dimensions on a 360 dp screen. Globally expanding their
hitboxes would cause ambiguous overlaps. A next pass should review screen-level
minimum sizes, text wrapping and responsive row/column priorities, stacking
panels on very narrow viewports and anchored confirmation actions, with visual
approval. Physical S24 verification and native Windows capture remain
separate; browser emulation cannot certify them.

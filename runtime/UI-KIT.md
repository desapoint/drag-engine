# Drag Engine UI toolkit and typography reference (M11)
The original deployed HTML/CSS alpha at main 5bd33e3 is the design reference. The Rust native and WASM runtimes share the same renderer, typefaces, input and layout system. These changes are limited to runtime presentation; engine timing, cars, physics, economy, seed, rules and save journals remain in the existing core.

## Authoring a screen
Use 1920×1080 logical units. The Layout transforms them into the fitted viewport (no viewport-dependent physical simulation). Prefer `Box2`, `row`, `stack`, `centered`, `ButtonSize::measure`, `split_right`, `inset`, or `bottom_right` anchored bounds instead of recreating calculations. Keep stable semantic IDs (e.g. `("garage", "vehicle", vehicle_id)`) across frames, not transient paint order. Use `ControlSpec::new(role).enabled(...).selected(...)`; an intentional style variation is a role rather than a new hit-test implementation.

```rust
let size = ui_layout::ButtonSize::NORMAL.measure(
    layout, painter, "Continuer",
    ui_type::font(layout, 20., ui_type::Role::Strong)
);
let r = layout.rect(1856. - size.x, 980., size.x, size.y);
if ui_style::button(ui, painter, layout, r, "continue", "Continuer",
    ui_style::ControlSpec::new(ui_style::ButtonRole::Primary)) {
    // Invoke the existing canonical action, not an independent UI rule.
}
```

Components:
- `ui_layout`: reference scale, spacing/gutter, rows/stacks, split panels, shared garage/parts region constants, auto button measurement, viewport clipping, bounded scrolling, rotated/rounded transformed rectangle.
- `ui_type`: bundled regular, bold, display italic and mono faces with legacy typography tokens; `TypeStyle` holds logical size and tracking. Common glyph fallback remains bundled for arbitrary save input. No external fonts at runtime.
- `ui_style`: ControlSpec / ControlState, primary/secondary/danger/segment/nav/tab/rail roles, shared focus/hover/pressed/disabled behavior, permanent active-choice indicator only for segment/nav/tab/rail, measured label fitting, normalized icons, slider (continuous or commit-on-release), radio/checkbox, stat rows, shared modal surface. The three approved animated styles Gloss, Momentum and Launch retain distinct motion as explicit Sweep variants, with centralized enter/exit/shine timings.
- `nav_ui`: the existing focused-target navigation; modal scope blocks background interaction, visible clipped areas alone register. Escape/B follows the same destination as explicit Back on championship and market.
- `race_ui`, `reward_ui`: shared gauge arc specification, classic cockpit and seven-segment board remain; card draw and pointer picking share rotation/scale/lift and corner bounds, selecting the topmost visible card. A click must begin and end on the same card. Preserve dedicated shortcuts and draft flow.
- `display_prefs`: localized non-negative numeric formatting, units, ETA. No stored SI values converted.

## Typography evidence
The older CSS specifies system-ui and ui-monospace, not an embedded fixed font. Actual Chromium platform-font metadata from the 1080p original interface identified Noto Sans Regular/Bold/BoldItalic and DejaVu Sans Mono Bold. The Windows system fallback can differ; matching this captured reference rather than copying OS-dependent fonts is how we avoid platform drift. Subset open-licensed faces are bundled with French/Latin and common units/symbols. License notices accompany every package. Original CSS hero 192 px, weight 950 italic, tracking -0.09 em; menu action 14.08 px, weight 850, tracking 0.085 em; kicker 10.72 px, weight 800, tracking 0.2 em; HUD heading 28.8 px italic, tracking -0.035 em; timing paper title 35.2 px mono bold, tracking -0.05 em and table cells 13.92 px. The same roles are now available to all UI. CSS and Rust rasterization cannot be claimed pixel-identical across OS fonts; inspect old vs new captures and retain the approved appearance.

## M12 typography fidelity pass
The browser requested 950 italic display, 850 menu actions, 870 upright subheadings, 650–780 labels and normal proportional body. Original system font availability did not guarantee those exact weights. Keep the existing reference Noto Sans regular and bold and DejaVu Sans Mono Bold; add static Noto Sans 600, 800 and 900 italic faces to approximate the original heavier appearance. These are true outlines, not duplicated glyph stamping. The variable font has a maximum weight of 900; no claim of a literal 950 font. Role selection is explicit at every text call: body, medium, strong, heavy, display, mono, tracked kicker, and tracked upright table heading. Font size does not determine italic or monospace. The common painter accepts explicit size, role, tracking; preserve numeric font for race gauges/ticket. The save form, menu labels, garage/parts headings and stats, map badges, dyno readings, and reward headings now use reference-based sizes and weights. No button geometry, background, hit areas, rules, economy, core, DSP, or motion changed. The next pass can give the existing controls a per-context visual skin.

Font provenance: Google Fonts Noto Sans at commit ba5b6e57f9ba58c967fbe54dafb5eaa12fcc77c9, OFL 1.1. Static instances pin width=100 and weight=600/800/900 (italic for 900), using the existing regular face's character repertoire and retaining glyph fallback. SHA-256 of source variable regular: bfb7bb691513f12e734dc346c03a03f784912432d7e3fa8e56efcf906fe86b3d; italic: 58e6e0ebd1931b29a365aa2d3e2ee9a9e831a3af7cf3ad1462d4e72154f0b291. Full notices are distributed in FONT-LICENSE.txt.

## Review fixtures
Run the Web build with `?parity=ui-kit` or native `--capture-parity ui-kit screenshot.png`. The component catalogue is a fixture, not a player menu. It covers neutral, hover/focus, press, selected, selected + focus and disabled; momentary action roles have no selected state, as well as slider, checkbox/radio and auto-width action. The official native/Web comparison includes it alongside all 25 existing screen fixtures. Never use fixture paths to make a real save.

## M13 annotations
Buttons separate semantic action/selection state from a configurable skin (header, underline tab, flat segment, left-aligned choice row, disclosure, square), with shared measured icon/title/subtitle content. Header navigation has no active bottom stripe; tabs are underline-only. Native engine checkbox, dropdown, reusable wheel/drag scrollbar, non-interactive pills and color picker are available. The compact cockpit is retired from Rust and settings and the direct mystery claim no longer requires a redundant confirmation. Vehicle paint masks support individually applied arbitrary RGB/hex and globally saved favorites; paint and dyno strap displacement remain cosmetic. Dyno readout separators, chart legend and auto-width buttons, visual rope anchors, map icons/colors, thermal paper and loss modal restore legacy references. The user-approved championship layout remains. Fixture screens `ui-kit`, `ui-kit-variants`, `ui-kit-dialogs`, and `paint-picker` demonstrate styling and editability; they are not additional player-game menu items. Core actions, physics, audio, progression and race timing are unchanged.

## M13.1 workshop and color controls

- Compact copy action uses the legacy two-sheet vector, with copied, hover, and press states.
- Visual HSV plane + hue spectrum, RGB sliders/fields, HEX, preview and favorites are all drawn by the common Rust renderer. Manual channels remain usable by keyboard; the picker is cosmetic.
- Inventory, market, delivery screens share workshop background and divider; their right detail uses one geometry.
- Dyno metrics use equal row spacing and an independent axis caption. Rank tiles share a compact non-overlapping hit strip.

- Part icon textures normalize visible bounds once, preserving aspect ratio; category rail uses 34-logical-pixel slots and mechanically distinct symbols. Settings uses a larger checkbox style with 25-pixel labels, while form and maintenance controls retain compact sizing.

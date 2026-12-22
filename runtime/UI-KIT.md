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
- `race_ui`, `reward_ui`: shared gauge arc specification, classic/compact layouts and seven-segment board remain; card draw and pointer picking share rotation/scale/lift and corner bounds, selecting the topmost visible card. A click must begin and end on the same card. Preserve dedicated shortcuts and draft flow.
- `display_prefs`: localized non-negative numeric formatting, units, ETA. No stored SI values converted.

## Typography evidence
The older CSS specifies system-ui and ui-monospace, not an embedded fixed font. Actual Chromium platform-font metadata from the 1080p original interface identified Noto Sans Regular/Bold/BoldItalic and DejaVu Sans Mono Bold. The Windows system fallback can differ; matching this captured reference rather than copying OS-dependent fonts is how we avoid platform drift. Subset open-licensed faces are bundled with French/Latin and common units/symbols. License notices accompany every package. Original CSS hero 192 px, weight 950 italic, tracking -0.09 em; menu action 14.08 px, weight 850, tracking 0.085 em; kicker 10.72 px, weight 800, tracking 0.2 em; HUD heading 28.8 px italic, tracking -0.035 em; timing paper title 35.2 px mono bold, tracking -0.05 em and table cells 13.92 px. The same roles are now available to all UI. CSS and Rust rasterization cannot be claimed pixel-identical across OS fonts; inspect old vs new captures and retain the approved appearance.

## Review fixtures
Run the Web build with `?parity=ui-kit` or native `--capture-parity ui-kit screenshot.png`. The component catalogue is a fixture, not a player menu. It covers neutral, hover/focus, press, selected, selected + focus and disabled; momentary action roles have no selected state, as well as slider, checkbox/radio and auto-width action. The official native/Web comparison includes it alongside all 25 existing screen fixtures. Never use fixture paths to make a real save.

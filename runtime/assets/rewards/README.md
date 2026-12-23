# Reward card artwork

All current perks (IDs 9–18) and historical point-tuning cards (IDs 1–8) have unique, unbranded illustrations. Models are actual procedural 3D geometry, not physical simulation parts. The shared camera, lighting, subtle stepped shading, alpha trim and material palette match the approved part-detail visual language.

- ECU modules use modeled heatsink fins, connector and fasteners.
- Tachometer uses modeled dial, ticks, red range and pointer.
- Gear profiles, tire carcasses and tread, pads and vented rotor are mesh geometry.
- Tools, tester, rescue case are models with individual details.
- Card rendering embeds the 512px transparent WebP assets, without a network dependency. The previous illustrative SVG files are retained as source design sketches, not used as a fallback. Each reward ID has a distinct image; the game logic and card availability are unchanged.

To regenerate from repo root (requires Blender, Python Pillow and numpy):

```sh
blender -b -t 4 --python runtime/assets/rewards/render_models.py -- /tmp/drag-reward-render
python runtime/assets/rewards/pack_renders.py /tmp/drag-reward-render runtime/assets/rewards
```

The `reward-catalog` offscreen fixture displays all 18 cards through the actual card renderer. The active game still only shows its own seeded offers.

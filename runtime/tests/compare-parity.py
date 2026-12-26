"""Compare actual framebuffers from native Windows and offline WASM.

Allow only small per-pixel GPU rasterization differences; do not rescale,
crop, or reposition either image to make a mismatch pass.
"""
import sys
from pathlib import Path
import numpy as np
from PIL import Image

native, web, out = map(Path, sys.argv[1:4])
if sys.argv[4:] not in ([], ["--release-smoke"]): raise SystemExit("Invalid parity mode")
out.mkdir(parents=True, exist_ok=True)
failed = False
roster=["roster-garage-1",*(f"roster-garage-{i}" for i in range(14,72)),*(f"roster-{view}-{i}" for i in (14,52,56) for view in ("parts","dyno","hub","race","paint")),"roster-race-17"]
full_scenes=("title", "create", "slots", "delete-confirm", "garage", "driver", "bonus", "progression", "paint", "dyno", "dyno-hub", "diagnostic", "maintenance", "parts", "market", "market-confirm", "champ", "settings", "map", "map-hover", "map-hover-challenge", "map-hover-mystery", "race", "receipt", "draft", "draft-expanded", "draft-block", "slots-empty", "vehicles", "deliveries", "race-active", "race-instruments", "loss", "mystery-reveal", "champ-failed", "ui-kit", "ui-kit-variants", "ui-kit-dialogs", "paint-picker", "reward-catalog","receipt-0","receipt-1","receipt-2","receipt-3","receipt-feed-0","receipt-feed-1","receipt-feed-2","receipt-feed-3","race-crossing","race-finish-approach","settings-reset-confirm","preparation","final-ready","final-won","history",*roster)
scenes=("title","create","garage","race") if sys.argv[4:] else full_scenes
for scene in scenes:
    a=np.asarray(Image.open(native / f"{scene}.png").convert("RGB"), dtype=np.int16)
    b=np.asarray(Image.open(web / f"{scene}.png").convert("RGB"), dtype=np.int16)
    if a.shape != (1080,1920,3) or a.shape != b.shape:
        raise SystemExit(f"Unexpected framebuffer dimensions: {scene}: {a.shape} {b.shape}")
    delta=np.abs(a-b)
    mean=float(delta.mean())
    changed=float((delta.max(axis=2)>20).mean())
    max_tile=max(float(delta[y:y+120,x:x+120].mean()) for y in range(0,1080,120) for x in range(0,1920,120))
    Image.fromarray(np.minimum(delta*4,255).astype(np.uint8)).save(out/f"{scene}-diff.png")
    print(f"{scene}: mean={mean:.3f}/255, >20={changed:.3%}, maximum 120px tile mean={max_tile:.3f}")
    # Provisional strict gates: no geometry shift or missing region may hide
    # behind global averages. Tighten after the first verified native result.
    failed |= mean>2.0 or changed>0.015 or max_tile>9.0
if failed: raise SystemExit("Native/WASM visual parity outside tolerance")

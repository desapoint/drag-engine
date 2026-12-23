"""Pack Blender's transparent 3D renders as game-ready, band-lit sprites.
Usage: python pack_renders.py INPUT_DIR [OUTPUT_DIR]
"""
from pathlib import Path
import sys
from PIL import Image
import numpy as np
src=Path(sys.argv[1]);dst=Path(sys.argv[2]) if len(sys.argv)>2 else Path(__file__).parent
dst.mkdir(parents=True,exist_ok=True)
for path in src.glob('*.png'):
    im=Image.open(path).convert('RGBA')
    # Preserve hue, anti-aliased silhouette, dark outline and small surface
    # details. The subtle stepped lighting is applied only inside the model,
    # never to transparent pixels; 8 luminance bands with soft boundaries.
    arr=np.array(im).astype(np.float32)
    rgb=arr[:,:,:3]
    lum=(rgb*np.array([.2126,.7152,.0722],dtype=np.float32)).sum(axis=2)
    step=32.;quant=np.round(lum/step)*step
    new=lum*.34+quant*.66
    fac=(arr[:,:,3]/255.)**3
    delta=(new-lum)*fac
    rgb[:]=np.clip(rgb+delta[:,:,None],0,255)
    im=Image.fromarray(arr.astype(np.uint8),'RGBA')
    bbox=im.getbbox()
    if not bbox:raise RuntimeError(f'Empty render: {path}')
    im=im.crop(bbox);im.thumbnail((438,438),Image.Resampling.LANCZOS)
    canvas=Image.new('RGBA',(512,512));canvas.paste(im,((512-im.width)//2,(512-im.height)//2))
    canvas.save(dst/(path.stem+'.webp'),lossless=True,method=6)

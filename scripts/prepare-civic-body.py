"""Crop and prepare the generated transparent Civic shell, with locked axle coordinates."""
from pathlib import Path
from PIL import Image
import json

root=Path(__file__).resolve().parents[1]
dest=root/'web/civic-sprite'
im=Image.open(root/'art/civic-ek/body-master.png').convert('RGBA')
crop=(28,106,1954,820)
scale=.5
body=im.crop(crop).resize((963,357),Image.Resampling.LANCZOS)
body.putalpha(body.getchannel('A').point(lambda a: a if a>=8 else 0))
body.save(dest/'body.png',optimize=True)
def pt(i,origin): return round((i-origin)*scale,2)
m={"vehicle_id":"civic-ek-hatch-fixture","facing":"right","width":body.width,"height":body.height,
   "axles":[pt(340,crop[0]),pt(1576,crop[0])],"axleY":[pt(646,crop[1]),pt(644,crop[1])],"radii":[75,78],
   "paint":{"midY":pt(350,crop[1]),"rearDoorX":pt(705,crop[0]),"frontDoorX":pt(1311,crop[0]),
            "rearCurve":[[pt(y,crop[1]),pt(x,crop[0])] for y,x in [[150,682],[350,706],[430,696],[540,699],[650,716]]],
            "frontCurve":[[pt(y,crop[1]),pt(x,crop[0])] for y,x in [[250,1175],[350,1308],[430,1335],[540,1338],[650,1315]]]},
   "layers":[["body-local wheel liner",False],["rotor",True],["caliper",False],["wheel-stock or wheel-modified",True],["body",False]],
   "notes":"Generated EK-style body, not a certified OEM trim. Runtime paint key preserves the non-teal graphics. SVG mechanical assets are stylized and share exact pivots."}
(dest/'manifest.json').write_text(json.dumps(m,indent=2)+'\n')
mask=Image.new('RGBA',body.size)
mask.putdata([(255,255,255,a) if a and g-r>=24 and b-r>=18 and g>=b*.80 and b>=g*.66 else (0,0,0,0) for r,g,b,a in body.getdata()])
mask.save(dest/'paint-mask.png',optimize=True)

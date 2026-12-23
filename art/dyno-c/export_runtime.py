"""Export reusable vector assets from the approved procedural geometry.
Requires Python, NumPy, Pillow and Inkscape (authoring only).
No runtime dependency, no AI-generated artwork in the garage/rig layers.
"""
from pathlib import Path
import importlib.util, subprocess,tempfile,json,random
from PIL import Image
P=Path(__file__).resolve().parent
ASSETS=P.parents[1]/'runtime'/'assets'/'dyno'/'c'
ASSETS.mkdir(parents=True,exist_ok=True)
spec=importlib.util.spec_from_file_location('scene',P/'generate.py')
m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
# SVG filters and broad floor lighting are shared with the reviewed images.
with tempfile.TemporaryDirectory() as tmp:
 m.OUT=Path(tmp)
 m.output('hub')
 s=(m.OUT/'C-hub.svg').read_text()
 defs=s[s.index('<defs>'):s.index('</defs>')+7]
m.configure(False)
sources=[]
def reset():
 m.model=[];m.parts=[];m.faces=[]
def export(name,anchor=None):
 svg='<svg xmlns="http://www.w3.org/2000/svg" width="1920" height="1080" viewBox="0 0 1920 1080">'+defs+''.join(m.parts)+'</svg>'
 if anchor is None:
  (ASSETS/(name+'.svg')).write_text(svg);return
 with tempfile.TemporaryDirectory() as tmp:
  p=Path(tmp)/'test.svg';q=Path(tmp)/'test.png';p.write_text(svg)
  subprocess.run(['inkscape',str(p),'--export-filename='+str(q)],check=True,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
  b=Image.open(q).convert('RGBA').getbbox();x0,y0,x1,y1=b;pad=4
  x0=max(0,x0-pad);y0=max(0,y0-pad);x1=min(1920,x1+pad);y1=min(1080,y1+pad);w=x1-x0;h=y1-y0
  svg=svg.replace('width="1920" height="1080" viewBox="0 0 1920 1080"',f'width="{w}" height="{h}" viewBox="{x0} {y0} {w} {h}"',1)
  (ASSETS/(name+'.svg')).write_text(svg)
  sources.append({'name':name,'size':[w,h],'anchor':[anchor[0]-x0,anchor[1]-y0],'reference_radius':anchor[2]})
reset();m.garage();m.ramp_platform(False)
rng=random.Random(19);paths=[]
for i in range(2500):
 x=rng.uniform(-5.3,5.3);y=rng.uniform(-3.8,3.3);a,b=m.project((x,y,.029));paths.append(f'M{a:.2f} {b:.2f}l{rng.uniform(.3,1.8):.2f} .18')
m.parts.append(f'<path d="{"".join(paths)}" stroke="#a5b0af" stroke-width=".8" opacity=".13" fill="none"/>')
export('bay')
for i,axle in enumerate(m.axles):
 x,z,r=axle;cx,cy=m.axle_screen(i);ref=r*m.near_scale;anchor=(cx,cy,ref)
 reset()
 gr=[]
 for y in [m.yn,.76]:
  for sign in [-1,1]:gr.append(m.chock_mesh(x,y,m.ground_z,r,sign))
 m.flush()
 for g in gr:m.line(g,'#988d5c',3)
 export(f'chocks-{i}',anchor)
 for side in [-1,1]:
  reset();m.hub_module(axle,side);export(f'hub-{"near" if side<0 else "far"}-{i}',anchor)
(ASSETS/'manifest.json').write_text(json.dumps(sources,indent=2)+'\n')
print(json.dumps(sources))

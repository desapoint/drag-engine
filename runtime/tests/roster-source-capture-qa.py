#!/usr/bin/env python3
"""Measure expected model body identity against actual runtime garage framebuffer.
No alignment search: coordinates derive exact runtime art_rect + roster fit.
Samples only stable opaque source regions, avoiding transparent edges and wheel layers.
"""
import argparse, json, pathlib, sys
import numpy as np
from PIL import Image
P=pathlib.Path(__file__).resolve().parents[2]
ap=argparse.ArgumentParser();ap.add_argument('--captures',type=pathlib.Path,required=True);ap.add_argument('--normalized',type=pathlib.Path,required=True);ap.add_argument('--repo',type=pathlib.Path,default=P);ap.add_argument('--out',type=pathlib.Path,required=True);ap.add_argument('--allow-partial',action='store_true');a=ap.parse_args()
man=json.loads((a.repo/'web/roster-sprite/manifest.json').read_text());rows=[]
for m in man['models']:
 id=m['id'];key=m['key'];scene=f'roster-garage-{id}';p=a.captures/(scene+'.png');
 if not p.exists():rows.append(dict(id=id,key=key,missing=True));continue
 cap=np.array(Image.open(p).convert('RGB')).astype('int16');H,W=cap.shape[:2];
 # Layout::responsive and art_rect preserve car artwork scale.
 scale=min(W/1920,H/1080);xs=min(W/1920,scale*1.5) if W/H>=1.90 else scale;ox=(W-1920*xs)/2;oy=(H-1080*scale)/2;
 # platform_panel uses l.art_rect(141,360,987,365), not a guessed crop.
 logical_y,logical_h=(410,987*357/963) if id==1 else (360,365)
 cx=ox+(141+987/2)*xs;cy=oy+(logical_y+logical_h/2)*scale;bw=987*scale;bh=logical_h*scale
 ss=min(bw/m['canvas'][0],bh/m['ground_y']);left=cx-m['canvas'][0]*ss/2;top=cy+bh/2-m['ground_y']*ss
 body=np.array(Image.open(a.normalized/key/'body.png').convert('RGBA')).astype('int16');hh,ww=body.shape[:2]
 # Use a uniform sampling grid; require all four adjacent source pixels
 # opaque and source RGB locally stable. This avoids mistaking AA and
 # hardware-specific sampling for sprite identity failure.
 y,x=np.mgrid[3:hh-3:4,3:ww-3:4];y=y.ravel();x=x.ravel();rgb=body[y,x,:3];stable=np.ones(len(x),bool)
 for dy,dx in ((0,0),(-2,0),(2,0),(0,-2),(0,2),(-2,-2),(2,2),(-2,2),(2,-2)):
  q=body[y+dy,x+dx];stable &= (q[:,3]==255)&(np.abs(q[:,:3]-rgb).max(1)<=4)
 if id==1:
  # The legacy stored teal palette recolors paint. Compare fixed windows,
  # lamp housings and trim against the factory source, not the pigment.
  md=json.loads((a.normalized/key/'meta.json').read_text());coverage=np.zeros((hh,ww),np.uint16)
  for src in md['paint_masks'].values():coverage+=np.array(Image.open(a.normalized/key/src).convert('RGBA'))[:,:,3]
  for dy,dx in ((0,0),(-2,0),(2,0),(0,-2),(0,2),(-2,-2),(2,2),(-2,2),(2,-2)):stable &= coverage[y+dy,x+dx]==0
 y=y[stable];x=x[stable];rgb=rgb[stable];px=np.rint(left+(x+0.5)*ss-.5).astype(int);py=np.rint(top+(y+0.5)*ss-.5).astype(int)
 valid=(px>=0)&(px<W)&(py>=0)&(py<H);rgb=rgb[valid];px=px[valid];py=py[valid]
 delta=np.abs(cap[py,px]-rgb);match=float((delta.max(1)<=16).mean()) if len(delta) else 0.;near=float((delta.max(1)<=32).mean()) if len(delta) else 0.;
 # Independent visual mechanical comparison (both stock axle assemblies).
 # Source layer order/placement exactly mirror the normalized manifests.
 # Legacy EK uses saved rim variants so its authored factory rotor/caliper
 # and fixed body remain checked separately rather than claiming same rims.
 wheel_results=[]
 if id!=1:
  md=json.loads((a.normalized/key/'meta.json').read_text());canvas=Image.open(a.normalized/key/md['underlay']).convert('RGBA');
  for ax in md['axles']:
   for layer in sorted(ax['mechanicals'],key=lambda q:q['z']):
    img=Image.open(a.normalized/key/layer['file']).convert('RGBA');sz=tuple(max(1,round(t)) for t in layer['size']);
    if img.size!=sz:img=img.resize(sz,Image.Resampling.LANCZOS)
    pos=tuple(round(ax['center'][i]+layer['offset'][i]) for i in range(2));canvas.alpha_composite(img,pos)
  canvas.alpha_composite(Image.fromarray(body.astype('uint8'),'RGBA'));comp=np.asarray(canvas).astype('int16')
  for ax in md['axles']:
   cx0,cy0=ax['center'];rad=ax['radius'];yy,xx=np.mgrid[max(3,int(cy0-rad)):min(hh-3,int(cy0+rad)):2,max(3,int(cx0-rad)):min(ww-3,int(cx0+rad)):2];yy=yy.ravel();xx=xx.ravel();col=comp[yy,xx,:3];ok=((xx-cx0)**2+(yy-cy0)**2<(.83*rad)**2)&(body[yy,xx,3]==0)
   for dy,dx in ((0,0),(-1,0),(1,0),(0,-1),(0,1)):
    q=comp[yy+dy,xx+dx];ok &= (q[:,3]==255)&(np.abs(q[:,:3]-col).max(1)<=10)
   yy=yy[ok];xx=xx[ok];col=col[ok];sx=np.rint(left+(xx+0.5)*ss-.5).astype(int);sy=np.rint(top+(yy+0.5)*ss-.5).astype(int);inside=(sx>=0)&(sx<W)&(sy>=0)&(sy<H);d=np.abs(cap[sy[inside],sx[inside]]-col[inside]);f=float((d.max(1)<=40).mean()) if len(d) else 0.
   wheel_results.append(dict(axle=ax['name'],samples=len(d),fraction_within40=f,pass_identity=len(d)>15 and f>=.65))
 row=dict(id=id,key=key,dimensions=[W,H],sample_count=len(delta),mean_rgb_delta=float(delta.mean()) if len(delta) else 255.,fraction_rgba_rgb_within16=match,fraction_rgb_within32=near,pass_identity=len(delta)>100 and near>=.80,wheel_identity=wheel_results,geometry=[left,top,ss]);rows.append(row);print(key,'samples',len(delta),'within32',round(near,4),row['pass_identity'],'wheels',[(x['axle'],round(x['fraction_within40'],3),x['pass_identity']) for x in wheel_results],flush=True)
a.out.write_text(json.dumps(rows,indent=2));print('Passed identity',sum(q.get('pass_identity',False) for q in rows),'of',sum('pass_identity' in q for q in rows),'missing',sum(q.get('missing',False) for q in rows))

failed=[r for r in rows if (r.get("missing") and not a.allow_partial) or (not r.get("missing") and (not r.get("pass_identity") or any(not ax["pass_identity"] for ax in r.get("wheel_identity",[]))))]
if failed:print("Identity QA failures",[r["key"] for r in failed],file=sys.stderr);sys.exit(1)

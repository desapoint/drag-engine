#!/usr/bin/env python3
"""Capture real native WGPU / offline WASM framebuffers for the approved roster.

Usage:
 python /tmp/roster-runtime-validation.py --repo /path/to/drag-engine \
  --binary /path/to/drag-runtime --html /path/to/Drag-Engine-Rust-Offline.html \
  --out /tmp/roster-runtime-evidence
 --phase native/web/compare lets build/capture stages run independently.
 --mobile adds an S24-like 1560x720 landscape cross-platform smoke matrix.
 --reuse permits existing verified 1920x1080 or 1560x720 images to be reused.
No image resizing/registration is used in visual parity measurements.
"""
from __future__ import annotations
import argparse, hashlib, json, os, subprocess, sys, time
from pathlib import Path
from PIL import Image, ImageDraw
import numpy as np

def matrix(mobile):
    # Every new named model plus the original Civic. IDs 2..7 placeholders and
    # separately accepted Mazda3 IDs 8..13 are deliberately excluded.
    base=[f'roster-garage-{i}' for i in [1,*range(14,72)]]
    # Real selected FWD (EK/14 CVT /17 DCT/2024 Si manual), AWD (52 WRX),
    # RWD (56 Mustang GT). Each major surface exercises all drivetrain layouts.
    main=[*base,*[f'roster-{view}-{i}' for view in ('parts','dyno','hub','race','paint') for i in (14,52,56)],'roster-race-17']
    cases=[(1920,1080,main)]
    if mobile:cases.append((1560,720,[f'roster-{view}-{i}' for view in ('garage','parts','dyno','hub','race','paint') for i in (14,52,56)]))
    return cases

def verify_image(p,w,h):
    with Image.open(p) as im:
        assert im.size==(w,h),(p,im.size)
        a=np.asarray(im.convert('RGB'))
    assert a.max()-a.min()>20 and np.std(a)>5,(p,'blank or uninitialized frame')
    return a

def invoke(cmd,repo,log,env=None,timeout=300):
    log.parent.mkdir(parents=True,exist_ok=True)
    with log.open('w') as f:
        f.write(' '.join(map(str,cmd))+'\n');f.flush()
        cp=subprocess.run(list(map(str,cmd)),cwd=repo,env=env,stdout=f,stderr=subprocess.STDOUT,timeout=timeout)
    if cp.returncode:raise RuntimeError(f'Exit {cp.returncode}: {log}')

def main():
    p=argparse.ArgumentParser(__doc__,formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument('--repo',type=Path,default=Path(__file__).resolve().parents[2]);p.add_argument('--binary',type=Path);p.add_argument('--html',type=Path);p.add_argument('--out',type=Path,required=True)
    p.add_argument('--phase',choices=('all','native','web','compare'),default='all');p.add_argument('--mobile',action='store_true');p.add_argument('--reuse',action='store_true')
    p.add_argument('--backend',default='gl');p.add_argument('--node',default='node');p.add_argument('--web-batch-size',type=int,default=8)
    args=p.parse_args();args.out.mkdir(parents=True,exist_ok=True);results=[];failures=[]
    env=dict(os.environ,WGPU_BACKEND=args.backend,LIBGL_ALWAYS_SOFTWARE='1')
    if sys.platform.startswith('linux'):env.setdefault('XDG_RUNTIME_DIR','/tmp')
    if Path('/usr/bin/chromium').exists():env.setdefault('CHROMIUM_PATH','/usr/bin/chromium')
    for w,h,scenes in matrix(args.mobile):
        dim=f'{w}x{h}';dest=args.out/dim;native=dest/'native';web=dest/'web';diff=dest/'diff';logs=dest/'logs'
        for d in (native,web,diff,logs):d.mkdir(parents=True,exist_ok=True)
        if args.phase in ('all','native'):
            assert args.binary and args.binary.exists(),'--binary missing'
            for scene in scenes:
                fp=native/(scene+'.png')
                try:
                    if not (args.reuse and fp.exists()):
                        flag='--capture-offscreen-s24' if w==1560 else '--capture-offscreen'
                        invoke([args.binary,flag,scene,fp],args.repo,logs/f'native-{scene}.log',env=env,timeout=180)
                    verify_image(fp,w,h)
                    print('NATIVE',dim,scene,'PASS',flush=True)
                except Exception as ex:failures.append({'platform':'native','dimensions':dim,'scene':scene,'error':str(ex)});print('NATIVE FAIL',scene,ex,flush=True)
        if args.phase in ('all','web'):
            assert args.html and args.html.exists(),'--html missing'
            pending=[s for s in scenes if not(args.reuse and (web/(s+'.png')).exists())]
            batch=max(1,args.web_batch_size)
            for ix in range(0,len(pending),batch):
                ss=pending[ix:ix+batch]
                try:invoke([args.node,args.repo/'runtime/tests/capture-web.cjs',args.html,web,','.join(ss),w,h],args.repo,logs/f'web-batch-{ix}.log',env=env,timeout=len(ss)*190+60)
                except Exception as ex:failures.append({'platform':'web','dimensions':dim,'scene':ss,'error':str(ex)});print('WEB FAIL',ss,ex,flush=True)
            for scene in scenes:
                try:verify_image(web/(scene+'.png'),w,h);print('WEB',dim,scene,'PASS',flush=True)
                except Exception as ex:failures.append({'platform':'web','dimensions':dim,'scene':scene,'error':str(ex)})
        if args.phase in ('all','compare'):
            for scene in scenes:
                try:
                    na=verify_image(native/(scene+'.png'),w,h).astype('int16');wa=verify_image(web/(scene+'.png'),w,h).astype('int16')
                    delta=np.abs(na-wa)
                    mean=float(delta.mean());changed=float((delta.max(2)>20).mean());tile=max(float(delta[y:y+120,x:x+120].mean()) for y in range(0,h,120) for x in range(0,w,120))
                    ok=mean<=2 and changed<=.015 and tile<=9
                    Image.fromarray(np.minimum(delta*4,255).astype('uint8')).save(diff/(scene+'.png'))
                    row={'dimensions':dim,'scene':scene,'mean':mean,'changed_gt20':changed,'max_tile_mean':tile,'pass':ok,'native_sha256':hashlib.sha256((native/(scene+'.png')).read_bytes()).hexdigest(),'web_sha256':hashlib.sha256((web/(scene+'.png')).read_bytes()).hexdigest()}
                    results.append(row)
                    print('PARITY',dim,scene,round(mean,3),round(changed,5),round(tile,3),ok,flush=True)
                    if not ok:failures.append({'platform':'compare',**row})
                except Exception as ex:failures.append({'platform':'compare','dimensions':dim,'scene':scene,'error':str(ex)})
            # Thumbnails for human inspection only, not parity input.
            for platform,folder in [('native',native),('web',web)]:
                garage=[s for s in scenes if s.startswith('roster-garage-') and (folder/(s+'.png')).exists()]
                if not garage:continue
                tw=384;th=round(tw*h/w);cols=4;im=Image.new('RGB',(cols*tw,((len(garage)+cols-1)//cols)*(th+24)), '#10232e');dr=ImageDraw.Draw(im)
                for i,s in enumerate(garage):
                    x=(i%cols)*tw;y=(i//cols)*(th+24);dr.text((x+5,y+3),s,fill='white');tmp=Image.open(folder/(s+'.png')).convert('RGB');tmp.thumbnail((tw,th));im.paste(tmp,(x,y+24))
                im.save(dest/f'{platform}-garage-contact-sheet.png')
    info={'phase':args.phase,'tested_cases':sum(len(s) for _,_,s in matrix(args.mobile)),'expected_parity':sum(len(s) for _,_,s in matrix(args.mobile)) if args.phase in ('all','compare') else None,'captures':[],'parity':results,'failures':failures,'backend':args.backend}
    for w,h,ss in matrix(args.mobile):
        d=args.out/f'{w}x{h}'
        for name in ('native','web'):
            info['captures'].append({'dimensions':f'{w}x{h}','platform':name,'count':sum((d/name/(s+'.png')).exists() for s in ss),'expected':len(ss)})
    (args.out/f'report-{args.phase}.json').write_text(json.dumps(info,indent=2))
    print(json.dumps({k:v for k,v in info.items() if k!='parity'},indent=2),flush=True)
    return int(bool(failures))
if __name__=='__main__':sys.exit(main())

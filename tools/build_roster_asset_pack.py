#!/usr/bin/env python3
"""Build lossless, deduplicated, individually bounded PNG runtime asset shards.

Inputs: normalized approved sprite directories (one meta.json per model).
Outputs: web/roster-sprite/{manifest.json,shard-NNN.bin,provenance.json,validation.json},
runtime/src/roster_asset_shards.rs. No sprite is resampled during packing.
"""
import argparse, hashlib, io, json, re
from pathlib import Path
from PIL import Image
import numpy as np
MAX_SHARD=180*1024

def sha(b):return hashlib.sha256(b).hexdigest()
def read(r):return Image.open(r).convert('RGBA')
def encode(im):
    b=io.BytesIO();im.save(b,format='PNG',optimize=True,compress_level=9)
    out=b.getvalue()
    # Check actual lossless canonical encoding, including RGB under transparent alpha.
    restored=Image.open(io.BytesIO(out)).convert('RGBA')
    assert np.array_equal(np.asarray(restored),np.asarray(im.convert('RGBA')))
    return out
def source_ids(repo):
    s=(repo/'src/vehicle_platform.rs').read_text();e=s[s.index('pub enum ModelId'):s.index('impl ModelId')]
    ids={k:int(v) for k,v in re.findall(r'\b(\w+)\s*=\s*(\d+),',e)}
    texts='\n'.join((repo/'src'/f).read_text() for f in ('daily_roster.rs','vehicle_platform.rs'))
    return {key:ids[model] for model,key in re.findall(r'ModelId::(\w+)\s*,\s*(?:key\s*:\s*)?"([\w-]+)"',texts) if model in ids}
def provenance_record(root,d,m,model_id):
    key=m['key'];sz=Path(m['source_zip'])
    approved=root.parent/'approved-roster-integration'/key/sz.name
    candidates=[p for p in (approved,sz) if p.is_file()]
    recorded=m.get('source_zip_sha256') or m.get('qa',{}).get('source_zip_sha256')
    hashes={sha(p.read_bytes()) for p in candidates}
    if recorded:
        assert re.fullmatch(r'[0-9a-f]{64}',recorded),key
        hashes.add(recorded)
    assert len(hashes)==1,(key,'missing or conflicting approved source ZIP hashes',hashes)
    return {'id':model_id,'key':key,'source_zip':sz.name,'source_sha256':hashes.pop(),'canvas':m['canvas'],'source_direction':m['direction'],'normalized_meta_sha256':sha((d/'meta.json').read_bytes())}
def main():
    ap=argparse.ArgumentParser()
    ap.add_argument('--normalized',type=Path,required=True)
    ap.add_argument('--repo',type=Path,default=Path(__file__).resolve().parents[1])
    ap.add_argument('--provenance-only',action='store_true',help='Refresh verified source ZIP hashes without modifying packed assets')
    a=ap.parse_args();root=a.normalized;repo=a.repo;dest=repo/'web/roster-sprite';dest.mkdir(parents=True,exist_ok=True)
    keys=source_ids(repo)
    metas=[(p.parent,json.loads(p.read_text())) for p in root.glob('*/meta.json')]
    assert len(metas)==59,len(metas)
    assert all(m['key'] in keys for _,m in metas)
    metas.sort(key=lambda p:keys[p[1]['key']]);assert len(set(keys[m['key']] for _,m in metas))==59
    if a.provenance_only:
        provenance=[provenance_record(root,d,m,keys[m['key']]) for d,m in metas]
        (dest/'provenance.json').write_text(json.dumps(provenance,separators=(',',':'),ensure_ascii=False))
        print(f'Verified provenance records: {len(provenance)}')
        return
    models=[];blobs=[];dedup={};raw_dedup={};uses=[];provenance=[];validation=[];logical_bytes=0
    def asset(im,logical):
        nonlocal logical_bytes
        # Identical RGBA pixels/dimensions produce identical canonical PNG
        # bytes. Avoid re-encoding exact repeated assets across many trims.
        rawkey=(im.size,sha(im.tobytes()))
        if rawkey in raw_dedup:
            idx=raw_dedup[rawkey];b=blobs[idx]
        else:
            b=encode(im);digest=sha(b)
            if digest in dedup:
                idx=dedup[digest];assert blobs[idx]==b
            else:
                idx=len(blobs);blobs.append(b);dedup[digest]=idx;uses.append([])
            raw_dedup[rawkey]=idx
        logical_bytes+=len(b)
        uses[idx].append(logical)
        return idx
    for d,m in metas:
        key=m['key'];W,H=m['canvas'];W=int(W);H=int(H);assert m['direction']=='right'
        source_layer_count=0;model_assets=set()
        body=read(d/m['body']);underlay=read(d/m['underlay']);assert body.size==underlay.size==(W,H)
        bb=body.getchannel('A').getbbox();assert bb
        def crop_layer(im,logical,offset=(0.,0.),size=None,rotate=False,wheel_surface=False,z=0,box=None):
            nonlocal source_layer_count
            source_layer_count+=1
            iw,ih=im.size;rw,rh=size or (iw,ih);x,y=offset
            if box is None:box=im.getchannel('A').getbbox()
            if box is None:box=(0,0,1,1) # preserve transparent underlay without bogus opaque pixels
            x0,y0,x1,y1=box
            cropped=im.crop(box)
            idx=asset(cropped,key+'/'+logical);model_assets.add(idx)
            sx=float(rw)/iw;sy=float(rh)/ih
            # Verify exact crop representation without resize and no lost nonzero alpha.
            full=Image.new('RGBA',im.size);full.paste(cropped,(x0,y0))
            n=np.asarray(full);old=np.asarray(im)
            assert np.array_equal(n[:,:,3],old[:,:,3]),(key,logical,'alpha mismatch')
            support=old[:,:,3]>0
            assert np.array_equal(n[support],old[support]),(key,logical,'visible mismatch')
            return {'asset':idx,'offset':[float(x+x0*sx),float(y+y0*sy)],'size':[float((x1-x0)*sx),float((y1-y0)*sy)],'rotate':bool(rotate),'wheel_surface':bool(wheel_surface),'z':int(z)}
        bl=crop_layer(body,'body',z=10000,box=bb);ul=crop_layer(underlay,'underlay',z=-10000)
        neutral=None
        if m.get('neutral'):
            im=read(d/m['neutral']);assert im.size==body.size
            neutral=crop_layer(im,'neutral',z=10000,box=bb)
        axles=[]
        for axle in m['axles']:
            mechanicals=[]
            for l in axle['mechanicals']:
                im=read(d/l['file'])
                mechanicals.append(crop_layer(im,axle['name']+'/'+l['id'],l['offset'],l['size'],l['rotate'],l['wheel_surface'],l['z']))
            variants={}
            for name,l in axle.get('wheel_variants',{}).items():
                im=read(d/l['file'])
                variants[name]=crop_layer(im,axle['name']+'/variant/'+name,l['offset'],l['size'],l['rotate'],l['wheel_surface'],l['z'])
            axles.append({'center':list(map(float,axle['center'])),'radius':float(axle['radius']),'mechanicals':mechanicals,'wheel_variants':variants})
        assert len(axles)==2 and m['axles'][0]['name']=='rear' and m['axles'][1]['name']=='front'
        masks=[]
        names=list(m['paint_masks']) # preserve original panel order
        x0,y0,x1,y1=bb;bw=x1-x0;bh=y1-y0
        for i in range(0,len(names),4):
            group=names[i:i+4]
            planes=[]
            for n in group:
                im=Image.open(d/m['paint_masks'][n]);assert im.size==(W,H)
                mono=im.getchannel('A') if im.mode=='RGBA' else im.convert('L')
                cropped=mono.crop(bb);back=Image.new('L',(W,H));back.paste(cropped,(x0,y0))
                assert np.array_equal(np.asarray(back),np.asarray(mono)),(key,n,'mask crop lost coverage')
                planes.append(cropped)
            planes += [Image.new('L',(bw,bh),0)]*(4-len(planes))
            packed=Image.merge('RGBA',tuple(planes));idx=asset(packed,key+'/maskgroup/'+str(i//4));model_assets.add(idx)
            # Coverage exact in actual redecoded PNG channels, including RGB with alpha 0.
            decoded=Image.open(io.BytesIO(blobs[idx])).convert('RGBA')
            for ch,n in enumerate(group):
                assert np.array_equal(np.asarray(decoded.getchannel(ch)),np.asarray(planes[ch])),(key,n,'packed mask mismatch')
                masks.append({'name':n,'asset':idx,'channel':ch})
        illumination=[]
        for l in m.get('illumination',[]):
            im=read(d/l['file'])
            assert not l.get('enabled_default',False),(key,l['id'])
            layer=crop_layer(im,'illumination/'+l['id'],l['placement'],l['size'],False,False,10001)
            illumination.append({'id':l['id'],'layer':layer})
        pal=list(m['factory_palette'])
        # Preserve legitimate special-order colors, marked rather than silently
        # conflating their availability with normal factory trim colors.
        for p in m.get('factory_special_order_palette',[]):
            pal.append({**p,'availability':'special_order'})
        model={'id':keys[key],'key':key,'canvas':[float(W),float(H)],'ground_y':float(m['ground_y']),'body_pivot':list(map(float,m['body_pivot'])),'body':bl,'underlay':ul,'axles':axles,'paint_masks':masks,'factory_palette':pal,'default_rgb':m['default_rgb'],'neutral':neutral,'illumination':illumination}
        models.append(model)
        # Full compositing proof on same normalized source canvas. Use same
        # deterministic rasterization convention for source and packed. No
        # texture is resized by the packer; resizing here is QA simulation only.
        def draw(canvas,im,off,sz):
            ox,oy=off;rw,rh=sz
            w=max(1,round(rw));h=max(1,round(rh))
            if im.size!=(w,h):im=im.resize((w,h),Image.Resampling.LANCZOS)
            canvas.alpha_composite(im,(round(ox),round(oy)))
        before=Image.new('RGBA',(W,H));after=Image.new('RGBA',(W,H))
        draw(before,underlay,(0,0),(W,H));draw(after,Image.open(io.BytesIO(blobs[ul['asset']])).convert('RGBA'),ul['offset'],ul['size'])
        for axle,aa in zip(m['axles'],axles):
            cx,cy=axle['center']
            for l,q in sorted(zip(axle['mechanicals'],aa['mechanicals']),key=lambda pair:pair[0]['z']):
                draw(before,read(d/l['file']),(cx+l['offset'][0],cy+l['offset'][1]),l['size'])
                draw(after,Image.open(io.BytesIO(blobs[q['asset']])).convert('RGBA'),(cx+q['offset'][0],cy+q['offset'][1]),q['size'])
        draw(before,body,(0,0),(W,H));draw(after,Image.open(io.BytesIO(blobs[bl['asset']])).convert('RGBA'),bl['offset'],bl['size'])
        n=np.asarray(before).astype(np.int16);e=np.asarray(after).astype(np.int16)
        visible=(n[:,:,3]>0)|(e[:,:,3]>0)
        eq=np.all(n[visible]==e[visible]);diff=np.abs(n-e);neq=(np.any(n!=e,axis=2)&visible)
        # Normalized mechanical crops should already be alpha tight. Any
        # fractional-placement difference after secondary crop is reported, not hidden.
        validation.append({'id':keys[key],'key':key,'packed_vs_normalized_default_exact':bool(eq),'visible_difference_pixels':int(neq.sum()),'max_visible_channel_delta':int(diff[visible].max()) if visible.any() else 0,'all_masks_exact':True,'all_layers_lossless_visible':True,'assets_referenced':len(model_assets),'layer_count':source_layer_count,'illumination_count':len(illumination),'source_normalization_qa':m.get('qa',{})})
        provenance.append(provenance_record(root,d,m,keys[key]))
        print(key,'assets',len(model_assets),'QA composite',eq,'diff',int(neq.sum()),flush=True)
    # Best-fit descending guarantees no asset straddles shards; each individual
    # asset must fit 180 KiB or stop with an explicit failure (never quantize).
    too=[(i,len(b),uses[i]) for i,b in enumerate(blobs) if len(b)>MAX_SHARD]
    if too:raise ValueError(f'asset exceeds shard size: {too!r}')
    shard_data=[];asset_records=[None]*len(blobs)
    for i in sorted(range(len(blobs)),key=lambda i:(-len(blobs[i]),i)):
        b=blobs[i];choices=[(MAX_SHARD-len(s)-len(b),j) for j,s in enumerate(shard_data) if len(s)+len(b)<=MAX_SHARD]
        if choices:j=min(choices)[1]
        else:j=len(shard_data);shard_data.append(bytearray())
        offset=len(shard_data[j]);shard_data[j].extend(b);asset_records[i]={'shard':j,'offset':offset,'length':len(b)}
    assert all(x is not None for x in asset_records)
    for old in dest.glob('shard-*.bin'):old.unlink()
    for j,s in enumerate(shard_data):
        assert len(s)<=MAX_SHARD
        (dest/f'shard-{j:03d}.bin').write_bytes(s)
    # Verify on-disk shard byte slices match each original lossless PNG.
    checked_shards=[(dest/f'shard-{j:03d}.bin').read_bytes() for j in range(len(shard_data))]
    for i,r in enumerate(asset_records):
        s=checked_shards[r['shard']]
        assert s[r['offset']:r['offset']+r['length']]==blobs[i]
    man={'models':models,'assets':asset_records}
    raw=json.dumps(man,separators=(',',':'),ensure_ascii=False).encode()
    (dest/'manifest.json').write_bytes(raw)
    (dest/'provenance.json').write_text(json.dumps(provenance,separators=(',',':'),ensure_ascii=False))
    stats={'model_count':len(models),'unique_assets':len(blobs),'asset_references':sum(map(len,uses)),'logical_png_bytes':logical_bytes,'deduplicated_png_bytes':sum(map(len,blobs)),'shards':len(shard_data),'max_shard_bytes':max(map(len,shard_data)),'manifest_bytes':len(raw),'default_composite_exact_count':sum(x['packed_vs_normalized_default_exact'] for x in validation),'models':validation}
    (dest/'validation.json').write_text(json.dumps(stats,separators=(',',':'),ensure_ascii=False))
    # Include path resolves relative to generated Rust source under runtime/src.
    rust='// @generated by tools/build_roster_asset_pack.py; do not edit.\nconst SHARDS: &[&[u8]] = &[\n'+''.join(f'    include_bytes!("../../web/roster-sprite/shard-{j:03d}.bin"),\n' for j in range(len(shard_data)))+'];\n'
    (repo/'runtime/src/roster_asset_shards.rs').write_text(rust)
    print(json.dumps({k:v for k,v in stats.items() if k!='models'},indent=2))
    if len(raw)>MAX_SHARD:print('WARNING manifest exceeds target 180KiB')
if __name__=='__main__':main()

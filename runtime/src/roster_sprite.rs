//! Approved roster art, independent of simulation state. Source pixels are packed
//! losslessly; wheel assemblies use authored offsets, radii and rotation axes.
//! Texture decoding and paint material generation happen only on bounded-cache misses.
use eframe::egui::{self, Color32, Pos2, Rect, TextureHandle, Vec2};
use image::{Rgba, RgbaImage};
use serde::Deserialize;
use std::{cell::RefCell, collections::{HashMap, VecDeque}, sync::OnceLock};
use super::{profile, sprite::{self, texture}};

const MANIFEST: &str = include_str!("../../web/roster-sprite/manifest.json");
include!("roster_asset_shards.rs");
const STATIC_COUNT:usize=112;
const STATIC_BYTES:usize=48*1024*1024;
const DYNAMIC_COUNT:usize=20;
const DYNAMIC_BYTES:usize=36*1024*1024;
const LEGACY_W:f32=963.;
const LEGACY_H:f32=357.;
const UV:Rect=Rect::from_min_max(Pos2::ZERO,Pos2::new(1.,1.));

#[derive(Deserialize)]
struct Root { models:Vec<Model>,assets:Vec<Asset> }
#[derive(Deserialize)]
struct Asset { shard:usize,offset:usize,length:usize }
#[derive(Deserialize)]
struct Model {
    id:u32,key:String,canvas:[f32;2],ground_y:f32,body_pivot:[f32;2],
    body:Layer,underlay:Layer,axles:[Axle;2],paint_masks:Vec<Mask>,
    factory_palette:Vec<serde_json::Value>,default_rgb:[u8;3],
    #[serde(default)]neutral:Option<Layer>,
    #[serde(default)]illumination:Vec<Light>,
}
#[derive(Deserialize,Clone)]
struct Layer { asset:usize,offset:[f32;2],size:[f32;2],rotate:bool,wheel_surface:bool,z:i32 }
#[derive(Deserialize)]
struct Axle { center:[f32;2],radius:f32,mechanicals:Vec<Layer>,#[serde(default)]wheel_variants:HashMap<String,Layer> }
#[derive(Deserialize)]
struct Mask { name:String,asset:usize,channel:u8 }
#[derive(Deserialize)]
struct Light { id:String,layer:Layer }

fn manifest()->&'static Root {
    static ROOT:OnceLock<Root>=OnceLock::new();
    ROOT.get_or_init(||serde_json::from_str(MANIFEST).expect("validated roster sprite manifest"))
}
fn model(id:u32)->Option<&'static Model>{manifest().models.iter().find(|m|m.id==id)}
fn asset_bytes(index:usize)->Option<&'static [u8]>{
    let a=manifest().assets.get(index)?;
    SHARDS.get(a.shard)?.get(a.offset..a.offset.checked_add(a.length)?)
}
fn png(index:usize)->Option<RgbaImage>{
    Some(image::load_from_memory(asset_bytes(index)?).ok()?.to_rgba8())
}
fn vec(v:[f32;2])->Vec2{Vec2::new(v[0],v[1])}
fn is_ek(m:&Model)->bool{m.key=="civic-ek-fixture"}

#[derive(Clone,Copy,Debug,PartialEq)]
pub(super) struct Geometry {
    pub canvas:[f32;2],pub axles:[[f32;2];2],pub radii:[f32;2],
    pub ground_y:f32,pub body_pivot:[f32;2],
}
pub(super) fn geometry(id:u32)->Option<Geometry>{
    let m=model(id)?;
    Some(Geometry{canvas:m.canvas,axles:[m.axles[0].center,m.axles[1].center],
        radii:[m.axles[0].radius,m.axles[1].radius],ground_y:m.ground_y,body_pivot:m.body_pivot})
}
pub(super) fn has_model(id:u32)->bool{model(id).is_some()}
/// Factory colors are data, not arbitrary replacement swatches.
pub(super) fn factory_palette(id:u32)->Option<Vec<(String,[u8;3])>>{
    let m=model(id)?;
    Some(m.factory_palette.iter().filter_map(|v|{
        if v.get("availability").and_then(|v|v.as_str())==Some("special_order"){return None}
        let name=v.get("name")?.as_str()?.to_owned();
        let rgb=v.get("rgb")?;
        let rgb=if let Some(a)=rgb.as_array(){
            if a.len()!=3{return None}
            [u8::try_from(a[0].as_u64()?).ok()?,u8::try_from(a[1].as_u64()?).ok()?,u8::try_from(a[2].as_u64()?).ok()?]
        }else if let Some(s)=rgb.as_str(){
            let s=s.trim_start_matches('#');if s.len()!=6||!s.is_ascii(){return None}
            [u8::from_str_radix(&s[0..2],16).ok()?,u8::from_str_radix(&s[2..4],16).ok()?,u8::from_str_radix(&s[4..6],16).ok()?]
        }else{return None};
        Some((name,rgb))
    }).collect())
}

/// Full authored canvas, uniformly scaled and positioned at actual tire contact.
/// The transparent canvas margin below ground may extend beyond the layout box;
/// visible pixels above the contact line remain within the requested bounds.
pub(super) fn fit(bounds:Rect,id:u32)->Option<Rect>{
    let g=geometry(id)?;
    if !bounds.is_finite()||bounds.width()<=0.||bounds.height()<=0.||g.canvas[0]<=0.||g.ground_y<=0.{return None}
    let s=(bounds.width()/g.canvas[0]).min(bounds.height()/g.ground_y);
    let size=vec(g.canvas)*s;
    Some(Rect::from_min_size(Pos2::new(bounds.center().x-size.x/2.,bounds.bottom()-g.ground_y*s),size))
}

/// Legacy controls still have eight save slots. Group independently authored
/// actual panels into those slots, including camelCase and snake_case source IDs.
/// Roof/quarter/trunk/mirror/fuel flap follow bodywork; handles follow doors.
fn legacy_panel(name:&str)->usize{
    let n:String=name.chars().filter(|c|c.is_ascii_alphanumeric()).flat_map(char::to_lowercase).collect();
    if n.contains("spoiler")||n=="wing"||n=="rearwing"{7}
    else if n.contains("bumper")&&n.contains("rear"){0}
    else if n.contains("bumper")&&n.contains("front"){6}
    else if n.contains("door")&&!n.contains("fuel")||n.contains("handle"){2}
    else if n.contains("rocker")||n.contains("sill")||n.contains("sideskirt"){3}
    else if n.contains("frontfender")||n=="fender"||n=="frontwing"{4}
    else if n=="hood"||n=="bonnet"{5}
    else{1}
}
fn lum(p:[f32;3])->f32{0.22*p[0]+0.66*p[1]+0.12*p[2]}
fn f3(p:[u8;3])->[f32;3]{[p[0]as f32,p[1]as f32,p[2]as f32]}
fn clamp8(v:f32)->u8{v.round().clamp(0.,255.)as u8}

/// Only these package generators explicitly attest the RGB of the independently
/// re-rendered neutral image. Other neutral assets are not assumed calibrated.
fn neutral_rgb(m:&Model)->Option<[u8;3]>{
    if is_ek(m){Some([128,131,134])}
    else if ["accord-","focus-","mazda6-","mx5-","brz-","gr86-"].iter().any(|s|m.key.starts_with(s)){Some([128;3])}
    else{None}
}
struct DecodedMasks {
    packed:HashMap<usize,RgbaImage>,
}
impl DecodedMasks{
    fn new(m:&Model,size:(u32,u32))->Option<Self>{
        let mut packed=HashMap::new();
        for x in &m.paint_masks{
            if x.channel>3{return None}
            if !packed.contains_key(&x.asset){
                let im=png(x.asset)?;if im.dimensions()!=size{return None}
                packed.insert(x.asset,im);
            }
        }
        Some(Self{packed})
    }
    fn at(&self,m:&Mask,idx:usize)->u8{self.packed[&m.asset].as_raw()[4*idx+m.channel as usize]}
}
fn recolored(m:&Model,palette:[u32;8])->Option<RgbaImage>{
    let mut out=png(m.body.asset)?;
    // Named stock vehicles use the artist's exact factory image, not the old
    // fictional Civic teal slot. EK retains the original saved palette meaning.
    if !is_ek(m)&&palette==[0;8]{return Some(out)}
    let masks=DecodedMasks::new(m,out.dimensions())?;
    let neutral=match(m.neutral.as_ref(),neutral_rgb(m)){
        (Some(layer),Some(rgb))=>png(layer.asset).filter(|p|p.dimensions()==out.dimensions()).map(|p|(p,rgb)),
        _=>None,
    };
    let factory=f3(m.default_rgb);let factory_l=lum(factory);
    let selected:[Option<[f32;3]>;8]=std::array::from_fn(|i|{
        if !is_ek(m)&&palette[i]==0{None}else{Some(f3(profile::paint_rgb(palette[i])))}
    });
    let slots:Vec<usize>=m.paint_masks.iter().map(|x|legacy_panel(&x.name)).collect();
    for (idx,px) in out.pixels_mut().enumerate(){
        if px[3]==0{continue}
        let orig=[px[0]as f32,px[1]as f32,px[2]as f32];
        let mut coverage=[0f32;8];let mut sum=0.;
        for (mask,slot) in m.paint_masks.iter().zip(&slots){
            let a=f32::from(masks.at(mask,idx));coverage[*slot]+=a;sum+=a;
        }
        if sum<=0.{continue}
        let mut weighted=[0.;3];let mut chosen=0.;
        for i in 0..8{
            if let Some(c)=selected[i]{
                let a=coverage[i];if a>0.{chosen+=a;for ch in 0..3{weighted[ch]+=a*c[ch];}}
            }
        }
        if chosen<=0.{continue}
        for c in &mut weighted{*c/=chosen}
        let mut result:Option<[f32;3]>=None;
        // Two real composited renders give a per-pixel linear response to
        // pigment. Fixed component highlights and alpha remain unchanged.
        if let Some((ref neu,nrgb))=neutral{
            let n=&neu.as_raw()[4*idx..4*idx+3];let nrgb=f3(nrgb);
            let (mut dot,mut denom)=(0.,0.);
            for ch in 0..3{let diff=factory[ch]-nrgb[ch];dot+=diff*(orig[ch]-n[ch]as f32);denom+=diff*diff;}
            if denom>50.{
                let gain=(dot/denom).clamp(0.,1.25);let f=(chosen/sum).clamp(0.,1.);
                result=Some(std::array::from_fn(|ch|orig[ch]+gain*(weighted[ch]-factory[ch])*f));
            }
        }
        // Generic fallback from the source paint's luminance: multiplicative
        // shadows, and highlight rolloff towards white. Blend only true mask
        // coverage, never a guessed geometric or colour-keyed region.
        let c=result.unwrap_or_else(||{
            let l=lum(orig);let w=(chosen/sum.max(255.)).clamp(0.,1.);
            std::array::from_fn(|ch|{
                let target=if l<=factory_l{
                    weighted[ch]*(l/factory_l.max(1.)).clamp(0.,1.)
                }else{
                    weighted[ch]+(255.-weighted[ch])*((l-factory_l)/(255.-factory_l).max(1.)).clamp(0.,1.)
                };
                orig[ch]+(target-orig[ch])*w
            })
        });
        for ch in 0..3{px[ch]=clamp8(c[ch]);}
    }
    Some(out)
}
fn mask_image(m:&Model,panel:usize,carbon:bool)->Option<RgbaImage>{
    let body=png(m.body.asset)?;let (w,h)=body.dimensions();let masks=DecodedMasks::new(m,(w,h))?;
    let slots:Vec<usize>=m.paint_masks.iter().map(|x|legacy_panel(&x.name)).collect();
    Some(RgbaImage::from_fn(w,h,|x,y|{
        let idx=(y*w+x)as usize;
        let body_px=body.get_pixel(x,y);
        let a=m.paint_masks.iter().zip(&slots).filter(|(_,s)|if carbon{matches!(**s,4|5)}else{**s==panel})
            .fold(0u16,|sum,(mask,_)|sum.saturating_add(masks.at(mask,idx)as u16)).min(u16::from(body_px[3]))as u8;
        if carbon{
            let l=lum([body_px[0]as f32,body_px[1]as f32,body_px[2]as f32]);
            let weave=if ((x/3)+(y/3))%2==0{3.}else{-3.};
            let value=(l*0.39+weave+10.).clamp(12.,120.)as u8;
            Rgba([value,value.saturating_add(3),value.saturating_add(6),a])
        }else{Rgba([255,255,255,a])}
    }))
}

// A bounded LRU stores GPU handles only; compressed bytes remain static.
// A texture is cloned before painting so a later eviction cannot invalidate
// the handle during the call. No decoded full-roster images at startup.
struct Entry<K>{key:K,texture:TextureHandle,bytes:usize}
struct Cache<K>{entries:VecDeque<Entry<K>>,bytes:usize,max_count:usize,max_bytes:usize}
impl<K:PartialEq> Cache<K>{
    fn new(max_count:usize,max_bytes:usize)->Self{Self{entries:VecDeque::new(),bytes:0,max_count,max_bytes}}
    fn get(&mut self,key:&K)->Option<TextureHandle>{
        let i=self.entries.iter().position(|x|&x.key==key)?;
        let e=self.entries.remove(i)?;let t=e.texture.clone();self.entries.push_back(e);Some(t)
    }
    fn insert(&mut self,key:K,texture:TextureHandle,bytes:usize)->TextureHandle{
        let t=texture.clone();self.entries.push_back(Entry{key,texture,bytes});self.bytes+=bytes;
        while self.entries.len()>1&&(self.entries.len()>self.max_count||self.bytes>self.max_bytes){
            if let Some(e)=self.entries.pop_front(){self.bytes=self.bytes.saturating_sub(e.bytes);}
        }
        t
    }
}
#[derive(Clone,Copy,PartialEq,Eq)]
enum DynamicKey{Paint(u32,[u32;8]),Highlight(u32,usize),Carbon(u32),LegacyWing}
pub(super) struct RosterArt{
    ctx:egui::Context,
    assets:RefCell<Cache<usize>>,
    dynamic:RefCell<Cache<DynamicKey>>,
}
impl RosterArt{
    pub(super) fn new(ctx:&egui::Context)->Self{Self{
        ctx:ctx.clone(),assets:RefCell::new(Cache::new(STATIC_COUNT,STATIC_BYTES)),
        dynamic:RefCell::new(Cache::new(DYNAMIC_COUNT,DYNAMIC_BYTES)),
    }}
    fn asset(&self,id:usize)->Option<TextureHandle>{
        if let Some(t)=self.assets.borrow_mut().get(&id){return Some(t)}
        let im=png(id)?;let bytes=im.len();
        Some(self.assets.borrow_mut().insert(id,texture(&self.ctx,&format!("roster-asset-{id}"),im),bytes))
    }
    fn dynamic(&self,key:DynamicKey,make:impl FnOnce()->Option<RgbaImage>)->Option<TextureHandle>{
        if let Some(t)=self.dynamic.borrow_mut().get(&key){return Some(t)}
        let im=make()?;let bytes=im.len();
        Some(self.dynamic.borrow_mut().insert(key,texture(&self.ctx,"roster-dynamic",im),bytes))
    }
    fn body_texture(&self,m:&Model,palette:Option<[u32;8]>)->Option<TextureHandle>{
        match palette{
            None=>self.asset(m.body.asset),
            Some(c) if !is_ek(m)&&c==[0;8]=>self.asset(m.body.asset),
            Some(c)=>self.dynamic(DynamicKey::Paint(m.id,c),||recolored(m,c))
        }
    }
    /// Default public draw: source fitting, no inherited active player
    /// equipment. Race and garage callers choose the active-aware API.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw(&self,p:&egui::Painter,bounds:Rect,id:u32,angles:[f32;2],pitch:f32,heave:f32,heading:f32,tint:Color32,wheels:[bool;2],palette:Option<[u32;8]>,rim:u32,modified:bool,extra_wheel:Option<&TextureHandle>)->bool{
        self.draw_active(p,bounds,id,angles,pitch,heave,heading,tint,wheels,palette,rim,modified,extra_wheel,false)
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_active(&self,p:&egui::Painter,bounds:Rect,id:u32,angles:[f32;2],pitch:f32,heave:f32,heading:f32,tint:Color32,wheels:[bool;2],palette:Option<[u32;8]>,rim:u32,modified:bool,extra_wheel:Option<&TextureHandle>,active:bool)->bool{
        self.draw_active_lit(p,bounds,id,angles,pitch,heave,heading,tint,wheels,palette,rim,modified,extra_wheel,active,false)
    }
    /// Source-supported rear-lamp overlay only; no headlamp/indicator is
    /// enabled by braking. Cars without a source state remain unchanged.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_lit(&self,p:&egui::Painter,bounds:Rect,id:u32,angles:[f32;2],pitch:f32,heave:f32,heading:f32,tint:Color32,wheels:[bool;2],palette:Option<[u32;8]>,rim:u32,modified:bool,extra_wheel:Option<&TextureHandle>,brake:bool)->bool{
        self.draw_active_lit(p,bounds,id,angles,pitch,heave,heading,tint,wheels,palette,rim,modified,extra_wheel,false,brake)
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_active_lit(&self,p:&egui::Painter,bounds:Rect,id:u32,angles:[f32;2],pitch:f32,heave:f32,heading:f32,tint:Color32,wheels:[bool;2],palette:Option<[u32;8]>,rim:u32,modified:bool,extra_wheel:Option<&TextureHandle>,active:bool,brake:bool)->bool{
        let Some(rect)=fit(bounds,id)else{return false};
        self.draw_exact_active_lit(p,rect,id,angles,pitch,heave,heading,tint,wheels,palette,rim,modified,extra_wheel,active,brake)
    }
    /// Dyno/other landmarks may already use the full authored canvas rectangle.
    /// Do not re-fit that rectangle or move the actual axle contact.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_exact(&self,p:&egui::Painter,rect:Rect,id:u32,angles:[f32;2],pitch:f32,heave:f32,heading:f32,tint:Color32,wheels:[bool;2],palette:Option<[u32;8]>,rim:u32,modified:bool,extra_wheel:Option<&TextureHandle>)->bool{
        self.draw_exact_active(p,rect,id,angles,pitch,heave,heading,tint,wheels,palette,rim,modified,extra_wheel,false)
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_exact_active(&self,p:&egui::Painter,rect:Rect,id:u32,angles:[f32;2],pitch:f32,heave:f32,heading:f32,tint:Color32,wheels:[bool;2],palette:Option<[u32;8]>,rim:u32,modified:bool,extra_wheel:Option<&TextureHandle>,active:bool)->bool{
        self.draw_exact_active_lit(p,rect,id,angles,pitch,heave,heading,tint,wheels,palette,rim,modified,extra_wheel,active,false)
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_exact_active_lit(&self,p:&egui::Painter,rect:Rect,id:u32,angles:[f32;2],pitch:f32,heave:f32,heading:f32,tint:Color32,wheels:[bool;2],palette:Option<[u32;8]>,rim:u32,modified:bool,extra_wheel:Option<&TextureHandle>,active:bool,brake:bool)->bool{
        let Some(m)=model(id)else{return false};
        if !rect.is_finite()||rect.width()<=0.||m.canvas[0]<=0.{return false}
        let s=rect.width()/m.canvas[0];
        let origin=rect.min;let pivot=origin+vec(m.body_pivot)*s;
        let chassis_heading=origin+vec(m.canvas)*s*0.5;
        // Legacy heave was measured in 963-pixel source units; normalize
        // to native source width so suspension travel does not scale by trim.
        let heave=heave*m.canvas[0]/LEGACY_W;
        let draw_layer=|tex:&TextureHandle,r:Rect,c:Pos2,a:f32,chassis:bool|{
            if a==0.&&heading==0.&&(!chassis||(pitch==0.&&heave==0.)){
                p.image(tex.id(),r,UV,tint);return
            }
            let mut mesh=egui::Mesh::with_texture(tex.id());mesh.add_rect_with_uv(r,UV,tint);
            rotate(&mut mesh,c,a);
            if chassis{
                rotate(&mut mesh,pivot,pitch);
                for v in &mut mesh.vertices{v.pos.y+=heave*s;}
            }
            rotate(&mut mesh,chassis_heading,heading);
            p.add(egui::Shape::mesh(mesh));
        };
        let body_rect=|l:&Layer|Rect::from_min_size(origin+vec(l.offset)*s,vec(l.size)*s);
        let Some(under)=self.asset(m.underlay.asset)else{return false};
        let Some(body)=self.body_texture(m,palette)else{return false};
        draw_layer(&under,body_rect(&m.underlay),pivot,0.,true);

        let legacy_active=is_ek(m)&&active&&super::de_f_status(276,0)!=0;
        let tire_factor=if legacy_active{(super::de_f_status(326,0)as f32/285.).clamp(0.95,1.05)}else{1.};
        for (i,ax) in m.axles.iter().enumerate(){
            let c=origin+vec(ax.center)*s;
            let brake_factor=if legacy_active&&i==1&&super::de_f_status(105,12)==204{300./262.}else{1.};
            if !wheels[i]{
                // Hub dyno removes tire/rim only, not rotor or stationary caliper.
                let center=rotate_pos(c,chassis_heading,heading);
                p.circle_filled(center,ax.radius*s*0.92,Color32::from_rgb(24,38,45));
            }
            let variant=if wheels[i]&&extra_wheel.is_none(){
                if is_ek(m){
                    if rim==65||(rim==0&&modified){ax.wheel_variants.get("wheel-gold6")}
                    else if rim==66{ax.wheel_variants.get("wheel-factory14")}
                    else{ax.wheel_variants.get(&rim.to_string())}
                }else{ax.wheel_variants.get(&rim.to_string())}
            }else{None};
            let replacing=wheels[i]&&(variant.is_some()||extra_wheel.is_some());
            let mut layers:Vec<&Layer>=ax.mechanicals.iter().collect();layers.sort_by_key(|l|l.z);
            for l in layers{
                if l.wheel_surface&&(!wheels[i]||replacing){continue}
                let Some(t)=self.asset(l.asset)else{return false};
                let factor=if l.wheel_surface{tire_factor}else{brake_factor};
                let r=Rect::from_min_size(c+vec(l.offset)*s*factor,vec(l.size)*s*factor);
                draw_layer(&t,r,c,if l.rotate{angles[i]}else{0.},false);
            }
            if wheels[i]{
                if let Some(t)=extra_wheel{
                    let r=Rect::from_center_size(c,Vec2::splat(2.*ax.radius*s*tire_factor));
                    draw_layer(t,r,c,angles[i],false);
                }else if let Some(l)=variant{
                    let Some(t)=self.asset(l.asset)else{return false};
                    let r=Rect::from_min_size(c+vec(l.offset)*s*tire_factor,vec(l.size)*s*tire_factor);
                    draw_layer(&t,r,c,if l.rotate{angles[i]}else{0.},false);
                }
            }
        }
        draw_layer(&body,body_rect(&m.body),pivot,0.,true);

        // Equipment overlays remain presentation-only, mounted on the new
        // approved EK chassis. Carbon uses actual mask membership. The old
        // detachable drag wing is an approximate legacy overlay, not a new
        // permanent shell or a claim of exact-fit OEM geometry.
        if legacy_active&&super::de_f_status(105,50)==194{
            if let Some(t)=self.dynamic(DynamicKey::Carbon(m.id),||mask_image(m,5,true)){
                draw_layer(&t,body_rect(&m.body),pivot,0.,true);
            }
        }
        if legacy_active&&super::de_f_status(105,52)==198{
            if let Some(t)=self.dynamic(DynamicKey::LegacyWing,||{
                Some(sprite::svg(include_bytes!("../assets/drag-wing.svg"),LEGACY_W as u32,LEGACY_H as u32))
            }){
                // Source overlay mounts at original x=125..183, y=21..24.
                // New hatch spoiler attachment is x195..272,y33..59.
                let k=m.canvas[0]/LEGACY_W;
                let off=Vec2::new(195.-125.*k,42.-24.*k);
                let r=Rect::from_min_size(origin+off*s,Vec2::new(LEGACY_W,LEGACY_H)*k*s);
                draw_layer(&t,r,pivot,0.,true);
            }
        }
        // The approved pack contains explicit source rear-on art for some
        // models. Use that exact image when braking; do not synthesize an
        // intensity change or mistake an ambient/headlamp for a rear light.
        if brake{
            let mut lights:Vec<&Light>=m.illumination.iter().filter(|l|rear_light_state(&l.id)).collect();
            lights.sort_by_key(|l|l.layer.z);
            for l in lights{
                if let Some(t)=self.asset(l.layer.asset){
                    draw_layer(&t,body_rect(&l.layer),pivot,0.,true);
                }
            }
        }
        true
    }
    pub(super) fn highlight(&self,p:&egui::Painter,bounds:Rect,id:u32,panel:usize)->bool{
        let Some(r)=fit(bounds,id)else{return false};self.highlight_exact(p,r,id,panel)
    }
    pub(super) fn highlight_panel(&self,p:&egui::Painter,bounds:Rect,id:u32,panel:usize)->bool{self.highlight(p,bounds,id,panel)}
    pub(super) fn highlight_exact(&self,p:&egui::Painter,rect:Rect,id:u32,panel:usize)->bool{
        let Some(m)=model(id)else{return false};
        if panel>=8||!m.paint_masks.iter().any(|x|legacy_panel(&x.name)==panel){return false}
        let Some(t)=self.dynamic(DynamicKey::Highlight(id,panel),||mask_image(m,panel,false))else{return false};
        let s=rect.width()/m.canvas[0];let r=Rect::from_min_size(rect.min+vec(m.body.offset)*s,vec(m.body.size)*s);
        p.image(t.id(),r,UV,Color32::from_rgba_unmultiplied(230,255,226,68));true
    }
}
fn rear_light_state(id:&str)->bool{
    let name:String=id.chars().filter(|c|c.is_ascii_alphanumeric()).flat_map(char::to_lowercase).collect();
    matches!(name.as_str(),"taillighton"|"taillightson"|"taillampon"|"taillampson"|
        "brakelighton"|"brakelightson"|"brakelampon"|"brakelampson"|
        "rearlighton"|"rearlightson"|"rearlampon"|"rearlampson")
}
fn rotate_pos(v:Pos2,c:Pos2,a:f32)->Pos2{
    if a==0.{return v}
    let (sn,cs)=a.sin_cos();let d=v-c;c+Vec2::new(d.x*cs-d.y*sn,d.x*sn+d.y*cs)
}
fn rotate(mesh:&mut egui::Mesh,c:Pos2,a:f32){
    if a!=0.{for v in &mut mesh.vertices{v.pos=rotate_pos(v.pos,c,a);}}
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn manifest_asset_ranges_and_geometry(){
        let r=manifest();assert!(!r.models.is_empty());let mut ids=std::collections::HashSet::new();
        for m in &r.models{
            assert!(ids.insert(m.id));let g=geometry(m.id).unwrap();
            assert!(g.canvas[0]>0.&&g.canvas[1]>0.&&g.ground_y<=g.canvas[1]);
            assert!(g.axles[0][0]<g.axles[1][0]);
            let bounds=Rect::from_min_size(Pos2::new(11.,30.),Vec2::new(987.,350.));
            let rect=fit(bounds,m.id).unwrap();let s=rect.width()/g.canvas[0];
            assert!((rect.min.y+g.ground_y*s-bounds.bottom()).abs()<0.001);
            assert!((rect.height()/rect.width()-g.canvas[1]/g.canvas[0]).abs()<1e-5);
            for ax in &m.axles{
                assert!(ax.radius>0.&&ax.center[0]>=ax.radius&&ax.center[0]+ax.radius<=m.canvas[0]+2.);
                for l in ax.mechanicals.iter().chain(ax.wheel_variants.values()){
                    assert!(asset_bytes(l.asset).is_some());assert!(l.size[0]>0.&&l.size[1]>0.);
                }
                assert!(ax.mechanicals.iter().any(|l|!l.rotate&&!l.wheel_surface));
            }
            for l in [&m.body,&m.underlay]{assert!(asset_bytes(l.asset).is_some());}
            for mask in &m.paint_masks{assert!(mask.channel<4);assert!(asset_bytes(mask.asset).is_some());}
            for light in &m.illumination{assert!(!light.id.is_empty());assert!(asset_bytes(light.layer.asset).is_some());}
        }
    }
    #[test]fn legacy_panel_aliases_are_correct(){
        for (n,i) in [("rear-bumper",0),("rearBumper",0),("roof",1),("fuelDoor",1),("frontDoor",2),("rear_handle",2),("rocker",3),("frontFender",4),("hood",5),("front_bumper",6),("hatch_spoiler",7),("deck-spoiler",7)]{
            assert_eq!(legacy_panel(n),i,"{}",n);
        }
    }
    #[test]fn source_factory_and_panel_repaint_do_not_touch_fixed_art(){
        let named=manifest().models.iter().find(|m|!is_ek(m)).unwrap();
        let base=png(named.body.asset).unwrap();
        assert_eq!(recolored(named,[0;8]).unwrap(),base);
        let mut pal=[0;8];pal[5]=profile::custom_paint([210,35,77]);
        let changed=recolored(named,pal).unwrap();let mask=mask_image(named,5,false).unwrap();
        let mut visible=0;
        for ((a,b),m) in base.pixels().zip(changed.pixels()).zip(mask.pixels()){
            assert_eq!(a[3],b[3]);if a!=b{assert!(m[3]>0);visible+=1;}
        }
        assert!(visible>0);
        let ek=manifest().models.iter().find(|m|is_ek(m)).unwrap();
        let body=png(ek.body.asset).unwrap();let legacy=recolored(ek,[0;8]).unwrap();
        assert_ne!(body,legacy,"legacy palette zero remains original saved teal, not factory amethyst");
    }
    #[test]fn packed_mask_planes_and_source_illumination_bounds(){
        let mut rear_count=0;
        for m in &manifest().models{
            let body=png(m.body.asset).unwrap();
            let masks=DecodedMasks::new(m,body.dimensions()).unwrap();
            // Coverage is checked from decoded packed channels, even if
            // another channel used for storage alpha is zero.
            let mut visible=0usize;
            for mask in &m.paint_masks{
                let plane=&masks.packed[&mask.asset];
                assert_eq!(plane.dimensions(),body.dimensions());
                // Some original masks are deliberately empty (fixed-colour
                // mirror/trim). Preserve them rather than inventing coverage.
                for (p,b) in plane.pixels().zip(body.pixels()){
                    if p[mask.channel as usize]!=0{assert!(b[3]>0);visible+=1;}
                }
            }
            assert!(visible>0);
            for light in &m.illumination{
                let l=&light.layer;let image=png(l.asset).unwrap();
                assert!(image.pixels().any(|p|p[3]>0));
                assert!(!l.rotate&&!l.wheel_surface);
                assert!(l.offset[0]>=0.&&l.offset[1]>=0.&&l.offset[0]+l.size[0]<=m.canvas[0]+0.01&&l.offset[1]+l.size[1]<=m.canvas[1]+0.01);
                assert!((image.width()as f32-l.size[0]).abs()<0.01&&(image.height()as f32-l.size[1]).abs()<0.01);
                if rear_light_state(&light.id){rear_count+=1;assert!(l.offset[0]<m.canvas[0]*0.5);}
            }
        }
        assert!(rear_count>0,"expected source-supported rear lamp overlays in roster");
        assert!(rear_light_state("taillight_on")&&rear_light_state("brake-lamps-on"));
        assert!(!rear_light_state("headlight_on")&&!rear_light_state("front_indicator_on"));
    }
    #[test]fn centered_rotation_and_fit_are_stable(){
        let c=Pos2::new(240.,280.);assert_eq!(rotate_pos(c,c,1.2),c);
        let p=rotate_pos(c+Vec2::new(20.,0.),c,std::f32::consts::FRAC_PI_2);
        assert!((p.x-c.x).abs()<1e-5&&(p.y-c.y-20.).abs()<1e-5);
    }
}

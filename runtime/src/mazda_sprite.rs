//! Approved Mazda3 BP 2025 body families. Two body masters, independently
//! rotating wheels/rotors and stationary calipers, with factory trim overlays.
//! Presentation only: coordinates are authored sprite pixels, not physics.
use eframe::egui::{self, Color32, Pos2, Rect, TextureHandle, Vec2};
use image::RgbaImage;
use serde::Deserialize;
use super::sprite::texture;
const W:f32=1190.;const H:f32=418.;
const AXLES:[(f32,f32,f32);2]=[(237.,310.,91.),(971.,310.,91.)];
const SCALE:f32=0.959156785;
const PIVOT:Vec2=Vec2::new(595.,252.);
const FACTORY:&str=include_str!("../../web/mazda3-sprite/manifest.json");

#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
struct Root{models:Vec<Model>}
#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
struct Model{
    model_id:u32,body:String,default_rgb:[u8;3],paint_mask:String,overlays:Vec<String>,
    wheel:String,front_rotor:String,front_caliper:String,rear_rotor:String,rear_caliper:String,
    driven_axles:[bool;2],tire_radius_metres:f64,factory_palette:Vec<Swatch>,
}
#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
struct Swatch{name:String,render_rgb_approx:[u8;3],availability_verified:bool}
pub(super) fn factory_palette(id:u32)->Option<Vec<(String,[u8;3])>>{
    static PALETTES:std::sync::OnceLock<Vec<(u32,Vec<(String,[u8;3])>)>>=std::sync::OnceLock::new();
    PALETTES.get_or_init(||manifest().models.into_iter().map(|m|(m.model_id,m.factory_palette.into_iter().filter(|c|c.availability_verified).map(|c|(c.name,c.render_rgb_approx)).collect())).collect()).iter().find(|(m,_)|*m==id).map(|(_,p)|p.clone())
}
fn manifest()->Root{serde_json::from_str(FACTORY).expect("validated Mazda sprite manifest")}
fn bytes(path:&str)->&'static [u8]{
    macro_rules! assets {($($s:literal),*$(,)?)=>{match path {$($s=>include_bytes!(concat!("../../web/mazda3-sprite/",$s)),)* _=>panic!("unknown Mazda sprite asset {path}")}}}
    assets!("sedan/body.png","sport/body.png","sedan/paint-mask.png","sport/paint-mask.png","sedan-turbo-paint.png","sport-turbo-paint.png","sedan/underlay.png","sport/underlay.png","wheel-16-silver.png","wheel-18-dark.png","wheel-18-black.png","rotor-280-front.png","rotor-295-front.png","rotor-265-rear.png","caliper-280-front.png","caliper-295-front.png","caliper-265-rear.png","gt-led-signature.png","turbo-black-mirror.png","turbo-black-wing.png")
}
fn png(path:&str)->RgbaImage{image::load_from_memory(bytes(path)).expect("approved Mazda PNG").to_rgba8()}
/// Same palette formula as the source sprite package. Preserve all nonpaint
/// pixels exactly; a Turbo mirror has a trim-specific mask exclusion.
fn painted(model:&Model)->RgbaImage{painted_rgb(model,model.default_rgb)}
fn painted_rgb(model:&Model,rgb:[u8;3])->RgbaImage{
    let mut body=png(&format!("{}/body.png",model.body));let mask=png(&model.paint_mask);
    assert_eq!(body.dimensions(),mask.dimensions());
    for(p,m) in body.pixels_mut().zip(mask.pixels()){
        if m[3]==0{continue}
        let lum=p[0]as f32*0.22+p[1]as f32*0.66+p[2]as f32*0.12;
        let a=m[3]as f32/255.;
        for i in 0..3{let c=rgb[i]as f32;let t=lum/124.*c+((lum-140.)/100.).clamp(0.,0.5)*(255.-c)*0.18;
            p[i]=(p[i]as f32+(t-p[i]as f32)*a).clamp(0.,255.).round()as u8}
    }
    body
}
struct Art{model:Model,body:TextureHandle,under:TextureHandle,mechanics:[TextureHandle;5],overlays:Vec<TextureHandle>}
pub(super) struct MazdaArt{models:Vec<Art>,active:Option<(u32,[u8;3],TextureHandle)>}
pub(super) fn has_model(model:u32)->bool{(8..=13).contains(&model)}
pub(super) fn geometry(model:u32)->Option<([bool;2],f64)>{
    match model {8|11=>Some(([false,true],0.3262)),9=>Some(([true,true],0.3262)),10|13=>Some(([true,true],0.32535)),12=>Some(([false,true],0.32535)),_=>None}
}
/// Fit the actual source aspect ratio in any existing layout rectangle, and
/// keep both tire contacts aligned to its bottom edge. Never stretch artwork.
pub(super) fn fit(bounds:Rect)->Rect{
    let s=(bounds.width()/W).min(bounds.height()/H);
    let size=Vec2::new(W*s,H*s);Rect::from_min_size(Pos2::new(bounds.center().x-size.x/2.,bounds.bottom()-size.y),size)
}
fn rotate(mesh:&mut egui::Mesh,c:Pos2,a:f32){if a!=0.{let (sn,cs)=a.sin_cos();for v in &mut mesh.vertices{let d=v.pos-c;v.pos=c+Vec2::new(d.x*cs-d.y*sn,d.x*sn+d.y*cs)}}}
impl MazdaArt{
    pub(super) fn new(ctx:&egui::Context)->Self{
        // Deduplicate immutable underlays, spokes and brake textures across
        // trims. Only six palette-dependent body textures are distinct.
        use std::collections::HashMap;
        let mut textures=HashMap::<String,TextureHandle>::new();
        let mut get=|p:&str|textures.entry(p.into()).or_insert_with(||texture(ctx,p,png(p))).clone();
        let models=manifest().models.into_iter().map(|model|{
            debug_assert_eq!(geometry(model.model_id),Some((model.driven_axles,model.tire_radius_metres)));
            let body=texture(ctx,&format!("mazda-body-{}",model.model_id),painted(&model));
            let under=get(&format!("{}/underlay.png",model.body));
            let mechanics=[get(&model.rear_rotor),get(&model.rear_caliper),get(&model.wheel),get(&model.front_rotor),get(&model.front_caliper)];
            let overlays=model.overlays.iter().map(|id|get(&format!("{id}.png"))).collect();
            Art{model,body,under,mechanics,overlays}
        }).collect();
        Self{models,active:None}
    }
    pub(super) fn set_paint(&mut self,ctx:&egui::Context,id:u32,rgb:Option<[u8;3]>){
        let Some(rgb)=rgb else{self.active=None;return};
        if self.active.as_ref().is_some_and(|(m,c,_)|*m==id&&*c==rgb){return}
        self.active=self.models.iter().find(|m|m.model.model_id==id).map(|m|(id,rgb,texture(ctx,"mazda-active-paint",painted_rgb(&m.model,rgb))));
    }
    pub(super) fn draw(&self,p:&egui::Painter,bounds:Rect,id:u32,angles:[f32;2],pitch:f32,heave:f32,tint:Color32,wheels:[bool;2],active:bool)->bool{
        let Some(a)=self.models.iter().find(|m|m.model.model_id==id)else{return false};
        let rect=fit(bounds);let s=rect.width()/W;let uv=Rect::from_min_max(Pos2::ZERO,Pos2::new(1.,1.));
        // Chassis-local layers pitch about the same authored pivot; mechanical layers remain anchored.
        let layer=|tex:&TextureHandle,r:Rect,c:Pos2,angle:f32,chassis:bool|{
            if angle==0.&&(!chassis||(pitch==0.&&heave==0.)){p.image(tex.id(),r,uv,tint);return}
            let mut mesh=egui::Mesh::with_texture(tex.id());mesh.add_rect_with_uv(r,uv,tint);rotate(&mut mesh,c,angle);
            if chassis{rotate(&mut mesh,rect.min+PIVOT*s,pitch);for vertex in &mut mesh.vertices{vertex.pos.y+=heave*s;}}
            p.add(egui::Shape::mesh(mesh));
        };
        layer(&a.under,rect,rect.center(),0.,true);
        for (i,(x,y,_)) in AXLES.into_iter().enumerate(){
            let c=rect.min+Vec2::new(x*s,y*s);
            let tile=Rect::from_center_size(c,Vec2::splat(192.*SCALE*s));
            let (rotor,caliper)=if i==0{(0,1)}else{(3,4)};
            if !wheels[i]{p.circle_filled(c,91.*s*0.92,Color32::from_rgb(24,38,45));}
            layer(&a.mechanics[rotor],tile,c,angles[i],false);
            layer(&a.mechanics[caliper],tile,c,0.,false);
            if wheels[i]{layer(&a.mechanics[2],tile,c,angles[i],false)}
        }
        let body=if active{self.active.as_ref().filter(|(m,_,_)|*m==id).map_or(&a.body,|(_,_,t)|t)}else{&a.body};
        layer(body,rect,rect.center(),0.,true);
        for t in &a.overlays{layer(t,rect,rect.center(),0.,true)}
        true
    }
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn exact_six_models_and_variant_art(){
        let root=manifest();assert_eq!(root.models.iter().map(|m|m.model_id).collect::<Vec<_>>(),(8..=13).collect::<Vec<_>>());
        for m in root.models{
            let body=painted(&m);let original=png(&format!("{}/body.png",m.body));let mask=png(&m.paint_mask);
            assert_eq!(body.dimensions(),(1190,418));assert_eq!(png(&format!("{}/underlay.png",m.body)).dimensions(),(1190,418));
            for((a,b),c)in body.pixels().zip(original.pixels()).zip(mask.pixels()){if c[3]==0{assert_eq!(a,b)}}
            for f in [&m.wheel,&m.front_rotor,&m.front_caliper,&m.rear_rotor,&m.rear_caliper]{assert_eq!(png(f).dimensions(),(192,192));}
            assert_eq!(geometry(m.model_id),Some((m.driven_axles,m.tire_radius_metres)));
            let turbo=matches!(m.model_id,10|13);assert_eq!(m.overlays.iter().any(|p|p=="turbo-black-mirror"),turbo);assert_eq!(m.wheel=="wheel-18-black.png",turbo);
        }
        assert!(!has_model(1)&&!has_model(14));
    }
    #[test]fn factory_repaint_preserves_nonpaint_and_default(){
        for m in manifest().models{
            let palette=factory_palette(m.model_id).unwrap();assert!(!palette.is_empty());
            let original=painted(&m);let changed=painted_rgb(&m,palette[0].1);
            let mask=png(&m.paint_mask);
            for((a,b),c)in original.pixels().zip(changed.pixels()).zip(mask.pixels()){assert_eq!(a[3],b[3]);if c[3]==0{assert_eq!(a,b)}}
            assert_eq!(painted_rgb(&m,m.default_rgb),original);
        }
    }
    #[test]fn source_ratio_and_ground_alignment(){
        for r in [Rect::from_min_size(Pos2::ZERO,Vec2::new(987.,365.)),Rect::from_min_size(Pos2::ZERO,Vec2::new(420.,140.))]{
            let b=fit(r);assert!(r.contains_rect(b));assert!((b.height()/b.width()-H/W).abs()<1e-5);assert_eq!(r.bottom(),b.bottom());
            for (x,y,rad) in AXLES{assert!(x-rad>=0.&&x+rad<=W&&y+rad<=H);}
        }
    }
}

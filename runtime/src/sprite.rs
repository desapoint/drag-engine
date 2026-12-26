//! Presentation assets. Decode and classify the original artwork once, then
//! cache only the palette-dependent body texture. The wheel/rotor/caliper
//! remain independently layered, and the source artwork is never downscaled.
use eframe::egui::{self, Color32, ColorImage, Pos2, Rect, TextureHandle, TextureOptions, Vec2};
use image::RgbaImage;
const TILE:u32=192;const APRON:u32=2;const STRIDE:u32=TILE+2*APRON;const ATLAS_SIDE:u32=STRIDE*2;
use resvg::{tiny_skia, usvg};
use std::collections::VecDeque;
const W:u32=963;const H:u32=357;
use super::profile::paint_rgb;
pub const TITLE_PAINT:[u32;8]=[3,3,0,3,3,3,3,3];
pub const PANEL_NAMES:[&str;8]=["Pare-chocs arrière","Carrosserie","Porte","Bas de caisse","Aile avant","Capot","Pare-chocs avant","Aileron"];
pub(crate) fn svg(data:&[u8],width:u32,height:u32)->RgbaImage{
    let tree=usvg::Tree::from_data(data,&usvg::Options::default()).expect("authored SVG");
    let mut pix=tiny_skia::Pixmap::new(width,height).unwrap();
    let t=tiny_skia::Transform::from_scale(width as f32/tree.size().width(),height as f32/tree.size().height());
    resvg::render(&tree,t,&mut pix.as_mut());
    let mut data=pix.take();
    for p in data.chunks_exact_mut(4){if p[3]>0{for i in 0..3{p[i]=((p[i]as u32*255+p[3]as u32/2)/p[3]as u32).min(255)as u8;}}}
    RgbaImage::from_raw(width,height,data).unwrap()
}
fn png(data:&[u8])->RgbaImage{image::load_from_memory(data).unwrap().into_rgba8()}
struct Material{base:RgbaImage,coverage:Vec<u8>,panel:Vec<u8>,door:Vec<bool>,light:Vec<f32>}
impl Material{
    fn new()->Self{
        let base=png(include_bytes!("../../web/civic-sprite/body.png"));
        let mask=png(include_bytes!("../../web/civic-sprite/paint-mask.png"));
        let manifest:serde_json::Value=serde_json::from_str(include_str!("../../web/civic-sprite/manifest.json")).unwrap();
        let n=(W*H)as usize;
        let mut panel=vec![1;n];let mut door=vec![false;n];
        for (i,p) in manifest["paintPanels"].as_array().unwrap().iter().enumerate(){
            let Some(path)=p["path"].as_str()else{continue};
            let shape=svg(format!("<svg xmlns='http://www.w3.org/2000/svg' width='{W}' height='{H}'><path d='{path}' fill='white'/></svg>").as_bytes(),W,H);
            for (j,px) in shape.pixels().enumerate(){if px[3]>=128{panel[j]=i as u8;if i==2{door[j]=true}}}
        }
        let mut coverage=vec![0;n];let mut light=vec![0.;n];let bands=[30.,52.,76.,105.,139.,174.,205.,234.];
        for (j,p) in base.pixels().enumerate(){
            let (r,g,b)=(p[0]as f32,p[1]as f32,p[2]as f32);
            let m=mask.as_raw()[j*4+3];
            if p[3]==0||m==0||g-r<24.||b-r<18.||g<b*0.8||b<g*0.66{continue}
            coverage[j]=m;
            let l=0.2*r+0.65*g+0.15*b;let mut band=l;
            if let Some(pair)=bands.windows(2).find(|p|l>p[0]&&l<p[1]){
                let u=(((l-pair[0])/(pair[1]-pair[0])-0.37)/0.26).clamp(0.,1.);
                band=l*0.24+(pair[0]+(pair[1]-pair[0])*u*u*(3.-2.*u))*0.76;
            }
            light[j]=l+(band-l)*(p[3]as f32/230.).min(1.)*(((g-r).min(b-r)-18.)/24.).clamp(0.,1.);
        }
        Self{base,coverage,panel,door,light}
    }
    // Use the very same per-pixel material membership and coverage as
    // repainting; no geometric approximation or changes to sprite data.
    fn panel_highlight(&self,index:usize)->RgbaImage{
        RgbaImage::from_fn(W,H,|x,y|{
            let j=(y*W+x)as usize;
            let a=if self.panel[j]as usize==index{self.coverage[j].min(self.base.get_pixel(x,y)[3])}else{0};
            image::Rgba([255,255,255,a])
        })
    }
    /// Mask-based composite panel finish retains the original cel shadows and outlines.
    fn light_panels(&self)->RgbaImage{
        RgbaImage::from_fn(W,H,|x,y|{let j=(y*W+x)as usize;let a=if matches!(self.panel[j],4|5){self.coverage[j].min(self.base.get_pixel(x,y)[3])}else{0};
            let weave=if ((x/3)+(y/3))%2==0{3.}else{-3.};let value=(self.light[j]*0.39+weave+10.).clamp(12.,120.) as u8;
            image::Rgba([value,value.saturating_add(3),value.saturating_add(6),a])
        })
    }
    fn body(&self,palette:[u32;8],title:bool)->RgbaImage{
        let mut body=self.base.clone();
        for(j,p)in body.pixels_mut().enumerate(){
            let m=self.coverage[j];if m==0{continue}
            let lit=self.light[j];let c=if title{if self.door[j]{0}else{3}}else{palette[self.panel[j]as usize]};
            if c==0{
                let l=0.2*p[0]as f32+0.65*p[1]as f32+0.15*p[2]as f32;
                for i in 0..3{p[i]=(p[i]as f32*lit/l.max(1.)).min(255.).round()as u8;}
            }else{
                for i in 0..3{p[i]=(p[i]as f32+((f32::from(paint_rgb(c)[i])*lit/142.).min(255.)-p[i]as f32)*(m as f32/255.*1.02).min(1.)).round()as u8;}
            }
        }
        body
    }
}
pub(crate) fn texture(ctx:&egui::Context,label:&str,im:RgbaImage)->TextureHandle{
    ctx.load_texture(label,ColorImage::from_rgba_unmultiplied([im.width()as usize,im.height()as usize],im.as_raw()),TextureOptions::LINEAR)
}
/// Four immutable mechanical textures share one atlas; the two wheels still
/// get independent rotor and rim angles and stationary caliper geometry.
fn mechanical_atlas()->RgbaImage{
    let layers=[svg(include_bytes!("../../web/civic-sprite/rotor.svg"),TILE,TILE),svg(include_bytes!("../../web/civic-sprite/caliper.svg"),TILE,TILE),svg(include_bytes!("../../web/civic-sprite/wheel-stock.svg"),TILE,TILE),svg(include_bytes!("../../web/civic-sprite/wheel-modified.svg"),TILE,TILE)];
    RgbaImage::from_fn(ATLAS_SIDE,ATLAS_SIDE,|x,y|{
        let tile=((y/STRIDE)*2+x/STRIDE) as usize;
        let sx=(x%STRIDE).saturating_sub(APRON).min(TILE-1);
        let sy=(y%STRIDE).saturating_sub(APRON).min(TILE-1);
        *layers[tile].get_pixel(sx,sy)
    })
}
fn mechanical_uv(index:u32)->Rect{
    let x=(index%2)*STRIDE+APRON;let y=(index/2)*STRIDE+APRON;let n=ATLAS_SIDE as f32;
    Rect::from_min_max(Pos2::new(x as f32/n,y as f32/n),Pos2::new((x+TILE)as f32/n,(y+TILE)as f32/n))
}
pub struct CarArt{
    mazda:super::mazda_sprite::MazdaArt,
    roster:super::roster_sprite::RosterArt,
    platform_paint:Option<(u32,u32)>,
    material:Material,body:TextureHandle,title:TextureHandle,rival_body:TextureHandle,under:TextureHandle,mechanical:TextureHandle,steel:TextureHandle,sport16:TextureHandle,drag15:TextureHandle,light_panels:TextureHandle,light_wing:TextureHandle,
    cache:VecDeque<([u32;8],TextureHandle)>,active:[u32;8],active_texture:TextureHandle, shadow:TextureHandle, panel_highlights:[Option<TextureHandle>;8],
}
impl CarArt{
    pub fn new(ctx:&egui::Context)->Self{
        let material=Material::new();
        let body=texture(ctx,"body",material.body([0;8],false));let title=texture(ctx,"title-body",material.body(TITLE_PAINT,true));
        let rival_body=texture(ctx,"race-rival-violet",material.body([3;8],false));
        let light_panels=texture(ctx,"composite-panel-mask",material.light_panels());
        let light_wing=texture(ctx,"drag-wing-vector",svg(include_bytes!("../assets/drag-wing.svg"),W,H));
        Self{platform_paint:None,mazda:super::mazda_sprite::MazdaArt::new(ctx),roster:super::roster_sprite::RosterArt::new(ctx),material,light_panels,light_wing,active_texture:body.clone(),body,title,rival_body,active:[0;8],cache:VecDeque::new(),panel_highlights:std::array::from_fn(|_|None),
            shadow:texture(ctx,"soft-ground-shadow",RgbaImage::from_fn(256,64,|x,y|{
                let u=(x as f32-127.5)/127.5;let v=(y as f32-31.5)/31.5;
                let d=(u*u+v*v).sqrt();let k=(1.-d).clamp(0.,1.);
                image::Rgba([0,0,0,(115.*k*k*(3.-2.*k)).round()as u8])
            })),
            under:texture(ctx,"underlay",svg(include_bytes!("../../web/civic-sprite/underlay.svg"),W,H)),
            mechanical:texture(ctx,"mechanical-wheel-atlas",mechanical_atlas()),
            sport16:texture(ctx,"sport16-wheel",svg(include_bytes!("../assets/wheel-sport16.svg"),TILE,TILE)),drag15:texture(ctx,"drag15-wheel",svg(include_bytes!("../assets/wheel-wide-drag15.svg"),TILE,TILE)),
            steel:texture(ctx,"steel-wheel",svg(include_bytes!("../../web/civic-sprite/wheel-steel.svg"),TILE,TILE))}
    }
    pub fn set_paint(&mut self,ctx:&egui::Context,palette:[u32;8]){
        if self.active==palette{return}
        self.active=palette;
        self.active_texture=self.cached_body(ctx,palette);
    }
    fn cached_body(&mut self,ctx:&egui::Context,palette:[u32;8])->TextureHandle{
        if palette==[0;8]{return self.body.clone()}
        if let Some(i)=self.cache.iter().position(|(c,_)|*c==palette){let item=self.cache.remove(i).unwrap();let t=item.1.clone();self.cache.push_back(item);return t}
        let t=texture(ctx,"painted-body",self.material.body(palette,false));self.cache.push_back((palette,t.clone()));
        if self.cache.len()>16{self.cache.pop_front();}t
    }
    pub fn preview_vehicle(&mut self,ctx:&egui::Context,p:&egui::Painter,rect:Rect,palette:[u32;8],modified:bool,tint:Color32){
        if self.roster.draw(p,rect,1,[0.;2],0.,0.,0.,tint,[true;2],Some(palette),0,modified,None){return}
        let body=self.cached_body(ctx,palette);self.draw(p,rect,&body,modified,[0.;2],0.,0.,0.,tint,[true;2],0,false);
    }
    /// Garage-only, transient overlay on the selected real panel. Texture
    /// creation is lazy per mask, and never affects the painted body cache.
    pub fn highlight_panel(&mut self,ctx:&egui::Context,p:&egui::Painter,rect:Rect,panel:usize){
        if self.roster.highlight(p,rect,1,panel){return}
        if panel>=self.panel_highlights.len(){return}
        if self.panel_highlights[panel].is_none(){
            self.panel_highlights[panel]=Some(texture(ctx,"panel-hover-mask",self.material.panel_highlight(panel)));
        }
        if let Some(t)=&self.panel_highlights[panel]{
            p.image(t.id(),rect,Rect::from_min_max(Pos2::ZERO,Pos2::new(1.,1.)),Color32::from_rgba_unmultiplied(230,255,226,68));
        }
    }
    pub(super) fn set_platform_paint(&mut self,ctx:&egui::Context,model:u32,color:Option<u32>){
        let next=color.map(|c|(model,c));if self.platform_paint==next{return}
        self.platform_paint=next;self.mazda.set_paint(ctx,model,color.map(paint_rgb));
    }
    fn platform_palette(&self,model:u32)->Option<[u32;8]>{self.platform_paint.filter(|(id,_)|*id==model).map(|(_,c)|[c;8])}
    /// Preview factory art independently of the active save's paint and hardware.
    pub fn starter_vehicle(&self,p:&egui::Painter,rect:Rect,model:u32)->bool{
        self.mazda.draw(p,rect,model,[0.;2],0.,0.,Color32::WHITE,[true;2],false)||self.roster.draw(p,rect,model,[0.;2],0.,0.,0.,Color32::WHITE,[true;2],(model==1).then_some([0;8]),0,false,None)
    }
    pub fn platform_vehicle(&self,p:&egui::Painter,rect:Rect,model:u32)->bool{
        self.mazda.draw(p,rect,model,[0.;2],0.,0.,Color32::WHITE,[true;2],true) || self.roster.draw(p,rect,model,[0.;2],0.,0.,0.,Color32::WHITE,[true;2],if model==1{Some(self.active)}else{self.platform_palette(model)},0,false,None)
    }
    pub fn platform_race(&self,p:&egui::Painter,rect:Rect,model:u32,pose:super::race_fx::Pose,braking:bool)->bool{
        self.mazda.draw(p,rect,model,pose.angles,pose.pitch,pose.heave,Color32::WHITE,[true;2],true) || self.roster.draw_lit(p,rect,model,pose.angles,pose.pitch,pose.heave,0.,Color32::WHITE,[true;2],self.platform_palette(model),0,false,None,braking)
    }
    pub fn platform_dyno(&self,p:&egui::Painter,rect:Rect,model:u32,pose:super::race_fx::Pose,wheels:[bool;2])->bool{
        self.mazda.draw(p,rect,model,pose.angles,pose.pitch,pose.heave,Color32::WHITE,wheels,true) || self.roster.draw_exact(p,rect,model,pose.angles,pose.pitch,pose.heave,0.,Color32::WHITE,wheels,self.platform_palette(model),0,false,None)
    }
    pub fn shadow(&self,p:&egui::Painter,rect:Rect){
        p.image(self.shadow.id(),rect,Rect::from_min_max(Pos2::ZERO,Pos2::new(1.,1.)),Color32::WHITE);
    }
    pub fn paint(&self,p:&egui::Painter,rect:Rect,title:bool,angle:f32,tint:Color32){
        if self.roster.draw(p,rect,1,[angle;2],0.,0.,0.,tint,[true;2],Some(if title{TITLE_PAINT}else{self.active}),0,title,None){return}
        self.draw(p,rect,if title{&self.title}else{&self.active_texture},title,[angle;2],0.,0.,0.,tint,[true;2],0,false);
    }
    pub fn vehicle(&self,p:&egui::Painter,rect:Rect,modified:bool,angle:f32,heading:f32,tint:Color32){
        let rim=super::de_f_status(105,18);if self.roster.draw_active(p,rect,1,[angle;2],0.,0.,heading,tint,[true;2],Some(self.active),rim,modified,self.extra_wheel(rim),true){return}
        self.draw(p,rect,&self.active_texture,modified,[angle;2],heading,0.,0.,tint,[true;2],super::de_f_status(105,18),true);
    }
    pub fn race_vehicle(&self,p:&egui::Painter,rect:Rect,rival:bool,modified:bool,pose:super::race_fx::Pose,tint:Color32){
        let rim=if rival{0}else{super::de_f_status(105,18)};if self.roster.draw_active(p,rect,1,pose.angles,pose.pitch,pose.heave,0.,tint,[true;2],Some(if rival{[3;8]}else{self.active}),rim,modified,self.extra_wheel(rim),!rival){return}
        self.draw(p,rect,if rival{&self.rival_body}else{&self.active_texture},modified,pose.angles,0.,pose.pitch,pose.heave,tint,[true;2],if rival{0}else{super::de_f_status(105,18)},!rival);
    }
    /// Dyno only: omit the tire/rim on driven hubs while preserving the
    /// stationary caliper, independent rotor and sprung wheel-arch liner.
    pub fn dyno_vehicle(&self,p:&egui::Painter,rect:Rect,modified:bool,pose:super::race_fx::Pose,wheels:[bool;2]){
        let rim=super::de_f_status(105,18);if self.roster.draw_exact_active(p,rect,1,pose.angles,pose.pitch,pose.heave,0.,Color32::WHITE,wheels,Some(self.active),rim,modified,self.extra_wheel(rim),true){return}
        self.draw(p,rect,&self.active_texture,modified,pose.angles,0.,pose.pitch,pose.heave,Color32::WHITE,wheels,super::de_f_status(105,18),true);
    }
    fn extra_wheel(&self,rim:u32)->Option<&TextureHandle>{match rim{201=>Some(&self.sport16),202=>Some(&self.drag15),_=>None}}
    fn draw(&self,p:&egui::Painter,rect:Rect,body:&TextureHandle,modified:bool,angles:[f32;2],heading:f32,pitch:f32,heave:f32,tint:Color32,wheels:[bool;2],rim:u32,active:bool){
        let uv=Rect::from_min_max(Pos2::ZERO,Pos2::new(1.,1.));let s=rect.width()/W as f32;
        let rotate=|mesh:&mut egui::Mesh,c:Pos2,a:f32|{if a!=0.{let(sin,cos)=a.sin_cos();for v in &mut mesh.vertices{let d=v.pos-c;v.pos=c+Vec2::new(d.x*cos-d.y*sin,d.x*sin+d.y*cos);}}};
        let draw_layer=|tex:&TextureHandle,r:Rect,center:Pos2,a:f32,chassis:bool,uv:Rect|{
            if a==0.&&heading==0.&&(!chassis||(pitch==0.&&heave==0.)){p.image(tex.id(),r,uv,tint);return}
            let mut mesh=egui::Mesh::with_texture(tex.id());mesh.add_rect_with_uv(r,uv,tint);rotate(&mut mesh,center,a);
            if chassis{rotate(&mut mesh,rect.min+Vec2::new(480.*s,220.*s),pitch);for vertex in &mut mesh.vertices{vertex.pos.y+=heave*s;}}
            rotate(&mut mesh,rect.center(),heading);p.add(egui::Shape::mesh(mesh));
        };
        draw_layer(&self.under,rect,rect.center(),0.,true,uv);
        for (i,(x,y,r))in[(156.,270.,75.),(774.,269.,78.)].into_iter().enumerate(){
            let c=rect.min+Vec2::new(x*s,y*s);let factor=if active&&super::de_f_status(276,0)!=0{(super::de_f_status(326,0)as f32/285.).clamp(0.95,1.05)}else{1.};
            let wheel=Rect::from_center_size(c,Vec2::splat(2.*r*s*factor));
            let brake_factor=if active&&i==1&&super::de_f_status(105,12)==204{300./262.}else{1.};
            let brake_rect=Rect::from_center_size(c,Vec2::splat(2.*r*s*brake_factor));
            if !wheels[i]{
                p.circle_filled(c,r*s*0.92,Color32::from_rgb(24,38,45));
                p.rect_filled(Rect::from_center_size(c-Vec2::new(0.,r*s*0.49),Vec2::new(18.*s,36.*s)),2.*s,Color32::from_rgb(53,70,77));
                for j in 0..5{p.rect_filled(Rect::from_center_size(c-Vec2::new(0.,(r*0.7-j as f32*6.)*s),Vec2::new(23.*s,3.*s)),s,Color32::from_rgb(108,123,130));}
            }
            draw_layer(&self.mechanical,brake_rect,c,angles[i],false,mechanical_uv(0));draw_layer(&self.mechanical,brake_rect,c,0.,false,mechanical_uv(1));
            if wheels[i]{if rim==201{draw_layer(&self.sport16,wheel,c,angles[i],false,uv);}else if rim==202{draw_layer(&self.drag15,wheel,c,angles[i],false,uv);}else if rim==66{draw_layer(&self.steel,wheel,c,angles[i],false,uv);}else{draw_layer(&self.mechanical,wheel,c,angles[i],false,mechanical_uv(if rim==65||rim==0&&modified{3}else{2}));}}
        }
        draw_layer(body,rect,rect.center(),0.,true,uv);
        if active&&super::de_f_status(276,0)!=0{
            if super::de_f_status(105,50)==194{draw_layer(&self.light_panels,rect,rect.center(),0.,true,uv);}
            if super::de_f_status(105,52)==198{draw_layer(&self.light_wing,rect,rect.center(),0.,true,uv);}
        }
    }

}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn mechanical_atlas_preserves_source_and_clamp_texels(){
        let atlas=mechanical_atlas();
        let sources=[include_bytes!("../../web/civic-sprite/rotor.svg").as_slice(),include_bytes!("../../web/civic-sprite/caliper.svg").as_slice(),include_bytes!("../../web/civic-sprite/wheel-stock.svg").as_slice(),include_bytes!("../../web/civic-sprite/wheel-modified.svg").as_slice()];
        for (i,source) in sources.into_iter().enumerate(){let original=svg(source,TILE,TILE);let ox=i as u32%2*STRIDE;let oy=i as u32/2*STRIDE;
            for y in 0..STRIDE{for x in 0..STRIDE{assert_eq!(atlas.get_pixel(ox+x,oy+y),original.get_pixel(x.saturating_sub(APRON).min(TILE-1),y.saturating_sub(APRON).min(TILE-1)));}}
        }
    }
    #[test]fn original_title_and_stock_pixels_are_unchanged(){
        // Recompute the previous implementation directly rather than
        // comparing this cache to itself. This guards optimization fidelity.
        let m=Material::new();
        let original=|title:bool|{
            let mut body=png(include_bytes!("../../web/civic-sprite/body.png"));
            let mask=png(include_bytes!("../../web/civic-sprite/paint-mask.png"));
            let bands=[30.,52.,76.,105.,139.,174.,205.,234.];
            for (x,y,p) in body.enumerate_pixels_mut(){
                let(r,g,b)=(p[0]as f32,p[1]as f32,p[2]as f32);
                let material=mask.get_pixel(x,y)[3]as f32/255.;
                if p[3]==0||material==0.||g-r<24.||b-r<18.||g<b*0.8||b<g*0.66{continue;}
                let l=0.2*r+0.65*g+0.15*b;let mut band=l;
                if let Some(pair)=bands.windows(2).find(|p|l>p[0]&&l<p[1]){
                    let u=(((l-pair[0])/(pair[1]-pair[0])-0.37)/0.26).clamp(0.,1.);
                    band=l*0.24+(pair[0]+(pair[1]-pair[0])*u*u*(3.-2.*u))*0.76;
                }
                let lit=l+(band-l)*(p[3]as f32/230.).min(1.)*(((g-r).min(b-r)-18.)/24.).clamp(0.,1.);
                if title&&!m.door[(y*W+x)as usize]{
                    for i in 0..3{p[i]=(p[i]as f32+(([167.,134.,220.][i]*lit/142.).min(255.)-p[i]as f32)*(material*1.02).min(1.)).round()as u8;}
                }else{for i in 0..3{p[i]=(p[i] as f32*lit/l.max(1.)).min(255.).round()as u8;}}
            }
            body
        };
        assert_eq!(original(false),m.body([0;8],false));
        assert_eq!(original(true),m.body(TITLE_PAINT,true));
    }
    #[test]fn panel_hover_masks_are_exact_and_disjoint(){
        let m=Material::new();for i in 0..8{
            let mask=m.panel_highlight(i);
            let mut visible=0;
            for (j,px) in mask.pixels().enumerate(){
                let expected=if m.panel[j]as usize==i{m.coverage[j].min(m.base.as_raw()[j*4+3])}else{0};
                assert_eq!(px[3],expected);if expected>0{visible+=1;}
            }
            assert!(visible>0);
        }
    }
    #[test]fn immutable_material_and_independent_panels(){
        let m=Material::new();let orig=m.body([0;8],false);let mut palette=[0;8];palette[2]=3;let repaint=m.body(palette,false);
        let mut changed=0;
        for(j,(a,b))in orig.pixels().zip(repaint.pixels()).enumerate(){if a!=b{changed+=1;assert_eq!(m.panel[j],2);assert!(m.coverage[j]>0);assert_eq!(a[3],b[3])}}
        assert!(changed>1000);assert_eq!(orig,m.body([0;8],false));
        palette[2]=super::super::profile::custom_paint([7,11,241]);
        let custom=m.body(palette,false);let mut changed=0;
        for (j,(a,b)) in orig.pixels().zip(custom.pixels()).enumerate(){if a!=b{changed+=1;assert_eq!(m.panel[j],2);assert_eq!(a[3],b[3]);}}
        assert!(changed>1000);
    }
}

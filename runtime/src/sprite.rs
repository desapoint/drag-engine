use eframe::egui::{self, Color32, ColorImage, Pos2, Rect, TextureHandle, TextureOptions, Vec2};
use image::RgbaImage;
use resvg::{tiny_skia, usvg};
const W: u32 = 963;
const H: u32 = 357;
fn svg(data: &[u8], width: u32, height: u32) -> RgbaImage {
    let tree = usvg::Tree::from_data(data, &usvg::Options::default()).expect("authored SVG");
    let mut pix = tiny_skia::Pixmap::new(width,height).unwrap();
    let t = tiny_skia::Transform::from_scale(width as f32/tree.size().width(),height as f32/tree.size().height());
    resvg::render(&tree,t,&mut pix.as_mut());
    // tiny-skia stores premultiplied channels; image/egui expect straight alpha.
    let mut data = pix.take();
    for p in data.chunks_exact_mut(4) { if p[3] > 0 { for i in 0..3 { p[i]=((p[i] as u32*255+p[3] as u32/2)/p[3] as u32).min(255) as u8; } } }
    RgbaImage::from_raw(width,height,data).unwrap()
}
fn png(data: &[u8]) -> RgbaImage { image::load_from_memory(data).unwrap().into_rgba8() }
fn tint(title: bool) -> RgbaImage {
    let mut body=png(include_bytes!("../../web/civic-sprite/body.png"));
    let mask=png(include_bytes!("../../web/civic-sprite/paint-mask.png"));
    let manifest:serde_json::Value=serde_json::from_str(include_str!("../../web/civic-sprite/manifest.json")).unwrap();
    let path=manifest["paintPanels"][2]["path"].as_str().unwrap();
    let door=svg(format!("<svg xmlns='http://www.w3.org/2000/svg' width='{W}' height='{H}'><path d='{path}' fill='white'/></svg>").as_bytes(),W,H);
    let bands=[30.,52.,76.,105.,139.,174.,205.,234.];
    for (x,y,p) in body.enumerate_pixels_mut() {
        let (r,g,b)=(p[0] as f32,p[1] as f32,p[2] as f32);
        let material=mask.get_pixel(x,y)[3] as f32/255.;
        if p[3]==0 || material==0. || g-r<24. || b-r<18. || g<b*0.8 || b<g*0.66 {continue;}
        let l=0.2*r+0.65*g+0.15*b; let mut band=l;
        if let Some(pair)=bands.windows(2).find(|p|l>p[0] && l<p[1]) {
            let u=(((l-pair[0])/(pair[1]-pair[0])-0.37)/0.26).clamp(0.,1.);
            band=l*0.24+(pair[0]+(pair[1]-pair[0])*u*u*(3.-2.*u))*0.76;
        }
        let lit=l+(band-l)*(p[3] as f32/230.).min(1.)*(((g-r).min(b-r)-18.)/24.).clamp(0.,1.);
        if title && door.get_pixel(x,y)[3]<128 {
            for i in 0..3 {p[i]=(p[i] as f32+(([167.,134.,220.][i]*lit/142.).min(255.)-p[i] as f32)*(material*1.02).min(1.)).round() as u8;}
        } else { for i in 0..3 {p[i]=(p[i] as f32*lit/l.max(1.)).min(255.).round() as u8;} }
    }
    body
}
fn texture(ctx:&egui::Context,label:&str,im:RgbaImage)->TextureHandle {
    ctx.load_texture(label,ColorImage::from_rgba_unmultiplied([im.width() as usize,im.height() as usize],im.as_raw()),TextureOptions::LINEAR)
}
pub struct CarArt { body: TextureHandle, title: TextureHandle, under:TextureHandle, rotor:TextureHandle, caliper:TextureHandle, stock:TextureHandle, modified:TextureHandle }
impl CarArt {
    pub fn new(ctx:&egui::Context)->Self {
        Self {body:texture(ctx,"body",tint(false)),title:texture(ctx,"title-body",tint(true)),
            under:texture(ctx,"underlay",svg(include_bytes!("../../web/civic-sprite/underlay.svg"),W,H)),
            rotor:texture(ctx,"rotor",svg(include_bytes!("../../web/civic-sprite/rotor.svg"),192,192)),
            caliper:texture(ctx,"caliper",svg(include_bytes!("../../web/civic-sprite/caliper.svg"),192,192)),
            stock:texture(ctx,"stock",svg(include_bytes!("../../web/civic-sprite/wheel-stock.svg"),192,192)),
            modified:texture(ctx,"modified",svg(include_bytes!("../../web/civic-sprite/wheel-modified.svg"),192,192))}
    }
    pub fn paint(&self,p:&egui::Painter,rect:Rect,title:bool,angle:f32,tint:Color32) {
        let uv=Rect::from_min_max(Pos2::ZERO,Pos2::new(1.,1.));
        let s=rect.width()/W as f32;
        p.image(self.under.id(),rect,uv,tint);
        for (x,y,r) in [(156.,270.,75.),(774.,269.,78.)] {
            let c=rect.min+Vec2::new(x*s,y*s);
            let wheel=Rect::from_center_size(c,Vec2::splat(2.*r*s));
            for (tex,a) in [(&self.rotor,angle),(&self.caliper,0.),(if title{&self.modified}else{&self.stock},angle)] {
                let mut mesh=egui::Mesh::with_texture(tex.id());
                mesh.add_rect_with_uv(wheel,uv,tint);
                for v in &mut mesh.vertices {
                    let d=v.pos-c; let (sin,cos)=a.sin_cos(); v.pos=c+Vec2::new(d.x*cos-d.y*sin,d.x*sin+d.y*cos);
                }
                p.add(egui::Shape::mesh(mesh));
            }
        }
        p.image(if title{self.title.id()}else{self.body.id()},rect,uv,tint);
    }
}

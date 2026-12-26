//! Rust presentation for the existing fixed-step race bridge.
//! Track art is the original authored SVGs. State changes only through the
//! existing session functions; no substitute driving, opponent, or wear model.
use super::*;
use garage_ui::{small,status};
use sprite::{svg,texture};
use race_fx::{Gap,Smoke,Suspension};
const END:f32=402.336;
const STEP:f32=1./120.;
/// World-cover mobile view can crop the upper part of the track. Fit only
/// the timing board's face into the band below the HUD and above the concrete
/// barrier. Preserve its horizontal world coordinate, uniform face proportions
/// and the original world-ground support bases. Desktop and uncropped mobile
/// projections use exactly the authored layout.
#[derive(Clone,Copy)]
struct TimingBoardGeometry{panel:Layout,posts:Option<Layout>,relocated:bool}
fn timing_board_geometry(world:Layout,hud:Layout,screen:Rect,board:f32,mobile:bool)->TimingBoardGeometry{
    let original=TimingBoardGeometry{panel:world,posts:Some(world),relocated:false};
    let pad=8.*hud.scale;
    let top=hud.pos(0.,88.).y+pad;
    if !mobile||world.pos(0.,188.).y>=top{return original}
    // On supported landscapes the barrier provides ample room; the fallback
    // merely keeps the face visible in an unusually shallow viewport.
    let bottom=(world.pos(0.,430.).y-pad/2.).max(top+176.*world.scale*0.35).min(screen.bottom()-pad);
    let scale=((bottom-top)/176.).min(world.scale).max(0.001);
    let center=world.pos(board,0.).x;
    let panel=Layout::uniform(pos2(center-board*scale,top-188.*scale),scale);
    let post_top=panel.pos(board,352.).y;
    let post_bottom=world.pos(board,452.).y;
    let posts=(post_bottom>post_top).then(||{
        let y_scale=(post_bottom-post_top)/100.;
        Layout{origin:pos2(panel.origin.x,post_top-352.*y_scale),scale:y_scale,x_scale:scale}
    });
    TimingBoardGeometry{panel,posts,relocated:true}
}

fn f(k:u32)->f32{de_f_frame(k)}
pub(super) struct RaceArt{dash:TextureHandle,rim:TextureHandle,gauge_face:TextureHandle,stands:[TextureHandle;4],horizon:[TextureHandle;4],road_surface:TextureHandle,island:TextureHandle,rewards:reward_ui::RewardArt,gravel:TextureHandle,tree_cast:TextureHandle}
// The original seed and stone sizes are visual only. Build once as a
// cached tile, with no dependency on the race or wall-clock RNG.
fn aggregate_svg()->String{
    use std::fmt::Write;
    let mut seed=42447u32;
    let mut random=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);f64::from(seed)/4294967296.};
    let mut paths:[String;4]=std::array::from_fn(|_|String::new());
    for _ in 0..8400{
        let x=(random()*320.)as u32;let y=(random()*192.)as u32;
        let n=random();let dx=if n>0.92{2.}else if n>0.55{1.3}else{0.72};let dy=0.42+random()*0.82;
        let group=(random()*4.)as usize;let _=write!(paths[group],"M{x} {y}l{dx} -.15 {:.2} {dy:.2} {:.2} .1Z",-dx*0.15,-dx*0.85);
    }
    let mut svg=String::from("<svg xmlns='http://www.w3.org/2000/svg' width='320' height='192'>");
    for ((path,color),opacity) in paths.iter().zip(["#191f23","#929a90","#b0b3a9","#263238"]).zip([0.55,0.37,0.32,0.42]){let _=write!(svg,"<path fill='{color}' opacity='{opacity}' d='{path}'/>");}
    svg.push_str("</svg>");svg
}
/// Reconstruct the original three authored texture components as one opaque,
/// repeatable luminance tile. Sample the original SVG at its native size and
/// preserve the deterministic aggregate. Normalizing before applying the
/// per-depth tint avoids backend-dependent translucent gamma brightening.
/// This is presentation only. One 960x1344 tile = 5.16 MiB RGBA GPU memory.
fn asphalt_surface(ctx:&Context)->TextureHandle{
    let stone=svg(include_bytes!("../assets/track/stone.svg"),224,144);
    let road=svg(include_bytes!("../assets/track/road.svg"),480,168);
    let aggregate=svg(aggregate_svg().as_bytes(),320,192);
    let (w,h)=(960,1344);
    let mut raw=Vec::with_capacity(w*h);
    let grey=|p:&image::Rgba<u8>|0.2126*p[0]as f32+0.7152*p[1]as f32+0.0722*p[2]as f32;
    for y in 0..h{for x in 0..w{
        // Integer repeats keep the texture continuous at both tile seams.
        let a=stone.get_pixel(((x*224*4/w)%224)as u32,((y*144*9/h)%144)as u32);
        let b=road.get_pixel((x%480)as u32,(y%168)as u32);
        let c=aggregate.get_pixel((x%320)as u32,(y%192)as u32);
        raw.push(0.67*grey(a)+0.33*grey(b)+(grey(c)-96.)*(c[3]as f32/255.)*0.42);
    }}
    let mean=(raw.iter().map(|&n|n as f64).sum::<f64>()/raw.len()as f64)as f32;
    let sigma=((raw.iter().map(|&n|(n-mean).powi(2)as f64).sum::<f64>()/raw.len()as f64).sqrt()as f32).max(0.1);
    let mut pixels=Vec::with_capacity(w*h*4);
    for (i,n) in raw.into_iter().enumerate(){
        let x=(i%w)as f32/w as f32*std::f32::consts::TAU;
        let y=(i/w)as f32/h as f32*std::f32::consts::TAU;
        let patch=(x*2.+y).sin()*4.+(x-y*2.).cos()*3.+(x*5.+y*4.).cos()*1.6;
        let v=(181.+(n-mean)*16./sigma+patch).round().clamp(0.,255.)as u8;
        pixels.extend_from_slice(&[v,v,v,255]);
    }
    ctx.load_texture("asphalt-composite",ColorImage::from_rgba_unmultiplied([w,h],&pixels),TextureOptions::LINEAR_REPEAT)
}
impl RaceArt{
    pub(super) fn reward_catalog(&self,p:&Painter,l:Layout){reward_ui::catalog(p,l,&self.rewards);}
    pub(super) fn new(ctx:&Context)->Self{
        let a=|name,bytes,w,h|texture(ctx,name,svg(bytes,w,h));
        let repeat=|name,bytes,w,h,opacity:f32|{
            let mut im=svg(bytes,w,h);
            for p in im.pixels_mut(){p[3]=(p[3]as f32*opacity).round() as u8;}
            ctx.load_texture(name,ColorImage::from_rgba_unmultiplied([w as usize,h as usize],im.as_raw()),TextureOptions::LINEAR_REPEAT)
        };
        // Keep the entire 2600px vector raster at source resolution while
        // supporting WebGL/software backends limited to 2048px textures.
        // Split at the transparent gap between the two centre grandstands.
        let mut stand_strip=svg(include_bytes!("../assets/track/stands.svg"),2600,350);
        for p in stand_strip.pixels_mut(){p[3]=(p[3]as f32*0.84).round() as u8;}
        let stands=[
            texture(ctx,"stands-0",image::imageops::crop_imm(&stand_strip,0,0,1300,350).to_image()),
            texture(ctx,"stands-1",image::imageops::crop_imm(&stand_strip,1300,0,1300,350).to_image()),
            repeat("stands-covered",include_bytes!("../assets/track/stands-covered.svg"),1300,350,0.84),
            repeat("stands-service",include_bytes!("../assets/track/stands-service.svg"),1300,350,0.84),
        ];
        Self{dash:a("cockpit",include_bytes!("../assets/track/dash.svg"),1920,420),rim:a("rim",include_bytes!("../assets/track/rim.svg"),980,350),gauge_face:a("gauge-face",include_bytes!("../assets/track/gauge-face.svg"),320,320),
            stands,horizon:[
                repeat("horizon",include_bytes!("../assets/track/horizon.svg"),1420,250,0.84),
                repeat("horizon-woodland",include_bytes!("../assets/track/horizon-woodland.svg"),1420,250,0.84),
                repeat("horizon-industrial",include_bytes!("../assets/track/horizon-industrial.svg"),1420,250,0.84),
                repeat("horizon-ridge",include_bytes!("../assets/track/horizon-ridge.svg"),1420,250,0.84),
            ],
            road_surface:asphalt_surface(ctx),
            island:a("island",include_bytes!("../assets/track/island.svg"),700,70),
            rewards:reward_ui::RewardArt::new(ctx),
            gravel:repeat("gravel",br##"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="55"><defs><pattern id="sand" width="8" height="5" patternUnits="userSpaceOnUse"><ellipse cx="2.7" cy="2" rx="1.2" ry="1" fill="#d1b89a" opacity=".54"/></pattern><pattern id="bands" width="11" height="11" patternUnits="userSpaceOnUse" patternTransform="rotate(-10)"><rect width="11" height="11" fill="#76624e"/><rect y="4" width="11" height="6" fill="#896f55"/><rect y="10" width="11" height="1" fill="#6a5644"/></pattern></defs><rect width="80" height="55" fill="url(#bands)"/><rect width="80" height="55" fill="url(#sand)"/></svg>"##,80,55,1.),
            tree_cast:texture(ctx,"tree-cast",svg(br##"<svg xmlns="http://www.w3.org/2000/svg" width="160" height="66"><defs><filter id="blur"><feGaussianBlur stdDeviation="5"/></filter><filter id="narrow"><feGaussianBlur stdDeviation="1.3"/></filter><linearGradient id="fade"><stop stop-color="#101611" stop-opacity=".55"/><stop offset="1" stop-color="#101611" stop-opacity=".12"/></linearGradient></defs><g transform="translate(3 55) rotate(-18)"><rect x="0" y="-3" width="82" height="6" fill="url(#fade)" filter="url(#narrow)"/><rect x="76" y="-22" width="70" height="41" rx="5" fill="url(#fade)" filter="url(#blur)"/></g></svg>"##,160,66))}
    }
}
// Rival is still an authored race pace, but the same post-finish
// four-contact solver is used for its synthetic reference vehicle.
fn rival_shutdown(v:f32,paved:f32)->drag_engine::f_shutdown::Runoff{
    use drag_engine::{f_shutdown,powertrain_wheels};
    let h=powertrain_wheels::Hardware::FWD;
    let mut pass=powertrain_wheels::State::new(h,3500.);
    pass.speed=v;pass.rear_angle=END/h.radius_m;
    for w in &mut pass.driven{w.omega=v/h.radius_m;w.angle=pass.rear_angle;}
    f_shutdown::simulate_physical(v,f_shutdown::Thermal::default(),
        f_shutdown::Hardware{grip:0.81,health:1.,fluid_health:1.,bite:1.,fade:0.6,cooling:1.,wear:3},
        paved,h,pass,[22.;2],0.)
}
#[derive(Default)] pub(super) struct RaceView{touch:touch_race::State,carry:f32,gas:u32,command:u32,audio_age:f32,runoff:u32,runoff_carry:f32,finish_clock:f32,restored:bool,playback_age:f32,parked:f32,result_visible:bool,draft:bool,loss:bool,receipt_age:f32,fixture_edge:Option<usize>,reward:reward_ui::Draft,wheel:f32,rival_stop:Option<drag_engine::f_shutdown::Runoff>,rpm:f32, springs:[Suspension;2],gap:Gap,smoke:Smoke,rear_smoke:Smoke,slip:f32,fixture_instruments:Option<(u32,[f32;3])>}
impl RaceView {
    pub(super) fn restored()->Self{Self{restored:true,..Self::default()}}
    pub(super) fn fixture_result(draft:bool)->Self{Self{restored:true,result_visible:true,draft,receipt_age:2.,reward:reward_ui::Draft::fixture(),..Self::default()}}
    pub(super) fn fixture_paper(&mut self,edge:usize,age:f32){self.fixture_edge=Some(edge%4);self.receipt_age=age;}
    pub(super) fn nav_layer(&self)->u64{if self.result_visible{if self.draft{8}else if status(0)==5&&(f(13)>0.||self.loss){7}else{6}}else if status(1)!=0&&f(0)==0.{5}else{0}}
    pub(super) fn result_or_finishing(&self)->bool{self.result_visible||f(0)==3.}
    pub(super) fn fixture_block(&mut self){self.reward.block=true;}
    pub(super) fn fixture_smoke_sample(&mut self,dt:f32){
        let width=124.*4.35;let height=width*357./963.;
        let camera=f(5)+f(16);
        self.slip=if f(9)>0.{f(17).clamp(0.,1.)}else{0.};
        let bounds=Rect::from_min_size(pos2(652.-width/2.,714.-height),vec2(width,height));
        let (contact,source_width)=if let (Some(g),Some(fit))=(super::roster_sprite::geometry(1),super::roster_sprite::fit(bounds,1)){
            let sc=fit.width()/g.canvas[0];(fit.min+vec2(g.axles[1][0],g.axles[1][1]+g.radii[1])*sc,fit.width())
        }else{(Smoke::contact(bounds.left(),bounds.top(),width,height,false),width)};
        self.smoke.advance(true,self.slip,dt,camera,contact,source_width);
    }
    pub(super) fn fixture_instruments(&mut self){self.fixture_instruments=Some((7,[12.5,63.,91.]));}
    pub(super) fn cancel_draft_block(&mut self){self.reward.cancel_block();}
    #[cfg(target_arch="wasm32")] pub(super) fn touch_reset(&mut self){self.touch.clear();}
    pub(super) fn release(&mut self){self.touch.clear();self.gas=0;self.command=0;self.carry=0.;}
}
fn draw_texture(p:&Painter,t:&TextureHandle,r:Rect,alpha:u8){p.image(t.id(),r,Rect::from_min_max(Pos2::ZERO,Pos2::new(1.,1.)),Color32::from_white_alpha(alpha));}
// Artwork-only hash; the signed world module index is stable even when
// reversing or when an adjacent tile first enters at the screen edge.
fn visual_hash(seed:u32,index:i32)->u32{
    let mut v=seed^((index as u32).wrapping_mul(0x9e3779b9));
    v^=v>>16;v=v.wrapping_mul(0x7feb352d);v^=v>>15;v=v.wrapping_mul(0x846ca68b);v^(v>>16)
}
// Every four world modules cover all horizon types. Seeded stride changes
// the order, and one position cannot suddenly change as the camera traverses
// a seam. Matching edge elevations keep the skyline continuous.
fn horizon_variant(seed:u32,index:i32)->usize{
    let mut slot=index.rem_euclid(4)as usize;
    let region=index.div_euclid(4);
    let start=(visual_hash(seed,17)&3)as usize;
    let stride=if visual_hash(seed,293)&1==0{1}else{3};
    // The middle pair may exchange places in each region, but retaining
    // the first and last slots prevents duplicate neighbours at boundaries.
    if (slot==1||slot==2)&&visual_hash(seed^0x59ebaccd,region)&1!=0{slot=3-slot;}
    (start+slot*stride)%4
}
fn tiled_horizon(p:&Painter,l:Layout,tiles:&[TextureHandle;4],offset:f32,seed:u32){
    let travelled=-offset;
    let base=(travelled/1420.).floor()as i32;
    let x=-travelled.rem_euclid(1420.);
    for i in 0..3{
        let left=x+i as f32*1420.;
        if left>=1920.{break}
        p.image(tiles[horizon_variant(seed,base+i)].id(),l.rect(left,88.,1420.,315.),
            Rect::from_min_max(pos2(0.,0.),pos2(1.,1.)),WHITE);
    }
}
fn stand_variant(seed:u32,index:i32)->usize{
    // The two original stands dominate, with a sparse covered stand / officials
    // shelter module, never adjacent. No selection from mutable race RNG.
    if index.rem_euclid(3)==(seed%3)as i32 && visual_hash(seed,index)%4!=0{
        2+(visual_hash(seed,index^125)&1)as usize
    }else{index.rem_euclid(2)as usize}
}
fn tiled_stands(p:&Painter,l:Layout,tiles:&[TextureHandle;4],offset:f32,seed:u32){
    let travelled=-offset;
    let base=(travelled/1300.).floor() as i32;
    let x=-(travelled.rem_euclid(1300.));
    for i in 0..3{let left=x+i as f32*1300.;if left>=1920.{break}
        p.image(tiles[stand_variant(seed,base+i)].id(),l.rect(left,104.,1300.,327.),Rect::from_min_max(pos2(0.,0.),pos2(1.,1.)),WHITE);
    }
}
fn tile_road(p:&Painter,l:Layout,t:&TextureHandle,offset:f32){
    // Continuous world texture coordinates across depth bands. The far
    // lane projects smaller aggregate than the near lane, so the texture
    // is neither a screen-space overlay nor a uniform bright speckle.
    let stops=[(455.,[99,119,132],0.72,0.),(550.,[94,111,122],0.82,0.15),(630.,[88,102,111],0.92,0.25),(710.,[82,94,100],1.0,0.34),(790.,[63,75,82],1.08,0.42),(870.,[46,58,68],1.16,0.49),(1080.,[30,40,50],1.24,0.64)];
    let mut mesh=Mesh::with_texture(t.id());
    for (y,[r,g,b],depth,v) in stops{let color=Color32::from_rgb(r,g,b);
        let tile=960.*depth;
        let u=-offset/960.-652./tile;
        mesh.vertices.push(eframe::egui::epaint::Vertex{pos:l.pos(0.,y),uv:pos2(u,v),color});
        mesh.vertices.push(eframe::egui::epaint::Vertex{pos:l.pos(1920.,y),uv:pos2(u+1920./tile,v),color});
    }
    for i in 0..6{let a=i*2;mesh.add_triangle(a,a+1,a+2);mesh.add_triangle(a+1,a+3,a+2);}
    p.add(Shape::mesh(mesh));
}
// Ground-plane paint projection in the same depth bands as the asphalt.
// Centreline at y=643 remains at the original world position. Longitudinal
// lengths increase towards the near lane, and transverse edges recede with
// the staging line's slight slant.
fn road_mark_xy(x:f32,along:f32,y:f32)->(f32,f32){
    let stops=[(455.,0.72),(550.,0.82),(630.,0.92),(710.,1.0),(790.,1.08),(870.,1.16),(1080.,1.24)];
    let depth=stops.windows(2).find(|w|y<=w[1].0).map_or(1.24,|w|{
        let t=((y-w[0].0)/(w[1].0-w[0].0)).clamp(0.,1.);w[0].1+(w[1].1-w[0].1)*t
    });
    (x+along*depth/0.933-(y-643.)*17./278.,y)
}
fn road_mark(l:Layout,x:f32,along:f32,y:f32)->Pos2{let (x,y)=road_mark_xy(x,along,y);l.pos(x,y)}
// Small resurfaced areas and worn longitudinal seams. Use soft-edged meshes
// projected in the same road coordinate system as paint; world position and
// shape never depend on frame time. Draw before gravel, marks and vehicles.
fn local_road_wear(p:&Painter,l:Layout,offset:f32,seed:u32){
    let travelled=-offset;
    let period=710.;
    let base=(travelled/period).floor()as i32;
    for i in -1..5{
        let idx=base+i;
        let bits=visual_hash(seed^0xe4318af7,idx);
        let x=i as f32*period-travelled.rem_euclid(period)+(bits&127)as f32;
        let y=510.+((bits>>7)&127)as f32*1.7;
        let half=64.+((bits>>14)&127)as f32*0.8;
        let radius=5.+((bits>>21)&15)as f32*0.8;
        let mut m=Mesh::default();
        for step in 0..=8{
            let t=step as f32/8.;
            let t2=(t*std::f32::consts::PI).sin();
            let y=y+(t-0.5)*6.;
            for (k,c) in [(-1.,0.),(-0.66,1.),(0.,0.9),(0.66,1.),(1.,0.)]{
                let at=road_mark(l,x,(t*2.-1.)*half,y+k*radius);
                m.colored_vertex(at,Color32::from_black_alpha((c*t2*if bits&1==0{24.}else{16.}) as u8));
            }
            if step>0{for j in 0..4{
                let a=(step-1)*5+j;let b=step*5+j;
                m.add_triangle(a,b,a+1);m.add_triangle(a+1,b,b+1);
            }}
        }
        p.add(Shape::mesh(m));
        if bits%4==0{
            let y=y+radius+2.;
            let pts=(0..=7).map(|j|{let t=j as f32/7.;road_mark(l,x,(t*2.-1.)*half,y+((bits.rotate_left(j*3)&3) as f32-1.5)*0.6)}).collect();
            p.add(Shape::line(pts,Stroke::new(0.9*l.scale,Color32::from_black_alpha(22))));
        }
    }
}
fn lane_progress(p:&Painter,l:Layout,y:f32,dist:f32,col:Color32){p.rect_filled(l.rect(45.,y,1830.,4.),0.,Color32::from_rgb(53,75,89));p.rect_filled(l.rect(45.,y,1830.*(dist/END).clamp(0.,1.),4.),0.,col);let progress=(dist/END).clamp(0.,1.);if progress>0.&&progress<1.{p.rect_filled(l.rect(45.+1830.*progress-1.,y,2.,4.),0.,mix(col,WHITE,0.42));}}
/// Presentation-only configurable gauge arc; car layouts supply sizes and
/// sensor ranges. A fitted auxiliary gauge can use another arc without changing
/// the simulation or the stored value.
#[derive(Clone,Copy)]
struct GaugeArc{start:f32,sweep:f32,min:f32,max:f32}
impl GaugeArc{fn angle(self,value:f32)->f32{
    let fraction=if self.max>self.min&&value.is_finite(){((value-self.min)/(self.max-self.min)).clamp(0.,1.)}else{0.};
    (self.start+self.sweep*fraction).to_radians()
}}
fn gauge(p:&Painter,l:Layout,c:Pos2,diam:f32,max:f32,value:f32,n:usize,label:&str,redline:Option<f32>,face:&TextureHandle){
    let s=l.scale;let r=diam*0.5*s;let u=s*diam/150.;
    draw_texture(p,face,Rect::from_center_size(c,Vec2::splat(2.*r)),255);
    let arc=GaugeArc{start:142.,sweep:256.,min:0.,max};let angle=|v:f32|arc.angle(v*max);
    let arc=(0..=48).map(|i|{let a=angle(i as f32/48.);c+vec2(a.cos(),a.sin())*(r-5.*u)}).collect();
    p.add(Shape::line(arc,Stroke::new(1.15*u,Color32::from_rgb(106,128,143))));
    // Place the red band before the ticks so the engraved markings remain
    // legible throughout the entire operating range.
    if let Some(limit)=redline{
        let start=(limit/max).clamp(0.,1.);
        let pts=(0..=40).map(|i|{let a=angle(start+(1.-start)*i as f32/40.);c+vec2(a.cos(),a.sin())*(r-5.*u)}).collect();
        p.add(Shape::line(pts,Stroke::new(5.*u,Color32::from_rgb(230,91,78))));
    }
    for i in 0..=n*4{
        let a=angle(i as f32/(n*4)as f32);let d=vec2(a.cos(),a.sin());let major=i%4==0;
        let hot=redline.is_some_and(|limit|max*i as f32/(n*4)as f32>=limit);
        let tint=if hot{if major{Color32::from_rgb(255,238,225)}else{Color32::from_rgb(253,176,143)}}else if major{Color32::from_rgb(248,249,242)}else{Color32::from_rgb(151,169,179)};
        p.line_segment([c+d*(r-if major{15.*u}else{9.*u}),c+d*(r-5.*u)],Stroke::new(if major{1.9*u}else{1.2*u},tint));
        if major{let v=max*i as f32/(n*4)as f32;p.text(c+d*(r-27.*u),Align2::CENTER_CENTER,format!("{v:.0}"),FontId::monospace(14.*u),WHITE);}
    }
    let a=angle(value/max);let d=vec2(a.cos(),a.sin());let side=vec2(-d.y,d.x);
    let pointer=vec![c-d*12.*u-side*2.8*u,c+d*(r-18.*u)-side*1.8*u,c+d*(r-9.*u),c+d*(r-18.*u)+side*1.8*u,c-d*12.*u+side*2.8*u];
    p.add(Shape::convex_polygon(pointer.iter().map(|&q|q+vec2(0.5,1.5)*u).collect(),Color32::from_black_alpha(180),Stroke::NONE));
    p.add(Shape::convex_polygon(pointer,Color32::from_rgb(247,195,111),Stroke::NONE));
    p.circle_filled(c,5.*u,Color32::from_rgb(46,60,71));p.circle_stroke(c,5.*u,Stroke::new(u,Color32::from_rgb(157,172,180)));p.circle_filled(c,2.7*u,Color32::from_rgb(163,179,186));
    p.text(c+vec2(0.,r*0.68),Align2::CENTER_CENTER,label,FontId::monospace(10.3*u),Color32::from_rgb(193,207,215));
}
/// Optional fitted sensors have fixed locations in this car's classic
/// dashboard, outside the two main dials and steering wheel geometry.
/// Only a live, finite reading with the corresponding advertised mask bit
/// renders; missing values leave the underlying molded dash untouched.
#[derive(Clone,Copy,Debug,PartialEq)]
struct Instrument{
    channel:u32,name:&'static str,min:f32,max:f32,value:f32,x:f32,
}
impl Instrument{
    fn order(mask:u32,mut read:impl FnMut(u32)->f32)->Vec<Self>{
        [(0,"BOOST",0.,25.,425.),(1,"CARBURANT",0.,100.,1530.),(2,"EAU",40.,140.,1433.)]
            .into_iter().filter_map(|(channel,name,min,max,x)|{
                if mask&(1<<channel)==0{return None}
                let value=read(channel);
                value.is_finite().then_some(Self{channel,name,min,max,value,x})
            }).collect()
    }
    fn arc(self)->GaugeArc{GaugeArc{start:180.,sweep:180.,min:self.min,max:self.max}}
    fn value_label(self,units:display_prefs::Display)->String{
        let (value,n,unit)=match self.channel{
            0=>{let (scale,unit)=units.boost();(f64::from(self.value)*scale,if unit=="kPa"{0}else{2},unit)},
            1=>(f64::from(self.value),0,"%"),
            _=>(f64::from(self.value),0,"°C"),
        };
        // The shared positive-only formatter is designed for distances/ET.
        // A finite signed reading (e.g. temperature below freezing) remains
        // a real reading rather than being displayed as missing.
        let sign=if value<0.{"−"}else{""};
        format!("{sign}{} {unit}",display_prefs::number64(value.abs(),n))
    }
}
fn draw_aux_instrument(p:&Painter,l:Layout,face:&TextureHandle,instrument:Instrument,units:display_prefs::Display){
    let s=l.scale;let c=l.pos(instrument.x,961.);let r=46.*s;
    // Compact gauge uses the same molded face as the tach and speedometer,
    // with a half-circle scale, orange pointer and engraved ticks.
    draw_texture(p,face,Rect::from_center_size(c,Vec2::splat(2.*r)),255);
    let pivot=c+vec2(0.,5.*s);
    let arc=instrument.arc();
    let track=|v:f32|{let a=arc.angle(v);vec2(a.cos(),a.sin())};
    let pts=(0..=32).map(|i|pivot+track(instrument.min+(instrument.max-instrument.min)*i as f32/32.)*(r-9.*s)).collect();
    p.add(Shape::line(pts,Stroke::new(1.4*s,Color32::from_rgb(128,154,165))));
    if instrument.channel==2{let hot=(0..=16).map(|i|pivot+track(103.+(instrument.max-103.)*i as f32/16.)*(r-9.*s)).collect();p.add(Shape::line(hot,Stroke::new(2.4*s,Color32::from_rgb(213,91,71))));}
    for i in 0..=8{
        let d=track(instrument.min+(instrument.max-instrument.min)*i as f32/8.);
        p.line_segment([pivot+d*(r-if i%2==0{16.*s}else{13.*s}),pivot+d*(r-9.*s)],Stroke::new(if i%2==0{1.6*s}else{s},Color32::from_rgb(203,219,223)));
    }
    let d=track(instrument.value);let side=vec2(-d.y,d.x);
    p.add(Shape::convex_polygon(vec![pivot-d*3.*s-side*1.6*s,pivot+d*(r-15.*s),pivot-d*3.*s+side*1.6*s],Color32::from_rgb(247,195,111),Stroke::NONE));
    p.circle_filled(pivot,3.5*s,Color32::from_rgb(153,171,181));
    p.text(c+vec2(0.,14.*s),Align2::CENTER_CENTER,instrument.name,FontId::monospace(9.*s),DIM);
    p.text(c+vec2(0.,29.*s),Align2::CENTER_CENTER,instrument.value_label(units),FontId::monospace(15.*s),if instrument.channel==2&&instrument.value>103.{Color32::from_rgb(239,145,107)}else{GREEN});
}
/// Decorative instruction keycaps, not clickable controls. Actual bindings
/// remain in race_tick and are unchanged on keyboard and gamepad.
fn stage_binding(p:&Painter,l:Layout,x:f32,y:f32,keys:&[&str],label:&str){
    let mut xx=x;
    for key in keys{
        let text=p.layout_no_wrap((*key).into(),l.font(13.,TextRole::Mono),WHITE);
        let width=(text.size().x/l.scale+14.).max(28.);
        let r=l.rect(xx,y,width,26.);
        p.rect_filled(r,3.*l.scale,Color32::from_rgb(30,42,54));
        p.rect_stroke(r,3.*l.scale,Stroke::new(l.scale,Color32::from_rgb(97,116,129)),StrokeKind::Inside);
        p.line_segment([r.left_bottom()+vec2(3.,-2.)*l.scale,r.right_bottom()+vec2(-3.,-2.)*l.scale],Stroke::new(l.scale,Color32::from_rgb(74,90,103)));
        p.galley(r.center()-text.size()/2.,text,WHITE);
        xx+=width+5.;
    }
    p.text(l.pos(xx+4.,y+13.),Align2::LEFT_CENTER,label,l.font(14.,TextRole::Body),WHITE);
}
impl Runtime{
    pub(super) fn enter_race(&mut self,ctx:&Context){
        if self.race_art.is_none(){self.race_art=Some(RaceArt::new(ctx));}
        self.race_origin=self.current.and_then(|i|self.saves.get(i)).map_or(Scene::Map,Self::origin);self.race=if status(1)==0{RaceView::restored()}else{RaceView::default()};self.change(Scene::Race);
    }
    pub(super) fn leave_race_ui(&mut self,frame:&mut eframe::Frame){
        self.race.release();self.sound.silence();self.store(frame);if self.race_origin==Scene::Champ{self.change(Scene::Champ);}else{self.change(Scene::Garage);}
    }
    pub(super) fn race_tick(&mut self,ctx:&Context,frame:&mut eframe::Frame,dt:f32,stage_click:bool){
        let phase=f(0)as u32;
        if self.fixture||status(1)==0{return}
        let (up,shift,focus,number,nitrous)=ctx.input(|i|{
            let digits=[Key::Num0,Key::Num1,Key::Num2,Key::Num3,Key::Num4,Key::Num5,Key::Num6,Key::Num7,Key::Num8,Key::Num9];
            (i.key_down(Key::W)||i.key_down(Key::ArrowUp),i.key_pressed(Key::E)||i.key_pressed(Key::Space),i.focused,digits.iter().position(|k|i.key_pressed(*k)),i.key_down(Key::N))
        });
        if !focus||self.touch_enabled&&!touch_race::active_document(){self.race.touch.clear();self.sound.silence();self.race.gas=0;self.race.command=0;self.race.carry=0.;return}
        if let Some(n)=number{self.race.gas=n as u32*10;}
        let touch_shift=self.race.touch.take_shift();
        if shift||stage_click||touch_shift||self.pad_frame.rb||(phase==0&&self.pad_frame.a){
            let assists=status(53);
            if phase==0{self.race.command=1;}else if (phase==1&&assists&1==0&&f(9)==0.)||(phase==2&&assists&2==0){self.race.command=2;}
        }
        if phase>0||self.race.command==1{self.race.carry+=dt.min(0.06);}
        while self.race.carry>=STEP{
            self.race.carry-=STEP;
            let amber_before=f(15);let green_before=f(1)>0.;let cmd=std::mem::take(&mut self.race.command)|if nitrous||self.pad_frame.lb||self.race.touch.nitrous(){4}else{0};let gas=input::combined_throttle(up,self.race.gas,self.pad_frame.pedal.max(self.race.touch.throttle()));
            if !self.current.and_then(|i|self.saves.get_mut(i)).is_some_and(|s|s.tick(cmd,gas)){break}
            let slip=if f(9)>0.&&status(1)!=0{if f(36)>0.{f(17).clamp(0.,1.)}else{(f(17)*(gas as f32/100.*1.5).min(1.)).clamp(0.,1.)}}else{0.};
            self.race.slip=slip;
            if !self.fixture&&status(1)!=0&&f(13)==0.{if !green_before&&f(1)>0.{self.sound.cue(true);}else if f(1)==0.&&f(15)>amber_before{self.sound.cue(false);}}
            self.race.audio_age+=STEP;
            if !self.fixture&&self.race.audio_age>=0.012{self.race.audio_age=0.;self.sound.update(audio_output::Frame{rpm:f(2),load:f(3),slip,on:f(10)>0.,speed:f(4),induction:status(172),boost:if de_f_instrument_mask()&1!=0{de_f_instrument(0)}else{0.},induction_mix:f(78)});}
            let rv=if f(0)>=2.&&f(13)==0.{let rt=de_f_rival_timing(0);let duration=(de_f_rival_timing(8)-rt).max(0.001);1.5*END*((f(7)-rt)/duration).clamp(0.,1.).sqrt()/duration}else{0.};
            self.race.springs[0].advance(f(4)as f64,slip as f64,STEP as f64);
            self.race.springs[1].advance(rv as f64,0.,STEP as f64);
            if f(1)>0.{self.race.gap.record(f(5)as f64,f(6)as f64,f(7)as f64);}
            self.race.wheel+=f(4)*STEP/0.285;
            if status(1)==0{if f(13)>0.&&f(13)!=4.{self.sound.silence();}self.store(frame);self.race.finish_clock=f(7);self.race.rpm=f(2);break}
        }
        ctx.request_repaint();
    }
    pub(super) fn race_screen(&mut self,ctx:&Context,frame:&mut eframe::Frame,ui:&mut Ui,p:&Painter,l:Layout,dt:f32){
        if self.race_art.is_none(){self.race_art=Some(RaceArt::new(ctx));}
        let phase=f(0)as u32;
        let active=status(1)!=0;
        let screen=ui.max_rect();let desktop_l=l;
        let mobile=self.touch_enabled&&screen.width()>=screen.height();
        #[cfg(target_os="android")]
        let safe=android::safe_rect(ctx,screen);
        #[cfg(not(target_os="android"))]
        let safe=screen;
        let controls_scale=(safe.width()/1920.).min(safe.height()/850.);
        let controls=Layout::uniform(pos2(safe.center().x-960.*controls_scale,safe.bottom()-1080.*controls_scale),controls_scale);
        let mobile_p=ui.painter().with_clip_rect(screen);
        let (l,hud_l,p)=if mobile{
            // Uniform world cover: crop scenic margins, never stretch car art.
            let scale=(screen.width()/1920.).max(screen.height()/1080.);
            let hud=Layout::uniform(pos2(safe.center().x-960.*controls_scale,safe.top()),controls_scale);
            let world=Layout::uniform(pos2(screen.center().x-960.*scale,screen.bottom()-1080.*scale),scale);
            let g=touch_race::Geometry::new(controls);
            self.race.touch.set_gearbox(status(400));
            if active&&!self.race.result_visible{ctx.input(|i|self.race.touch.update(&i.events,g,i.focused&&touch_race::active_document(),phase,f(9)as u32,status(53),status(255)>0&&status(256)==0,active,dt));}else{self.race.touch.clear();}
            if self.touch_art.as_ref().is_none_or(|a|!a.fits(self.units)){self.touch_art=Some(touch_race::Art::new(ctx,self.units));}
            (world,hud,&mobile_p)
        }else{self.race.touch.clear();(l,l,p)};
        if active&&phase!=0{self.race_tick(ctx,frame,dt,false);}
        let active=status(1)!=0;
        let foul=f(13)>0.;let mechanical=f(13)==4.;
        let phase=f(0)as u32;
        let mut player=f(5);let mut rival=f(6);let mut velocity=f(4);
        let finish=phase==3&&(!foul||mechanical)&&status(8)>0;
        if finish{
            if self.pad_frame.b&&!self.race.result_visible{self.race.restored=true;}
            if self.race.runoff==0&&self.race.finish_clock==0.{self.race.finish_clock=f(7);self.race.rpm=f(2);}
            if std::mem::take(&mut self.race.restored){self.race.runoff=14400;self.race.finish_clock+=120.;self.race.parked=0.24;self.race.rpm=((status(58)as f32)*0.12).clamp(650.,900.);}
            self.race.playback_age+=dt.min(0.06);self.race.runoff_carry+=dt.min(0.06)*(1.+0.5*smooth(self.race.playback_age/0.65));
            while self.race.runoff_carry>=STEP{self.race.runoff_carry-=STEP;self.race.runoff+=1;self.race.finish_clock+=STEP;}
            player=(if mechanical{f(5)}else{END})+de_f_runoff(self.race.runoff,0);velocity=de_f_runoff(self.race.runoff,1);
            let end=de_f_rival_timing(8);let rt=de_f_rival_timing(0);
            if self.race.finish_clock<end{let x=((self.race.finish_clock-rt)/(end-rt).max(0.001)).clamp(0.,1.);rival=END*x*x.sqrt();}
            else{
                if self.race.rival_stop.is_none(){self.race.rival_stop=Some(rival_shutdown(1.5*END/(end-rt).max(0.001),status(134)as f32));}
                let ticks=((self.race.finish_clock-end)/STEP).floor().max(0.)as u32;
                rival=END+self.race.rival_stop.as_ref().unwrap().at(ticks).x;
            }
            let idle=((status(58)as f32)*0.12).clamp(650.,900.);
            let coupled=idle+(f(2)-idle).max(0.)*velocity/f(4).max(1.);
            let target=if mechanical||velocity<3.5{idle}else{coupled};
            if de_f_runoff(self.race.runoff,35)>0.&&!mechanical{self.race.rpm=de_f_runoff(self.race.runoff,37);}else{self.race.rpm+=(target-self.race.rpm)*(dt.min(0.06)*7.5).min(1.);}
            self.race.wheel+=velocity*dt.min(0.06)/0.285;
            if !self.fixture&&ctx.input(|i|i.focused)&&!self.race.loss{self.race.audio_age+=dt.min(0.06);if self.race.audio_age>=0.012{self.race.audio_age=0.;self.sound.update(audio_output::Frame{rpm:self.race.rpm,load:0.10*(velocity/12.).clamp(0.,1.),slip:(17..=20).map(|i|de_f_runoff(self.race.runoff,i)).fold(0.,f32::max),on:true,speed:velocity,induction:status(172),boost:0.,induction_mix:1.});}}
            let rv=self.race.rival_stop.as_ref().map(|r|r.at(((self.race.finish_clock-end)/STEP).floor().max(0.)as u32).v as f64).unwrap_or_else(||{let dur=(end-rt).max(0.001);(1.5*END*((self.race.finish_clock-rt)/dur).clamp(0.,1.).sqrt()/dur)as f64});
            self.race.springs[0].advance(velocity as f64,0.,dt as f64);
            self.race.springs[1].advance(rv,0.,dt as f64);
            if velocity<=0.001{self.race.parked+=dt.min(0.06);}else{self.race.parked=0.;}
            self.race.result_visible=self.race.parked>=0.24&&(mechanical||self.race.finish_clock>=end);ctx.request_repaint();
        }else if phase==3||(!active&&status(8)>0){self.race.result_visible=true;}
        let art=self.race_art.as_ref().unwrap();
        let trim=status(41)==1;let palette=self.current.and_then(|i|self.saves.get(i)).map_or(profile::DEFAULT_PAINT[trim as usize],|s|s.paint[trim as usize]);self.art.set_paint(ctx,palette);
        let platform_color=self.current.and_then(|i|self.saves.get(i)).and_then(|s|s.platform_paint.get(&status(401))).copied();self.art.set_platform_paint(ctx,status(400),platform_color);
        p.rect_filled(l.rect(0.,0.,1920.,1080.),0.,DARK);
        gradient(p,l.rect(0.,88.,1920.,370.),Color32::from_rgb(45,60,76),Color32::from_rgb(79,99,108),true);
        let ppm=124.;let anchor=652.;
        let camera=player+f(16);
        let (seed,entries,last)=self.current.and_then(|i|self.saves.get(i)).map_or((0,0,0),|s|{let mut n=0;let mut last=0;for e in &s.events{if let profile::Event::Action(op,arg)=*e{if matches!(op,1|3){n+=1;last=arg;}}}(s.seed,n,last)});
        let scenic_seed=if status(148)!=0{drag_engine::campaign::FINAL_SEED}else{visual_hash(seed^last.wrapping_mul(0x45d9f3b),entries as i32)};
        tiled_horizon(p,l,&art.horizon,-camera*ppm*0.095,scenic_seed);
        tiled_stands(p,l,&art.stands,-camera*ppm*0.56,scenic_seed);
        tile_road(p,l,&art.road_surface,-camera*ppm);
        local_road_wear(p,l,-camera*ppm,scenic_seed);
        let arrestor=652.+(END+status(134)as f32-camera)*ppm;
        if arrestor<1920.{let x=arrestor.max(0.);let u=(x-arrestor)/80.;p.image(art.gravel.id(),l.rect(x,553.,1920.-x,527.),Rect::from_min_max(pos2(u,0.),pos2(u+(1920.-x)/80.,527./55.)),WHITE);
            if arrestor>=0.{for y in (553..1080).step_by(24){p.rect_filled(l.rect(x,y as f32,4.,12.),0.,Color32::from_rgb(208,195,164));}}
        }
        // Road markings share the same transverse projection. A centre
        // dash has physical width across the road rather than a thin UI line.
        for i in -2..12{
            let x=(i as f32*177.)-((camera*ppm).rem_euclid(177.));
            let mark=|left:f32,right:f32,top:f32,bottom:f32,color:Color32|
                p.add(Shape::convex_polygon(vec![road_mark(l,x,left,top),road_mark(l,x,right,top),
                    road_mark(l,x,right,bottom),road_mark(l,x,left,bottom)],color,Stroke::NONE));
            mark(0.,108.,639.,647.,Color32::from_rgb(152,157,145));
            let world_index=(camera*ppm/177.).floor()as i32+i;
            let weather=(world_index.wrapping_mul(37).rem_euclid(83))as f32;
            mark(weather,weather+7.+weather%6.,639.5,641.5,Color32::from_rgb(91,101,101));
            mark(13.+weather%28.,25.+weather%28.,644.5,647.,Color32::from_rgb(108,115,109));
        }
        // The timing board retains its world X coordinate. Only when the mobile
        // world cover crops the board into the HUD do we fit the panel into the
        // available physical band, retaining the support bases at the barrier.
        let board=anchor+(END+198.-player)*ppm;
        let timing_board=(board>-400.&&board<2320.).then(||timing_board_geometry(l,hud_l,screen,board,mobile));
        if let Some(geometry)=timing_board.filter(|g|!g.relocated){
            self.timing_board(p,geometry,board,finish,mechanical,rival);
        }
        // Parallax fence and concrete barrier, independent of the road.
        p.rect_filled(l.rect(0.,376.,1920.,56.),0.,Color32::from_rgba_unmultiplied(30,39,47,80));
        for i in -8..210{let x=i as f32*12.-(camera*ppm*0.83).rem_euclid(12.);
            p.line_segment([l.pos(x,376.),l.pos(x+56.,432.)],Stroke::new(l.scale,Color32::from_white_alpha(22)));
            p.line_segment([l.pos(x+56.,376.),l.pos(x,432.)],Stroke::new(l.scale,Color32::from_white_alpha(22)));
        }
        gradient(p,l.rect(0.,430.,1920.,29.),Color32::from_rgb(165,170,162),Color32::from_rgb(78,85,81),true);
        for i in -1..21{let offset=camera*ppm*0.83;let x=i as f32*104.-offset.rem_euclid(104.);
            let block=visual_hash(scenic_seed,(offset/104.).floor()as i32+i);
            let stain=x+14.+(block&31)as f32;
            p.line_segment([l.pos(stain,454.),l.pos(stain+18.+((block>>5)&15)as f32,453.)],Stroke::new(1.3*l.scale,Color32::from_black_alpha(22)));
            if block%5==0{
                p.line_segment([l.pos(x-2.,378.),l.pos(x+48.,429.)],Stroke::new(2.3*l.scale,Color32::from_rgb(84,99,101)));
                p.line_segment([l.pos(x+1.,378.),l.pos(x+50.,429.)],Stroke::new(l.scale,Color32::from_rgb(130,142,142)));
            }
            p.line_segment([l.pos(x,430.),l.pos(x,459.)],Stroke::new(2.*l.scale,Color32::from_rgb(49,57,58)));
            p.rect_filled(l.rect(x-3.,376.,6.,55.),0.,Color32::from_rgb(70,86,90));
            p.rect_filled(l.rect(x-3.,376.,2.,55.),0.,Color32::from_rgb(124,138,139));
            p.rect_filled(l.rect(x-7.,429.,14.,3.),0.,Color32::from_rgb(54,65,66));
        }
        p.rect_filled(l.rect(0.,375.,1920.,3.),0.,Color32::from_rgb(95,112,116));
        // A relocated mobile board sits in front of the fence rather than
        // having its lower digits covered by the fence pass.
        if let Some(geometry)=timing_board.filter(|g|g.relocated){
            self.timing_board(p,geometry,board,finish,mechanical,rival);
        }
        let front=(774./963.-0.5)*4.35;
        let beam=front+0.25;
        let start_x=anchor+(beam-camera)*ppm;
        if (-20.0..1940.0).contains(&start_x){p.line_segment([l.pos(start_x,460.),l.pos(start_x-17.,700.)],Stroke::new(4.*l.scale,Color32::from_rgb(200,201,188)));}
        let finish_x=anchor+(END-player)*ppm;
        if (-120.0..2040.0).contains(&finish_x){
            // Keep the existing timing location. Extend the painted band
            // across the entire asphalt plane; the cockpit naturally occludes
            // the near end. Preserve the large cells and project their width.
            let pt=|u:f32,y:f32|road_mark(l,finish_x,u*35.,y);
            for i in 0..14{for j in 0..2{
                let a=(458.+i as f32*46.).min(1080.);
                let b=(a+46.).min(1080.);
                if b<=a{continue}
                let u=j as f32-1.;
                let color=if(i+j)%2==0{Color32::from_rgb(198,201,189)}else{Color32::from_rgb(49,58,63)};
                p.add(Shape::convex_polygon(vec![pt(u,a),pt(u+1.,a),pt(u+1.,b),pt(u,b)],color,Stroke::NONE));
                let y=a+(b-a)*0.64;
                p.line_segment([pt(u+0.10,y),pt(u+0.29,y+1.5)],Stroke::new(l.scale,mix(color,Color32::from_rgb(95,109,116),0.6)));
            }}
        }
        // Original per-race visual seed. No game RNG calls, and no effect on grip.
        let mut rubber=if status(148)!=0{drag_engine::campaign::FINAL_SEED}else{seed^((entries+1)as u32).wrapping_mul(0x9e3779b1)^last.wrapping_mul(0x45d9f3b)};
        let mut random=||{rubber=rubber.wrapping_mul(1664525).wrapping_add(1013904223);rubber as f64/4294967296.};
        // Two axle-aligned parallel marks per lane. Each pair shares its
        // burnout origin, while width, length, wear breaks and edge vary.
        for (lane,ys) in [[589.,606.],[687.,710.]].into_iter().enumerate(){
            let pair_len=(1.1+random()*if lane==1{2.8}else{2.4})as f32*ppm;
            let pair_x=anchor+((156./963.-0.5)*4.35-camera)*ppm-random()as f32*0.34*ppm;
            let angle=(-0.7+random()*1.4).to_radians()as f32;
            for y in ys{
                let len=pair_len*(0.84+random()as f32*0.27);
                let x=pair_x-random()as f32*10.;
                let width=(5.+random()as f32*4.)*if lane==0{0.85}else{1.};
                let opacity=0.26+random()as f32*0.24;
                let visible=x>0.&&x-len<1920.;
                let steps=24;
                let mut mark=Mesh::default();
                for k in 0..=steps{
                    let t=k as f32/steps as f32;
                    let center_y=y-len*(1.-t)*angle+(random()as f32-0.5)*1.2;
                    let taper=(t*4.).min((1.-t)*5.).clamp(0.03,1.);
                    let shade=opacity*taper*(0.70+random()as f32*0.30);
                    // Shared vertices and soft shoulders: realistic feathered
                    // rubber rather than a line of square segment caps.
                    for (across,alpha) in [(-0.7,0.),(-0.43,0.72),(0.,1.),(0.43,0.72),(0.7,0.)]{
                        mark.colored_vertex(l.pos(x-len*(1.-t),center_y+across*width*taper),
                            Color32::from_black_alpha((255.*shade*alpha)as u8));}
                    if k>0{let k=k as u32;for j in 0..4{let a=(k-1)*5+j;let b=k*5+j;mark.add_triangle(a,b,a+1);mark.add_triangle(a+1,b,b+1);}}
                }
                if visible{p.add(Shape::mesh(mark));}
            }
        }
        let tree_x=anchor+(beam+0.95-camera)*ppm;
        if tree_x>-300.&&tree_x<2220.{draw_texture(p,&art.tree_cast,l.rect(tree_x,586.,160.,66.),200);draw_texture(p,&art.island,l.rect(tree_x-600.,588.,700.,71.),255);}
        let width=ppm*4.35;let rr=anchor+((rival-camera)*0.88+front*(1.-0.88)+0.14)*ppm;
        let far=l.rect(rr-width*0.88/2.,610.-width*0.88*357./963.,width*0.88,width*0.88*357./963.);
        self.art.shadow(p,Rect::from_center_size(far.center_bottom(),vec2(far.width(),42.*l.scale)));
        let mut rival_pose=self.race.springs[1].pose(rival as f64);
        if let Some(r)=&self.race.rival_stop{let a=r.at(((self.race.finish_clock-de_f_rival_timing(8))/STEP).max(0.)as u32);rival_pose.angles=[a.angles[2],a.angles[0]];}
        self.art.race_vehicle(p,far,true,true,rival_pose,Color32::from_gray(213));
        if tree_x>-300.&&tree_x<2220.{
            p.add(Shape::convex_polygon(vec![l.pos(tree_x-24.,634.),l.pos(tree_x+13.,623.),l.pos(tree_x+39.,625.),l.pos(tree_x+24.,641.)],Color32::from_black_alpha(56),Stroke::NONE));
            gradient(p,l.rect(tree_x-6.,552.,12.,86.),Color32::from_rgb(126,139,137),Color32::from_rgb(55,65,65),false);
            p.rect_filled(l.rect(tree_x-23.,636.,46.,5.),1.,Color32::from_rgb(54,62,58));
            p.add(Shape::convex_polygon(vec![l.pos(tree_x-23.,636.),l.pos(tree_x-14.,630.),l.pos(tree_x+14.,630.),l.pos(tree_x+23.,636.)],Color32::from_rgb(126,133,124),Stroke::new(l.scale,Color32::from_rgb(58,66,61))));
            for dx in [-15.,15.]{p.circle_filled(l.pos(tree_x+dx,635.),2.*l.scale,Color32::from_rgb(75,84,79));}
            p.add(Shape::convex_polygon(vec![l.pos(tree_x-55.,356.),l.pos(tree_x-46.,349.),l.pos(tree_x+62.,349.),l.pos(tree_x+53.,354.)],Color32::from_rgb(132,145,145),Stroke::new(l.scale,Color32::from_rgb(32,42,47))));
            p.add(Shape::convex_polygon(vec![l.pos(tree_x+53.,354.),l.pos(tree_x+62.,349.),l.pos(tree_x+62.,568.),l.pos(tree_x+53.,576.)],Color32::from_rgb(49,60,62),Stroke::new(l.scale,Color32::from_rgb(20,28,31))));
            p.rect_filled(l.rect(tree_x-55.,356.,110.,222.),4.,Color32::from_rgb(16,23,27));
            p.rect_filled(l.rect(tree_x-53.,354.,106.,222.),4.,Color32::from_rgb(93,108,113));
            p.rect_filled(l.rect(tree_x-47.,359.,94.,210.),2.,Color32::from_rgb(32,40,45));
            p.rect_filled(l.rect(tree_x-5.,366.,10.,194.),1.,Color32::from_rgb(50,61,65));
            for dx in [-49.,49.]{for y in [361.,569.]{p.circle_filled(l.pos(tree_x+dx,y),2.3*l.scale,Color32::from_rgb(158,168,167));}}
            for(y,label)in [(367.,"PRE-STAGE"),(395.,"STAGE")]{gradient(p,l.rect(tree_x-43.,y-2.,86.,14.),Color32::from_rgb(58,65,66),Color32::from_rgb(21,26,28),true);p.text(l.pos(tree_x,y),Align2::CENTER_TOP,label,FontId::monospace(10.*l.scale),DIM);}
            for lane in [-23.,23.]{
                for y in [385.,413.]{p.circle_filled(l.pos(tree_x+lane,y),5.*l.scale,if phase==1{Color32::from_rgb(253,218,120)}else{Color32::from_rgb(108,93,54)});}
                for i in 0..5{let lit=if i<3{f(15)as usize==i+1&&f(1)==0.}else if i==3{f(1)==1.}else{f(13)==1.&&lane>0.};let base=if i<3{Color32::from_rgb(243,164,50)}else if i==3{Color32::from_rgb(84,207,112)}else{Color32::from_rgb(238,78,76)};
                    let c=l.pos(tree_x+lane,435.+i as f32*28.);p.circle_filled(c+vec2(2.,2.)*l.scale,11.*l.scale,Color32::from_rgb(37,45,45));p.circle_filled(c,11.*l.scale,Color32::from_rgb(13,20,24));p.circle_stroke(c,10.2*l.scale,Stroke::new(1.1*l.scale,Color32::from_rgb(92,104,103)));p.circle_filled(c,8.6*l.scale,if lit{base}else{mix(DARK,base,0.27)});p.add(Shape::convex_polygon([vec2(-6.,-4.),vec2(-3.,-7.),vec2(3.,-7.),vec2(6.,-4.),vec2(-4.,-1.)].iter().map(|v|c+*v*l.scale).collect(),Color32::from_white_alpha(if lit{115}else{35}),Stroke::NONE));}
            }
        }
        let near=l.rect(anchor-width/2.,714.-width*357./963.,width,width*357./963.);
        self.art.shadow(p,Rect::from_center_size(near.center_bottom(),vec2(near.width(),46.*l.scale)));let braking=finish&&de_f_runoff(self.race.runoff,35)>0.;
        let front_smoke=if braking{de_f_runoff(self.race.runoff,17).max(de_f_runoff(self.race.runoff,18))}else{self.race.slip};
        let rear_smoke=if braking{de_f_runoff(self.race.runoff,19).max(de_f_runoff(self.race.runoff,20))}else{0.};
        let mut pose=self.race.springs[0].pose(player as f64);if f(36)>0.{let quant=|angle:f32|((angle/std::f32::consts::TAU*96.).round().rem_euclid(96.))*std::f32::consts::TAU/96.;
            pose.angles=if braking{[quant(de_f_runoff(self.race.runoff,4)),quant(de_f_runoff(self.race.runoff,2))]}else{[quant(f(43)),quant(f(41))]};}if de_f_status(400,0)>1{let model=de_f_status(400,0);if !self.art.platform_race(p,near,model,pose,braking){garage_ui::placeholder(p,near,model);}}else{self.art.race_vehicle(p,near,false,trim,pose,WHITE);}
        // The near-side tire haze can pass in front of the lower body as it rises.
        if de_f_status(400,0)==1{if let Some(g)=super::roster_sprite::geometry(1){
            let fit=super::roster_sprite::fit(near,1).expect("known EK geometry");let sc=fit.width()/g.canvas[0];let origin=fit.min;
            let factor=if de_f_status(276,0)!=0{(de_f_status(326,0)as f32/285.).clamp(0.95,1.05)}else{1.};
            let contact=|i:usize|pos2((origin.x+g.axles[i][0]*sc-l.origin.x)/l.scale,(origin.y+(g.axles[i][1]+g.radii[i]*factor)*sc-l.origin.y)/l.scale);
            self.race.smoke.render_contact(p,l,active||braking&&velocity>0.01,front_smoke,dt,camera,contact(1),g.canvas[0]*sc/l.scale);
            self.race.rear_smoke.render_contact(p,l,braking&&velocity>0.01,rear_smoke,dt,camera,contact(0),g.canvas[0]*sc/l.scale);
        }else{self.race.smoke.render(p,l,active||braking&&velocity>0.01,front_smoke,dt,camera,near);self.race.rear_smoke.render_axle(p,l,braking&&velocity>0.01,rear_smoke,dt,camera,near,true);}}
        // Visual built from the actual runoff deployment sample.
        if braking{let open=de_f_runoff(self.race.runoff,38).clamp(0.,1.);if open>0.001{
            let rear=near.left_center()+vec2(near.width()*0.08,near.height()*0.08);
            let c=rear-vec2(near.width()*(0.14+0.38*open),near.height()*0.25*open);
            let h=near.height()*0.44*open;let w=near.width()*0.11*open;
            let upper=c-vec2(0.,h);let lower=c+vec2(0.,h);let bulge=c-vec2(w,0.);
            for q in [upper,c,lower]{p.line_segment([rear,q],Stroke::new(1.5*l.scale,Color32::from_rgb(193,195,178)));}
            p.add(Shape::convex_polygon(vec![upper,bulge-vec2(0.,0.45*h),bulge+vec2(0.,0.45*h),lower,c+vec2(0.3*w,0.)],Color32::from_rgb(163,182,184),Stroke::new(1.4*l.scale,Color32::from_rgb(41,54,60))));
            p.add(Shape::convex_polygon(vec![upper,bulge-vec2(0.,0.45*h),bulge,c],Color32::from_rgb(214,222,216),Stroke::NONE));
        }}
        let (gy,diam,sx,rx)=(926.,178.,820.,1100.);
        draw_texture(p,&art.dash,l.rect(0.,770.,1920.,310.),255);
        let face=&art.gauge_face;let rpm=if finish{self.race.rpm}else{f(2)};
        gauge(p,l,l.pos(sx,gy),diam,if self.units.speed==1{150.}else{240.},self.units.speed(velocity),6,self.units.speed_unit(),None,face);
        let redline=status(58) as f32/1000.;
        let tach_limit=(redline.ceil()+1.).max(7.);
        gauge(p,l,l.pos(rx,gy),diam,tach_limit,rpm/1000.,tach_limit as usize,"×1000 tr/min",Some(redline),face);
        p.rect_filled(l.rect(sx-33.,gy+17.,66.,34.),2.*l.scale,Color32::from_rgba_unmultiplied(7,13,19,180));
        p.text(l.pos(sx,gy+34.),Align2::CENTER_CENTER,format!("{:.0}",self.units.speed(velocity)),FontId::monospace(30.*l.scale),WHITE);
        // Synthetic values exist solely in the explicitly selected preview
        // fixture. Real races query only the read-only core ABI.
        let instruments=if self.fixture{self.race.fixture_instruments.map(|(mask,values)|Instrument::order(mask,|channel|values[channel as usize]))}else{None}
            .unwrap_or_else(||Instrument::order(de_f_instrument_mask(),|channel|de_f_instrument(channel)));
        for instrument in instruments{draw_aux_instrument(p,l,face,instrument,self.units);}
        let gear_y=gy-3.;
        p.text(l.pos(960.,gear_y),Align2::CENTER_CENTER,"RAPPORT",FontId::monospace(12.*l.scale),DIM);
        p.text(l.pos(960.,gear_y+33.),Align2::CENTER_CENTER,if f(9)==0.||mechanical||(finish&&velocity<3.5){"N".into()}else{format!("{:.0}",f(9))},FontId::monospace(46.*l.scale),GREEN);
        let lamps=status(59);
        if lamps>0{let rpm=if finish{self.race.rpm}else{f(2)};let level=if phase==2&&f(9)>0.&&rpm>=f(11)*0.9{if rpm>=f(12){3}else if rpm>=f(11){2}else{1}}else{0};let count=if lamps==1{1}else{3};let light_y=gy-38.;p.rect_filled(l.rect(934.,light_y-10.,52.,20.),3.,Color32::from_rgb(9,15,22));for i in 0..count{let x=960.+(i as f32-(count-1)as f32/2.)*15.;let c=if count==1&&level>=2||count==3&&i<level{if i==2{Color32::from_rgb(220,116,91)}else{Color32::from_rgb(227,179,85)}}else{Color32::from_rgb(45,59,64)};p.circle_filled(l.pos(x,light_y),5.*l.scale,c);}}
        draw_texture(p,&art.rim,l.rect(480.,755.,960.,325.),255);
        if mobile&&active{if let Some(touch)=&self.touch_art{touch.paint(p,controls,touch_race::Geometry::new(controls),&self.race.touch,f(9)as u32,phase,status(53),status(255)>0&&status(256)==0);}}
        let l=hud_l;
        p.rect_filled(if mobile{Rect::from_min_max(screen.min,pos2(screen.right(),l.pos(0.,88.).y))}else{l.rect(0.,0.,1920.,88.)},0.,Color32::from_rgb(16,27,39));
        if Self::back_at(ui,p,l,l.rect(40.,ui_layout::COMPACT_BACK_Y,44.,44.),!self.race.result_visible){
            if finish{self.race.restored=true;}else{self.leave_race_ui(frame);return}
        }
        let at=l.pos(109.,13.);let w=ui_type::TypeStyle::HUD_TITLE.paint(p,l,at,"PISTE",WHITE).x;let dist=l.pos(109.+w/l.scale+12.,24.);p.text(dist,Align2::LEFT_TOP,self.units.distance(END),ui_type::font(l,14.,ui_type::Role::Mono),DIM);
        p.text(l.pos(960.,30.),Align2::CENTER_CENTER,format!("{:.2} s",f(7)).replace(".",","),FontId::monospace(20.*l.scale),WHITE);
        let delta=if foul{None}else if !active&&[1,2,4].contains(&status(8)){let a=de_f_slip(8,0);let b=de_f_slip(8,1);(a>=0.&&b>=0.).then_some((a-b)as f64)}else{self.race.gap.delta()};
        p.text(l.pos(960.,56.),Align2::CENTER_CENTER,Gap::format(delta),l.font(15.,TextRole::Mono),DIM);
        if active&&f(9)==0.&&status(57)>0{p.text(l.pos(1868.,30.),Align2::RIGHT_CENTER,format!("2-STEP · {} tr/min",status(57)),l.font(17.,TextRole::Mono),GREEN);}
        if status(255)>0{let remaining=(status(254) as f32/1000.-if active{f(76)}else{0.}).max(0.);let mode=if status(256)>0{"AUTO"}else{"N / LB · MAINTENIR"};p.text(l.pos(1830.,55.),Align2::RIGHT_CENTER,format!("N₂O · {:.2} kg · {mode}",remaining),l.font(15.,TextRole::Mono),if active&&f(77)>0.{GREEN}else{DIM});}
        lane_progress(p,l,69.,rival,Color32::from_rgb(173,145,205));lane_progress(p,l,77.,player,GREEN);
        if active&&phase==0{
            let l=desktop_l;
            ui_style::modal(ctx,p,l,l.rect(680.,370.,560.,340.),GREEN,151);
            txt(p,l,715.,398.,13.,"ZONE DE DÉPART",DIM,TextRole::Kicker);
            txt(p,l,715.,423.,32.,"PRÊT À TE PLACER ?",WHITE,TextRole::Display);
            if mobile{
                txt(p,l,715.,488.,19.,"TACTILE · maintien de la pédale",WHITE,TextRole::Body);
                txt(p,l,715.,524.,19.,"Glisse vers le bas pour doser les gaz.",DIM,TextRole::Body);
                txt(p,l,715.,558.,19.,"Glisse vers le haut pour passer au rapport suivant.",DIM,TextRole::Body);
            }else{
            txt(p,l,715.,478.,12.,"CLAVIER",DIM,TextRole::Kicker);
            txt(p,l,980.,478.,12.,"MANETTE",DIM,TextRole::Kicker);
            stage_binding(p,l,715.,504.,&["W","↑"],"Plein gaz");
            stage_binding(p,l,715.,540.,&["0–9"],"Dosage des gaz");
            stage_binding(p,l,715.,576.,&["E","Espace"],"Départ / rapports");
            stage_binding(p,l,980.,504.,&["RT"],"Accélérer");
            stage_binding(p,l,980.,540.,&["A"],"Se placer");
            stage_binding(p,l,980.,576.,&["RB"],"Départ / rapports");
            }
            let stage_click=small(ui,p,l,l.rect(715.,638.,490.,46.),"stage","Engager / Lancer",true,true);
            self.race_tick(ctx,frame,dt,stage_click);
        }
        if self.race.result_visible{self.race_results(ctx,frame,ui,p,desktop_l,dt);}
    }
    fn timing_board(&self,p:&Painter,geometry:TimingBoardGeometry,board:f32,finish:bool,mechanical:bool,rival:f32){
        if let Some(l)=geometry.posts{
            for x in [board-119.,board+119.]{
                gradient(p,l.rect(x-7.,352.,14.,100.),Color32::from_rgb(126,137,133),Color32::from_rgb(48,58,60),false);
                p.rect_filled(l.rect(x-16.,356.,32.,9.),1.,Color32::from_rgb(65,73,70));
                p.rect_filled(l.rect(x-4.,368.,8.,78.),0.,Color32::from_rgb(107,116,113));
                p.circle_filled(l.pos(x-11.,361.),2.*l.scale,DIM);
                p.circle_filled(l.pos(x+11.,361.),2.*l.scale,DIM);
            }
        }
        let l=geometry.panel;
        p.add(Shape::convex_polygon(vec![l.pos(board-182.,198.),l.pos(board-173.,188.),l.pos(board+192.,188.),l.pos(board+182.,198.)],Color32::from_rgb(90,104,110),Stroke::new(l.scale,Color32::from_rgb(36,47,53))));
        p.add(Shape::convex_polygon(vec![l.pos(board+182.,198.),l.pos(board+192.,188.),l.pos(board+192.,352.),l.pos(board+182.,364.)],Color32::from_rgb(42,54,59),Stroke::new(l.scale,Color32::from_rgb(28,35,39))));
        p.rect_filled(l.rect(board-182.,198.,364.,166.),4.,Color32::from_rgb(18,25,28));
        p.rect_stroke(l.rect(board-182.,198.,364.,166.),4.,Stroke::new(3.*l.scale,Color32::from_rgb(95,105,106)),StrokeKind::Inside);
        p.rect_filled(l.rect(board-173.,257.,346.,45.),1.,Color32::from_rgb(11,16,20));
        p.rect_filled(l.rect(board-173.,303.,346.,45.),1.,Color32::from_rgb(11,16,20));
        p.line_segment([l.pos(board-173.,302.),l.pos(board+173.,302.)],Stroke::new(l.scale,Color32::from_rgb(66,79,83)));
        for x in [board-176.,board+176.]{for y in [204.,358.]{p.circle_filled(l.pos(x,y),2.*l.scale,Color32::from_rgb(110,120,120));}}
        txt(p,l,board-165.,210.,20.,"DRAG ENGINE",DIM,TextRole::Mono);p.text(l.pos(board+165.,213.),Align2::RIGHT_TOP,"¼ MILE",l.font(14.,TextRole::Mono),DIM);
        p.line_segment([l.pos(board-166.,242.),l.pos(board+166.,242.)],Stroke::new(l.scale,DIM));
        txt(p,l,board-78.,245.,13.,"E.T. / S",DIM,TextRole::Mono);txt(p,l,board+89.,245.,13.,self.units.speed_unit().to_uppercase(),DIM,TextRole::Mono);
        let a=if finish&&!mechanical{format!("{:.3}",de_f_slip(5,0))}else{"--.---".into()};
        let b=if finish&&!mechanical{format!("{:.1}",self.units.speed(de_f_slip(7,0)))}else{"---.-".into()};
        let crossed=self.race.rival_stop.is_some()||rival>=END;
        let c=if crossed{format!("{:.3}",de_f_rival_timing(5))}else{"--.---".into()};
        let d=if crossed{format!("{:.1}",self.units.speed(de_f_rival_timing(7)))}else{"---.-".into()};
        let rival_col=Color32::from_rgb(173,145,205);txt(p,l,board-165.,278.,14.,"RIVAL",rival_col,TextRole::Mono);txt(p,l,board-165.,321.,14.,"VOUS",GREEN,TextRole::Mono);
        race_fx::digits(p,l,board-105.,265.,&c,1.04,rival_col);race_fx::digits(p,l,board+43.,265.,&d,1.04,rival_col);
        race_fx::digits(p,l,board-105.,308.,&a,1.04,GREEN);race_fx::digits(p,l,board+43.,308.,&b,1.04,GREEN);
    }
    fn race_results(&mut self,ctx:&Context,frame:&mut eframe::Frame,ui:&mut Ui,p:&Painter,l:Layout,dt:f32){
        nav_ui::overlay(ctx);
        if status(0)==5&&(f(13)>0.||self.race.loss){self.sound.silence();
            let reason=match f(13)as u32{
                1=>"Faux départ : ta voiture a bougé avant le vert.".into(),
                2=>"Départ manqué : tu n’as pas lancé la voiture à temps.".into(),
                3=>"Passe non terminée : ta voiture n’a pas franchi l’arrivée.".into(),
                4=>"Abandon mécanique : la transmission du couple a été interrompue. Un diagnostic est nécessaire.".into(),
                _=>format!("Ton adversaire a franchi l’arrivée en premier. {} s pour toi · {} s pour ton adversaire.",display_prefs::number(f(7),3),display_prefs::number(f(14),3)),
            };
            let note=reward_ui::runoff(self.units);
            let reason_color=Color32::from_rgb(255,211,212);
            let text_color=Color32::from_rgb(237,243,250);
            let reason_galley=p.layout(reason,l.font(16.,TextRole::Strong),reason_color,484.*l.scale);
            let note_galley=p.layout(note.clone(),l.font(15.,TextRole::Body),text_color,484.*l.scale);
            let extra=(reason_galley.size().y/l.scale-23.).max(0.)+if note.is_empty(){0.}else{note_galley.size().y/l.scale+12.};
            let h=325.+extra;
            let y=(1080.-h)/2.;
            let r=l.rect(680.,y,560.,h);
            p.rect_filled(p.clip_rect(),0.,Color32::from_rgba_unmultiplied(7,11,19,166));
            ui_style::dialog_skin(p,l,r,ui_style::DialogSkin::Loss,Color32::from_rgb(239,119,119));
            let x=717.;
            txt(p,l,x,y+27.,12.,"BILAN DE LA RUN",reason_color,TextRole::Kicker);
            txt(p,l,x,y+47.,54.,"RUN TERMINÉE",text_color,TextRole::Display);
            p.galley(l.pos(x,y+121.),reason_galley,reason_color);
            let content_y=y+164.+extra;
            txt(p,l,x,content_y,16.,format!("Arbre {} #{} · {} / {} étapes terminées",garage_ui::rank(status(44)),status(135),status(5),status(48)),text_color,TextRole::Body);
            if !note.is_empty(){p.galley(l.pos(x,content_y-note_galley.size().y/l.scale-10.),note_galley,text_color);}
            if small(ui,p,l,l.rect(x,content_y+44.,215.,43.),"retry","Recommencer la run",true,true){
                if let Some((slot,seed))=self.current.and_then(|i|self.saves.get(i).map(|s|(i,s.seed))){self.open_starter(seed,starter_ui::Origin::Retry{slot,previous:Scene::Race});}
            }
            if small(ui,p,l,l.rect(x+224.,content_y+44.,157.,43.),"loss-menu","Menu principal",true,false){self.change(Scene::Title);}
            txt(p,l,x,content_y+104.,13.,if self.current.and_then(|i|self.saves.get(i)).is_some_and(|s|s.meta){"Même seed · XP pilote conservée à la prochaine run."}else{"Même seed · XP pilote réinitialisée à la prochaine run."},DIM,TextRole::Body);
            return
        }
        let count=status(23);
        if self.race.draft&&count>0{
            let art=&self.race_art.as_ref().unwrap().rewards;
            match self.race.reward.draw(ctx,ui,p,l,art,dt,self.pad_frame,self.units,self.touch_enabled){
                reward_ui::Choice::None=>{},
                reward_ui::Choice::Take(id)=>{if self.run_action(frame,8,id){self.return_from_race();}},
                reward_ui::Choice::Block(id)=>{self.run_action(frame,9,id);},
                reward_ui::Choice::Reroll=>{self.run_action(frame,10,0);},
            }
        }else{
            if !self.fixture||self.race.fixture_edge.is_none(){self.race.receipt_age+=dt;}
            let edge=self.current.and_then(|i|self.saves.get(i)).map_or(0,|s|(s.seed^((s.events.len()as u32+1)).wrapping_mul(0x9e3779b1))as usize%4);
            let edge=if self.fixture{self.race.fixture_edge.unwrap_or(edge)}else{edge};
            if reward_ui::receipt(ui,p,l,&self.race_art.as_ref().unwrap().rewards,self.race.receipt_age,edge,self.units)||(self.race.receipt_age>=0.83&&(self.pad_frame.b&&count==0)){
                if status(0)==5{self.race.loss=true;}else if count>0{self.race.draft=true;}else{self.return_from_race();}
            }
        }
        ctx.request_repaint();
    }
}

#[cfg(test)] mod gauge_tests{use super::*;#[test]fn gauge_arc_clamps_sensor_values(){let a=GaugeArc{start:10.,sweep:180.,min:-5.,max:15.};assert!((a.angle(5.).to_degrees()-100.).abs()<0.001);assert!((a.angle(-40.).to_degrees()-10.).abs()<0.001);assert!((a.angle(30.).to_degrees()-190.).abs()<0.001);}}

#[cfg(test)] mod road_mark_tests{use super::*;#[test]fn paint_projects_continuously_across_asphalt(){let x=800.;assert_eq!(road_mark_xy(x,0.,643.),(x,643.));let far=road_mark_xy(x,35.,458.).0-road_mark_xy(x,-35.,458.).0;let near=road_mark_xy(x,35.,1080.).0-road_mark_xy(x,-35.,1080.).0;assert!(near>far);assert!(road_mark_xy(x,0.,1080.).0<road_mark_xy(x,0.,458.).0);assert_eq!(road_mark_xy(x,0.,1080.).1,1080.);}}

#[cfg(test)] mod scenery_tests{use super::*;#[test]fn seeded_scenery_keeps_occurrences_sparse_and_reproducible(){for seed in [0,31,99991]{let tiles=(-100..100).map(|i|stand_variant(seed,i)).collect::<Vec<_>>();assert!(tiles.contains(&2));assert!(tiles.contains(&3));assert!(tiles.windows(2).all(|w|w[0]<2||w[1]<2));assert!((30..=75).contains(&tiles.iter().filter(|&&v|v>=2).count()));assert_eq!(tiles,(-100..100).map(|i|stand_variant(seed,i)).collect::<Vec<_>>());}assert_ne!((0..20).map(|i|stand_variant(0,i)).collect::<Vec<_>>(),(0..20).map(|i|stand_variant(31,i)).collect::<Vec<_>>());}}

#[cfg(test)] mod horizon_tests{use super::*;#[test]fn horizon_covers_every_type_without_adjacent_repeats(){for seed in [0,31,99991]{let tiles=(-100..100).map(|i|horizon_variant(seed,i)).collect::<Vec<_>>();assert!(tiles.chunks_exact(4).all(|w|{let mut v=w.to_vec();v.sort();v==[0,1,2,3]}));assert!(tiles.windows(2).all(|w|w[0]!=w[1]));assert!(tiles.chunks_exact(4).any(|w|w!=&tiles[0..4]));assert_eq!(tiles,(-100..100).map(|i|horizon_variant(seed,i)).collect::<Vec<_>>());}}}

#[cfg(test)] mod optional_instruments_tests{
    use super::*;
    #[test]fn current_alpha_advertises_only_measured_coolant(){
        assert_eq!(de_f_instrument_mask(),4);
        assert!((0..2).all(|i|de_f_instrument(i).is_nan()));assert!(de_f_instrument(2).is_finite());
        assert_eq!(Instrument::order(de_f_instrument_mask(),|c|de_f_instrument(c)).len(),1);
    }
    #[test]fn finite_advertised_channels_only(){
        assert!(Instrument::order(0,|_|panic!("read of unadvertised channel")).is_empty());
        let selected=Instrument::order(7,|c|match c{0=>12.5,1=>f32::NAN,_=>91.});
        assert_eq!(selected.iter().map(|x|x.channel).collect::<Vec<_>>(),[0,2]);
        assert_eq!(Instrument::order(2,|c|{assert_eq!(c,1);0.}).len(),1);
        assert!(Instrument::order(7,|_|f32::INFINITY).is_empty());
    }
    #[test]fn independent_boost_conversion_keeps_physical_pointer(){
        let i=Instrument::order(7,|c|[12.5,63.,91.][c as usize]);
        let psi=display_prefs::Display::default();
        let kpa=display_prefs::Display{boost:2,speed:1,torque:1,power:2,..psi};
        assert_eq!(i[0].value_label(psi),"12,50 psi");
        assert_eq!(i[0].value_label(kpa),"86 kPa");
        assert_eq!(i[0].value_label(display_prefs::Display{boost:1,..psi}),"0,86 bar");
        assert_eq!(i[1].value_label(kpa),"63 %");assert_eq!(i[2].value_label(kpa),"91 °C");
        assert!((i[0].arc().angle(i[0].value).to_degrees()-270.).abs()<0.001);
        assert!((i[2].arc().angle(-10.).to_degrees()-180.).abs()<0.001);
    }
}

#[cfg(test)]mod timing_board_tests{
    use super::*;
    #[test]fn mobile_board_fits_below_hud_with_stable_world_x_and_support_base(){
        for (w,h,insets) in [(2048.,945.,[84.,0.,0.,0.]),(2048.,945.,[0.,0.,84.,0.]),(1560.,720.,[0.,0.,0.,0.]),(1560.,720.,[56.,0.,0.,0.]),(1920.,1080.,[0.,0.,0.,0.])]{
            let screen=Rect::from_min_size(Pos2::ZERO,vec2(w,h));let safe=Layout::safe(screen,insets);
            let scale=(screen.width()/1920.).max(screen.height()/1080.);
            let controls=(safe.width()/1920.).min(safe.height()/850.);
            let world=Layout::uniform(pos2(screen.center().x-960.*scale,screen.bottom()-1080.*scale),scale);
            let hud=Layout::uniform(pos2(safe.center().x-960.*controls,safe.top()),controls);
            let x=652.;let board=timing_board_geometry(world,hud,screen,x,true);
            let top=board.panel.pos(x,188.).y;let bottom=board.panel.pos(x,364.).y;
            assert!(top+0.001>=hud.pos(0.,88.).y+8.*hud.scale,"{w}x{h}: {top}");
            assert!(bottom<=screen.bottom());
            assert!((board.panel.pos(x,0.).x-world.pos(x,0.).x).abs()<0.001);
            assert_eq!(board.panel.scale,board.panel.x_scale);
            assert!(board.panel.scale<=world.scale);
            if let Some(posts)=board.posts{assert!((posts.pos(x,452.).y-world.pos(x,452.).y).abs()<0.001);}
            if w==1920.{assert!(!board.relocated);assert_eq!(board.panel.origin,world.origin);}
            else{assert!(board.relocated);assert!(bottom<=world.pos(0.,430.).y);}
            let desktop=timing_board_geometry(world,hud,screen,x,false);
            assert!(!desktop.relocated);assert_eq!(desktop.panel.origin,world.origin);assert_eq!(desktop.panel.scale,world.scale);
        }
    }
}

//! Direct port of legacy web/f-dyno.js. The dealership and race core are
//! read-only here: no time, wear, money, or journal is changed by the bench.
use super::*;
use garage_ui::{small,status};
use std::f64::consts::TAU;
use serde::Deserialize;
const DYNO_POWER:Color32=Color32::from_rgb(211,228,170);
const DYNO_TORQUE:Color32=Color32::from_rgb(174,226,245);
const DYNO_DIVIDER:Color32=Color32::from_rgb(59,76,91);
const DYNO_GRID:Color32=Color32::from_rgb(83,106,121);
const STEP:f64=1./240.;const RPM:f64=TAU/60.;const WATTS:f64=745.699872;const TIRE:f64=0.285;const ROLLER:f64=0.193;
fn smooth(a:f64,b:f64,h:f64)->f64{a+(b-a)*(1.-(-h).exp())}
fn torque(rpm:f64)->f64{let v=de_f_dyno(2,rpm as f32)as f64;if v.is_finite(){v.max(0.)}else{0.}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum Phase{Idle,Pull,Coast}
#[derive(Clone,Copy,Debug,PartialEq)]struct Sample{rpm:f64,nm:f64,hp:f64}
#[derive(Clone,Copy,Debug)]struct Car{redline:f64,idle:f64,gear:f64,first:f64,operable:bool,engine:bool}
impl Car{fn read()->Self{let redline=(de_f_dyno(0,0.)as f64).clamp(1500.,16000.);let idle=(redline*0.12).clamp(600.,900.);let gear=(de_f_dyno(1,0.)as f64).clamp(1.,30.);Self{redline,idle,gear,first:(redline-50.).min((idle+180.).max(1500.)),operable:status(0)==0&&status(1)==0&&status(23)==0&&status(27)!=0&&torque(redline*0.6)>0.,engine:status(1)==0&&status(23)==0&&de_f_status(20,0)>0}}}
#[derive(Clone,Debug)]struct Bench{phase:Phase,rpm:f64,rollers:f64,load:f64,travel:f64,pitch:f64,pitch_v:f64,heave:f64,heave_v:f64,wheel_nm:f64,nm:f64,hp:f64,time:f64,outcome:&'static str,samples:Vec<Sample>}
impl Bench{
    fn new(car:Car)->Self{Self{phase:Phase::Idle,rpm:car.idle,rollers:0.,load:0.05,travel:0.,pitch:0.,pitch_v:0.,heave:0.,heave_v:0.,wheel_nm:0.,nm:0.,hp:0.,time:0.,outcome:"",samples:Vec::new()}}
    fn coast(&mut self,finished:bool){if self.phase==Phase::Pull{self.phase=Phase::Coast;self.time=0.;self.outcome=if finished{"PASSE TERMINÉE"}else{"PASSE INTERROMPUE"};}}
    fn start(&mut self){self.phase=Phase::Pull;self.time=0.;self.samples.clear();self.outcome="";}
    fn step(&mut self,car:Car){
        let omega=self.rpm*RPM;let ratio=TIRE/ROLLER;let gear=car.gear;let reflected=self.rollers*gear/ratio;
        if self.phase==Phase::Pull{
            self.time+=STEP;self.load=smooth(self.load,1.,STEP*8.);
            let motor=torque(self.rpm)*self.load/gear;let clutch=(self.time/0.44).clamp(0.,1.);
            let coupling=motor.min(((omega-reflected)*2.35).max(0.)*clutch);
            let drag=if self.rollers>0.{3.6+0.12*self.rollers}else{0.};
            self.rollers=(self.rollers+(coupling*gear/ratio-drag)/13.*STEP).max(0.);
            self.rpm=((omega+(motor-coupling-3.)/0.27*STEP)/RPM).clamp(car.idle,car.redline);
            self.wheel_nm=coupling*gear;self.hp=self.wheel_nm*self.rollers/ratio/WATTS;
            self.nm=self.hp*WATTS/(self.rpm*RPM).max(1.);
            if clutch>=1.&&self.rpm>=car.first&&self.samples.last().map_or(true,|p|self.rpm>p.rpm+32.||self.rpm>=car.redline){self.samples.push(Sample{rpm:self.rpm,nm:self.nm,hp:self.hp});}
            if self.rpm>=car.redline{self.coast(true);}
        }else if self.phase==Phase::Coast{
            self.time+=STEP;
            let brake=80.*(self.time/0.34).clamp(0.,1.)+0.78*self.rollers+if self.rollers>0.{3.6+0.12*self.rollers}else{0.};
            self.rollers=(self.rollers-brake/13.*STEP).max(0.);
            self.rpm=smooth(omega,(car.idle*RPM).max(self.rollers*gear/ratio),STEP*5.)/RPM;
            self.wheel_nm=smooth(self.wheel_nm,0.,STEP*13.);self.hp=0.;self.nm=0.;self.load=smooth(self.load,0.05,STEP*9.);
            if self.rollers==0.&&self.rpm<car.idle+2.&&self.pitch.abs()<0.0006{self.rpm=car.idle;self.wheel_nm=0.;self.hp=0.;self.load=0.05;self.phase=Phase::Idle;}
        }
        let force=self.wheel_nm/TIRE;let pitch=(-force*0.0000045).clamp(-0.035,0.);let heave=(-force*0.0012).clamp(-8.,0.);
        self.pitch_v+=(pitch-self.pitch)*98.*STEP-self.pitch_v*13.*STEP;self.pitch+=self.pitch_v*STEP;
        self.heave_v+=(heave-self.heave)*118.*STEP-self.heave_v*14.*STEP;self.heave+=self.heave_v*STEP;
        self.travel+=self.rollers*ROLLER*STEP;
    }
}
#[derive(Deserialize,Clone)]#[serde(rename_all="camelCase")]struct Geometry{width:f64,height:f64,axles:[f64;2],axle_y:[f64;2],radii:[f64;2],driven_axles:[bool;2],tire_radii_metres:[f64;2]}
#[derive(Clone,Copy,Debug)]struct Drum{x:f64,y:f64,r:f64}
#[derive(Clone,Copy,Debug)]struct Axle{x:f64,y:f64,r:f64,metres:f64,drums:Option<[Drum;2]>}
#[derive(Clone,Copy,Debug)]struct Rig{x:f64,y:f64,w:f64,h:f64,axles:[Axle;2]}
impl Geometry{fn civic()->Self{serde_json::from_str(include_str!("../../web/civic-sprite/manifest.json")).unwrap()}}
impl Rig{
    fn fit(g:&Geometry)->Option<Self>{
        if !g.driven_axles.iter().any(|v|*v)||g.width<=0.||g.height<=0.||g.axles[0]>=g.axles[1]||!(0..2).all(|i|g.radii[i]>0.&&g.axles[i]>=g.radii[i]&&g.axles[i]<=g.width-g.radii[i]&&g.axle_y[i]>=g.radii[i]&&g.axle_y[i]+g.radii[i]<=g.height){return None}
        let span=g.axles[1]-g.axles[0]+2.65*(g.radii[0]+g.radii[1]);let scale=(820./g.width).min(860./span).min(345./g.height);
        let (w,h)=(g.width*scale,g.height*scale);let x=(1100.-w)/2.;let y=492.-scale*(g.axle_y[0]+g.radii[0]).max(g.axle_y[1]+g.radii[1]);
        let axles=std::array::from_fn(|i|{let ax=x+g.axles[i]*scale;let ay=y+g.axle_y[i]*scale;let r=g.radii[i]*scale;let metres=if g.tire_radii_metres[i]>0.{g.tire_radii_metres[i]}else{TIRE};let dr=r*ROLLER/metres;let sep=(dr+2.).max(0.77*r);let depth=((r+dr).powi(2)-sep.powi(2)).sqrt();
        Axle{x:ax,y:ay,r,metres,drums:g.driven_axles[i].then(||[-1.,1.].map(|side|Drum{x:ax+side*sep,y:ay+depth,r:dr}))}});
        if axles.iter().any(|a|a.drums.is_some_and(|d|d.iter().any(|v|!v.y.is_finite()))){return None}Some(Self{x,y,w,h,axles})
    }
    fn angles(self,travel:f64)->[f32;2]{self.axles.map(|a|if a.drums.is_some(){(travel/a.metres%TAU)as f32}else{0.})}
}
/// Visual-only tether. Its fixed deck endpoint and sprung-body attachment
/// track the exact sprite transform (same pivot, scale, pitch and heave).
/// Fixed-cost elastic catenary approximation: a little slack at rest,
/// tightening when the body pulls away. No new simulation or frame state.
fn strap_points(rig:Rig,side:usize,pitch:f64,heave:f64)->[(f64,f64);9]{
    // The visible near-side restraints attach to reinforced eyes under the
    // bumper overhangs, not to tire sidewalls or to sprung wheel arches.
    let axle=rig.axles[side];
    let from=if side==0{rig.x-33.}else{rig.x+rig.w+33.};
    let start=(from,523.);
    let neutral=(if side==0{axle.x-1.53*axle.r}else{axle.x+1.72*axle.r},axle.y+0.24*axle.r);
    let scale=rig.w/963.;
    let pivot=(rig.x+480.*scale,rig.y+220.*scale);
    let (sin,cos)=pitch.sin_cos();
    let (dx,dy)=(neutral.0-pivot.0,neutral.1-pivot.1);
    let end=(pivot.0+dx*cos-dy*sin,pivot.1+dx*sin+dy*cos+heave*scale);
    let baseline=(neutral.0-start.0).hypot(neutral.1-start.1);
    let delta=(end.0-start.0,end.1-start.1);
    let length=delta.0.hypot(delta.1);
    // Keep sag modest for ratchet straps. Fixed arclength approximation;
    // gravity acts downwards rather than sliding the rope along the deck.
    let sag=(baseline*1.004*(baseline*1.004)-length*length).max(0.).sqrt()*0.43;
    let sag=sag.min(14.);
    std::array::from_fn(|i|{let t=i as f64/8.;(start.0+delta.0*t,start.1+delta.1*t+4.*sag*t*(1.-t))})
}
/// Peaks are actual sampled dyno measurements. No forecast or instantaneous
/// value is presented as a recorded maximum, even while a pull is active.
fn recorded_peak(samples:&[Sample],hp:bool)->Option<f64>{
    samples.iter().map(|s|if hp{s.hp}else{s.nm}).reduce(f64::max)
}
/// Paint the cylinder's tread and endcap as separate surfaces. The near end's
/// circle remains tangent to its tire; offsetting only the far face conveys
/// depth without moving the roller axis or changing the simulated radius.
// Match the authored deck trapezoid (near x=42..1073 at y=530,
// far x=155..979 at y=462). The transverse axis converges near x=604
// and the far endcap is slightly smaller. Near tire contacts never move.
const DECK_VANISH_X:f32=604.;
fn deck_depth_scale(depth:f32)->f32{(1.-depth*0.20/68.).clamp(0.65,1.)}
fn deck_far_x(x:f32,depth:f32)->f32{DECK_VANISH_X+(x-DECK_VANISH_X)*deck_depth_scale(depth)}
fn drum_depth(x:f32,r:f32)->(Vec2,f32){
    let depth=0.47*r;
    (vec2(deck_far_x(x,depth)-x,-depth),deck_depth_scale(depth))
}
fn drum_art(p:&Painter,l:Layout,d:Drum,axle:Axle,angle:f64,art:&sprite::CarArt){
    let r=(d.r as f32)*l.scale;
    let c=l.pos(d.x as f32,d.y as f32);
    let (delta,scale)=drum_depth(d.x as f32,d.r as f32);
    let far=c+delta*l.scale;
    let far_r=r*scale;
    let visible=|normal:Vec2|normal.dot(far-c)>r-far_r;
    let outline=Color32::from_rgb(30,43,49);
    let rim=Color32::from_rgb(111,132,138);
    let steel=Color32::from_rgb(84,105,114);
    let radial=|a:f64|vec2(a.cos()as f32,a.sin()as f32);
    p.circle_filled(far,far_r,steel);
    p.circle_stroke(far,far_r,Stroke::new(1.25*l.scale,outline));
    // Broad, stationary lighting facets follow the projected cylinder,
    // whereas the knurled bands and bolt highlights below rotate.
    for i in 0..24{
        let a=i as f64*TAU/24.;let b=(i+1)as f64*TAU/24.;
        let normal=radial((a+b)*0.5);
        if !visible(normal){continue}
        let shade=if ((a+b)*0.5).sin()< -0.65{Color32::from_rgb(139,154,158)}
            else if ((a+b)*0.5).sin()<0.0{Color32::from_rgb(97,118,123)}
            else{Color32::from_rgb(57,75,82)};
        let lo=radial(a)*r;let hi=radial(b)*r;
        p.add(Shape::convex_polygon(vec![c+lo,far+lo*scale,far+hi*scale,c+hi],shade,Stroke::NONE));
    }
    // The engraved axial traction bars are fixed in roller-local angle.
    for k in 0..24{
        let a=angle+k as f64*TAU/24.;
        let v=radial(a);
        if visible(v){
            let edge=v*r;
            p.line_segment([c+edge,far+edge*scale],Stroke::new(1.5*l.scale,Color32::from_rgb(51,68,75)));
            let highlight=radial(a+0.025)*r;
            p.line_segment([c+highlight,far+highlight*scale],Stroke::new(0.7*l.scale,Color32::from_rgb(170,183,183)));
        }
    }
    // Machined lip / inset bearing end. No false wheel-like spokes.
    p.circle_filled(c,r,outline);
    p.circle_filled(c,r*0.966,rim);
    p.circle_filled(c,r*0.879,Color32::from_rgb(55,74,84));
    p.circle_stroke(c,r*0.879,Stroke::new(1.1*l.scale,Color32::from_rgb(35,53,61)));
    p.circle_filled(c,r*0.73,Color32::from_rgb(65,85,92));
    p.circle_filled(c,r*0.28,Color32::from_rgb(45,60,66));
    p.circle_stroke(c,r*0.28,Stroke::new(l.scale,Color32::from_rgb(124,141,146)));
    p.circle_filled(c,r*0.16,Color32::from_rgb(88,108,114));
    for k in 0..5{
        let center=c+radial(angle+k as f64*TAU/5.)*r*0.52;
        p.circle_filled(center,2.1*l.scale,outline);
        p.circle_filled(center+vec2(-0.4,-0.5)*l.scale,1.1*l.scale,Color32::from_rgb(155,172,174));
    }
    // Tight contact patch directly around the mathematical tire tangency;
    // keep ambient occlusion behind the tire, not superimposed as a sticker.
    let u=d.r/(axle.r+d.r);
    let contact=l.pos((d.x+(axle.x-d.x)*u)as f32,(d.y+(axle.y-d.y)*u)as f32);
    art.shadow(p,Rect::from_center_size(contact+vec2(2.,1.)*l.scale,vec2(r*0.82,r*0.26)));
}
/// Deck-mounted eye and a ratchet aligned with the loaded webbing.
fn strap_art(p:&Painter,l:Layout,pts:[(f64,f64);9],art:&sprite::CarArt){
    let points=pts.map(|(x,y)|l.pos(x as f32,y as f32));
    let start=points[0];let end=points[8];
    let ink=Color32::from_rgb(28,35,37);
    let metal=Color32::from_rgb(116,135,142);
    art.shadow(p,Rect::from_center_size(start+vec2(0.,3.)*l.scale,vec2(37.,13.)*l.scale));
    p.add(Shape::convex_polygon(vec![start+vec2(-14.,-1.)*l.scale,start+vec2(10.,-1.)*l.scale,start+vec2(15.,5.)*l.scale,start+vec2(-10.,5.)*l.scale],Color32::from_rgb(69,85,91),Stroke::new(l.scale,ink)));
    for dx in [-8.,9.]{p.circle_filled(start+vec2(dx,2.)*l.scale,1.5*l.scale,Color32::from_rgb(159,170,172));}
    let eye=start-vec2(0.,3.)*l.scale;
    p.circle_stroke(eye,4.5*l.scale,Stroke::new(3.*l.scale,ink));
    p.circle_stroke(eye,4.5*l.scale,Stroke::new(1.5*l.scale,metal));
    // A dark tow eye behind each bumper moves with exactly the same sprung
    // pose as the strap endpoint; the body naturally occludes its top.
    p.line_segment([end-vec2(0.,6.)*l.scale,end],Stroke::new(5.*l.scale,ink));
    p.circle_stroke(end,4.*l.scale,Stroke::new(2.3*l.scale,ink));
    p.circle_stroke(end,4.*l.scale,Stroke::new(1.1*l.scale,metal));
    p.add(Shape::line(points.to_vec(),Stroke::new(8.*l.scale,ink)));
    p.add(Shape::line(points.to_vec(),Stroke::new(4.8*l.scale,Color32::from_rgb(179,144,77))));
    // Mesh of the closed ratchet housing, drum slot, and lever; all are
    // expressed in the strap's local basis and follow its suspension motion.
    let mid=points[3];let axis=(points[4]-points[2]).normalized();
    let across=vec2(-axis.y,axis.x);
    let q=|x:f32,y:f32|mid+(axis*x+across*y)*l.scale;
    p.add(Shape::convex_polygon(vec![q(-12.,-5.5),q(10.,-5.5),q(12.,4.5),q(-11.,5.5)],metal,Stroke::new(l.scale,ink)));
    p.add(Shape::convex_polygon(vec![q(-8.,-2.),q(8.,-2.),q(8.,2.5),q(-8.,2.5)],ink,Stroke::NONE));
    p.line_segment([q(-8.,0.),q(8.,0.)],Stroke::new(2.7*l.scale,Color32::from_rgb(184,149,79)));
    p.line_segment([q(-8.,-4.),q(8.,-4.)],Stroke::new(1.3*l.scale,Color32::from_rgb(200,210,208)));
    p.line_segment([q(-5.,5.),q(7.,5.)],Stroke::new(2.*l.scale,Color32::from_rgb(53,66,69)));
    p.circle_filled(q(-9.,0.),1.4*l.scale,Color32::from_rgb(183,193,193));
    p.circle_filled(q(9.,0.),1.4*l.scale,Color32::from_rgb(183,193,193));
}
// Dyno telemetry is f64; localize only the rounded display string and
// preserve the same measurement/rounding used before grouping.
fn measurement(v:f64,unit:&str)->String{if unit.is_empty(){display_prefs::number64(v,0)}else{display_prefs::value_unit64(v,0,unit)}}
fn chart_max(value:f64)->f64{let target=(value*1.08/5.).max(5.);let pow=10_f64.powf(target.log10().floor());5.*(target/pow).ceil()*pow}
fn interpolate(samples:&[Sample],rpm:f64)->Option<Sample>{let first=samples.first()?;let last=samples.last()?;if rpm<first.rpm||rpm>last.rpm{return None}let hi=samples.partition_point(|s|s.rpm<rpm).min(samples.len()-1);let a=samples[hi.saturating_sub(1)];let b=samples[hi];let t=if a.rpm==b.rpm{0.}else{(rpm-a.rpm)/(b.rpm-a.rpm)};Some(Sample{rpm,nm:a.nm+(b.nm-a.nm)*t,hp:a.hp+(b.hp-a.hp)*t})}
pub(super) struct Dyno{car:Car,bench:Bench,rig:Rig,max_nm:f64,max_hp:f64,start:f64,end:f64,carry:f64,audio_age:f64,art:TextureHandle,hover:Option<f64>,signature:Vec<u32>,present:bool}
impl Dyno{
    pub(super) fn fixture_completed(ctx:&Context)->Self{let mut view=Self::new(ctx);view.bench.start();for _ in 0..14400{if view.bench.phase==Phase::Idle{break}view.bench.step(view.car);}view.hover=Some(3720.);view}
    fn signature(car:Car)->Vec<u32>{let mut s=vec![car.redline as u32,(car.gear as f32).to_bits(),status(41),car.operable as u32,car.engine as u32];s.extend((0..41).map(|i|(torque(car.first+(car.redline-car.first)*i as f64/40.)as f32).to_bits()));s}
    fn new(ctx:&Context)->Self{
        let car=Car::read();let rig=Rig::fit(&Geometry::civic()).expect("validated Civic axle manifest");
        let mut forecast=Bench::new(car);forecast.start();if car.operable{for _ in 0..7200{if forecast.phase!=Phase::Pull{break}forecast.step(car);}}
        let complete=car.operable&&forecast.outcome=="PASSE TERMINÉE"&&forecast.samples.len()>=2;
        let (mut nm,mut hp)=(40_f64,40_f64);
        if complete{for s in &forecast.samples{nm=nm.max(s.nm);hp=hp.max(s.hp);}}else{for i in 0..=40{let r=car.first+(car.redline-car.first)*i as f64/40.;let t=torque(r)/car.gear;nm=nm.max(t);hp=hp.max(t*r*RPM/WATTS);}}
        Self{car,bench:Bench::new(car),rig,max_nm:chart_max(nm),max_hp:chart_max(hp),start:((car.first-80.).max(0.)/500.).floor()*500.,end:((car.redline+80.)/500.).ceil()*500.,carry:0.,audio_age:0.,art:sprite::texture(ctx,"dyno-background",sprite::svg(include_bytes!("../assets/dyno/bench.svg"),1100,650)),hover:None,signature:Self::signature(car),present:true}
    }
    pub fn leave(&mut self){let (samples,outcome)=if self.bench.outcome=="PASSE TERMINÉE"{(std::mem::take(&mut self.bench.samples),self.bench.outcome)}else{(Vec::new(),"")};self.bench=Bench::new(self.car);self.bench.samples=samples;self.bench.outcome=outcome;self.carry=0.;self.audio_age=0.;self.hover=None;self.present=false;}
    fn advance(&mut self,dt:f64){if self.bench.phase!=Phase::Idle{self.carry+=dt.clamp(0.,0.045);while self.carry>=STEP{self.carry-=STEP;self.bench.step(self.car);}}}
    fn rig(&self,p:&Painter,layout:Layout,bounds:Rect,art:&sprite::CarArt,modified:bool){
        // The original authored doors/deck are a cached texture. Geometry
        // and drum angles come from manifest and the original fit algorithm.
        p.image(self.art.id(),bounds,Rect::from_min_max(Pos2::ZERO,pos2(1.,1.)),WHITE);
        let sl=Layout{origin:bounds.min,scale:bounds.width()/1100.};
        let f=|v:f64|v as f32;let pt=|x:f64,y:f64|sl.pos(f(x),f(y));let rect=|x:f64,y:f64,w:f64,h:f64|sl.rect(f(x),f(y),f(w),f(h));
        let rig=self.rig;let roller=-(self.bench.travel/ROLLER%TAU);
        art.shadow(p,rect(550.-rig.w*0.45,480.,rig.w*0.9,30.));
        for axle in rig.axles{
            if let Some(drums)=axle.drums{
                // Fit the cutout to the *actual* projected roller envelope,
                // not a second independently projected, oversized trapezoid.
                // The opening lies on the deck; the drums protrude above it.
                let d0=drums[0];let d1=drums[1];
                let (v0,k0)=drum_depth(d0.x as f32,d0.r as f32);
                let (v1,k1)=drum_depth(d1.x as f32,d1.r as f32);
                let near_left=d0.x-d0.r;let near_right=d1.x+d1.r;
                let far_left=d0.x+v0.x as f64-d0.r*k0 as f64;
                let far_right=d1.x+v1.x as f64+d1.r*k1 as f64;
                let top=(d0.y+v0.y as f64-d0.r*k0 as f64-4.).max(466.);
                let bottom=524.;
                let outer=vec![pt(far_left-8.,top),pt(far_right+8.,top),pt(near_right+8.,529.),pt(near_left-8.,529.)];
                p.add(Shape::convex_polygon(outer,Color32::from_rgb(58,76,83),Stroke::new(sl.scale*1.5,Color32::from_rgb(30,44,51))));
                let inner=vec![pt(far_left-3.,top+4.),pt(far_right+3.,top+4.),pt(near_right+3.,bottom),pt(near_left-3.,bottom)];
                p.add(Shape::convex_polygon(inner,Color32::from_rgb(24,35,40),Stroke::new(sl.scale,Color32::from_rgb(23,31,36))));
                p.line_segment([pt(far_left-8.,top),pt(far_right+8.,top)],Stroke::new(sl.scale,Color32::from_rgb(132,147,151)));
                let clip=p.with_clip_rect(Rect::from_min_max(pt(near_left.min(far_left)-4.,0.),pt(near_right.max(far_right)+4.,bottom)));
                for d in drums{drum_art(&clip,sl,d,axle,roller,art);}
                p.line_segment([pt(near_left-8.,529.),pt(near_right+8.,529.)],Stroke::new(sl.scale*2.2,Color32::from_rgb(29,43,49)));
                p.line_segment([pt(near_left-3.,bottom),pt(near_right+3.,bottom)],Stroke::new(sl.scale,Color32::from_rgb(101,119,124)));
            }else{art.shadow(p,rect(axle.x-axle.r*0.44,axle.y+axle.r-4.,axle.r*0.88,8.));}
        }
        for side in 0..2{strap_art(p,sl,strap_points(rig,side,self.bench.pitch,self.bench.heave),art);}
        art.race_vehicle(p,rect(rig.x,rig.y,rig.w,rig.h),false,modified,race_fx::Pose{pitch:self.bench.pitch as f32,heave:self.bench.heave as f32,angles:rig.angles(self.bench.travel)},WHITE);
        for a in rig.axles{if a.drums.is_none(){let k=a.r/64.;let y=a.y+a.r;for sign in [-1.,1.]{p.add(Shape::convex_polygon(vec![pt(a.x+sign*16.*k,y),pt(a.x+sign*35.*k,y-11.*k),pt(a.x+sign*47.*k,y-11.*k),pt(a.x+sign*47.*k,y)],Color32::from_rgb(59,69,73),Stroke::new(sl.scale*1.4,Color32::from_rgb(32,43,48))));p.line_segment([pt(a.x+sign*16.*k,y),pt(a.x+sign*35.*k,y-11.*k)],Stroke::new(sl.scale*2.,Color32::from_rgb(104,117,122)));}}}
        let _=layout;
    }
    fn chart(&mut self,ctx:&Context,ui:&mut Ui,p:&Painter,l:Layout,units:display_prefs::Display){
        let (torque_scale,torque_unit)=units.torque();let (power_scale,power_unit)=units.power();let blue=DYNO_TORQUE;let green=DYNO_POWER;let plot=l.rect(1320.,497.,485.,300.);
        let chart=l.rect(1270.,453.,588.,389.);
        p.rect_filled(chart,0.,Color32::from_rgb(16,27,37));
        p.rect_stroke(chart,0.,Stroke::new(l.scale,DYNO_DIVIDER),StrokeKind::Inside);
        let xr=|rpm:f64|plot.left()+plot.width()*((rpm-self.start)/(self.end-self.start))as f32;
        let yr=|value:f64,max:f64|plot.bottom()-plot.height()*(value/max)as f32;
        let tick_font_for=|maximum:f64,space:f32,color:Color32|{
            let font=l.font(12.,TextRole::Mono);
            let width=p.layout_no_wrap(measurement(maximum,""),font.clone(),color).size().x;
            if width>space{l.font(12.*space/width,TextRole::Mono)}else{font}
        };
        let left_font=tick_font_for(self.max_nm*torque_scale,plot.left()-chart.left()-12.*l.scale,blue);
        let right_font=tick_font_for(self.max_hp*power_scale,chart.right()-plot.right()-12.*l.scale,green);
        for i in 0..=5{let v=i as f64/5.;let y=yr(v,1.);p.line_segment([pos2(plot.left(),y),pos2(plot.right(),y)],Stroke::new(l.scale,Color32::from_rgb(48,70,83)));p.text(pos2(plot.left()-8.*l.scale,y),Align2::RIGHT_CENTER,measurement(self.max_nm*v*torque_scale,""),left_font.clone(),blue);p.text(pos2(plot.right()+8.*l.scale,y),Align2::LEFT_CENTER,measurement(self.max_hp*v*power_scale,""),right_font.clone(),green);}
        // Keep the same 1 000 RPM grid and fixed plotting range while
        // skipping alternate labels only if their measured widths would
        // overlap (e.g. a future 16 000 RPM engine).
        let tick_font=l.font(12.,TextRole::Mono);
        let max_label=p.layout_no_wrap(measurement(self.end,""),tick_font.clone(),DIM).size().x;
        let tick_width=plot.width()*1000./(self.end-self.start)as f32;
        let label_every=((max_label+6.*l.scale)/tick_width).ceil().max(1.)as usize;
        let mut i=0;let mut r=(self.start/1000.).ceil()*1000.;while r<=self.end{let x=xr(r);p.line_segment([pos2(x,plot.top()),pos2(x,plot.bottom())],Stroke::new(l.scale,Color32::from_rgb(41,61,74)));if i%label_every==0{p.text(pos2(x,plot.bottom()+8.*l.scale),Align2::CENTER_TOP,measurement(r,""),tick_font.clone(),DIM);}i+=1;r+=1000.;}
        txt(p,l,1290.,470.,15.,torque_unit,blue,TextRole::Mono);p.text(l.pos(1847.,470.),Align2::RIGHT_TOP,power_unit,l.font(15.,TextRole::Mono),green);
        p.text(l.pos(1562.,829.),Align2::CENTER_CENTER,"tr/min",l.font(12.,TextRole::Mono),DIM);
        if self.bench.samples.len()>1{let points=|hp:bool|self.bench.samples.iter().map(|s|pos2(xr(s.rpm),if hp{yr(s.hp,self.max_hp)}else{yr(s.nm,self.max_nm)})).collect::<Vec<_>>();p.add(Shape::line(points(false),Stroke::new(3.*l.scale,blue)));p.add(Shape::line(points(true),Stroke::new(3.*l.scale,green)));}
        let hit=nav_ui::adjust(ui,plot,Id::new("dyno-chart"),Sense::click());
        if self.bench.phase!=Phase::Pull&&self.bench.samples.len()>=2{if let Some(mouse)=hit.hover_pos(){self.hover=Some(self.start+(mouse.x-plot.left())as f64/plot.width()as f64*(self.end-self.start));}else if !hit.has_focus(){self.hover=None;}
            if hit.has_focus(){let first=self.bench.samples.first().unwrap().rpm;let last=self.bench.samples.last().unwrap().rpm;let delta=match nav_ui::direction(ctx){input::Direction::Left=>-100.,input::Direction::Right=>100.,_=>0.};if delta!=0.{self.hover=Some((self.hover.unwrap_or(first)+delta).clamp(first,last));}}
            if let Some(sample)=self.hover.and_then(|r|interpolate(&self.bench.samples,r)){let x=xr(sample.rpm);p.line_segment([pos2(x,plot.top()),pos2(x,plot.bottom())],Stroke::new(l.scale,DIM));p.circle_filled(pos2(x,yr(sample.nm,self.max_nm)),5.*l.scale,blue);p.circle_filled(pos2(x,yr(sample.hp,self.max_hp)),5.*l.scale,green);let tx=if x+200.*l.scale>plot.right(){x-204.*l.scale}else{x+8.*l.scale};let r=Rect::from_min_size(pos2(tx,plot.top()+12.*l.scale),vec2(196.,94.)*l.scale);p.rect_filled(r,3.,DARK);p.rect_stroke(r,3.,Stroke::new(l.scale,DIM),StrokeKind::Inside);for(i,(label,color))in [(measurement(sample.rpm,"tr/min"),WHITE),(measurement(sample.hp*power_scale,power_unit),green),(measurement(sample.nm*torque_scale,torque_unit),blue)].iter().enumerate(){p.text(r.min+vec2(12.,12.+i as f32*26.)*l.scale,Align2::LEFT_TOP,label,l.font(19.,TextRole::Body),*color);}}
        }else if let Some(s)=self.bench.samples.last(){let x=xr(s.rpm);p.line_segment([pos2(x,plot.top()),pos2(x,plot.bottom())],Stroke::new(l.scale,DIM));}
    }
}
impl Runtime{
    pub(super) fn dyno_screen(&mut self,ctx:&Context,ui:&mut Ui,p:&Painter,l:Layout,dt:f32){
        // As in the legacy dyno, resolve the vehicle/forecast on entry,
        // not on every frame while controls are locked.
        if self.dyno.as_ref().map_or(true,|v|!v.present&&v.signature!=Dyno::signature(Car::read())){self.dyno=Some(Dyno::new(ctx));}
        let view=self.dyno.as_mut().unwrap();view.present=true;
        let dt=dt as f64;view.advance(dt);
        txt(p,l,68.,188.,12.16,"GARAGE / BANC D’ESSAI",GREEN,TextRole::Kicker);txt(p,l,68.,190.,76.8,"Dyno",WHITE,TextRole::Display);txt(p,l,68.,289.,15.2,if status(41)==1{"Civic EK bricolée · 3e rapport"}else{"Civic EK d’origine · 3e rapport"},DIM,TextRole::Body);
        view.rig(p,l,l.rect(68.,337.,1100.,650.),&self.art,status(41)==1);
        ui_layout::divider(p,l,68.,1168.,989.,DYNO_DIVIDER);
        txt(p,l,68.,1003.,12.16,"BANC À ROULEAUX · TRACTION AVANT",DIM,TextRole::Kicker);
        let size=ui_layout::ButtonSize{min_width:84.,height:42.,padding:17.,gap:0.,icon:0.};
        let start=size.measure(l,p,"Lancer la passe",l.font(15.2,TextRole::Strong));
        let stop=size.measure(l,p,"Arrêter",l.font(15.2,TextRole::Body));
        let start_x=1168.-stop.x-12.-start.x;
        if small(ui,p,l,l.rect(start_x,998.,start.x,start.y),"dyno-pull","Lancer la passe",view.car.operable&&view.bench.phase==Phase::Idle,true){view.bench.start();view.hover=None;}
        if small(ui,p,l,l.rect(1168.-stop.x,998.,stop.x,stop.y),"dyno-stop","Arrêter",view.bench.phase==Phase::Pull,false){view.bench.coast(false);}
        ui_type::subhead(p,l,l.pos(1270.,198.),"Mesures",48.,WHITE);
        let state=if !view.car.operable{"VÉHICULE INDISPONIBLE"}else{match view.bench.phase{Phase::Pull=>"PASSE EN COURS",Phase::Coast=>"RETOUR AU RALENTI",Phase::Idle if view.bench.outcome.is_empty()=>"AU RALENTI",Phase::Idle=>view.bench.outcome}};
        txt(p,l,1270.,258.,12.16,state,GREEN,TextRole::Kicker);
        let (torque_scale,torque_unit)=self.units.torque();let (power_scale,power_unit)=self.units.power();
        let maximum=|hp,scale,unit|recorded_peak(&view.bench.samples,hp).map_or_else(||"—".to_owned(),|v|measurement(v*scale,unit));
        let rows=[("Régime actuel",if view.car.engine{measurement(view.bench.rpm,"tr/min")}else{"—".into()}),
            ("Charge actuelle",if view.car.engine{measurement(view.bench.load*100.,"%")}else{"—".into()}),
            ("Puissance max. (roues)",maximum(true,power_scale,power_unit)),
            ("Couple max. (équiv. moteur)",maximum(false,torque_scale,torque_unit))];
        for(i,(name,v))in rows.iter().enumerate(){let x=1270.+(i%2)as f32*302.;let y=286.+(i/2)as f32*80.;
            ui_layout::divider(p,l,x,x+286.,y,DYNO_GRID);
            txt(p,l,x,y+9.,11.84,name.to_uppercase(),DIM,TextRole::TableHead);
            txt(p,l,x,y+28.,33.92,v,match i{2=>DYNO_POWER,3=>DYNO_TORQUE,_=>WHITE},TextRole::Strong);
        }
        view.chart(ctx,ui,p,l,self.units);
        for (x,label,color) in [(1270.,"Puissance",DYNO_POWER),(1400.,"Couple",DYNO_TORQUE)]{
            p.line_segment([l.pos(x,856.),l.pos(x+19.,856.)],Stroke::new(3.*l.scale,color));
            p.text(l.pos(x+25.,856.),Align2::LEFT_CENTER,label,l.font(13.76,TextRole::Body),WHITE);
        }
        txt(p,l,1270.,878.,17.,"Puissance aux roues · couple rapporté au régime moteur",DIM,TextRole::Body);txt(p,l,1270.,906.,17.,"Modèle du jeu · aucun changement à la sauvegarde",DIM,TextRole::Body);
        view.audio_age+=dt;if view.car.engine&&ctx.input(|i|i.focused)&&view.audio_age>=if view.bench.phase==Phase::Idle{0.25}else{0.06}{view.audio_age=0.;self.sound.update(audio_output::Frame{rpm:view.bench.rpm as f32,load:view.bench.load as f32,slip:0.,on:true,speed:(view.bench.rollers*ROLLER)as f32});}
        if !view.car.engine{self.sound.silence();}
        ctx.request_repaint();
    }
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn maxima_use_only_recorded_samples(){
        assert_eq!(recorded_peak(&[],true),None);
        let samples=[Sample{rpm:3000.,hp:42.,nm:100.},Sample{rpm:4000.,hp:58.,nm:90.}];
        assert_eq!(recorded_peak(&samples,true),Some(58.));
        assert_eq!(recorded_peak(&samples,false),Some(100.));
    }
    #[test]fn measurement_grouping_preserves_rounding_and_units(){
        assert_eq!(measurement(3722.1,"tr/min"),"3 722 tr/min");
        assert_eq!(measurement(999.9,"hp"),"1 000 hp");
        assert_eq!(measurement(1234.5,"N·m"),"1 234 N·m");
        assert_eq!(measurement(1235.5,"lb·pi"),"1 236 lb·pi");
        assert_eq!(measurement(1000.,""),"1 000");
        assert_eq!(measurement(f64::NAN,"kW"),"—");
    }
    #[test]fn exact_legacy_sweep(){let s=Save::new("Dyno".into(),450,1,0);assert!(s.restore());let car=Car::read();let mut b=Bench::new(car);b.start();let mut n=0;while b.phase==Phase::Pull&&n<7200{b.step(car);n+=1;}assert_eq!(n,1246);assert_eq!(b.samples.len(),157);let peak=|hp|b.samples.iter().map(|s|if hp{s.hp}else{s.nm}).fold(0.,f64::max);assert!((peak(true)-123.29398404866993).abs()<0.0001);assert!((peak(false)-142.71219286373784).abs()<0.0001);let mut coast=0;while b.phase!=Phase::Idle&&coast<12000{b.step(car);coast+=1;}assert_eq!(coast,3871);assert_eq!(b.rpm,828.);assert!(s.events.is_empty());}
    #[test]fn strap_is_static_at_rest_and_tracks_sprung_attachment(){
        let rig=Rig::fit(&Geometry::civic()).unwrap();
        for side in 0..2{
            let rest=strap_points(rig,side,0.,0.);
            let (ex,ey)=rest[8];let axle=rig.axles[side];
            assert!((ex-axle.x).hypot(ey-axle.y)>axle.r);
            assert!(ex>=rig.x&&ex<=rig.x+rig.w);
            assert_eq!(rest,strap_points(rig,side,0.,0.));
            let pull=strap_points(rig,side,-0.02,-4.);
            assert_eq!(rest[0],pull[0]);assert_ne!(rest[8],pull[8]);
            assert!(pull.iter().all(|(x,y)|x.is_finite()&&y.is_finite()));
            assert!(rest[4].1>(rest[0].1+rest[8].1)/2.);
        }
    }
    #[test]fn cylinder_depth_converges_to_deck_vanishing_point(){
        for r in [10.,28.,55.,90.]{for x in [200.,604.,900.]{
            let (v,scale)=drum_depth(x,r);assert!((v.y+0.47*r).abs()<1e-6);
            assert!(scale<1.&&scale>0.65);
            assert!(((x+v.x)-604.).abs()<= (x-604.).abs());
            assert!((v.x-(604.-x)*(1.-scale)).abs()<0.0001);
        }}
    }
    #[test]fn geometry_handles_fwd_rwd_awd(){for mode in [[false,true],[true,false],[true,true]]{let mut g=Geometry::civic();g.driven_axles=mode;let rig=Rig::fit(&g).unwrap();for(i,a)in rig.axles.into_iter().enumerate(){assert_eq!(a.drums.is_some(),mode[i]);if let Some(drums)=a.drums{for d in drums{assert!(((d.x-a.x).hypot(d.y-a.y)-(d.r+a.r)).abs()<1e-8);}}}let angles=rig.angles(1.0);for i in 0..2{assert_eq!(angles[i]!=0.,mode[i]);}}}
}

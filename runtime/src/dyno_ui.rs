//! Direct port of legacy web/f-dyno.js. The dealership and race core are
//! read-only here: no time, wear, money, or journal is changed by the bench.
use super::*;
use garage_ui::{small,status};
use std::f64::consts::TAU;
use serde::Deserialize;
use drag_engine::powertrain_thermal::{State as Heat,Hardware as Cooling};
use drag_engine::session::{dyno_live_hardware,dyno_live_values};
const DYNO_POWER:Color32=Color32::from_rgb(211,228,170);
const DYNO_TORQUE:Color32=Color32::from_rgb(174,226,245);
const DYNO_DIVIDER:Color32=Color32::from_rgb(59,76,91);
const DYNO_GRID:Color32=Color32::from_rgb(83,106,121);
const STEP:f64=1./240.;const RPM:f64=TAU/60.;const WATTS:f64=745.699872;const TIRE:f64=0.285;const ROLLER:f64=0.193;
fn smooth(a:f64,b:f64,h:f64)->f64{a+(b-a)*(1.-(-h).exp())}
fn torque(rpm:f64)->f64{let v=de_f_dyno(2,rpm as f32)as f64;if v.is_finite(){v.max(0.)}else{0.}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum BenchType{Roller,Hub}
impl BenchType{
    // The hub version drives the axle directly. Reflect the existing
    // ideal roller load to axle coordinates so the approved power model
    // and run pacing remain consistent; no invented tire loss correction.
    fn ratio(self)->f64{if self==Self::Roller{TIRE/ROLLER}else{1.}}
    fn inertia(self)->f64{if self==Self::Roller{13.}else{13.*(TIRE/ROLLER).powi(2)}}
    fn drag(self,w:f64)->f64{if w<=0.{0.}else if self==Self::Roller{3.6+0.12*w}else{let k=TIRE/ROLLER;(3.6+0.12*w*k)*k}}
    fn braking(self,w:f64,time:f64)->f64{if self==Self::Roller{80.*(time/0.34).clamp(0.,1.)+0.78*w+self.drag(w)}else{let k=TIRE/ROLLER;(80.*(time/0.34).clamp(0.,1.)+0.78*w*k)*k+self.drag(w)}}
    fn metre_per_rad(self)->f64{if self==Self::Roller{ROLLER}else{TIRE}}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum Phase{Idle,Pull,Coast}
#[derive(Clone,Copy,Debug,PartialEq)]struct Sample{rpm:f64,nm:f64,hp:f64}
#[derive(Clone,Copy,Debug)]struct Car{service:drag_engine::powertrain_service::Hardware,boost_control:drag_engine::powertrain_boost::Hardware,inlet_delta:f32,redline:f64,physical_rpm:f64,idle:f64,gear:f64,first:f64,operable:bool,engine:bool,cooling:Cooling,effort:f32,heat:Heat,clutch:drag_engine::powertrain_clutch::Hardware,gear_eff:f64,gears:drag_engine::powertrain_gears::Hardware}
impl Car{fn read()->Self{let (service,boost_control,inlet_delta)=dyno_live_hardware();let redline=(de_f_dyno(0,0.)as f64).clamp(1500.,16000.);let idle=(redline*0.12).clamp(600.,900.);let gear=(de_f_dyno(1,0.)as f64).clamp(1.,30.);Self{service,boost_control,inlet_delta,redline,physical_rpm:(de_f_dyno(33,0.)as f64).max(1200.),idle,gear,gear_eff:(de_f_dyno(22,0.)as f64).clamp(0.1,1.1),gears:drag_engine::powertrain_gears::Hardware{gearbox_nm:de_f_dyno(31,0.),axle_nm:de_f_dyno(32,0.),gearbox_health:de_f_dyno(29,0.),axle_health:de_f_dyno(30,0.),mesh_eff:de_f_dyno(27,0.),axle_eff:de_f_dyno(28,0.),gearbox_temp:de_f_dyno(23,0.),axle_temp:de_f_dyno(24,0.),shaft_nm:de_f_dyno(34,0.),shaft_health:de_f_dyno(35,0.),..drag_engine::powertrain_gears::Hardware::REFERENCE}.finite(),first:(redline-50.).min((idle+180.).max(1500.)),operable:status(0)==0&&status(1)==0&&status(23)==0&&status(27)!=0&&torque(redline*0.6)>0.,engine:status(1)==0&&status(23)==0&&status(175)>0,cooling:Cooling{radiator:de_f_dyno(9,0.),oil:de_f_dyno(10,0.),charge:de_f_dyno(11,0.)}.finite(),effort:de_f_dyno(12,0.).max(0.5),clutch:drag_engine::powertrain_clutch::Hardware{nominal_nm:de_f_dyno(15,0.).max(0.),health:de_f_dyno(16,0.).max(0.),temperature:de_f_dyno(14,0.).max(22.),inertia:de_f_dyno(17,0.),kinetic_ratio:de_f_dyno(18,0.),fade_start:de_f_dyno(19,0.),fade_end:de_f_dyno(20,0.),heat_capacity:de_f_dyno(21,0.),wear_energy_j:90_000.}.finite(),heat:Heat{coolant:de_f_dyno(6,0.),oil:de_f_dyno(7,0.),intake:de_f_dyno(8,0.)}.finite().prepared()}}}
#[derive(Clone,Debug)]struct Bench{nitrous:bool,nitrous_used:f32,nitrous_fraction:f32,kind:BenchType,phase:Phase,rpm:f64,rollers:f64,load:f64,travel:f64,pitch:f64,pitch_v:f64,heave:f64,heave_v:f64,wheel_nm:f64,nm:f64,hp:f64,time:f64,outcome:&'static str,samples:Vec<Sample>,heat:Heat,peak:Heat,min_fuel:f32,min_pressure:f32,clutch_temp:f64,gears:drag_engine::powertrain_gears::State}
impl Bench{
    fn new(car:Car)->Self{Self::with_kind(car,BenchType::Roller)}
    fn with_kind(car:Car,kind:BenchType)->Self{Self{nitrous:false,nitrous_used:0.,nitrous_fraction:0.,kind,phase:Phase::Idle,rpm:car.idle,rollers:0.,load:0.05,travel:0.,pitch:0.,pitch_v:0.,heave:0.,heave_v:0.,wheel_nm:0.,nm:0.,hp:0.,time:0.,outcome:"",samples:Vec::new(),heat:car.heat,peak:car.heat,min_fuel:100.,min_pressure:100.,clutch_temp:car.clutch.temperature as f64,gears:drag_engine::powertrain_gears::State::new(car.gears)}}
    fn coast(&mut self,finished:bool){if self.phase==Phase::Pull{self.phase=Phase::Coast;self.time=0.;self.outcome=if finished{"PASSE TERMINÉE"}else{"PASSE INTERROMPUE"};}}
    fn start(&mut self){self.nitrous_used=0.;self.nitrous_fraction=0.;self.phase=Phase::Pull;self.time=0.;self.samples.clear();self.outcome="";self.peak=self.heat;self.min_fuel=100.;self.min_pressure=100.;}
    fn step(&mut self,car:Car){
        let omega=self.rpm*RPM;let ratio=self.kind.ratio();let gear=car.gear;let reflected=self.rollers*gear/ratio;
        if self.phase==Phase::Pull{
            self.time+=STEP;self.load=smooth(self.load,1.,STEP*8.);
            let (shot,used)=if self.nitrous{car.boost_control.shot_fraction(self.nitrous_used,self.rpm as f32,3,self.load as f32,true,STEP as f32)}else{(0.,0.)};
            self.nitrous_fraction=shot;self.nitrous_used+=used;
            let values=dyno_live_values(self.rpm as f32,self.heat,self.load as f32,shot);
            let motor=f64::from(values[0].max(0.))*self.load/gear;let clutch=(self.time/0.44).clamp(0.,1.);
            let slip=omega-reflected;
            let capacity=car.clutch.capacity(self.clutch_temp as f32) as f64;
            let ie=car.clutch.inertia as f64;let ir=self.kind.inertia();let q=gear/ratio;
            let drag=self.kind.drag(self.rollers);
            let free_engine=omega+(motor-3.)*STEP/ie;
            let free_roller=(self.rollers-drag*STEP/ir).max(0.);
            // Same finite friction constraint used on the road, with loaded
            // roller/hub inertia reflected into the shaft. No artificial
            // continuous slip once the clutch is locked.
            let bound=capacity*clutch*STEP*if slip.abs()>12.{car.clutch.kinetic_ratio as f64}else{1.};
            let impulse=((free_engine-q*free_roller)/(1./ie+car.gear_eff*q*q/ir)).clamp(-bound,bound);
            let coupling=impulse/STEP;
            self.rollers=(free_roller+impulse*car.gear_eff*q/ir).max(0.);
            self.rpm=((free_engine-impulse/ie)/RPM).clamp(car.idle,car.redline);
            self.gears.step(car.gears,coupling.abs()as f32,(self.rollers*q/RPM)as f32,gear as f32,STEP as f32);
            self.gears.shaft_step(car.gears,[(coupling*gear*car.gear_eff*0.5) as f32;2],STEP as f32);
            let work=(impulse*(slip+self.rpm*RPM-self.rollers*q)*0.5).max(0.);
            self.clutch_temp=(self.clutch_temp+work/car.clutch.heat_capacity as f64).min(450.);
            self.wheel_nm=coupling*gear*car.gear_eff;self.hp=self.wheel_nm*self.rollers/ratio/WATTS;
            self.nm=self.hp*WATTS/(self.rpm*RPM).max(1.);
            if clutch>=1.&&self.rpm>=car.first&&self.samples.last().map_or(true,|p|self.rpm>p.rpm+32.||self.rpm>=car.redline){self.samples.push(Sample{rpm:self.rpm,nm:self.nm,hp:self.hp});
                self.min_fuel=self.min_fuel.min(values[1]);
                self.min_pressure=self.min_pressure.min(values[2]);}
            if self.gears.broken(car.gears){self.coast(false);self.outcome="PASSE INTERROMPUE · TRANSMISSION";}else if self.rpm>=car.redline{self.coast(true);}
        }else if self.phase==Phase::Coast{
            self.nitrous_fraction=0.;self.gears.step(car.gears,0.,0.,gear as f32,STEP as f32);
            self.time+=STEP;
            let brake=self.kind.braking(self.rollers,self.time);
            self.rollers=(self.rollers-brake/self.kind.inertia()*STEP).max(0.);
            self.rpm=smooth(omega,(car.idle*RPM).max(self.rollers*gear/ratio),STEP*5.)/RPM;
            self.wheel_nm=smooth(self.wheel_nm,0.,STEP*13.);self.hp=0.;self.nm=0.;self.load=smooth(self.load,0.05,STEP*9.);
            if self.rollers==0.&&self.rpm<car.idle+2.&&self.pitch.abs()<0.0006{self.rpm=car.idle;self.wheel_nm=0.;self.hp=0.;self.load=0.05;self.phase=Phase::Idle;}
        }
        if car.engine{
            let rpm=(self.rpm/car.physical_rpm)as f32;let load=self.load as f32;
            let boost=de_f_dyno(3,self.rpm as f32).max(0.)*load;
            let delivered=dyno_live_values(self.rpm as f32,self.heat,load,self.nitrous_fraction)[1].max(0.)/100.;
            // The strapped car sees roller/fan airflow only; never assume road speed alone.
            let air=(self.rollers*self.kind.metre_per_rad()).min(27.) as f32;
            self.heat.step_with_service(car.cooling,car.effort,rpm,load*delivered*self.heat.derate(boost),boost+self.nitrous_fraction*14.7/1.25,air,STEP as f32,car.inlet_delta,car.service);
            self.peak.coolant=self.peak.coolant.max(self.heat.coolant);self.peak.oil=self.peak.oil.max(self.heat.oil);self.peak.intake=self.peak.intake.max(self.heat.intake);
        }
        self.clutch_temp=22.+(self.clutch_temp-22.)*(-STEP/450.).exp();
        let force=self.wheel_nm/TIRE;let pitch=(-force*0.0000045).clamp(-0.035,0.);let heave=(-force*0.0012).clamp(-8.,0.);
        self.pitch_v+=(pitch-self.pitch)*98.*STEP-self.pitch_v*13.*STEP;self.pitch+=self.pitch_v*STEP;
        self.heave_v+=(heave-self.heave)*118.*STEP-self.heave_v*14.*STEP;self.heave+=self.heave_v*STEP;
        self.travel+=self.rollers*self.kind.metre_per_rad()*STEP;
    }
}
const NEAR_Y:f64=-0.76;
const GROUND:f64=0.018;
fn project3(x:f64,y:f64,z:f64)->(f64,f64){let q=1./(1.+0.044*y);(960.+x*180.*q,780.-(z*180.+42.*y)*q)}
fn near_scale()->f64{180./(1.+0.044*NEAR_Y)}
fn world_x(px:f64)->f64{(px-960.)/near_scale()}
fn world_z(py:f64)->f64{(project3(0.,NEAR_Y,0.).1-py)/near_scale()}
fn point3(l:Layout,x:f64,y:f64,z:f64)->Pos2{let (u,v)=project3(x,y,z);l.pos(u as f32,v as f32)}
fn polygon3(p:&Painter,l:Layout,points:&[(f64,f64,f64)],colour:Color32,stroke:Stroke){
    p.add(Shape::convex_polygon(points.iter().map(|&(x,y,z)|point3(l,x,y,z)).collect(),colour,stroke));
}
#[derive(Deserialize,Clone)]#[serde(rename_all="camelCase")]struct Geometry{width:f64,height:f64,axles:[f64;2],axle_y:[f64;2],radii:[f64;2],driven_axles:[bool;2],tire_radii_metres:[f64;2],#[serde(default)]body_pivot:Option<[f64;2]>,#[serde(default)]ground_y:Option<f64>,#[serde(default)]roster_heave:bool}
#[derive(Clone,Copy,Debug)]struct Drum{x:f64,y:f64,r:f64}
#[derive(Clone,Copy,Debug)]struct Axle{x:f64,y:f64,r:f64,metres:f64,drums:Option<[Drum;2]>}
#[derive(Clone,Copy,Debug)]struct Rig{x:f64,y:f64,w:f64,h:f64,axles:[Axle;2],pixel_width:f64,pivot:[f64;2],heave_factor:f64}
impl Geometry{fn civic()->Self{serde_json::from_str(include_str!("../../web/civic-sprite/manifest.json")).unwrap()}
fn active(model:u32)->Self{if let Some((driven_axles,radius))=super::mazda_sprite::geometry(model){Self{width:1190.,height:418.,axles:[237.,971.],axle_y:[310.;2],radii:[91.;2],driven_axles,tire_radii_metres:[radius;2],body_pivot:Some([595.,252.]),ground_y:None,roster_heave:false}}else if let Some(g)=super::roster_sprite::geometry(model){
    let m=drag_engine::vehicle_platform::ModelId::from_id(model as u16).expect("model id validated").model();let d=match m.drive{drag_engine::driveline::DriveLayout::Front=>[false,true],drag_engine::driveline::DriveLayout::Rear=>[true,false],drag_engine::driveline::DriveLayout::AllWheel=>[true,true]};
    Self{width:g.canvas[0] as f64,height:g.canvas[1] as f64,axles:g.axles.map(|a|a[0]as f64),axle_y:g.axles.map(|a|a[1]as f64),radii:g.radii.map(|r|r as f64),driven_axles:d,tire_radii_metres:[m.tire_radius_m as f64;2],body_pivot:Some(g.body_pivot.map(|v|v as f64)),ground_y:Some(g.ground_y as f64),roster_heave:true}
    }else{Self::civic()}}}
impl Rig{
    fn fit(g:&Geometry)->Option<Self>{
        if !g.driven_axles.iter().any(|v|*v)||g.width<=0.||g.height<=0.||g.axles[0]>=g.axles[1]||!(0..2).all(|i|g.radii[i]>0.&&g.axles[i]>=g.radii[i]&&g.axles[i]<=g.width-g.radii[i]&&g.axle_y[i]>=g.radii[i]&&g.axle_y[i]+g.radii[i]<=g.height){return None}
        let span=g.axles[1]-g.axles[0]+2.65*(g.radii[0]+g.radii[1]);let scale=(near_scale()*4.35/g.width).min(1080./g.width).min(960./span).min(430./g.height);
        let (w,h)=(g.width*scale,g.height*scale);let x=(1920.-w)/2.;let y=project3(0.,NEAR_Y,GROUND).1-scale*g.ground_y.unwrap_or((g.axle_y[0]+g.radii[0]).max(g.axle_y[1]+g.radii[1]));
        let axles=std::array::from_fn(|i|{let ax=x+g.axles[i]*scale;let ay=y+g.axle_y[i]*scale;let r=g.radii[i]*scale;let metres=if g.tire_radii_metres[i]>0.{g.tire_radii_metres[i]}else{TIRE};let dr=r*ROLLER/metres;let sep=(dr+2.).max(0.77*r);let depth=((r+dr).powi(2)-sep.powi(2)).sqrt();
        Axle{x:ax,y:ay,r,metres,drums:g.driven_axles[i].then(||[-1.,1.].map(|side|Drum{x:ax+side*sep,y:ay+depth,r:dr}))}});
        if axles.iter().any(|a|a.drums.is_some_and(|d|d.iter().any(|v|!v.y.is_finite()))){return None}Some(Self{x,y,w,h,axles,pixel_width:g.width,pivot:g.body_pivot.unwrap_or([480.,220.]),heave_factor:if g.roster_heave{g.width/963.}else{1.}})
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
    let sign=if side==0{-1.}else{1.};
    let from=sign*(rig.w/(2.*near_scale())+0.755).min(3.45);
    let start=project3(from,-1.57,0.035);
    let neutral=(if side==0{axle.x-1.53*axle.r}else{axle.x+1.72*axle.r},axle.y+0.24*axle.r);
    let scale=rig.w/rig.pixel_width;
    let pivot=(rig.x+rig.pivot[0]*scale,rig.y+rig.pivot[1]*scale);
    let (sin,cos)=pitch.sin_cos();
    let (dx,dy)=(neutral.0-pivot.0,neutral.1-pivot.1);
    let end=(pivot.0+dx*cos-dy*sin,pivot.1+dx*sin+dy*cos+heave*scale*rig.heave_factor);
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
/// Render a short individual drum in the same perspective as the authored bay.
/// Geometry is derived from mathematical contact centers (the same Rig that
/// owns wheel placement). The local angular position drives ribs and bolts.
fn drum_art(p:&Painter,l:Layout,d:Drum,cy:f64,angle:f64){
    let (x,z,r)=(world_x(d.x),world_z(d.y),d.r/near_scale());
    let (near,far)=(cy-0.24,cy+0.24);
    let outline=Color32::from_rgb(24,39,47);
    let steel=Color32::from_rgb(104,125,133);
    let rim=Color32::from_rgb(158,172,173);
    let radial=|a:f64,yy:f64,k:f64|point3(l,x+r*k*a.cos(),yy,z+r*k*a.sin());
    let disk=|yy:f64,k:f64| (0..48).map(|i|radial(i as f64*TAU/48.,yy,k)).collect::<Vec<_>>();
    p.add(Shape::convex_polygon(disk(far,1.),steel,Stroke::new(l.scale*1.3,outline)));
    for i in 0..32{let a=i as f64*TAU/32.;let b=(i+1)as f64*TAU/32.;
        let mid=(a+b)*0.5;let normal=(mid.cos(),mid.sin());
        let c=point3(l,x,near,z);let f=point3(l,x,far,z);
        let n=vec2(normal.0 as f32,-normal.1 as f32);
        if n.dot(f-c)<=0.{continue}
        let shade=if mid.sin()>0.85{Color32::from_rgb(157,174,176)}else if mid.sin()>0.4{Color32::from_rgb(125,145,151)}else{Color32::from_rgb(76,97,106)};
        p.add(Shape::convex_polygon(vec![radial(a,near,1.),radial(a,far,1.),radial(b,far,1.),radial(b,near,1.)],shade,Stroke::NONE));
    }
    for i in 0..12{let a=angle+i as f64*TAU/12.;if a.sin()>0.02{p.line_segment([radial(a,near,1.),radial(a,far,1.)],Stroke::new(l.scale*1.4,Color32::from_rgb(49,68,77)));}}
    p.add(Shape::convex_polygon(disk(near-0.015,0.955),rim,Stroke::new(l.scale*1.4,outline)));
    p.add(Shape::convex_polygon(disk(near-0.022,0.89),Color32::from_rgb(57,75,84),Stroke::NONE));
    p.add(Shape::convex_polygon(disk(near-0.028,0.795),Color32::from_rgb(82,105,114),Stroke::new(l.scale,outline)));
    p.add(Shape::convex_polygon(disk(near-0.048,0.27),Color32::from_rgb(128,147,151),Stroke::new(l.scale,outline)));
    for i in 0..6{let a=angle+i as f64*TAU/6.;p.circle_filled(radial(a,near-0.031,0.51),2.1*l.scale,outline);}
}
// World Z points up, unlike the wheel texture's screen Y. The cylinder
// therefore takes a positive world angle to spin opposite the wheel.
fn roller_angle(travel:f64)->f64{travel/ROLLER%TAU}
fn roller_pair(p:&Painter,l:Layout,axle:Axle,angle:f64){
    let Some(drums)=axle.drums else{return};
    let r=drums[0].r/near_scale();let left=world_x(drums[0].x)-r-0.045;let right=world_x(drums[1].x)+r+0.045;
    let edge=Stroke::new(l.scale*1.7,Color32::from_rgb(27,42,48));
    // Twin short-drum pits, on near and far tire planes, not a full-width belt.
    for cy in [0.76,NEAR_Y]{
        let near=cy-0.24-0.31;let far=cy+0.24+0.075;
        polygon3(p,l,&[(left,near,0.026),(right,near,0.026),(right,far,0.026),(left,far,0.026)],Color32::from_rgb(32,45,52),edge);
        let y=point3(l,world_x(axle.x),near,0.03).y;
        let clip=p.with_clip_rect(Rect::from_min_max(p.clip_rect().min,pos2(p.clip_rect().right(),y)));
        for d in drums{drum_art(&clip,l,d,cy,angle);}
        polygon3(p,l,&[(left,near-0.045,0.027),(right,near-0.045,0.027),(right,near,0.027),(left,near,0.027)],Color32::from_rgb(82,101,110),edge);
        p.line_segment([point3(l,left,near,0.029),point3(l,right,near,0.029)],Stroke::new(l.scale*1.8,Color32::from_rgb(147,161,163)));
    }
}
#[derive(Deserialize)]struct SpriteMeta{name:String,size:[u32;2],anchor:[f32;2],reference_radius:f32}
struct BenchSprite{tex:TextureHandle,meta:SpriteMeta}
impl BenchSprite{
    fn draw(&self,p:&Painter,l:Layout,a:Axle){
        let k=a.r as f32/self.meta.reference_radius;
        let r=l.rect(a.x as f32-self.meta.anchor[0]*k,a.y as f32-self.meta.anchor[1]*k,self.meta.size[0]as f32*k,self.meta.size[1]as f32*k);
        p.image(self.tex.id(),r,Rect::from_min_max(Pos2::ZERO,pos2(1.,1.)),WHITE);
    }
}
/// The approved 10% C-bay camera crop, anchored horizontally at the car
/// and vertically near its lower half. Both bench modes share the same
/// transform. Future longer vehicles reduce zoom rather than clip hardware.
fn scene_camera(bounds:Rect,rig:Rig)->Rect{
    let w=bounds.width().min(bounds.height()*1920./1080.);let base=Rect::from_center_size(bounds.center(),vec2(w,w*1080./1920.));
    let anchors=[project3(-(rig.w/(2.*near_scale())+0.755).min(3.45),-1.57,0.035),
        project3((rig.w/(2.*near_scale())+0.755).min(3.45),-1.57,0.035)];
    let min_x=(rig.x-60.).min(anchors[0].0-35.);
    let max_x=(rig.x+rig.w+60.).max(anchors[1].0+35.);
    let half=(960.-min_x).max(max_x-960.).max(1.);
    let zoom=(1.10_f64.min(960./half)).max(1.) as f32;
    let size=base.size()*zoom;
    // Crop the approved 1.10x reference around 50% X, 63% Y,
    // preserving original proportions and the entire vehicle/rig.
    let extra=size-base.size();
    Rect::from_min_size(base.min-vec2(extra.x*0.50,extra.y*0.63),size)
}
struct BayArt{background:TextureHandle,chocks:[BenchSprite;2],front:[BenchSprite;2],back:[BenchSprite;2]}
impl BayArt{
    fn new(ctx:&Context)->Self{
        let mut items:Vec<SpriteMeta>=serde_json::from_str(include_str!("../assets/dyno/c/manifest.json")).expect("approved C rig sprite manifest");
        let mut mk=|name:&str,svg:&[u8]|{let i=items.iter().position(|m|m.name==name).unwrap();let m=items.remove(i);let tex=sprite::texture(ctx,name,sprite::svg(svg,m.size[0],m.size[1]));BenchSprite{tex,meta:m}};
        // Composite the authored light bounce once into the cached backdrop,
        // avoiding a full-screen translucent texture and per-frame overdraw.
        let mut background=sprite::svg(include_bytes!("../assets/dyno/c/bay.svg"),1920,1080);
        image::imageops::overlay(&mut background,&sprite::svg(include_bytes!("../assets/dyno/c/bay-lighting.svg"),1920,1080),0,0);
        Self{background:sprite::texture(ctx,"dyno-c-bay",background),
            chocks:[mk("chocks-0",include_bytes!("../assets/dyno/c/chocks-0.svg")),mk("chocks-1",include_bytes!("../assets/dyno/c/chocks-1.svg"))],
            front:[mk("hub-near-0",include_bytes!("../assets/dyno/c/hub-near-0.svg")),mk("hub-near-1",include_bytes!("../assets/dyno/c/hub-near-1.svg"))],
            back:[mk("hub-far-0",include_bytes!("../assets/dyno/c/hub-far-0.svg")),mk("hub-far-1",include_bytes!("../assets/dyno/c/hub-far-1.svg"))]}
    }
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
    p.add(Shape::line(points.to_vec(),Stroke::new(12.*l.scale,ink)));
    p.add(Shape::line(points.to_vec(),Stroke::new(8.*l.scale,Color32::from_rgb(200,171,89))));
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
pub(super) struct Dyno{car:Car,bench:Bench,rig:Rig,max_nm:f64,max_hp:f64,start:f64,end:f64,carry:f64,audio_age:f64,art:BayArt,hover:Option<f64>,signature:Vec<u32>,present:bool}
impl Dyno{
    pub(super) fn fixture_nitrous(ctx:&Context)->Self{let mut view=Self::new(ctx);view.bench.nitrous=true;view.bench.start();for _ in 0..14400{if view.bench.phase==Phase::Idle{break}view.bench.step(view.car);}view.hover=Some(4500.);view}
    pub(super) fn fixture_completed(ctx:&Context)->Self{Self::fixture_mode(ctx,false)}
    pub(super) fn fixture_mode(ctx:&Context,hub:bool)->Self{let mut view=Self::new(ctx);if hub{view.switch_kind(BenchType::Hub);}view.bench.start();for _ in 0..14400{if view.bench.phase==Phase::Idle{break}view.bench.step(view.car);}view.hover=Some(3720.);view}
    fn signature(car:Car)->Vec<u32>{let mut s=vec![car.redline as u32,(car.gear as f32).to_bits(),status(41),status(400),status(401),car.operable as u32,car.engine as u32,car.clutch.nominal_nm.to_bits(),car.clutch.inertia.to_bits(),car.clutch.temperature.to_bits(),(car.gear_eff as f32).to_bits(),car.gears.gearbox_nm.to_bits(),car.gears.axle_nm.to_bits(),car.gears.gearbox_temp.to_bits(),car.gears.axle_temp.to_bits()];s.extend([car.boost_control.remaining_kg.to_bits(),car.boost_control.shot.to_bits(),car.boost_control.health[2].to_bits(),car.service.oil_flow.to_bits(),car.service.sump_l.to_bits(),car.service.water_flow.to_bits(),car.service.thermostat_c.to_bits(),car.service.hose_flow.to_bits(),car.inlet_delta.to_bits()]);s.extend(car.service.health.map(f32::to_bits));s.extend((0..41).map(|i|(torque(car.first+(car.redline-car.first)*i as f64/40.)as f32).to_bits()));s}
    fn new(ctx:&Context)->Self{
        let car=Car::read();let rig=Rig::fit(&Geometry::active(de_f_status(400,0))).expect("validated vehicle axle manifest");
        let mut forecast=Bench::new(car);forecast.start();if car.operable{for _ in 0..7200{if forecast.phase!=Phase::Pull{break}forecast.step(car);}}
        let complete=car.operable&&forecast.outcome=="PASSE TERMINÉE"&&forecast.samples.len()>=2;
        let (mut nm,mut hp)=(40_f64,40_f64);
        if complete{for s in &forecast.samples{nm=nm.max(s.nm);hp=hp.max(s.hp);}}else{for i in 0..=40{let r=car.first+(car.redline-car.first)*i as f64/40.;let t=torque(r)/car.gear;nm=nm.max(t);hp=hp.max(t*r*RPM/WATTS);}}
        if car.operable&&car.boost_control.remaining_kg>0.&&car.boost_control.health[2]>0.{let mut wet=Bench::new(car);wet.nitrous=true;wet.start();for _ in 0..7200{if wet.phase!=Phase::Pull{break}wet.step(car);}for s in &wet.samples{nm=nm.max(s.nm);hp=hp.max(s.hp);}}
        Self{car,bench:Bench::new(car),rig,max_nm:chart_max(nm),max_hp:chart_max(hp),start:((car.first-80.).max(0.)/500.).floor()*500.,end:((car.redline+80.)/500.).ceil()*500.,carry:0.,audio_age:0.,art:BayArt::new(ctx),hover:None,signature:Self::signature(car),present:true}
    }
    pub fn leave(&mut self){let (wet,used)=(self.bench.nitrous,self.bench.nitrous_used);let (samples,outcome)=if self.bench.outcome=="PASSE TERMINÉE"{(std::mem::take(&mut self.bench.samples),self.bench.outcome)}else{(Vec::new(),"")};self.bench=Bench::with_kind(self.car,self.bench.kind);self.bench.samples=samples;self.bench.outcome=outcome;self.bench.nitrous=wet;self.bench.nitrous_used=used;self.carry=0.;self.audio_age=0.;self.hover=None;self.present=false;}
    fn advance(&mut self,dt:f64){if self.bench.phase!=Phase::Idle{self.carry+=dt.clamp(0.,0.045);while self.carry>=STEP{self.carry-=STEP;self.bench.step(self.car);}}}
    fn switch_kind(&mut self,kind:BenchType){
        if self.bench.phase==Phase::Idle&&self.bench.kind!=kind{
            let wet=self.bench.nitrous;self.bench=Bench::with_kind(self.car,kind);self.bench.nitrous=wet;self.carry=0.;self.hover=None;self.audio_age=0.;
        }
    }
    fn rig(&self,p:&Painter,_layout:Layout,bounds:Rect,art:&sprite::CarArt,modified:bool){
        // Same approved C view, aspect-fit (not stretched) and independent
        // reusable equipment sprites from the actual modeled geometry.
        p.rect_filled(bounds,0.,Color32::from_rgb(26,39,46));
        let scene=scene_camera(bounds,self.rig);
        let clip=p.with_clip_rect(bounds);
        clip.image(self.art.background.id(),scene,Rect::from_min_max(Pos2::ZERO,pos2(1.,1.)),WHITE);
        let sl=Layout::uniform(scene.min,scene.width()/1920.);
        let rig=self.rig;
        let hub=self.bench.kind==BenchType::Hub;
        let model=de_f_status(400,0);if model>1&&!super::mazda_sprite::has_model(model)&&super::roster_sprite::geometry(model).is_none(){super::garage_ui::placeholder(&clip,sl.rect(rig.x as f32,rig.y as f32,rig.w as f32,rig.h as f32),model);return}
        art.shadow(&clip,sl.rect(960.-rig.w as f32*0.5,rig.y as f32+rig.h as f32-55.,rig.w as f32,75.));
        for (i,a) in rig.axles.into_iter().enumerate(){
            if a.drums.is_some(){if hub{
                for y in [-1.47,1.47]{let (x,z)=project3(world_x(a.x),y,0.035);art.shadow(&clip,sl.rect(x as f32-82.,z as f32-13.,164.,27.));}
                self.art.back[i].draw(&clip,sl,a);
            }else{roller_pair(&clip,sl,a,roller_angle(self.bench.travel));}}
            else{self.art.chocks[i].draw(&clip,sl,a);}
        }
        if !hub{for side in 0..2{strap_art(&clip,sl,strap_points(rig,side,self.bench.pitch,self.bench.heave),art);}}
        let wheels=rig.axles.map(|a|!hub||a.drums.is_none());
        let pose=race_fx::Pose{pitch:self.bench.pitch as f32,heave:self.bench.heave as f32,angles:rig.angles(self.bench.travel)};
        let rect=sl.rect(rig.x as f32,rig.y as f32,rig.w as f32,rig.h as f32);
        if model>1{art.platform_dyno(&clip,rect,model,pose,wheels);}else{art.dyno_vehicle(&clip,rect,modified,pose,wheels);}
        if hub{for (i,a) in rig.axles.into_iter().enumerate(){if a.drums.is_some(){self.art.front[i].draw(&clip,sl,a);}}}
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
        if self.bench.phase!=Phase::Pull&&self.bench.samples.len()>=2{if let Some(mouse)=if hit.clicked(){hit.interact_pointer_pos()}else{hit.hover_pos()}{self.hover=Some(self.start+(mouse.x-plot.left())as f64/plot.width()as f64*(self.end-self.start));}else if !l.wide()&&!hit.has_focus(){self.hover=None;}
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
        txt(p,l,68.,188.,12.16,"GARAGE / BANC D’ESSAI",GREEN,TextRole::Kicker);txt(p,l,68.,190.,76.8,"Dyno",WHITE,TextRole::Display);txt(p,l,68.,289.,15.2,if status(400)>1{drag_engine::vehicle_platform::ModelId::from_id(status(400)as u16).unwrap().model().name}else if status(41)==1{"Civic EK bricolée · 3e rapport"}else{"Civic EK d’origine · 3e rapport"},DIM,TextRole::Body);
        view.rig(p,l,l.rect(68.,337.,1100.,650.),&self.art,status(41)==1);
        ui_layout::divider(p,l,68.,1168.,989.,DYNO_DIVIDER);
        let idle=view.bench.phase==Phase::Idle;
        for (i,(kind,label)) in [(BenchType::Roller,"Rouleaux"),(BenchType::Hub,"Moyeux")].into_iter().enumerate(){
            if ui_style::button(ui,p,l,l.rect(68.+i as f32*122.,998.,114.,42.),("dyno-kind",i),label,ui_style::ControlSpec::new(ui_style::ButtonRole::Segment).selected(view.bench.kind==kind).enabled(idle)){
                view.switch_kind(kind);
            }
        }
        if view.car.boost_control.shot>0.&&view.car.boost_control.enabled{
            for (i,(wet,label)) in [(false,"Sec"),(true,"N₂O simulé")].into_iter().enumerate(){
                if ui_style::button(ui,p,l,l.rect(320.+i as f32*104.,998.,96.,42.),("dyno-nitrous",i),label,ui_style::ControlSpec::new(ui_style::ButtonRole::Segment).selected(view.bench.nitrous==wet).enabled(idle&&(!wet||view.car.boost_control.remaining_kg>0.&&view.car.boost_control.health[2]>0.))){
                    if view.bench.nitrous!=wet{view.bench=Bench::with_kind(view.car,view.bench.kind);view.bench.nitrous=wet;view.hover=None;}
                }
            }
            txt(p,l,536.,1008.,12.,format!("Réserve simulée : {:.2} kg",(view.car.boost_control.remaining_kg-view.bench.nitrous_used).max(0.)),DIM,TextRole::Mono);
        }else{txt(p,l,320.,1009.,12.16,if let Some(m)=drag_engine::vehicle_platform::ModelId::from_id(status(400) as u16){match m.model().drive{drag_engine::driveline::DriveLayout::Front=>"TRACTION AVANT",drag_engine::driveline::DriveLayout::Rear=>"PROPULSION",drag_engine::driveline::DriveLayout::AllWheel=>"TRACTION INTÉGRALE"}}else{"PLATEFORME PROVISOIRE"},DIM,TextRole::Kicker);}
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
            (if view.bench.kind==BenchType::Hub{"Puissance max. (moyeux)"}else{"Puissance max. (roues)"},maximum(true,power_scale,power_unit)),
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
        txt(p,l,1270.,878.,17.,if view.bench.kind==BenchType::Hub{"Puissance aux moyeux · charge équivalente"}else{"Puissance aux roues · couple rapporté au régime moteur"},DIM,TextRole::Body);txt(p,l,1270.,906.,17.,if view.bench.nitrous{"N₂O simulé · aucune consommation réelle"}else{"Modèle du jeu · aucun changement à la sauvegarde"},DIM,TextRole::Body);
        if view.car.engine{let finished=view.bench.phase==Phase::Idle&&!view.bench.samples.is_empty();let t=if finished{view.bench.peak}else{view.bench.heat};txt(p,l,1270.,934.,15.,format!("{}Eau {:.0}° · Huile {:.0}° · Admission {:.0}°",if finished{"Max. · "}else{""},t.coolant,t.oil,t.intake),if t.coolant>103.||t.oil>120.{Color32::from_rgb(225,160,100)}else{DIM},TextRole::Body);
            if !view.bench.samples.is_empty(){let fuel=view.bench.min_fuel;txt(p,l,1270.,960.,15.,format!("Débit min. {:.0} % · Pression min. {:.0} %",fuel,view.bench.min_pressure),if fuel<99.9{Color32::from_rgb(225,160,100)}else{DIM},TextRole::Body);}}
        if view.car.engine{let g=view.bench.gears;let finished=view.bench.phase==Phase::Idle&&!view.bench.samples.is_empty();let (gt,at)=if finished{(g.peak_gearbox,g.peak_axle)}else{(g.gearbox_temp,g.axle_temp)};txt(p,l,1270.,985.,15.,format!("{}Boîte {:.0}° · Différentiel {:.0}°",if finished{"Max. · "}else{""},gt,at),if g.gear_overload_s>0.2||g.axle_overload_s>0.2{Color32::from_rgb(225,160,100)}else{DIM},TextRole::Body);}
        if !self.fixture {let audio=self.sound.status();if audio.is_failure(){txt(p,l,1270.,1008.,16.,audio.message(),Color32::from_rgb(239,179,124),TextRole::Strong);}}
        view.audio_age+=dt;if view.car.engine&&ctx.input(|i|i.focused)&&view.audio_age>=if view.bench.phase==Phase::Idle{0.25}else{0.06}{view.audio_age=0.;self.sound.update(audio_output::Frame{rpm:view.bench.rpm as f32,load:view.bench.load as f32,slip:0.,on:true,speed:(view.bench.rollers*view.bench.kind.metre_per_rad())as f32,induction:status(172),boost:de_f_dyno(3,view.bench.rpm as f32).max(0.)*view.bench.load as f32,induction_mix:1.});}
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
    #[test]fn deterministic_physical_sweep(){
        let save=Save::new("Dyno".into(),450,1,0);assert!(save.restore());let car=Car::read();
        let run=||{let mut b=Bench::new(car);b.start();let mut n=0;while b.phase==Phase::Pull&&n<7200{b.step(car);n+=1;}assert_eq!(b.outcome,"PASSE TERMINÉE");assert!(b.samples.len()>100);assert!(b.samples.windows(2).all(|w|w[0].rpm<w[1].rpm));let peak=|hp|b.samples.iter().map(|s|if hp{s.hp}else{s.nm}).fold(0.,f64::max);let peaks=(peak(true),peak(false));let mut coast=0;while b.phase!=Phase::Idle&&coast<12000{b.step(car);coast+=1;}assert_eq!(b.phase,Phase::Idle);assert_eq!(b.rpm,car.idle);(n,coast,peaks,b.samples)};
        let a=run();let b=run();assert_eq!(a,b);eprintln!("Physical dyno sweep ticks={} coast={} peaks={:?} samples={}",a.0,a.1,a.2,a.3.len());assert!(save.events.is_empty());
    }
    #[test]fn bought_intercooler_cools_live_dyno_without_saving_test_heat(){
        let save:Save=serde_json::from_str(include_str!("../tests/fixtures/cooling-boosted.json")).unwrap();assert!(save.restore());
        let snapshot=save.events.clone();
        let run=||{let car=Car::read();let mut bench=Bench::new(car);bench.start();for _ in 0..7200{if bench.phase!=Phase::Pull{break}bench.step(car);}assert!(!bench.samples.is_empty());(bench.peak,bench.min_fuel)};
        let (cooled,_)=run();
        // Remove the upgrade using the real spare from this journal.
        let mut stock=save.clone();
        let id=(0..status(100)).find(|&i|de_f_status(102,i)==23).map(|i|de_f_status(101,i)).unwrap();
        assert!(stock.action(27,id));assert_eq!(de_f_status(105,7),23);
        let (original,_)=run();
        assert!(cooled.intake+3.<original.intake);
        assert_eq!(save.events,snapshot);assert!(save.restore());assert_eq!(de_f_status(105,7),24);
    }
    #[test]fn nitrous_dyno_uses_actual_fuel_and_reserve_without_changing_save(){
        let mut save=Save::new("Dyno nitrous".into(),100,0,3);assert!(save.restore());
        while status(18)<700{assert!(save.action(5,0));}
        for op in [45,53,57,58,63,64,65,66,67]{assert!(save.action(op,0));}
        for part in [14,17,144]{
            assert!(save.action(28,part));assert!(save.action(11,0));assert!(save.action(11,0));
            let id=(0..status(100)).find(|&i|de_f_status(102,i)==part).map(|i|de_f_status(101,i)).unwrap();
            assert!(save.action(39,id));assert!(save.action(50,0));
        }
        assert!(save.action(69,0));assert!(save.action(68,0));let snapshot=save.events.clone();let reserve=status(254);let cash=status(18);let rank=status(137);
        let car=Car::read();let run=|wet,kind|{let mut b=Bench::with_kind(car,kind);b.nitrous=wet;b.start();
            for _ in 0..7200{if b.phase!=Phase::Pull{break}b.step(car);}
            assert_eq!(b.outcome,"PASSE TERMINÉE");(recorded_peak(&b.samples,true).unwrap(),b.nitrous_used,b.min_fuel,b.peak)};
        let dry=run(false,BenchType::Roller);let wet=run(true,BenchType::Roller);let hub=run(true,BenchType::Hub);
        assert_eq!(dry.1,0.);assert!(wet.1>0.&&wet.1<=car.boost_control.remaining_kg);
        assert!(wet.0>dry.0);assert!((hub.0-wet.0).abs()<0.001);
        eprintln!("DYN0 dry={:.2} hp wet={:.2} hp simulated={:.4} kg",dry.0,wet.0,wet.1);
        assert_eq!(status(254),reserve);assert_eq!(status(18),cash);assert_eq!(status(137),rank);assert_eq!(save.events,snapshot);
        assert!(save.restore());assert_eq!(status(254),reserve);
    }
    #[test]fn coolant_service_hardware_changes_read_only_bench_heat(){
        let mut save=Save::new("Dyno service".into(),100,0,3);assert!(save.restore());
        while status(18)<600{assert!(save.action(5,0));}
        for op in [45,53,57,58,63,64,65,66]{assert!(save.action(op,0));}
        let run=||{let car=Car::read();let mut b=Bench::new(car);b.heat.coolant=105.;b.heat.oil=125.;b.start();for _ in 0..7200{if b.phase!=Phase::Pull{break}b.step(car);}b.heat};
        let stock=run();
        for part in [120,125,129]{
            assert!(save.action(28,part));assert!(save.action(11,0));assert!(save.action(11,0));
            let id=(0..status(100)).find(|&i|de_f_status(102,i)==part).map(|i|de_f_status(101,i)).unwrap();
            assert!(save.action(39,id));assert!(save.action(50,0));
        }
        let installed=Car::read().service;assert!(installed.water_flow>1.25);let upgraded=run();
        assert!(upgraded.coolant<stock.coolant);
    }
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
        for x in [-2.,0.,2.]{let near=project3(x,-1.,0.);let far=project3(x,-0.52,0.);
            assert!(far.1<near.1);assert!((far.0-960.).abs()<=(near.0-960.).abs());
            assert!(near.1-far.1<30.); // approved short drum, not a long belt
        }
    }
    #[test]fn hub_runs_direct_at_equivalent_ideal_load(){
        let save=Save::new("Dyno hub".into(),450,1,0);assert!(save.restore());let car=Car::read();
        let mut roller=Bench::new(car);let mut hub=Bench::with_kind(car,BenchType::Hub);
        roller.start();hub.start();
        for _ in 0..12000{roller.step(car);hub.step(car);
            assert!((roller.travel-hub.travel).abs()<0.00001);
            assert!((roller.rpm-hub.rpm).abs()<0.00001);
            assert!((roller.hp-hub.hp).abs()<0.00001);
            if roller.phase==Phase::Idle&&hub.phase==Phase::Idle{break;}
        }
        assert_eq!(hub.phase,Phase::Idle);assert!(hub.samples.len()>100);assert!(save.events.is_empty());
        assert_eq!(BenchType::Hub.ratio(),1.);
    }
    #[test]fn rolling_contact_has_equal_surface_velocity(){
        // The car wheel is clockwise on screen (negative world angle),
        // whereas the drums rotate positive in world X/Z. Check both
        // oblique contacts, not just the direction of a horizontal line.
        let v=4.2;
        for n in [[-0.6_f64,-0.8_f64],[0.6,-0.8]]{
            let tire_point=[n[0]*TIRE,n[1]*TIRE];
            let drum_point=[-n[0]*ROLLER,-n[1]*ROLLER];
            let twist=|p:[f64;2],w:f64|[-p[1]*w,p[0]*w];
            let a=twist(tire_point,-v/TIRE);
            let b=twist(drum_point,v/ROLLER);
            assert!((a[0]-b[0]).abs()<1e-12&&(a[1]-b[1]).abs()<1e-12);
        }
        assert!(roller_angle(0.01)>0.);
        let (a,b)=(project3(0.1,NEAR_Y,0.),project3(0.1*0.2_f64.cos(),NEAR_Y,0.1*0.2_f64.sin()));
        assert!(b.1<a.1); // positive world rotation is counter-clockwise on screen
    }
    #[test]fn approved_camera_zoom_keeps_rig_and_tethers_inside_viewport(){
        let viewport=Rect::from_min_size(Pos2::ZERO,vec2(1100.,650.));
        let rig=Rig::fit(&Geometry::civic()).unwrap();let scene=scene_camera(viewport,rig);
        assert!((scene.width()/viewport.width()-1.10).abs()<0.0001);
        assert!((scene.width()/scene.height()-1920./1080.).abs()<0.0001);
        let to_screen=|x:f64,y:f64|scene.min+vec2(x as f32/1920.*scene.width(),y as f32/1080.*scene.height());
        for side in 0..2{for (x,y) in strap_points(rig,side,-0.02,-4.){assert!(viewport.contains(to_screen(x,y)));}}
        assert!(viewport.contains(to_screen(rig.x,rig.y)));
        assert!(viewport.contains(to_screen(rig.x+rig.w,rig.y+rig.h)));
    }
    #[test]fn all_roster_dyno_geometry_matches_source_and_drivetrain(){
        for id in std::iter::once(1u32).chain(8..=71){
            let g=Geometry::active(id);let rig=Rig::fit(&g).unwrap_or_else(||panic!("invalid dyno fit for model {id}"));
            let m=drag_engine::vehicle_platform::ModelId::from_id(id as u16).unwrap().model();
            let driven=match m.drive{drag_engine::driveline::DriveLayout::Front=>[false,true],drag_engine::driveline::DriveLayout::Rear=>[true,false],drag_engine::driveline::DriveLayout::AllWheel=>[true,true]};
            assert_eq!(g.driven_axles,driven,"model {id}");
            for i in 0..2{let a=rig.axles[i];assert_eq!(a.drums.is_some(),driven[i]);assert!(a.x.is_finite()&&a.y.is_finite()&&a.r>0.);
                assert!((a.metres-m.tire_radius_m as f64).abs()<0.0001,"model {id}");
                if let Some(drums)=a.drums{for d in drums{assert!(((d.x-a.x).hypot(d.y-a.y)-(d.r+a.r)).abs()<1e-8);}}
            }
            // At fixed pitch the sprung attachment must translate by the
            // same pixel amount as the renderer's normalized heave.
            let before=strap_points(rig,0,0.,0.);let after=strap_points(rig,0,0.,-5.);
            assert!((after[8].1-before[8].1+5.*rig.w/rig.pixel_width*rig.heave_factor).abs()<1e-7,"model {id}");
        }
    }
    #[test]fn geometry_handles_fwd_rwd_awd(){for mode in [[false,true],[true,false],[true,true]]{let mut g=Geometry::civic();g.driven_axles=mode;let rig=Rig::fit(&g).unwrap();for(i,a)in rig.axles.into_iter().enumerate(){assert_eq!(a.drums.is_some(),mode[i]);if let Some(drums)=a.drums{for d in drums{assert!(((d.x-a.x).hypot(d.y-a.y)-(d.r+a.r)).abs()<1e-8);}}}let angles=rig.angles(1.0);for i in 0..2{assert_eq!(angles[i]!=0.,mode[i]);}}}
}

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
    let (from,to)=if side==0{(rig.x-33.,rig.x+rig.w*0.12)}else{(rig.x+rig.w+33.,rig.x+rig.w*0.88)};
    let start=(from,523.);
    let neutral=(to,rig.y+rig.h*0.78);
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
                let left=drums[0].x-drums[0].r-12.;let right=drums[1].x+drums[1].r+24.;let top=drums[0].y-drums[0].r-14.;
                p.add(Shape::convex_polygon(vec![pt(left+17.,top),pt(right,top),pt(right+8.,529.),pt(left-12.,529.)],Color32::from_rgb(32,45,49),Stroke::new(sl.scale*1.6,Color32::from_rgb(127,145,148))));
                let clip=p.with_clip_rect(rect(left-12.,top,right-left+20.,529.-top));
                for d in drums{
                    let r=f(d.r)*sl.scale;let c=pt(d.x-d.r*0.075,d.y+d.r*0.08);let far=pt(d.x+d.r*0.145,d.y-d.r*0.13);
                    clip.circle_filled(far,r,Color32::from_rgb(97,118,126));clip.circle_filled(c,r,Color32::from_rgb(62,84,96));clip.circle_stroke(c,r,Stroke::new(sl.scale*1.7,Color32::from_rgb(37,54,62)));clip.circle_filled(c,r*0.76,Color32::from_rgb(52,73,80));clip.circle_stroke(c,r*0.76,Stroke::new(sl.scale*1.2,Color32::from_rgb(119,138,141)));
                    for k in 0..12{let a=roller+k as f64*TAU/12.;if a.sin()< -0.09{let off=vec2(a.cos()as f32,a.sin()as f32)*r;clip.line_segment([c+off,far+off],Stroke::new(sl.scale*1.5,Color32::from_rgb(53,72,83)));}}
                    for k in [0.,TAU/4.,TAU/2.]{let a=roller+k;let dir=vec2(a.cos()as f32,a.sin()as f32);clip.line_segment([c+dir*r*0.35,c+dir*r*0.6],Stroke::new(sl.scale*2.,Color32::from_rgb(179,197,204)));}
                    let u=d.r/(axle.r+d.r);let contact=pt(d.x+(axle.x-d.x)*u,d.y+(axle.y-d.y)*u+3.);art.shadow(&clip,Rect::from_center_size(contact,vec2(r*1.06,r*0.58)));
                }
            }else{art.shadow(p,rect(axle.x-axle.r*0.44,axle.y+axle.r-4.,axle.r*0.88,8.));}
        }
        for side in 0..2{
            let tether=strap_points(rig,side,self.bench.pitch,self.bench.heave);
            let (from,_)=tether[0];
            p.rect_filled(rect(from-9.,522.,18.,7.),0.,Color32::from_rgb(37,50,58));
            p.circle_stroke(pt(from,523.),3.*sl.scale,Stroke::new(sl.scale*1.5,Color32::from_rgb(129,145,150)));
            let points=tether.map(|(x,y)|pt(x,y));
            p.add(Shape::line(points.to_vec(),Stroke::new(sl.scale*8.,Color32::from_rgb(29,32,33))));
            p.add(Shape::line(points.to_vec(),Stroke::new(sl.scale*4.,Color32::from_rgb(190,157,97))));
        }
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
        let value=|hp:bool|{if view.bench.phase==Phase::Pull{if hp{view.bench.hp}else{view.bench.nm}}else{view.bench.samples.iter().map(|s|if hp{s.hp}else{s.nm}).fold(0.,f64::max)}};
        let (torque_scale,torque_unit)=self.units.torque();let (power_scale,power_unit)=self.units.power();let rows=[("Régime",if view.car.engine{measurement(view.bench.rpm,"tr/min")}else{"—".into()}),("Charge",if view.car.engine{measurement(view.bench.load*100.,"%")}else{"—".into()}),("Puissance aux roues",if view.bench.samples.is_empty()&&view.bench.phase==Phase::Idle{"—".into()}else{measurement(value(true)*power_scale,power_unit)}),("Couple équiv. moteur",if view.bench.samples.is_empty()&&view.bench.phase==Phase::Idle{"—".into()}else{measurement(value(false)*torque_scale,torque_unit)})];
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
            assert_eq!(rest,strap_points(rig,side,0.,0.));
            let pull=strap_points(rig,side,-0.02,-4.);
            assert_eq!(rest[0],pull[0]);assert_ne!(rest[8],pull[8]);
            assert!(pull.iter().all(|(x,y)|x.is_finite()&&y.is_finite()));
            assert!(rest[4].1>(rest[0].1+rest[8].1)/2.);
        }
    }
    #[test]fn geometry_handles_fwd_rwd_awd(){for mode in [[false,true],[true,false],[true,true]]{let mut g=Geometry::civic();g.driven_axles=mode;let rig=Rig::fit(&g).unwrap();for(i,a)in rig.axles.into_iter().enumerate(){assert_eq!(a.drums.is_some(),mode[i]);if let Some(drums)=a.drums{for d in drums{assert!(((d.x-a.x).hypot(d.y-a.y)-(d.r+a.r)).abs()<1e-8);}}}let angles=rig.angles(1.0);for i in 0..2{assert_eq!(angles[i]!=0.,mode[i]);}}}
}

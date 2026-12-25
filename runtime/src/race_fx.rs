//! Presentation-only race effects ported from the legacy renderer. No values
//! feed into race ticks, ranking, wear, or physics.
use super::*;
pub const RADIUS:f64=0.285;
#[derive(Clone,Copy,Debug,Default)]pub struct Suspension {speed:Option<f64>,accel:f64,pitch:f64,pitch_rate:f64,heave:f64,heave_rate:f64,pub spin:f64}
#[derive(Clone,Copy,Debug,Default)]pub struct Pose{pub pitch:f32,pub heave:f32,pub angles:[f32;2]}
impl Suspension {
    pub fn advance(&mut self,speed:f64,slip:f64,dt:f64){
        if !speed.is_finite()||!dt.is_finite()||dt<=0.{return}
        let dt=dt.min(1./60.);let speed=speed.clamp(0.,150.);
        let measured=self.speed.map_or(0.,|prev|((speed-prev)/dt).clamp(-12.,12.));self.speed=Some(speed);
        self.accel+=(measured-self.accel)*-(-dt*15.).exp_m1();
        let pt=(-self.accel*0.0027).clamp(-0.023,0.023);let ht=(-self.accel*0.28).clamp(-2.5,2.5);
        self.pitch_rate+=(94.*(pt-self.pitch)-14.*self.pitch_rate)*dt;
        self.heave_rate+=(118.*(ht-self.heave)-15.*self.heave_rate)*dt;
        self.pitch+=self.pitch_rate*dt;self.heave+=self.heave_rate*dt;
        if self.accel.abs()<0.003&&self.pitch.abs()<0.00008&&self.pitch_rate.abs()<0.001&&self.heave.abs()<0.025&&self.heave_rate.abs()<0.2{self.pitch=0.;self.pitch_rate=0.;self.heave=0.;self.heave_rate=0.;}
        if slip.is_finite(){self.spin+=slip.clamp(0.,1.)*(5.+speed.min(20.)*0.6)*dt;}
    }
    pub fn pose(&self,travel:f64)->Pose{
        let angle=|travel:f64|((travel/(RADIUS*std::f64::consts::TAU)*96.).round().rem_euclid(96.)*std::f64::consts::TAU/96.) as f32;
        // EK manifest is [rear, front], front is driven.
        Pose{pitch:self.pitch as f32,heave:self.heave as f32,angles:[angle(travel),angle(travel+self.spin)]}
    }
}
#[derive(Clone)]struct Trace{time:[f64;403],metres:usize,pos:f64,elapsed:f64}
impl Default for Trace{fn default()->Self{Self{time:[0.;403],metres:0,pos:0.,elapsed:0.}}}
impl Trace{
    fn record(&mut self,position:f64,elapsed:f64){
        let jump=position-self.pos;
        if jump>0.{for m in self.metres+1..=(position.floor().min(402.)as usize){self.time[m]=self.elapsed+(elapsed-self.elapsed)*(m as f64-self.pos)/jump;self.metres=m;}}
        self.pos=position;self.elapsed=elapsed;
    }
}
#[derive(Default)]pub struct Gap{traces:[Trace;2]}
impl Gap{
    pub fn record(&mut self,player:f64,rival:f64,elapsed:f64){self.traces[0].record(player,elapsed);self.traces[1].record(rival,elapsed);}
    pub fn delta(&self)->Option<f64>{let m=self.traces[0].metres.min(self.traces[1].metres);(m>0).then(||self.traces[0].time[m]-self.traces[1].time[m])}
    pub fn format(delta:Option<f64>)->String{
        match delta {None=>"—".into(),Some(d)=>{let n=(d.abs()*10.).round()/10.;let sign=if n==0.{""}else if d<0.{"−"}else{"+"};format!("{sign}{n:.1} s").replace(".",",")}}
    }
}
// Tire haze is a world-space, non-emissive effect. The old radial white
// sprites produced a chain of bright beads when several births fell on one
// slow render frame. Distribute those births along the contact's motion,
// then expand and lift irregular translucent wisps as they age.
const MAX_PUFFS:usize=96;
#[derive(Clone,Copy,Debug)]
struct Puff{x:f32,y:f32,age:f32,life:f32,size:f32,dx:f32,dy:f32,density:f32,phase:f32,stretch:f32}
impl Puff{
    fn advance(&mut self,dt:f32){self.age+=dt;self.x+=self.dx*dt;self.y+=self.dy*dt;}
    fn envelope(&self)->f32{
        let t=(self.age/self.life).clamp(0.,1.);
        // Smooth birth and dissipation; no full-opacity flash.
        let rise=(t/0.15).clamp(0.,1.);let fall=1.-t;
        self.density*rise*fall
    }
    fn mesh(&self,l:Layout)->Mesh{
        let t=(self.age/self.life).clamp(0.,1.);
        let size=self.size*(0.66+1.85*t.sqrt());
        let height=size*(0.80+0.42*t);
        let center=l.pos(self.x+(self.phase+t*3.).sin()*size*0.12,self.y-height*0.80+(self.phase*2.+t*4.).sin()*size*0.18);
        let alpha=self.envelope();
        let color=|strength:f32,shade:f32|{
            // Explicit unmultiplied colour (not an additive white tint).
            // The grey-blue palette belongs to the road/art lighting.
            let value=(158.+shade).clamp(144.,177.);
            let a=(alpha*strength).clamp(0.,1.);
            // The egui colour path blends gamma-space premultiplied
            // vertices. Premultiply in that space to avoid luminous haze.
            let coverage=0.70*a+0.30*a.sqrt();
            Color32::from_rgba_premultiplied((value*coverage).round() as u8,((value+5.)*coverage).round() as u8,((value+8.)*coverage).round() as u8,(255.*a).round() as u8)
        };
        const N:u32=16;
        let mut m=Mesh::default();
        m.colored_vertex(center,color(1.,3.));
        for (radius,strength) in [(0.46,0.76),(0.76,0.30),(1.,0.)]{
            for i in 0..N{
                let theta=i as f32/N as f32*std::f32::consts::TAU;
                let r=1.+0.14*(theta*3.+self.phase+t*1.7).sin()+0.10*(theta*5.-self.phase+t).cos();
                let x=theta.cos()*size*self.stretch*r*radius;
                let y=theta.sin()*height*r*radius;
                m.colored_vertex(center+vec2(x,y)*l.scale,color(strength,-theta.sin()*11.));
            }
        }
        for i in 0..N{
            let j=(i+1)%N;
            m.add_triangle(0,1+i,1+j);
            for ring in 0..2{
                let a=1+ring*N+i;let b=1+ring*N+j;
                let c=a+N;let d=b+N;
                m.add_triangle(a,c,b);m.add_triangle(b,c,d);
            }
        }
        m
    }
}
pub struct Smoke{puffs:Vec<Puff>,clock:f32,seed:u32,last_cam:Option<f32>}
impl Default for Smoke{fn default()->Self{Self{puffs:Vec::with_capacity(MAX_PUFFS),clock:0.,seed:137,last_cam:None}}}
impl Smoke{
    fn random(&mut self)->f32{self.seed=self.seed.wrapping_mul(1664525).wrapping_add(1013904223);(f64::from(self.seed)/4294967296.)as f32}
    // Coordinates in the shared 1920x1080 race world. The sprite manifest
    // owns the tire-contact placement; front and rear never share an emitter.
    pub fn contact(left:f32,top:f32,width:f32,height:f32,rear:bool)->Pos2{
        pos2(left+width*if rear{156./963.}else{774./963.},top+height*if rear{345./357.}else{347./357.})
    }
    pub fn advance(&mut self,active:bool,slip:f32,dt:f32,camera:f32,contact:Pos2,width:f32){
        if !dt.is_finite()||!camera.is_finite()||!slip.is_finite()||!width.is_finite(){return}
        let previous=self.last_cam.replace(camera).unwrap_or(camera);
        let moved=(camera-previous)*124.;
        // A restored/teleported race must not leave a screen-spanning smear.
        if moved.abs()>1920.{self.puffs.clear();self.clock=0.;}
        let moved=if moved.abs()>1920.{0.}else{moved};
        let dt=dt.clamp(0.,0.10);
        for q in &mut self.puffs{q.x-=moved;q.advance(dt);}
        self.puffs.retain(|p|p.age<p.life&&p.x>-220.&&p.x<2140.);
        // Normal elastic tire slip is not a burnout. Strong physical slip
        // at the contact increases the density, never the underlying grip.
        let strength=if active{((slip.abs()-0.12)/0.78).clamp(0.,1.)}else{0.};
        if strength<=0.||dt<=0.{if strength<=0.{self.clock=0.;}return}
        let rate=24.+76.*strength;
        let before=self.clock;
        let total=before+dt*rate;
        let births=total.floor() as usize;
        self.clock=total-births as f32;
        for i in 0..births{
            if self.puffs.len()>=MAX_PUFFS{break}
            let remaining=(dt-(i as f32+1.-before)/rate).clamp(0.,dt);
            // Earlier births were at an earlier road position, even if all
            // render ticks arrived together. The camera follows the car;
            // emitted smoke stays attached to the asphalt, not the sprite.
            let jitter=self.random()-0.5;
            let life=0.64+self.random()*0.35;
            let size=width*(0.019+self.random()*0.017);
            let dx=-20.-self.random()*44.;
            let dy=-37.-self.random()*87.;
            let phase=self.random()*std::f32::consts::TAU;
            let stretch=1.0+self.random()*0.48;
            let density=(0.05+strength*0.15)*(0.72+self.random()*0.28);
            let mut q=Puff{x:contact.x-moved*remaining/dt+jitter*size*0.8,y:contact.y-1.,age:0.,life,size,dx,dy,density,phase,stretch};
            q.advance(remaining);self.puffs.push(q);
        }
    }
    pub fn render(&mut self,p:&Painter,l:Layout,active:bool,slip:f32,dt:f32,camera:f32,near:Rect){
        self.render_axle(p,l,active,slip,dt,camera,near,false);
    }
    pub fn render_axle(&mut self,p:&Painter,l:Layout,active:bool,slip:f32,dt:f32,camera:f32,near:Rect,rear:bool){
        let width=near.width()/l.scale;
        let contact=Self::contact((near.left()-l.origin.x)/l.scale,(near.top()-l.origin.y)/l.scale,width,near.height()/l.scale,rear);
        self.render_contact(p,l,active,slip,dt,camera,contact,width);
    }
    pub fn render_contact(&mut self,p:&Painter,l:Layout,active:bool,slip:f32,dt:f32,camera:f32,contact:Pos2,width:f32){
        self.advance(active,slip,dt,camera,contact,width);
        for q in &self.puffs{
            if q.envelope()>0.002{p.add(Shape::mesh(q.mesh(l)));}
        }
    }
}
// Original seven-segment LED board: actual segment polygons, not glyphs.
const SEGMENTS:[&str;10]=["abcdef","bc","abdeg","abcdg","bcfg","acdfg","acdefg","abc","abcdefg","abcdfg"];
const PATHS:[&[(f32,f32)];7]=[
    &[(4.,1.),(16.,1.),(18.,3.),(16.,5.),(4.,5.),(2.,3.)],
    &[(17.,6.),(19.,4.),(19.,15.),(17.,17.),(15.,15.),(15.,8.)],
    &[(17.,21.),(19.,19.),(19.,30.),(17.,32.),(15.,30.),(15.,23.)],
    &[(4.,31.),(16.,31.),(18.,33.),(16.,35.),(4.,35.),(2.,33.)],
    &[(2.,19.),(4.,21.),(4.,30.),(2.,32.),(0.,30.),(0.,21.)],
    &[(2.,4.),(4.,6.),(4.,15.),(2.,17.),(0.,15.),(0.,6.)],
    &[(4.,16.),(16.,16.),(18.,18.),(16.,20.),(4.,20.),(2.,18.)],
];
pub fn digits(p:&Painter,l:Layout,x:f32,y:f32,text:&str,scale:f32,lit:Color32){
    let mut at=x;
    for ch in text.chars(){
        if ch=='.'{p.rect_filled(l.rect(at+scale,y+30.*scale,4.*scale,5.*scale),0.,lit);at+=8.*scale;continue}
        let mask=ch.to_digit(10).map(|i|SEGMENTS[i as usize]).unwrap_or(if ch=='-'{"g"}else{""});
        for (i,path) in PATHS.iter().enumerate(){
            let on=mask.contains((b'a'+i as u8)as char);p.add(Shape::convex_polygon(path.iter().map(|&(px,py)|l.pos(at+px*scale,y+py*scale)).collect(),if on{lit}else{Color32::from_rgb(48,29,24)},Stroke::NONE));
        }
        at+=22.*scale;
    }
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn suspension_and_axles_are_independent(){
        let mut s=Suspension::default();s.advance(0.,0.,1./120.);
        for i in 1..=120{s.advance(i as f64/40.,0.8,1./120.);}
        let p=s.pose(12.);assert!(p.pitch<0.);assert_ne!(p.angles[0],p.angles[1]);assert!(s.spin>0.);
        for _ in 0..1200{s.advance(3.,0.,1./120.);}assert_eq!(s.pose(12.).pitch,0.);
    }
    #[test]fn gap_exact_crossing_interpolation(){let mut g=Gap::default();g.record(2.,1.,1.);g.record(4.,2.,2.);assert_eq!(g.delta(),Some(-1.));assert_eq!(Gap::format(g.delta()),"−1,0 s");}
    #[test]fn smoke_follows_contacts_and_dissipates(){
        let mut s=Smoke::default();
        let f=Smoke::contact(382.,514.,539.,200.,false);
        let r=Smoke::contact(382.,514.,539.,200.,true);
        assert!(f.x>r.x+300.);assert!((f.y-r.y).abs()<2.);
        for i in 0..60{s.advance(true,0.08,1./60.,i as f32/60.,f,539.);}
        assert!(s.puffs.is_empty(),"ordinary rolling slip is not smoke");
        for i in 60..95{s.advance(true,0.9,1./60.,1.+(i-60)as f32/60.*10.,f,539.);}
        assert!(s.puffs.len()>25&&s.puffs.len()<=MAX_PUFFS);
        let x_min=s.puffs.iter().map(|q|q.x).fold(f32::INFINITY,f32::min);
        let x_max=s.puffs.iter().map(|q|q.x).fold(f32::NEG_INFINITY,f32::max);
        assert!(x_max-x_min>250.,"new emissions stay with the road, not with the car");
        assert!(s.puffs.iter().all(|q|q.envelope()<=0.28&&q.y<=f.y));
        let before=s.puffs.len();s.advance(false,1.,1./60.,7.,f,539.);
        assert!(s.puffs.len()>0&&s.puffs.len()<=before,"lift-off lets existing haze fade");
        for i in 1..=70{s.advance(false,0.,1./60.,7.+i as f32/60.,f,539.);}
        assert!(s.puffs.is_empty());
    }
    #[test]fn smoke_births_are_distributed_during_slow_frames(){
        let f=pos2(790.,710.);let mut s=Smoke::default();
        s.advance(true,0.,0.01,0.,f,539.);
        s.advance(true,1.,0.05,0.5,f,539.);
        assert!(s.puffs.len()>=5);
        let oldest=s.puffs.first().unwrap();let latest=s.puffs.last().unwrap();
        assert!(oldest.x<latest.x-35.&&oldest.age>latest.age);
        let mesh=oldest.mesh(Layout::uniform(Pos2::ZERO,1.));
        assert_eq!(mesh.vertices.len(),49);
        assert!(mesh.vertices.iter().all(|v|v.pos.x.is_finite()&&v.pos.y.is_finite()&&v.color.a()<75));
        assert!(mesh.vertices.iter().any(|v|v.color.a()==0));
    }
}

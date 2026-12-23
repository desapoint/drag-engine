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
#[derive(Clone,Copy)]struct Puff{x:f32,y:f32,age:f32,life:f32,size:f32,dx:f32,dy:f32,alpha:f32}
pub struct Smoke{puffs:Vec<Puff>,clock:f32,seed:u32,last_cam:Option<f32>}
impl Default for Smoke{fn default()->Self{Self{puffs:Vec::with_capacity(65),clock:0.,seed:137,last_cam:None}}}
impl Smoke{
    fn random(&mut self)->f32{self.seed=self.seed.wrapping_mul(1664525).wrapping_add(1013904223);(f64::from(self.seed)/4294967296.)as f32}
    pub fn render(&mut self,p:&Painter,l:Layout,texture:&TextureHandle,active:bool,slip:f32,dt:f32,camera:f32,near:Rect){self.render_axle(p,l,texture,active,slip,dt,camera,near,false);}
    pub fn render_axle(&mut self,p:&Painter,l:Layout,texture:&TextureHandle,active:bool,slip:f32,dt:f32,camera:f32,near:Rect,rear:bool){
        let prev=self.last_cam.replace(camera).unwrap_or(camera);let moved=(camera-prev)*124.;
        if !active{self.puffs.clear();self.clock=0.;return}
        let dt=dt.clamp(0.,0.05);for q in &mut self.puffs{q.x-=moved;q.age+=dt;q.x+=q.dx*dt;q.y+=q.dy*dt;}
        self.puffs.retain(|p|p.age<p.life);
        self.clock+=dt*slip.clamp(0.,1.)*70.;
        while self.clock>=1.&&self.puffs.len()<65{self.clock-=1.;let life=0.38+self.random()*0.42;let dx=(-6.-self.random()*13.)*2.;let dy=(-6.-self.random()*12.)*2.;
            // Exact front contact: manifest axle x=774,y=269,r=78.
            let x=(near.left()-l.origin.x)/l.scale+near.width()/l.scale*if rear{156./963.}else{774./963.};
            let y=(near.top()-l.origin.y)/l.scale+near.height()/l.scale*if rear{345./357.}else{347./357.};
            self.puffs.push(Puff{x,y,age:0.,life,size:6.+near.width()/l.scale*0.028,dx,dy,alpha:0.22+slip*0.38});
        }
        self.clock=self.clock.min(1.);
        for q in &self.puffs{let ease=q.age/q.life;let r=q.size*(1.+ease*2.);let rect=Rect::from_center_size(l.pos(q.x,q.y),Vec2::splat(r*2.*l.scale));p.image(texture.id(),rect,Rect::from_min_max(Pos2::ZERO,Pos2::new(1.,1.)),Color32::from_white_alpha((q.alpha*(1.-ease).max(0.)*255.)as u8));}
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
}

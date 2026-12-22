//! Deterministic straight-line runoff in SI units. Temperatures are normalized
//! gameplay indices; speeds, metres and times are real units, not OEM estimates.
pub const DT: f32=1./120.;
pub const SAMPLE_EVERY:u32=4;
pub const BOARD:f32=198.;
pub const fn pavement(tier:u32)->f32 {if tier<=1{400.}else if tier==2{600.}else{800.}}
#[derive(Clone,Copy,Default,Debug,PartialEq)]
pub struct Thermal { pub rotor:f32, pub fluid:f32 }
impl Thermal {
    pub fn cool(&mut self,factor:f32) {self.rotor*=factor;self.fluid*=factor.sqrt();}
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Hardware {
    pub grip:f32,pub health:f32,pub fluid_health:f32,pub bite:f32,pub fade:f32,pub cooling:f32,
    pub wear:u8,
}
#[derive(Clone,Copy,Default,Debug,PartialEq)]
pub struct Sample {pub x:f32,pub v:f32}
#[derive(Clone,Default,Debug,PartialEq)]
pub struct Runoff {
    pub samples:Vec<Sample>,pub paved:f32,pub thermal:Thermal,pub entry:f32,pub wear:u8,
    pub tires:u8,pub chassis:u8,pub hot:bool,pub boil:bool,pub missed:bool,
}
#[derive(Clone,Copy)]
struct Car {x:f32,v:f32,b:f32,time:f32,thermal:Thermal,entry:f32, peak:f32,boil:bool,work:f32,heat_dose:f32}
#[derive(Clone,Copy)]
struct Plan {coast:f32,service:f32,grip:f32,hardware:f32,paved:f32,fade:f32,cooling:f32,boil_at:f32}
impl Car {
    fn new(v:f32,thermal:Thermal)->Self {Self{x:0.,v,b:0.,time:0.,thermal,entry:0.,peak:thermal.rotor,boil:false,work:0.,heat_dose:0.}}
    fn step(&mut self,p:Plan) {
        let mut left=DT;
        while self.v>0. && left>1e-7 {
            let gravel=self.x>=p.paved;
            let boil=((self.thermal.fluid-p.boil_at)/0.4).clamp(0.,0.7);
            self.boil |= boil>0.03;
            let fade=1.-p.fade*((self.thermal.rotor-0.32)/0.67).clamp(0.,1.);
            let grip=if gravel{p.grip*0.52}else{p.grip};
            let limit=grip.min(p.hardware*fade*(1.-boil));
            let demand=if self.time<p.coast{0.}else{p.service.min(limit).min((10.4*self.v).sqrt())};
            self.b=(self.b+(demand-self.b).clamp(-5.2*left,3.8*left)).min(limit);
            let resistance=if gravel{3.15+0.021*self.v}else{0.075};
            let decel=resistance+0.00045*self.v*self.v+self.b;
            let mut used=left.min(self.v/decel);
            let mut hit=false;
            if !gravel && (self.v-0.5*decel*used)*used>=p.paved-self.x {
                let remaining=p.paved-self.x;
                used=2.*remaining/(self.v+(self.v*self.v-2.*decel*remaining).max(0.).sqrt());
                hit=true;
            }
            let next=(self.v-decel*used).max(0.);
            let distance=(self.v+next)*0.5*used;
            self.work+=self.b*distance;
            self.thermal.rotor=(self.thermal.rotor+self.b*distance/2050.-
                used*self.thermal.rotor*(0.06+self.v*0.0013)*p.cooling).max(0.);
            self.thermal.fluid=(self.thermal.fluid+used*(0.18*(self.thermal.rotor-self.thermal.fluid)-0.024*self.thermal.fluid*p.cooling)).max(0.);
            self.peak=self.peak.max(self.thermal.rotor);
            self.heat_dose+=used*(self.thermal.rotor-0.58).max(0.);
            self.x+=distance;
            if hit{self.x=p.paved;self.entry=next;}
            self.time+=used;
            left-=used;
            self.v=next;
            if !hit && self.v<1e-5 {self.v=0.;}
        }
    }
}
pub fn simulate(v:f32, thermal:Thermal,h:Hardware,paved:f32)->Runoff{
    let mut car=Car::new(v,thermal);
    if !(v>0.){return Runoff{samples:vec![Sample::default()],paved,thermal,..Runoff::default()};}
    let mut p=Plan{coast:0.,service:0.,grip:9.81*h.grip*0.86,
        hardware:8.5*(0.21+0.79*h.health.clamp(0.,1.))*h.bite,paved,fade:h.fade,cooling:h.cooling,
        boil_at:0.52+0.20*h.fluid_health.clamp(0.,1.)};
    let max=p.grip.min(p.hardware);
    let comfort=max.min(5.3);
    let distance=|coast,service| {
        let mut trial=car;
        // Open pavement while choosing the board target. The actual run below
        // uses the real length, not a target that magically catches the car.
        for _ in 0..14400 {if trial.v==0.{break;}trial.step(Plan{coast,service,paved:f32::INFINITY,..p});}
        trial.x
    };
    let search=|mut lo:f32,mut hi:f32,keep_low:&dyn Fn(f32)->bool| {
        for _ in 0..13 {let mid=(lo+hi)*0.5;if keep_low(mid){lo=mid;}else{hi=mid;}}
        (lo+hi)*0.5
    };
    if distance(0.,comfort)>BOARD {
        p.service=if distance(0.,max)>BOARD{max}else{search(comfort,max,&|x|distance(0.,x)>BOARD)};
    } else {
        p.service=comfort;p.coast=search(0.,18.,&|t|distance(t,comfort)<BOARD);
    }
    let mut samples=vec![Sample{x:0.,v}];
    for i in 1..=14400 {
        car.step(p);
        if i%SAMPLE_EVERY==0 || car.v==0.{samples.push(Sample{x:car.x,v:car.v});}
        if car.v==0.{break;}
    }
    let entry_energy=0.5*car.entry*car.entry; // J/kg, no assumed vehicle mass
    let tires=(entry_energy/23.).round().min(100.) as u8;
    let chassis=((entry_energy-35.).max(0.)/29.).round().min(100.) as u8;
    let wear=((car.work/(0.5*45.*45.))*f32::from(h.wear)+car.heat_dose*2.0).round().min(100.) as u8;
    Runoff{samples,paved,thermal:car.thermal,entry:car.entry,wear,tires,chassis,
        hot:car.peak>=0.49,boil:car.boil,missed:car.x>BOARD+5.}
}

#[cfg(test)]
mod tests {
    use super::*;
    fn standard()->Hardware{Hardware{grip:0.88,health:1.,fluid_health:1.,bite:1.,fade:0.60,cooling:1.,wear:3}}
    #[test]
    fn board_is_not_a_wall_and_arrestor_is_energy_dependent() {
        let cool=Thermal::default();
        let healthy=simulate(43.,cool,standard(),pavement(1));
        assert!((healthy.samples.last().unwrap().x-BOARD).abs()<0.7);
        assert_eq!((healthy.entry,healthy.tires,healthy.chassis),(0.,0,0));
        let weaker=Hardware{health:0.6,..standard()};
        let missed=simulate(58.,cool,weaker,pavement(1));
        assert!(missed.missed && missed.samples.last().unwrap().x<400.);
        assert_eq!((missed.entry,missed.tires,missed.chassis),(0.,0,0));
        let low=simulate(80.,cool,weaker,pavement(1));
        let high=simulate(90.,cool,weaker,pavement(1));
        assert!(low.entry>0.&&high.entry>low.entry);
        assert!(high.tires>low.tires&&high.chassis>low.chassis);
        let end=high.samples.last().unwrap();
        assert!(end.x>400.&&end.v==0.);
        for pair in high.samples.windows(2) {
            assert!(pair[0].x<=pair[1].x&&pair[0].v>=pair[1].v);
            assert!(pair[1].x-pair[0].x<=pair[0].v/30.+0.001);
        }
        let long=simulate(75.,cool,weaker,pavement(2));
        assert_eq!(long.entry,0.);
    }
    #[test]
    fn hot_weak_fluid_softens_brakes_and_energy_wears_them() {
        let h=Hardware{health:0.75,fluid_health:0.35,..standard()};
        let cold=simulate(61.,Thermal::default(),h,400.);
        let hot=simulate(61.,Thermal{rotor:0.92,fluid:0.94},h,400.);
        assert!(hot.hot&&hot.boil);
        assert!(hot.samples.last().unwrap().x>cold.samples.last().unwrap().x);
        assert!(hot.wear>cold.wear);
        assert_eq!(hot,simulate(61.,Thermal{rotor:0.92,fluid:0.94},h,400.));
        let zero=simulate(0.,hot.thermal,h,400.);
        assert_eq!((zero.wear,zero.tires,zero.chassis),(0,0,0));
        assert_eq!(zero.thermal,hot.thermal);
    }
}

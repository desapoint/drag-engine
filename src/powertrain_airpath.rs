//! External intake, exhaust header and downstream exhaust. Relative flow
//! ceilings and resonance are provisional fixtures, not OEM measurements.
use crate::f_garage::RunningPart;
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Hardware {
    pub enabled:bool,
    pub flow:[f32;3],
    pub health:[f32;3],
    pub header:[f32;2],
    pub spool:f32,
    pub inlet_c:f32,
}
impl Hardware {
    pub const LEGACY:Self=Self{enabled:false,flow:[1.2;3],health:[1.;3],header:[1.;2],spool:0.,inlet_c:0.};
    pub fn from_parts(parts:[RunningPart;3],enabled:bool,healthy:bool)->Self{
        let mut h=Self{enabled,..Self::LEGACY};
        let inlet=parts[0].kind as u8;
        let header=parts[1].kind as u8;
        let line=parts[2].kind as u8;
        (h.flow[0],h.inlet_c)=match inlet{104=>(1.23,-4.),105=>(1.40,2.),_=>(1.08,0.)};
        (h.flow[1],h.header,h.spool)=match header{108=>(1.22,[1.045,0.98],-0.025),109=>(1.42,[0.97,1.045],-0.045),_=>(1.12,[1.;2],0.)};
        h.flow[2]=match line{112=>1.24,113=>1.40,_=>1.10};
        h.health=parts.map(|p|if healthy{1.}else{p.health as f32/100.});h
    }
    pub fn nominal_flow(kind:u8)->f32{match kind{103=>1.08,104=>1.23,105=>1.40,107=>1.12,108=>1.22,109=>1.42,111=>1.10,112=>1.24,113=>1.40,_=>0.}}
    pub fn finite(mut self)->Self{
        fn clamp(v:f32,a:f32,b:f32,d:f32)->f32{if v.is_finite(){v.clamp(a,b)}else{d}}
        self.flow=self.flow.map(|v|clamp(v,0.2,2.,1.));
        self.health=self.health.map(|v|clamp(v,0.,1.,1.));
        self.header=self.header.map(|v|clamp(v,0.8,1.2,1.));
        self.spool=clamp(self.spool,-0.1,0.1,0.);
        self.inlet_c=clamp(self.inlet_c,-10.,10.,0.);self
    }
    pub fn header_factor(self,u:f32)->f32{
        if !self.enabled{return 1.}
        let t=((u-0.30)/0.65).clamp(0.,1.);
        self.header[0]+(self.header[1]-self.header[0])*t*t*(3.-2.*t)
    }
    pub fn limit(self,charge:f32,u:f32)->f32{
        if !self.enabled{return charge}
        (0..3).fold(charge,|x,i|x.min((self.flow[i]+0.12*(1.-u).max(0.))*(0.45+0.55*self.health[i])))
    }
    pub fn spool_offset(self)->f32{if self.enabled{self.spool+0.04*(1.-self.health[1])+0.025*(1.-self.health[2])}else{0.}}
    pub fn inlet_delta(self)->f32{if self.enabled{self.inlet_c}else{0.}}
    pub fn wear(self,damage:&mut [f32;3],boost:f32,load:f32,dt:f32){
        if !self.enabled{return}
        let demand=load.clamp(0.,1.)*(1.+boost.max(0.)/14.7);
        for i in 0..3 {
            // Relative endurance, not claiming a pressure drop measurement.
            let excess=(demand/(self.flow[i]*(0.65+0.35*self.health[i])*1.2)-1.).max(0.);
            damage[i]=(damage[i]+(0.002*load+0.14*excess+0.65*excess*excess)*dt).min(100.);
        }
    }
    pub fn broken(self,damage:[f32;3])->bool{self.enabled&&(0..3).any(|i|damage[i]>=100.*self.health[i])}
}
#[cfg(test)]
mod tests {
 use super::*;
 #[test]fn serial_limits_and_health_are_not_free_power(){
  let mut h=Hardware{enabled:true,flow:[1.08,1.4,1.4],..Hardware::LEGACY};
  assert_eq!(h.limit(1.,1.),1.);
  assert_eq!(h.limit(1.3,1.),1.08);
  h.flow[0]=1.4;assert_eq!(h.limit(1.3,1.),1.3);
  h.health[2]=0.4;assert!(h.limit(1.3,1.)<1.);
  let mut d=[0.;3];h.wear(&mut d,15.,1.,10.);assert!(d[2]>d[0]);
 }
}

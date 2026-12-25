//! Turbo pressure-control hardware and consumable nitrous assist. Calibrated
//! game fixtures; the nitrous fraction augments oxygen demand, not boost PSI.
use crate::f_garage::RunningPart;
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Hardware{
 pub enabled:bool,pub health:[f32;3],pub wastegate_psi:f32,pub relief_tau:f32,pub flutter:bool,pub external_gate:bool,pub atmospheric_bov:bool,
 pub shot:f32,pub bottle_kg:f32,pub remaining_kg:f32,pub automatic:bool,
}
impl Hardware{
 pub const LEGACY:Self=Self{enabled:false,health:[1.;3],wastegate_psi:9.,relief_tau:0.16,flutter:false,external_gate:false,atmospheric_bov:false,shot:0.,bottle_kg:0.,remaining_kg:0.,automatic:true};
 pub fn from_parts(p:[RunningPart;3],enabled:bool,healthy:bool,remaining:f32,automatic:bool)->Self{
  let mut h=Self{enabled,automatic,..Self::LEGACY};
  h.health=p.map(|p|if healthy{1.}else{p.health as f32/100.});
  h.wastegate_psi=match p[0].kind as u8{136=>16.,137=>24.,_=>9.};
  h.external_gate=matches!(p[0].kind as u8,136|137);h.atmospheric_bov=p[1].kind as u8==140;
  (h.relief_tau,h.flutter)=match p[1].kind as u8{140=>(0.10,false),141=>(0.30,true),_=>(0.16,false)};
  (h.shot,h.bottle_kg)=match p[2].kind as u8{144=>(0.16,1.8),145=>(0.30,3.6),_=>(0.,0.)};
  h.remaining_kg=remaining.clamp(0.,h.bottle_kg);h
 }
 pub fn finite(mut self)->Self{
  fn f(x:f32,l:f32,h:f32,d:f32)->f32{if x.is_finite(){x.clamp(l,h)}else{d}}
  self.health=self.health.map(|x|f(x,0.,1.,1.));self.wastegate_psi=f(self.wastegate_psi,0.,40.,9.);self.relief_tau=f(self.relief_tau,0.04,0.8,0.16);self.shot=f(self.shot,0.,0.5,0.);self.bottle_kg=f(self.bottle_kg,0.,10.,0.);self.remaining_kg=f(self.remaining_kg,0.,self.bottle_kg,0.);self
 }
 pub fn pressure_cap(self,requested:f32,kind:u8)->f32{
  if !self.enabled||kind!=1{return requested}
  requested.min(self.wastegate_psi*(0.5+0.5*self.health[0]))
 }
 pub fn release_tau(self)->f32{if self.enabled{self.relief_tau*(1.+0.5*(1.-self.health[1]))}else{0.16}}
 /// Relative mix of the existing induction voice, following actual pressure
 /// rather than a permanent part-specific sound bonus. No effect on physics.
 pub fn voice_gain(self,boost:f32,wanted:f32,request:f32,kind:u8)->f32{
  if !self.enabled||kind!=1||!boost.is_finite()||!wanted.is_finite()||!request.is_finite(){return 1.}
  let cap=self.pressure_cap(request.max(0.),kind);
  let gate_open=if self.external_gate&&request>cap&&wanted>=cap*0.95&&cap>0.{((boost/cap-0.85)/0.15).clamp(0.,1.)}else{0.};
  let release=((boost-wanted).max(0.)/14.7).clamp(0.,1.);
  let release_mix=if self.atmospheric_bov{0.85}else if self.flutter{0.5}else{0.};
  1.+0.45*gate_open+release_mix*release
 }
 pub fn shot_fraction(self,used:f32,rpm:f32,gear:usize,load:f32,manual:bool,dt:f32)->(f32,f32){
  // Rule: never inject in staging, low rpm, first gear, low throttle or
  // while torque is cut. Both oxygen and bottle mass follow actual command.
  if !self.enabled||self.shot<=0.||self.health[2]<=0.||gear<2||rpm<3000.||load<0.90||!self.automatic&&!manual||dt<=0.{return (0.,0.)}
  let gas=(self.remaining_kg-used).max(0.);
  let fraction=self.shot*(0.5+0.5*self.health[2]);
  let rate=0.14*fraction*(rpm/6000.).clamp(0.45,1.8)*load;
  let amount=(rate*dt).min(gas);
  if amount<=0.{(0.,0.)}else{(fraction*(amount/(rate*dt)).clamp(0.,1.),amount)}
 }
 pub fn wear(self,d:&mut[f32;4],boost:f32,wanted:f32,kind:u8,nitrous:f32,dt:f32){
  if !self.enabled{return}
  if kind==1{
   let load=boost.max(0.)/self.wastegate_psi.max(1.);
   d[0]=(d[0]+(0.012*load+0.3*(load-0.85).max(0.))*dt).min(100.);
   if wanted<boost{let release=(boost-wanted)/14.7;d[1]=(d[1]+0.04*release*dt).min(100.);if self.flutter{d[3]=(d[3]+0.12*release*release*dt).min(100.);}}
  }
  d[2]=(d[2]+0.02*nitrous*dt).min(100.);
 }
 pub fn broken(self,d:[f32;4],turbo:bool)->bool{self.enabled&&turbo&&(d[0]>=100.*self.health[0]||d[1]>=100.*self.health[1])}
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn existing_voice_mix_follows_hardware_and_actual_pressure(){
  let h=Hardware{enabled:true,..Hardware::LEGACY};
  let gate=Hardware{external_gate:true,..h};
  let atmosphere=Hardware{atmospheric_bov:true,..h};
  let flutter=Hardware{flutter:true,..h};
  assert_eq!(gate.voice_gain(4.,9.,15.,1),1.);
  assert!(gate.voice_gain(9.,9.,15.,1)>1.);
  assert_eq!(gate.voice_gain(9.,9.,9.,1),1.);
  assert_eq!(atmosphere.voice_gain(9.,9.,9.,1),1.);
  assert!(atmosphere.voice_gain(9.,0.,9.,1)>flutter.voice_gain(9.,0.,9.,1));
  assert!(flutter.voice_gain(9.,0.,9.,1)>h.voice_gain(9.,0.,9.,1));
  assert_eq!(atmosphere.voice_gain(9.,0.,9.,2),1.);
  assert_eq!(atmosphere.voice_gain(9.,0.,9.,0),1.);
 }
 #[test]fn nitrous_has_consumption_and_gate_and_turbo_control_is_not_free_boost(){
  let h=Hardware{enabled:true,shot:0.30,bottle_kg:3.6,remaining_kg:0.001,automatic:false,..Hardware::LEGACY};
  assert_eq!(h.pressure_cap(18.,0),18.);assert_eq!(h.pressure_cap(18.,1),9.);
  assert_eq!(h.shot_fraction(0.,6000.,1,1.,true,0.1),(0.,0.));
  assert_eq!(h.shot_fraction(0.,6000.,2,1.,false,0.1),(0.,0.));
  let (n,d)=h.shot_fraction(0.,6000.,2,1.,true,0.1);assert!(n>0.&&n<0.3);assert_eq!(d,0.001);
  assert_eq!(h.shot_fraction(d,6000.,2,1.,true,0.1),(0.,0.));
  let mut wear=[0.;4];Hardware{flutter:true,..h}.wear(&mut wear,12.,0.,1,0.,1.);assert!(wear[3]>0.);
 }
}

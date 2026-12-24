//! Oil supply, coolant circulation and timing drive. Ratings are tunable
//! representative game fixtures, not measured OEM values.
use crate::f_garage::RunningPart;
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Hardware {
 pub enabled:bool,pub health:[f32;5],pub oil_flow:f32,pub sump_l:f32,pub sump_baffle:f32,
 pub water_flow:f32,pub thermostat_c:f32,pub hose_flow:f32,pub timing_rpm:f32,
}
impl Hardware{
 pub const LEGACY:Self=Self{enabled:false,health:[1.;5],oil_flow:1.15,sump_l:4.,sump_baffle:0.35,water_flow:1.25,thermostat_c:86.,hose_flow:1.30,timing_rpm:7800.};
 pub fn from_parts(p:[RunningPart;5],enabled:bool,healthy:bool)->Self{
  let mut h=Self{enabled,..Self::LEGACY};
  h.health=p.map(|p|if healthy{1.}else{p.health as f32/100.});
  h.oil_flow=match p[0].kind as u8{116=>1.50,117=>1.9,_=>1.15};
  (h.sump_l,h.sump_baffle)=match p[1].kind as u8{120=>(4.3,0.80),121=>(5.6,0.92),_=>(4.,0.35)};
  h.water_flow=match p[2].kind as u8{124=>1.65,125=>2.10,_=>1.25};
  (h.thermostat_c,h.hose_flow)=match p[3].kind as u8{128=>(82.,1.65),129=>(78.,2.15),_=>(86.,1.30)};
  h.timing_rpm=match p[4].kind as u8{132=>9200.,133=>11000.,_=>7800.};h
 }
 pub fn finite(mut self)->Self{
  fn f(x:f32,lo:f32,hi:f32,d:f32)->f32{if x.is_finite(){x.clamp(lo,hi)}else{d}}
  self.health=self.health.map(|x|f(x,0.,1.,1.));self.oil_flow=f(self.oil_flow,0.1,4.,1.15);self.sump_l=f(self.sump_l,2.,12.,4.);self.sump_baffle=f(self.sump_baffle,0.,1.,0.35);self.water_flow=f(self.water_flow,0.1,4.,1.25);self.thermostat_c=f(self.thermostat_c,65.,105.,86.);self.hose_flow=f(self.hose_flow,0.1,4.,1.3);self.timing_rpm=f(self.timing_rpm,2000.,16000.,7800.);self
 }
 fn capacity(self,i:usize)->f32{0.35+0.65*self.health[i]}
 pub fn oil_supply(self,rpm:f32,boost:f32,load:f32,accel_g:f32,oil_temp:f32)->f32{
  if !self.enabled{return 1.}
  let demand=(rpm.abs()/7400.)*(0.52+0.48*load.clamp(0.,1.))*(1.+0.10*boost.max(0.)/14.7);
  let hot=1.-0.18*((oil_temp-105.)/55.).clamp(0.,1.);
  let pickup=1.-(accel_g.abs()-0.45).max(0.)*(1.-self.sump_baffle*self.capacity(1))*0.25;
  let capacity=self.oil_flow*self.capacity(0)*hot*pickup.clamp(0.15,1.);
  if demand>0.{(capacity/demand).clamp(0.,1.)}else{1.}
 }
 pub fn coolant_limit(self,radiator:f32)->f32{if self.enabled{radiator.min(self.water_flow*self.capacity(2)).min(self.hose_flow*self.capacity(3))}else{radiator}}
 pub fn oil_limit(self,cooler:f32)->f32{if self.enabled{cooler.min(self.oil_flow*self.capacity(0))}else{cooler}}
 pub fn oil_heat_capacity(self)->f32{if self.enabled{self.sump_l/4.}else{1.}}
 pub fn thermostat(self)->f32{if self.enabled{self.thermostat_c+8.*(1.-self.health[3])}else{86.}}
 pub fn timing_efficiency(self,rpm:f32)->f32{if !self.enabled{1.}else{(1.-0.16*(1.-self.health[4])-0.15*(rpm.abs()/(self.timing_rpm*self.capacity(4))-1.).max(0.)).clamp(0.4,1.)}}
 pub fn wear(self,damage:&mut[f32;5],rpm:f32,load:f32,accel_g:f32,oil_supply:f32,coolant:f32,dt:f32)->f32{
  if !self.enabled{return 0.}
  let rpm_frac=rpm.abs()/7400.;let speed_over=(rpm_frac-1.).max(0.);
  let deficit=1.-oil_supply.clamp(0.,1.);
  let heat=((coolant-103.)/35.).clamp(0.,2.);
  let timing_over=(rpm.abs()/(self.timing_rpm*self.capacity(4))-1.).max(0.);
  let rates=[0.004*rpm_frac+0.12*speed_over+0.30*deficit,0.001*load+0.05*deficit*accel_g.abs(),0.004*rpm_frac+0.15*heat,0.002*load+0.10*heat,0.006*rpm_frac+0.6*timing_over+5.*timing_over*timing_over];
  for i in 0..5{damage[i]=(damage[i]+rates[i]*dt).min(100.);}
  // Loss of oil film accelerates bearing and piston assembly fatigue,
  // even though the pump itself may still be functional.
  3.5*deficit*deficit*(0.2+load.clamp(0.,1.))*dt
 }
 pub fn broken(self,d:[f32;5])->bool{self.enabled&&(0..5).any(|i|d[i]>=100.*self.health[i])}
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn service_is_a_real_bottleneck_not_a_power_bonus(){
  let stock=Hardware{enabled:true,..Hardware::LEGACY};
  assert_eq!(stock.oil_supply(6000.,0.,1.,0.1,90.),1.);
  let weak=stock.oil_supply(9500.,15.,1.,1.2,130.);
  let strong=Hardware{oil_flow:1.9,sump_baffle:0.92,sump_l:5.6,water_flow:2.1,hose_flow:2.15,timing_rpm:11000.,..stock};
  assert!(weak<0.9);assert!(strong.oil_supply(9500.,15.,1.,1.2,130.)>weak);
  assert_eq!(strong.coolant_limit(1.),1.);assert!(stock.coolant_limit(2.)<strong.coolant_limit(2.));
  assert_eq!(stock.timing_efficiency(6000.),strong.timing_efficiency(6000.));
  let mut d=[0.;5];assert!(stock.wear(&mut d,10000.,1.,1.,weak,130.,10.)>0.);assert!(d[4]>d[0]);
 }
}

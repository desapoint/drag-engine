//! Gearbox-family-specific coupling hardware. Converter, gearbox clutch
//! packs, and electronic controller are distinct. Synthetic fixtures only.
use crate::driveline::GearboxFamily;
use crate::powertrain_clutch::RPM_TO_RAD;

#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)]
pub enum TcuTune { #[default] Stock, Street, Drag }
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Controller {pub programmable:bool,pub tune:TcuTune}
impl Controller {
 pub const STOCK:Self=Self{programmable:false,tune:TcuTune::Stock};
 pub const PROGRAMMABLE:Self=Self{programmable:true,tune:TcuTune::Stock};
 pub fn tune(self,tune:TcuTune)->Option<Self>{if !self.programmable&&tune!=TcuTune::Stock{None}else{Some(Self{tune,..self})}}
 pub fn shift_seconds(self)->f32{match self.tune{TcuTune::Stock=>0.26,TcuTune::Street=>0.19,TcuTune::Drag=>0.12}}
 pub fn torque_reduction(self)->f32{match self.tune{TcuTune::Stock=>0.50,TcuTune::Street=>0.38,TcuTune::Drag=>0.26}}
 pub fn clutch_pressure(self)->f32{match self.tune{TcuTune::Stock=>0.85,TcuTune::Street=>0.94,TcuTune::Drag=>1.}}
 pub fn lock_threshold(self)->f32{match self.tune{TcuTune::Stock=>0.92,TcuTune::Street=>0.87,TcuTune::Drag=>0.82}}
 pub fn lock_min_gear(self)->usize{match self.tune{TcuTune::Stock=>3,TcuTune::Street=>3,TcuTune::Drag=>2}}
}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Converter {
 pub stall_rpm:f32,pub rating_nm:f32,pub stall_ratio:f32,pub turbine_inertia:f32,
 pub lockup_nm:f32,pub heat_capacity:f32,pub health:f32,pub temperature:f32,
}
impl Converter {
 pub const STOCK:Self=Self{stall_rpm:1900.,rating_nm:330.,stall_ratio:1.85,turbine_inertia:0.12,lockup_nm:320.,heat_capacity:16000.,health:1.,temperature:22.};
 pub const STREET:Self=Self{stall_rpm:2600.,rating_nm:520.,stall_ratio:1.95,turbine_inertia:0.14,lockup_nm:530.,heat_capacity:18000.,health:1.,temperature:22.};
 pub const DRAG:Self=Self{stall_rpm:3400.,rating_nm:850.,stall_ratio:2.15,turbine_inertia:0.16,lockup_nm:900.,heat_capacity:22000.,health:1.,temperature:22.};
 pub fn finite(mut self)->Self{let f=|x:f32,d:f32,l:f32,h:f32|if x.is_finite(){x.clamp(l,h)}else{d};
  self.stall_rpm=f(self.stall_rpm,1900.,1000.,5500.);self.rating_nm=f(self.rating_nm,330.,80.,1500.);self.stall_ratio=f(self.stall_ratio,1.85,1.0,2.6);self.turbine_inertia=f(self.turbine_inertia,0.12,0.04,0.5);
  self.lockup_nm=f(self.lockup_nm,320.,0.,1500.);self.heat_capacity=f(self.heat_capacity,16000.,3000.,50000.);self.health=f(self.health,1.,0.,1.);self.temperature=f(self.temperature,22.,22.,300.);self
 }
 pub fn capacity(self,temp:f32)->f32{self.rating_nm*(0.65+0.35*self.health)*(1.-0.4*((temp-120.)/100.).clamp(0.,1.))}
 /// Hydrodynamic pump torque and turbine reaction, conserving mechanical
 /// power. The stator can multiply torque only while speed ratio is low.
 pub fn flow(self,pump:f32,turbine:f32,temp:f32)->(f32,f32,f32){
  let pump=pump.max(0.);let turbine=turbine.max(0.);
  let cap=self.capacity(temp).max(1.);
  let reference=self.stall_rpm*RPM_TO_RAD;
  if pump>turbine{
    let ratio=(turbine/pump.max(1e-5)).clamp(0.,1.);
    let torque=(cap*(pump/reference).powi(2)*(1.-ratio).powf(0.72)).min(cap*2.4);
    let tr=(1.+(self.stall_ratio-1.)*((1.-ratio/0.88).clamp(0.,1.)).powf(1.3)).min(if ratio>0.001{1./ratio}else{self.stall_ratio});
    let output=torque*tr;
    (torque,output,(torque*pump-output*turbine).max(0.))
  }else if turbine>pump{
    // Backdriven converter freewheels hydraulically with small drag.
    let drag=(cap*0.12*((turbine-pump)/reference).powi(2)).min(cap*0.5);
    (-drag*0.8,-drag,(drag*turbine-drag*0.8*pump).max(0.))
  }else{(0.,0.,0.)}
 }
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Hardware{
 pub family:GearboxFamily,pub forward_gears:usize,pub converter:Converter,pub controller:Controller,
 pub internal_clutch_nm:f32,pub internal_health:f32,pub internal_temp:f32,
}
impl Hardware{
 /// Existing engine accepted six shifts internally even where the career
 /// uses five. Preserve historical journals with the old default; explicit
 /// engineering platforms declare their real number of forward gears.
 pub const LEGACY_MANUAL:Self=Self{family:GearboxFamily::Manual,forward_gears:6,converter:Converter::STOCK,controller:Controller::STOCK,internal_clutch_nm:1e6,internal_health:1.,internal_temp:22.};
 pub const MANUAL_5:Self=Self{forward_gears:5,..Self::LEGACY_MANUAL};
 pub const SEQUENTIAL_6:Self=Self{family:GearboxFamily::Sequential,forward_gears:6,..Self::LEGACY_MANUAL};
 pub const AUTOMATIC_5:Self=Self{family:GearboxFamily::ConverterAutomatic,forward_gears:5,internal_clutch_nm:500.,..Self::LEGACY_MANUAL};
 pub fn finite(mut self)->Self{
  self.forward_gears=self.forward_gears.clamp(1,6);self.converter=self.converter.finite();
  self.internal_clutch_nm=if self.internal_clutch_nm.is_finite(){self.internal_clutch_nm.clamp(50.,1e6)}else{1e6};
  self.internal_health=if self.internal_health.is_finite(){self.internal_health.clamp(0.,1.)}else{1.};
  self.internal_temp=if self.internal_temp.is_finite(){self.internal_temp.clamp(22.,300.)}else{22.};self
 }
 pub fn supports_converter(self)->bool{self.family==GearboxFamily::ConverterAutomatic}
 pub fn set_converter(self,part:Converter)->Option<Self>{self.supports_converter().then(||Self{converter:part,..self})}
 pub fn tune(self,tune:TcuTune)->Option<Self>{if !self.supports_converter(){return None}Some(Self{controller:self.controller.tune(tune)?,..self})}
 pub fn internal_capacity(self,temp:f32)->f32{self.internal_clutch_nm*(0.65+0.35*self.internal_health)*self.controller.clutch_pressure()*(1.-0.45*((temp-140.)/120.).clamp(0.,1.))}
 pub fn steady_capacity(self,temp:f32)->f32{self.converter.capacity(temp).min(self.internal_capacity(temp))}
}

/// The family-specific specialist component prototypes are separate
/// purchase/service identities; no unsupported Civic SKU is added.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(u16)]
pub enum Part {
 ConverterStock=156,ConverterStreet=157,ConverterDrag=158,
 AutomaticClutchesStock=159,AutomaticClutchesStreet=160,AutomaticClutchesDrag=161,
 ProgrammableController=162,
}
impl Part{
 pub fn from_id(id:u16)->Option<Self>{Some(match id{156=>Self::ConverterStock,157=>Self::ConverterStreet,158=>Self::ConverterDrag,159=>Self::AutomaticClutchesStock,160=>Self::AutomaticClutchesStreet,161=>Self::AutomaticClutchesDrag,162=>Self::ProgrammableController,_=>return None})}
 pub fn compatible(self,platform:crate::driveline::Platform)->bool{match self{Self::ProgrammableController=>matches!(platform.gearbox,GearboxFamily::ConverterAutomatic|GearboxFamily::DualClutch|GearboxFamily::Cvt),_=>platform.gearbox==GearboxFamily::ConverterAutomatic}}
 /// Synthetic material price and shared specialist fitting quote; not
 /// redeemable until that actual platform is available in the career.
 pub fn quote(self)->(u32,crate::workshop::FitQuote){let (material,labor,time,xp)=match self{
  Self::ConverterStock=>(40,8,6,6),Self::ConverterStreet=>(68,8,6,6),Self::ConverterDrag=>(108,8,6,6),
  Self::AutomaticClutchesStock=>(45,12,10,8),Self::AutomaticClutchesStreet=>(78,12,10,8),Self::AutomaticClutchesDrag=>(118,12,10,8),
  Self::ProgrammableController=>(48,4,3,5),
 };(material,crate::workshop::FitQuote{labor,professional_ticks:time,self_ticks:(3*time+1)/2,expertise_required:xp})}
 pub fn apply(self,h:Hardware,platform:crate::driveline::Platform)->Option<Hardware>{
   if !self.compatible(platform)||h.family!=platform.gearbox{return None}
   Some(match self{
     Self::ConverterStock=>h.set_converter(Converter::STOCK)?,Self::ConverterStreet=>h.set_converter(Converter::STREET)?,Self::ConverterDrag=>h.set_converter(Converter::DRAG)?,
     Self::AutomaticClutchesStock=>Hardware{internal_clutch_nm:500.,internal_health:1.,internal_temp:22.,..h},
     Self::AutomaticClutchesStreet=>Hardware{internal_clutch_nm:750.,internal_health:1.,internal_temp:22.,..h},
     Self::AutomaticClutchesDrag=>Hardware{internal_clutch_nm:1150.,internal_health:1.,internal_temp:22.,..h},
     Self::ProgrammableController=>Hardware{controller:Controller::PROGRAMMABLE,..h},
   })
 }
}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct State{
 pub turbine_omega:f32,pub converter_temp:f32,pub internal_temp:f32,pub converter_damage:f32,pub internal_damage:f32,
 pub lock_fraction:f32,pub speed_ratio:f32,pub pump_nm:f32,pub turbine_nm:f32,pub lock_nm:f32,pub peak_pump_nm:f32,
 pub peak_turbine_nm:f32,pub peak_temp:f32,pub heat_j:f32,pub peak_ratio:f32,pub max_slip_rpm:f32,
}
impl State{
 pub fn new(h:Hardware)->Self{Self{turbine_omega:0.,converter_temp:h.converter.temperature,internal_temp:h.internal_temp,converter_damage:0.,internal_damage:0.,lock_fraction:0.,speed_ratio:0.,pump_nm:0.,turbine_nm:0.,lock_nm:0.,peak_pump_nm:0.,peak_turbine_nm:0.,peak_temp:h.converter.temperature,heat_j:0.,peak_ratio:0.,max_slip_rpm:0.}}
 /// Advance actual pump and turbine dynamics. The returned turbine torque
 /// drives the *existing* wheel constraint with turbine inertia. No locked
 /// speed command, no velocity boost, no torque multiplier at lock-up.
 pub fn converter_exchange(&mut self,h:Hardware,engine_omega:f32,engine_inertia:f32,request_nm:f32,gear:usize,shifting:bool,dt:f32)->(f32,f32){
  let p=h.converter;let ie=engine_inertia.max(0.08);let it=p.turbine_inertia;
  let (pump,mut turbine,heat)=p.flow(engine_omega,self.turbine_omega,self.converter_temp);
  let ratio=(self.turbine_omega/engine_omega.max(1.)).clamp(0.,1.5);
  self.speed_ratio=ratio;self.max_slip_rpm=self.max_slip_rpm.max((engine_omega-self.turbine_omega).abs()/RPM_TO_RAD);
  let requested=!shifting&&gear>=h.controller.lock_min_gear()&&ratio>=h.controller.lock_threshold()&&p.lockup_nm>0.;
  // A small release hysteresis prevents a clutch oscillation at equality.
  let wanted=if requested||!shifting&&self.lock_fraction>0.8&&gear>=h.controller.lock_min_gear()&&ratio>=h.controller.lock_threshold()-0.08{1.}else{0.};
  self.lock_fraction=(self.lock_fraction+(wanted-self.lock_fraction).clamp(-8.*dt,5.*dt)).clamp(0.,1.);
  let mut e=(engine_omega+(request_nm-pump)*dt/ie).max(0.);
  let t=(self.turbine_omega+turbine*dt/it).max(0.);
  let lock_capacity=p.lockup_nm*p.health*(1.-0.35*((self.converter_temp-130.)/100.).clamp(0.,1.))*self.lock_fraction;
  let difference=e-t;let impulse=(difference/(1./ie+1./it)).clamp(-lock_capacity*dt,lock_capacity*dt);
  e=(e-impulse/ie).max(0.);turbine+=impulse/dt;
  let remaining=e-(t+impulse/it);
  let lock_work=(impulse*(difference+remaining)*0.5).max(0.);
  let heat_j=heat*dt+lock_work;
  self.heat_j+=heat_j;self.converter_temp=(crate::powertrain_gears::cool(self.converter_temp,dt)+heat_j/p.heat_capacity).min(300.);
  self.peak_temp=self.peak_temp.max(self.converter_temp);
  self.pump_nm=pump;self.turbine_nm=turbine;self.lock_nm=impulse/dt;
  self.peak_pump_nm=self.peak_pump_nm.max((pump+self.lock_nm).abs());self.peak_turbine_nm=self.peak_turbine_nm.max(turbine.abs());
  if pump>1.{self.peak_ratio=self.peak_ratio.max((turbine-self.lock_nm).abs()/pump);}
  let over=((pump+self.lock_nm).abs()/p.capacity(self.converter_temp).max(1.)-1.).max(0.);
  self.converter_damage+=dt*(0.03*(pump/p.rating_nm).powi(2)+1.5*over+3.*over*over+((self.converter_temp-140.)/30.).max(0.));
  (e,turbine)
 }
 pub fn internal_step(&mut self,h:Hardware,actual_nm:f32,work_j:f32,dt:f32){
  self.internal_temp=(crate::powertrain_gears::cool(self.internal_temp,dt)+work_j/9000.).min(300.);
  let load=actual_nm.abs()/h.internal_capacity(self.internal_temp).max(1.);
  let over=(load-1.).max(0.);
  // Condition is measured in points, not a percent multiplier per joule.
  // Keep the energy convention aligned with the existing dry-clutch model.
  self.internal_damage+=work_j/45000.+dt*(0.05*load*load+2.*over+4.*over*over+((self.internal_temp-140.)/30.).max(0.));
 }
 pub fn broken(self,h:Hardware)->bool{h.supports_converter()&&(self.converter_damage>=h.converter.health*100.||self.internal_damage>=h.internal_health*100.)}
}

#[cfg(test)]mod tests{
 use super::*;
 #[test]fn converter_multiplication_stall_and_power_are_physical(){
  let c=Converter::STREET;let pump=2600.*RPM_TO_RAD;
  let (i,o,w)=c.flow(pump,0.,22.);assert!((i-c.rating_nm).abs()<0.001);assert!(o>i&&w>0.);
  for r in [0.2f32,0.4,0.6,0.8,0.95,1.0,1.2]{let (i,o,heat)=c.flow(pump,pump*r,22.);assert!(i*pump-o*pump*r>=-0.05);assert!(heat>=0.);}
  let weak=Converter{health:0.1,..c};assert!(weak.flow(pump,0.,160.).0<c.flow(pump,0.,22.).0);
  assert!(!Hardware::MANUAL_5.supports_converter());assert!(Hardware::MANUAL_5.set_converter(c).is_none());
  assert!(Hardware::AUTOMATIC_5.tune(TcuTune::Drag).is_none());
  assert!(Hardware{controller:Controller::PROGRAMMABLE,..Hardware::AUTOMATIC_5}.tune(TcuTune::Drag).is_some());
  for id in 156..=162{let part=Part::from_id(id).unwrap();assert!(!part.compatible(crate::driveline::CIVIC));assert!(part.compatible(crate::driveline::RWD_AUTOMATIC));let(cost,quote)=part.quote();assert!(cost>0&&quote.labor>0&&quote.self_ticks>=quote.professional_ticks);}
  let auto=Hardware::AUTOMATIC_5;let converted=Part::ConverterDrag.apply(auto,crate::driveline::RWD_AUTOMATIC).unwrap();assert_eq!(converted.converter,Converter::DRAG);assert_eq!(converted.internal_clutch_nm,auto.internal_clutch_nm);
  let reinforced=Part::AutomaticClutchesDrag.apply(converted,crate::driveline::RWD_AUTOMATIC).unwrap();assert_eq!(reinforced.converter,Converter::DRAG);assert_eq!(reinforced.internal_clutch_nm,1150.);
  assert!(Part::ConverterDrag.apply(Hardware::MANUAL_5,crate::driveline::CIVIC).is_none());
 }
}

#[cfg(test)]mod race_tests{
 use super::*;
 use crate::{driveline::RWD_AUTOMATIC,race::{CarSpec,Race,Action,Phase}};
 fn configured(car:CarSpec,assisted:bool)->Race{
    let mut r=Race::new(45,car,40.,1.);r.configure_launch(true,0);r.configure_strict_launch_motion(true);r.configure_traction_feedback();r.configure_shift_assist(assisted);r
 }
 fn launch(r:&mut Race){
    let mut green=0;
    for _ in 0..1000 {let f=r.frame();let action=match f.phase{Phase::Ready=>Action::Stage,Phase::Staged if f.green&&f.gear==0=>{green+=1;if green>=14{Action::Launch}else{Action::None}},_=>Action::None};let f=r.step_controlled(action,1.);if f.phase==Phase::Racing{return}}
    panic!("automatic did not launch")
 }
 #[test]fn actual_automatic_manual_shift_and_assist_are_independent(){
    let car=RWD_AUTOMATIC.engineering_car();
    let mut manual=configured(car,false);launch(&mut manual);
    for _ in 0..800 {manual.step_controlled(Action::None,1.);}
    assert_eq!(manual.frame().gear,1);let before=manual.frame().rpm;
    let f=manual.step_controlled(Action::Shift,1.);assert_eq!(f.gear,2);assert!((f.rpm-before).abs()<200.);
    let mut assisted=configured(car,true);launch(&mut assisted);
    for _ in 0..12000{let f=assisted.step_controlled(Action::None,1.);if let Some(end)=f.result{assert_eq!(end.foul,0,"{:?}",assisted.transmission_state());break}}
    assert!(assisted.frame().gear>=3);assert!(assisted.frame().result.is_some());let state=assisted.transmission_state();
    assert!(state.peak_ratio>1.&&state.peak_turbine_nm>0.&&state.heat_j>0.&&state.max_slip_rpm>100.);
 }
 #[test]fn converter_lockup_and_hydraulic_stall_are_not_magic_traction(){
    let h=Hardware{controller:Controller::PROGRAMMABLE,..Hardware::AUTOMATIC_5}.tune(TcuTune::Drag).unwrap();
    let mut s=State::new(h);s.turbine_omega=350.;
    let mut e=365.;
    for _ in 0..240 {let (engine,turbine)=s.converter_exchange(h,e,0.27,0.,4,false,1./480.);e=engine;s.turbine_omega=(s.turbine_omega+turbine/h.converter.turbine_inertia/480.).max(0.);}
    assert!(s.lock_fraction>0.9);assert!((e-s.turbine_omega).abs()<2.0);
    assert!(s.heat_j>0.);
 }
}

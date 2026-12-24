//! Explicit driven-axle and gearbox-family metadata. All reference ratings
//! are synthetic engineering fixtures, not an OEM catalogue or new career cars.
use crate::race::CarSpec;

#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)]
pub enum DriveLayout { #[default] Front, Rear, AllWheel }
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)]
pub enum GearboxFamily { #[default] Manual, Sequential, ConverterAutomatic, DualClutch, Cvt }
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)]
pub enum CenterMode { #[default] Open, FixedLock, MechanicalLsd, ElectronicAuto, ElectronicAdjustable }

/// Transfer-case input rating is measured before the final drives. Base split
/// is the constraint's power-conjugate speed/torque weighting; coupling can
/// only transfer angular momentum from a faster axle to a slower one.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct TransferCase {
    pub mode:CenterMode,pub front_share:f32,pub final_ratio:f32,pub input_nm:f32,
    pub transfer_nm:f32,pub efficiency:f32,pub health:f32,pub temperature:f32,
}
impl TransferCase {
    pub const NONE:Self=Self{mode:CenterMode::Open,front_share:0.5,final_ratio:3.8,input_nm:1e6,transfer_nm:0.,efficiency:1.,health:1.,temperature:22.};
    pub const MECHANICAL:Self=Self{mode:CenterMode::MechanicalLsd,front_share:0.45,final_ratio:3.8,input_nm:600.,transfer_nm:180.,efficiency:0.97,health:1.,temperature:22.};
    pub const ELECTRONIC:Self=Self{mode:CenterMode::ElectronicAuto,input_nm:850.,transfer_nm:320.,efficiency:0.965,..Self::MECHANICAL};
    pub const ADJUSTABLE:Self=Self{mode:CenterMode::ElectronicAdjustable,input_nm:1100.,transfer_nm:500.,efficiency:0.965,..Self::MECHANICAL};
    pub const LOCKED:Self=Self{mode:CenterMode::FixedLock,input_nm:950.,transfer_nm:0.,efficiency:0.97,..Self::MECHANICAL};
    pub fn finite(mut self)->Self {
        let f=|v:f32,default:f32,lo:f32,hi:f32|if v.is_finite(){v.clamp(lo,hi)}else{default};
        self.front_share=f(self.front_share,0.5,0.15,0.85);
        self.final_ratio=f(self.final_ratio,3.8,2.,6.);
        self.input_nm=f(self.input_nm,1e6,50.,1e6);
        self.transfer_nm=f(self.transfer_nm,0.,0.,4000.);
        self.efficiency=f(self.efficiency,1.,0.75,1.);
        self.health=f(self.health,1.,0.,1.);self.temperature=f(self.temperature,22.,22.,300.);self
    }
    pub fn input_capacity(self)->f32{self.input_nm*(0.65+0.35*self.health.clamp(0.,1.))}
    pub fn adjust_split(self,front:f32)->Option<Self>{
        if self.mode!=CenterMode::ElectronicAdjustable||!front.is_finite()||!(0.30..=0.70).contains(&front){return None}
        Some(Self{front_share:front,..self})
    }
    /// A torque-limited center clutch. Automatic electronics progressively
    /// engage on measured shaft speed difference; no scripted grip bonus.
    pub fn coupling_nm(self,wheel_delta:f32)->f32{
        let command=match self.mode{
            CenterMode::Open|CenterMode::FixedLock=>0.,
            CenterMode::MechanicalLsd=>0.25+0.75*(wheel_delta.abs()/10.).clamp(0.,1.),
            CenterMode::ElectronicAuto=>((wheel_delta.abs()-0.15)/5.).clamp(0.,1.),
            CenterMode::ElectronicAdjustable=>0.2+0.8*(wheel_delta.abs()/4.).clamp(0.,1.),
        };
        self.transfer_nm*command*(0.65+0.35*self.health.clamp(0.,1.))
    }
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct RearAxle{pub ring_nm:f32,pub bias:f32,pub preload_nm:f32,pub locked:bool,pub health:f32,pub shaft_nm:f32,pub shaft_health:f32,pub temperature:f32}
impl RearAxle{
    pub const REFERENCE:Self=Self{ring_nm:1e6,bias:1.,preload_nm:0.,locked:false,health:1.,shaft_nm:1e6,shaft_health:1.,temperature:22.};
    pub const SPORT:Self=Self{ring_nm:8500.,bias:3.,preload_nm:90.,locked:false,health:1.,shaft_nm:3200.,shaft_health:1.,temperature:22.};
    pub fn finite(mut self)->Self{
        let f=|v:f32,default:f32,lo:f32,hi:f32|if v.is_finite(){v.clamp(lo,hi)}else{default};
        self.ring_nm=f(self.ring_nm,1e6,50.,1e6);self.shaft_nm=f(self.shaft_nm,1e6,50.,1e6);
        self.bias=f(self.bias,1.,1.,8.);self.preload_nm=f(self.preload_nm,0.,0.,500.);
        self.health=f(self.health,1.,0.,1.);self.shaft_health=f(self.shaft_health,1.,0.,1.);self.temperature=f(self.temperature,22.,22.,300.);self
    }
    pub fn ring_capacity(self)->f32{self.ring_nm*(0.65+0.35*self.health)}
    pub fn shaft_capacity(self)->f32{self.shaft_nm*(0.65+0.35*self.shaft_health)}
}
/// A platform describes actual topology and only its supported gearbox
/// family. The current career offers only the Civic FWD 5MT platform.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Platform{pub id:&'static str,pub drive:DriveLayout,pub gearbox:GearboxFamily,pub career_playable:bool}
pub const CIVIC:Platform=Platform{id:"civic-ek-fixture",drive:DriveLayout::Front,gearbox:GearboxFamily::Manual,career_playable:true};
pub const RWD_REFERENCE:Platform=Platform{id:"engineering-rwd",drive:DriveLayout::Rear,gearbox:GearboxFamily::Manual,career_playable:false};
pub const RWD_AUTOMATIC:Platform=Platform{id:"engineering-rwd-auto",drive:DriveLayout::Rear,gearbox:GearboxFamily::ConverterAutomatic,career_playable:false};
pub const FWD_DCT:Platform=Platform{id:"engineering-fwd-dct",drive:DriveLayout::Front,gearbox:GearboxFamily::DualClutch,career_playable:false};
pub const FWD_CVT:Platform=Platform{id:"engineering-fwd-cvt",drive:DriveLayout::Front,gearbox:GearboxFamily::Cvt,career_playable:false};
pub const RWD_SEQUENTIAL:Platform=Platform{id:"engineering-rwd-seq",drive:DriveLayout::Rear,gearbox:GearboxFamily::Sequential,career_playable:false};
pub const AWD_REFERENCE:Platform=Platform{id:"engineering-awd",drive:DriveLayout::AllWheel,gearbox:GearboxFamily::Manual,career_playable:false};
impl Platform {
    pub fn supports(self,family:GearboxFamily)->bool{self.gearbox==family}
    pub fn supports_converter(self)->bool{self.gearbox==GearboxFamily::ConverterAutomatic}
    pub fn supports_transfer(self)->bool{self.drive==DriveLayout::AllWheel}
    /// Test-only/public engineering fixture: deliberately not a career
    /// listing and never represented as another car using the Civic sprite.
    pub fn engineering_car(self)->CarSpec{
        let base=crate::civic::STOCK;
        let all=self.drive==DriveLayout::AllWheel;
        let mut wheels=crate::powertrain_wheels::Hardware{enabled:true,layout:self.drive,front_weight:if self.drive==DriveLayout::Front{0.62}else{0.53},mass_kg:if all{1370.}else if self.drive==DriveLayout::Rear{1240.}else{1040.},..crate::powertrain_wheels::Hardware::FWD};
        wheels.peak_mu=1.6;
        CarSpec{id:self.id,name:if all{"AWD engineering fixture"}else if self.drive==DriveLayout::Rear{"RWD engineering fixture"}else{"FWD engineering fixture"},drive:0.65,wheels,
            clutch:crate::powertrain_clutch::Hardware{nominal_nm:500.,..crate::powertrain_clutch::Hardware::UNLIMITED},
            gears:crate::powertrain_gears::Hardware{transmission:match self.gearbox{GearboxFamily::ConverterAutomatic=>crate::powertrain_transmission::Hardware::AUTOMATIC_5,GearboxFamily::Sequential=>crate::powertrain_transmission::Hardware::SEQUENTIAL_6,GearboxFamily::DualClutch=>crate::powertrain_transmission::Hardware::DCT_6,GearboxFamily::Cvt=>crate::powertrain_transmission::Hardware::CVT,_=>crate::powertrain_transmission::Hardware::MANUAL_5},gearbox_nm:500.,axle_nm:6500.,shaft_nm:2600.,bias:2.5,center:if all{TransferCase::MECHANICAL}else{TransferCase::NONE},rear:RearAxle::SPORT,..crate::powertrain_gears::Hardware::REFERENCE},..base}
    }
}

#[cfg(test)]mod tests{
 use super::*;
 #[test]fn hardware_specific_compatibility(){
  assert!(CIVIC.career_playable&&CIVIC.supports(GearboxFamily::Manual));
  for f in [GearboxFamily::ConverterAutomatic,GearboxFamily::DualClutch,GearboxFamily::Cvt,GearboxFamily::Sequential]{assert!(!CIVIC.supports(f));}
  assert!(!CIVIC.supports_transfer()&&!RWD_REFERENCE.supports_transfer()&&AWD_REFERENCE.supports_transfer());assert!(!CIVIC.supports_converter()&&RWD_AUTOMATIC.supports_converter());
  assert!(TransferCase::MECHANICAL.adjust_split(0.6).is_none());
  assert!(TransferCase::ELECTRONIC.adjust_split(0.6).is_none());
  assert_eq!(TransferCase::ADJUSTABLE.adjust_split(0.6).unwrap().front_share,0.6);
  assert!(TransferCase::ADJUSTABLE.adjust_split(0.95).is_none());
 }
}

#[cfg(test)]mod physical_tests{
 use super::*;
 use crate::{powertrain_wheels::{State as Wheels,BrakingState,G},powertrain_gears::{Hardware as Gears,State as Stress},race::{Race,Action,Phase}};
 fn step(w:&mut Wheels,c:CarSpec,grip:[f32;4]){w.step_four(c.wheels,10.,c.gears,0.27,230.,300.,0.86,grip,1./480.);}
 #[test]fn rear_driveline_moves_only_rear_wheels_and_transfers_load(){
  let c=RWD_REFERENCE.engineering_car();let mut w=Wheels::new(c.wheels,3500.);
  for _ in 0..1500{
   step(&mut w,c,[1.;4]);
   assert_eq!(w.driven[0].torque_nm,0.);assert_eq!(w.driven[1].torque_nm,0.);
   let sum=w.rear[0].torque_nm+w.rear[1].torque_nm;
   assert!((sum-w.clutch_nm*10.*c.gears.total_efficiency(c.wheels.layout)).abs()<0.05);
  }
  assert!(w.speed>5.&&w.rear[0].normal_n>c.wheels.mass_kg*G*(1.-c.wheels.front_weight)*0.5);
  let all=w.physical_wheels(c.wheels);assert!((all.iter().map(|x|x.normal_n).sum::<f32>()-c.wheels.mass_kg*G).abs()<0.02);
  assert!(w.rear[0].torque_nm.abs()>0.&&w.rear[0].angle!=w.driven[0].angle);
 }
 #[test]fn adjustable_awd_weighting_and_center_constraint_conserve_torque(){
  let mut c=AWD_REFERENCE.engineering_car();
  c.gears.center=TransferCase{mode:CenterMode::Open,front_share:0.30,..TransferCase::NONE};
  let mut w=Wheels::new(c.wheels,3500.);
  for _ in 0..1500 {step(&mut w,c,[1.;4]);}
  let f=w.driven.iter().map(|x|x.torque_nm).sum::<f32>();let r=w.rear.iter().map(|x|x.torque_nm).sum::<f32>();
  assert!((f/(f+r)-0.30).abs()<0.01);assert!((f+r-w.clutch_nm*10.*c.gears.total_efficiency(c.wheels.layout)).abs()<0.05);
  c.gears.center=TransferCase::LOCKED;
  c.gears.rear.locked=true;let mut locked=Wheels::new(c.wheels,3500.);
  for _ in 0..1800{
   step(&mut locked,c,[0.28,0.7,1.2,0.9]);
   let avg=|a:[crate::powertrain_wheels::Wheel;2]|(a[0].omega+a[1].omega)*0.5;
   assert!((avg(locked.driven)-avg(locked.rear)).abs()<0.001);
   assert!((locked.rear[0].omega-locked.rear[1].omega).abs()<0.001);
   let sum=locked.physical_wheels(c.wheels).iter().map(|v|v.torque_nm).sum::<f32>();
   assert!((sum-locked.clutch_nm*10.*c.gears.total_efficiency(c.wheels.layout)).abs()<0.05);
  }
  assert!(locked.center_transfer_nm.abs()>1.);
  assert_eq!(locked.center_work_j,0.);
  let mut braking=BrakingState::from_pass(c.wheels,locked,locked.speed,[22.;2]);
  for _ in 0..300{braking.step(c.wheels,[0.3,0.7,1.,1.],[1500.,800.,300.,250.],0.2,1./480.);
    assert!((braking.wheels[0].omega+braking.wheels[1].omega-braking.wheels[2].omega-braking.wheels[3].omega).abs()<0.002);
  }
  assert!(braking.speed<locked.speed);
 }
 #[test]fn transfer_case_and_rear_axles_have_independent_real_load_limits(){
  let mut c=AWD_REFERENCE.engineering_car();c.gears.center=TransferCase{input_nm:60.,health:0.1,..TransferCase::ELECTRONIC};
  c.gears.rear=RearAxle{ring_nm:800.,shaft_nm:180.,health:0.15,shaft_health:0.15,..RearAxle::SPORT};
  let mut w=Wheels::new(c.wheels,3500.);let mut s=Stress::new(c.gears);
  let strong=Gears{center:TransferCase::ADJUSTABLE,rear:RearAxle{ring_nm:12000.,shaft_nm:6000.,..RearAxle::SPORT},..c.gears};
  let mut healthy=Stress::new(strong);
  for _ in 0..960{
   step(&mut w,c,[0.3,0.6,1.1,1.]);let shaft=w.shaft_omega(10.).abs()/crate::powertrain_clutch::RPM_TO_RAD;
   s.step_topology(c.gears,w,w.clutch_nm,shaft,10.,1./480.);
   healthy.step_topology(strong,w,w.clutch_nm,shaft,10.,1./480.);
  }
  assert!(s.center_peak_nm>60.&&s.rear_peak_nm>800.);
  assert!(s.center_damage>healthy.center_damage&&s.rear_shaft_damage>healthy.rear_shaft_damage);
  assert!(s.broken(c.gears)&&!healthy.broken(strong));
  assert!(s.center_temp>22.&&s.rear_temp>22.);
 }
 fn race(c:CarSpec)->(crate::race::ResultSlip,Stress){
  let mut r=Race::new(77,c,30.,1.);r.configure_launch(true,0);r.configure_strict_launch_motion(true);r.configure_traction_feedback();
  let mut green=0;
  for _ in 0..12000{
   let f=r.frame();let cmd=match f.phase{Phase::Ready=>Action::Stage,Phase::Staged if f.green&&f.gear==0=>{green+=1;if green>=14{Action::Launch}else{Action::None}},Phase::Racing if f.gear<5&&f.rpm>c.redline*0.858=>Action::Shift,_=>Action::None};
   let f=r.step_controlled(cmd,1.);if let Some(result)=f.result{return (result,r.gear_state())}
  }panic!("engineering fixture failed to cross beam")
 }
 #[test]fn actual_rwd_awd_races_use_the_new_path_and_awd_dyno_has_no_free_power(){
  let rwd=RWD_REFERENCE.engineering_car();let awd=AWD_REFERENCE.engineering_car();
  let (rr,rs)=race(rwd);let (ar,as_)=race(awd);
  assert_eq!(rr.foul,0);assert_eq!(ar.foul,0);assert!(rr.et>0.&&ar.et>0.);
  assert!(!rs.multi_axle&&as_.multi_axle&&as_.rear_peak_nm>0.&&as_.center_peak_nm>0.);
  let baseline=CarSpec{wheels:crate::powertrain_wheels::Hardware{layout:DriveLayout::Rear,..awd.wheels},..awd};
  let (rear_nm,g)=crate::race::dyno_third(baseline,5500.);let (all_nm,g2)=crate::race::dyno_third(awd,5500.);
  assert_eq!(g,g2);assert!((all_nm/rear_nm-awd.gears.center.efficiency).abs()<0.001);
 }
}

//! Alpha calibration model, not real-world tuning maps. The ECU controls
//! combustion and its cut, never the mechanical gearing or component rating.
use crate::{race::CarSpec,powertrain_internals::Hardware};
pub const BASE_RPM:f32=6900.;
pub const MIN_RPM:u16=5900;
pub const MAX_RPM:u16=9500;
pub const PRESET_FEE:u32=12;
pub const PRESET_TICKS:u32=2;
pub const DIY_XP:u32=8;
pub const DIY_TICKS:u32=3;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Tune{pub rpm:u16,pub spark:i8,pub fuel:i8,pub boost:u8}
impl Tune{
    pub const STOCK:Self=Self{rpm:6900,spark:0,fuel:0,boost:100};
    /// Compact reversible journal payload; invalid values cannot be applied.
    pub fn encode(self)->Option<u32>{
        if !(MIN_RPM..=MAX_RPM).contains(&self.rpm)||(self.rpm-MIN_RPM)%100!=0||!(-3..=3).contains(&self.spark)||!(-3..=3).contains(&self.fuel)||!(80..=120).contains(&self.boost)||(self.boost-80)%10!=0{return None}
        Some(u32::from((self.rpm-MIN_RPM)/100)*245+(self.spark+3)as u32*35+(self.fuel+3)as u32*5+u32::from((self.boost-80)/10))
    }
    pub fn decode(code:u32)->Option<Self>{
        if code>=37*245{return None}
        Some(Self{rpm:MIN_RPM+(code/245)as u16*100,spark:((code%245)/35)as i8-3,fuel:((code%35)/5)as i8-3,boost:80+(code%5)as u8*10})
    }
    pub fn preset(id:u32,h:Hardware)->Option<Self>{
        let limit=(safe_rpm(h)/100.).floor()*100.;
        let rpm=match id{0=>BASE_RPM,1=>limit.min(7500.).max(BASE_RPM),2=>limit.min(9100.).max(BASE_RPM),_=>return None};
        Some(Self{rpm:rpm as u16,..Self::STOCK})
    }
}
/// Approximate condition-adjusted RPM envelope for diagnostic guidance; the
/// actual load and fatigue simulation still decides whether hardware survives.
pub fn safe_rpm(h:Hardware)->f32{
    let strength=|health:f32|(0.55+0.45*health).sqrt();
    let rods=h.rods_rpm/h.displacement().sqrt()*strength(h.rods_health);
    let head=h.head_rpm*strength(h.head_health);
    let cam=h.cam_rpm*strength(h.cam_health);
    rods.min(head).min(cam)
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Calibration{pub enabled:bool,pub tune:Tune}
impl Calibration{
    pub const LEGACY:Self=Self{enabled:false,tune:Tune::STOCK};
    pub fn apply(self,mut c:CarSpec)->CarSpec{
        if !self.enabled{return c}
        // Cards retain their power benefits. Their former automatic limiter
        // change cannot replace an ECU adjustment in the new rules.
        c.fuel_demand_scale*=BASE_RPM/c.redline.max(1.);
        c.redline=f32::from(self.tune.rpm);
        if c.induction_kind==1{c.boost_psi=(c.boost_psi*f32::from(self.tune.boost)/100.).min(c.maximum_boost_psi());}
        c.ecu=self;c
    }
    pub fn reference(self,limiter:f32)->f32{if self.enabled{BASE_RPM}else{limiter}}
    pub fn fuel_scale(self)->f32{if self.enabled{1.+0.035*f32::from(self.tune.fuel)}else{1.}}
    /// Timing can only recover a small fraction of combustion efficiency;
    /// excessive advance and enrichment/leaning decrease output.
    pub fn efficiency(self,boost:f32)->f32{
        if !self.enabled{return 1.}
        let s=f32::from(self.tune.spark);let f=f32::from(self.tune.fuel);
        let timing=(1.+0.012*s-0.006*s*s).clamp(0.85,1.015);
        let mixture=(1.-0.009*f*f-0.009*(-f).max(0.)*(boost/7.).clamp(0.,2.)).max(0.78);
        timing*mixture
    }
    pub fn stress(self,boost:f32,intake:f32,load:f32)->f32{
        if !self.enabled{return 0.}
        let s=f32::from(self.tune.spark);let f=f32::from(self.tune.fuel);
        let risk=(s-1.).max(0.)*0.15+(-f-0.5).max(0.)*0.17;
        risk*(1.+boost.max(0.)/7.+((intake-45.)/50.).max(0.))*load.clamp(0.,1.)
    }
    pub fn warning(self,h:Hardware,car:CarSpec)->u32{
        let mut bits=0;
        if f32::from(self.tune.rpm)>safe_rpm(h){bits|=1}
        if self.stress(car.boost_psi,car.heat.intake,1.)>0.17{bits|=2}
        let (_,delivery,_)=crate::race::fuel_delivery(car,1.,crate::race::boost_at(car,car.redline),1.);
        if delivery<0.92{bits|=4}
        if h.ignition_load(car.redline,car.boost_psi,1.)>1.05{bits|=32}
        if h.intake_load(car.boost_psi)>1.05{bits|=64}
        bits
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn ecu_limiter_is_not_a_free_torque_or_gearing_multiplier(){
        use crate::race::{dyno_third,axle_reduction,fuel_delivery};
        let base=CarSpec{redline:6900.,wheels:crate::powertrain_wheels::Hardware::FWD,..crate::CARS[0]};
        let stock=Calibration{enabled:true,tune:Tune::STOCK}.apply(base);
        let hi=Calibration{enabled:true,tune:Tune{rpm:9000,..Tune::STOCK}}.apply(base);
        assert_eq!(hi.redline,9000.);
        let a=dyno_third(stock,5200.).0;let b=dyno_third(hi,5200.).0;
        assert!((a-b).abs()<0.002,"{a} vs {b}");
        for gear in 1..=5{assert!((axle_reduction(stock,gear)-axle_reduction(hi,gear)).abs()<0.0001);}
        assert!(fuel_delivery(hi,1.,0.,1.).0>fuel_delivery(stock,1.,0.,1.).0);
    }
    #[test]fn ecu_payload_is_reversible_and_bounded(){for i in 0..37*245{assert_eq!(Tune::decode(i).unwrap().encode(),Some(i));}assert!(Tune::decode(37*245).is_none());assert!(Tune{rpm:6901,..Tune::STOCK}.encode().is_none());}
}

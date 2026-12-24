//! Experimental bottom-end load/fatigue model. Capacities are alpha fixture
//! ratings, not measured OEM limits; torque is a proxy for gas loading and
//! squared speed for reciprocating inertia. The ECU limiter is independent.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Hardware {
    pub enabled:bool,
    pub block_nm:f32,pub rods_nm:f32,pub rods_rpm:f32,
    pub block_health:f32,pub rods_health:f32,
}
impl Hardware{
    pub const LEGACY:Self=Self{enabled:false,block_nm:340.,rods_nm:300.,rods_rpm:7400.,block_health:1.,rods_health:1.};
    pub fn from_parts(block:crate::f_garage::RunningPart,rods:crate::f_garage::RunningPart,enabled:bool,healthy:bool)->Self{
        let (block_nm,_,_)=block.kind.internal_profile();
        let (_,rods_nm,rods_rpm)=rods.kind.internal_profile();
        let health=|p:crate::f_garage::RunningPart|if healthy{1.}else{p.health as f32/100.};
        Self{enabled,block_nm,rods_nm,rods_rpm,block_health:health(block),rods_health:health(rods)}
    }
    pub fn finite(self)->Self{
        let f=|v:f32,default:f32,lo:f32,hi:f32|if v.is_finite(){v.clamp(lo,hi)}else{default};
        Self{enabled:self.enabled,block_nm:f(self.block_nm,340.,1.,5000.),rods_nm:f(self.rods_nm,300.,1.,5000.),rods_rpm:f(self.rods_rpm,7400.,1200.,20000.),block_health:f(self.block_health,1.,0.,1.),rods_health:f(self.rods_health,1.,0.,1.)}
    }
    /// Existing healthy builds have exactly the same torque. Only lost
    /// sealing/structural condition costs output; upgrades never grant HP.
    pub fn sealing(self)->f32{if !self.enabled{1.}else{1.-0.16*(1.-self.rods_health)-0.06*(1.-self.block_health)}}
}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct State{pub damage:[f32;2],pub peak_load:[f32;2],pub overload_seconds:[f32;2]}
impl State{
    pub fn step(&mut self,h:Hardware,torque:f32,rpm:f32,oil:f32,dt:f32){
        if !h.enabled{return}
        let strength=|v:f32|0.55+0.45*v.clamp(0.,1.);
        let temp=1.-0.25*((oil-105.)/50.).clamp(0.,1.);
        let gas=torque.abs().max(0.);
        let inertial=(rpm.abs()/h.rods_rpm).powi(2);
        // Separate block gas load from piston/rod combined gas and inertia.
        let load=[gas/(h.block_nm*strength(h.block_health)*temp), 
            (0.76*(gas/(h.rods_nm*strength(h.rods_health)*temp)).powi(2)+0.24*inertial.powi(2)).sqrt().max(inertial)];
        for (i,v) in load.into_iter().enumerate(){
            self.peak_load[i]=self.peak_load[i].max(v);
            // No extra wear below rating. Load and duration matter; thermal
            // stress and existing damage narrow the margin. Fractional points
            // are carried between passes by the garage.
            let excess=(v-1.).max(0.);
            if excess>0.{self.overload_seconds[i]+=dt;}
            self.damage[i]=(self.damage[i]+(4.*excess+19.*excess*excess)*dt).min(100.);
        }
    }
    pub fn broken(self,h:Hardware)->bool{h.enabled&&(self.damage[0]>=100.*h.block_health||self.damage[1]>=100.*h.rods_health)}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn strong_parts_do_not_add_power_but_avoid_high_load_damage(){
        let stock=Hardware{enabled:true,..Hardware::LEGACY};
        let strong=Hardware{block_nm:800.,rods_nm:750.,rods_rpm:9500.,..stock};
        assert_eq!(stock.sealing(),strong.sealing());
        let mut a=State::default();let mut b=State::default();
        for _ in 0..1200{a.step(stock,550.,7800.,100.,1./120.);b.step(strong,550.,7800.,100.,1./120.);}
        assert!(a.damage[0]>25.&&a.damage[1]>25.);assert_eq!(b.damage,[0.;2]);
        let mut c=State::default();c.step(stock,120.,4000.,95.,10.);assert_eq!(c.damage,[0.;2]);
    }
    #[test]fn speed_alone_can_stress_rods_and_heat_worsens_load(){
        let stock=Hardware{enabled:true,..Hardware::LEGACY};let mut a=State::default();a.step(stock,0.,10000.,95.,1.);
        assert_eq!(a.damage[0],0.);assert!(a.damage[1]>0.);
        let mut b=State::default();let mut c=State::default();b.step(stock,350.,5000.,95.,1.);c.step(stock,350.,5000.,145.,1.);assert!(c.damage[0]>b.damage[0]);
    }
}

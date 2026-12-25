//! Experimental bottom-end load/fatigue model. Capacities are alpha fixture
//! ratings, not measured OEM limits; torque is a proxy for gas loading and
//! squared speed for reciprocating inertia. The ECU limiter is independent.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Hardware {
    pub airpath:crate::powertrain_airpath::Hardware,pub service:crate::powertrain_service::Hardware,pub boost_control:crate::powertrain_boost::Hardware,
    pub enabled:bool,
    pub block_nm:f32,pub rods_nm:f32,pub rods_rpm:f32,
    pub block_health:f32,pub rods_health:f32,
    pub crank_enabled:bool,pub crank_nm:f32,pub crank_health:f32,pub stroke_ratio:f32,pub crank_inertia:f32,
    pub intake_enabled:bool,pub intake_charge:[f32;3],pub intake_flow:f32,pub intake_pressure:f32,pub intake_health:f32,
    pub ignition_enabled:bool,pub ignition_pressure:f32,pub ignition_rpm:f32,pub ignition_health:f32,
    pub valve_enabled:bool,pub head_flow:f32,pub head_rpm:f32,pub cam_charge:[f32;3],pub cam_rpm:f32,pub head_health:f32,pub cam_health:f32,
}
impl Hardware{
    pub const LEGACY:Self=Self{boost_control:crate::powertrain_boost::Hardware::LEGACY,service:crate::powertrain_service::Hardware::LEGACY,airpath:crate::powertrain_airpath::Hardware::LEGACY,enabled:false,block_nm:340.,rods_nm:300.,rods_rpm:7400.,block_health:1.,rods_health:1.,crank_enabled:false,crank_nm:420.,crank_health:1.,stroke_ratio:1.,crank_inertia:0.10,intake_enabled:false,intake_charge:[1.;3],intake_flow:1.06,intake_pressure:1.60,intake_health:1.,ignition_enabled:false,ignition_pressure:1.27,ignition_rpm:7400.,ignition_health:1.,valve_enabled:false,head_flow:1.03,head_rpm:7400.,cam_charge:[1.;3],cam_rpm:7400.,head_health:1.,cam_health:1.};
    pub fn from_parts(block:crate::f_garage::RunningPart,rods:crate::f_garage::RunningPart,crank:crate::f_garage::RunningPart,enabled:bool,crank_enabled:bool,healthy:bool)->Self{
        let (block_nm,_,_)=block.kind.internal_profile();
        let (_,rods_nm,rods_rpm)=rods.kind.internal_profile();
        let health=|p:crate::f_garage::RunningPart|if healthy{1.}else{p.health as f32/100.};
        let (crank_nm,stroke_ratio,crank_inertia)=crank.kind.crank_profile();Self{enabled,block_nm,rods_nm,rods_rpm,block_health:health(block),rods_health:health(rods),crank_enabled,crank_nm,crank_health:health(crank),stroke_ratio,crank_inertia,..Self::LEGACY}
    }
    pub fn with_valvetrain(mut self,head:crate::f_garage::RunningPart,cam:crate::f_garage::RunningPart,enabled:bool,healthy:bool)->Self{
        self.valve_enabled=enabled; (self.head_flow,self.head_rpm)=head.kind.head_profile();(self.cam_charge,self.cam_rpm)=cam.kind.cam_profile();self.head_health=if healthy{1.}else{head.health as f32/100.};self.cam_health=if healthy{1.}else{cam.health as f32/100.};self
    }
    pub fn with_boost_control(mut self,p:[crate::f_garage::RunningPart;3],enabled:bool,healthy:bool,remaining:f32,automatic:bool)->Self{self.boost_control=crate::powertrain_boost::Hardware::from_parts(p,enabled,healthy,remaining,automatic);self}
    pub fn with_service(mut self,p:[crate::f_garage::RunningPart;5],enabled:bool,healthy:bool)->Self{self.service=crate::powertrain_service::Hardware::from_parts(p,enabled,healthy);self}
    pub fn with_airpath(mut self,parts:[crate::f_garage::RunningPart;3],enabled:bool,healthy:bool)->Self{self.airpath=crate::powertrain_airpath::Hardware::from_parts(parts,enabled,healthy);self}
    pub fn with_intake(mut self,part:crate::f_garage::RunningPart,enabled:bool,healthy:bool)->Self{
        self.intake_enabled=enabled;(self.intake_charge,self.intake_flow,self.intake_pressure)=part.kind.intake_profile();
        self.intake_health=if healthy{1.}else{part.health as f32/100.};self
    }
    pub fn intake_load(self,boost:f32)->f32{
        if !self.intake_enabled{return 0.}
        (1.+boost.max(0.)/14.7)/(self.intake_pressure*(0.65+0.35*self.intake_health))
    }
    pub fn with_ignition(mut self,part:crate::f_garage::RunningPart,enabled:bool,healthy:bool)->Self{
        self.ignition_enabled=enabled;(self.ignition_pressure,self.ignition_rpm)=part.kind.ignition_profile();
        self.ignition_health=if healthy{1.}else{part.health as f32/100.};self
    }
    /// Relative pressure needed to establish a spark and recharge frequency.
    /// At low load, capacity is not a source of additional power.
    pub fn ignition_load(self,rpm:f32,boost:f32,load:f32)->f32{
        if !self.ignition_enabled{return 0.}
        let health=0.55+0.45*self.ignition_health;
        let pressure=(0.5+0.5*load.clamp(0.,1.))*self.breathing(rpm)*(1.+boost.max(0.)/14.7);
        (pressure/(self.ignition_pressure*health)).max(rpm.abs()/(self.ignition_rpm*health))
    }
    pub fn ignition_efficiency(self,rpm:f32,boost:f32,load:f32)->f32{
        if !self.ignition_enabled{return 1.}
        let overload=(self.ignition_load(rpm,boost,load)-1.).max(0.);
        // Mean successful combustion fraction; no additional output if sufficient.
        (1.-0.62*overload).clamp(0.,1.)
    }
    /// Cam demand follows absolute engine speed, not the tunable ECU limiter.
    /// Head limits flow; wear and valve float reduce realized charge.
    pub fn breathing(self,rpm:f32)->f32{
        if !self.valve_enabled{return 1.}
        let u=(rpm.abs()/7400.).clamp(0.,1.5);
        let mix=|a:f32,b:f32,t:f32|{let t=t.clamp(0.,1.);a+(b-a)*t*t*(3.-2.*t)};
        let cam=if u<0.66{mix(self.cam_charge[0],self.cam_charge[1],(u-0.25)/0.41)}else{mix(self.cam_charge[1],self.cam_charge[2],(u-0.66)/0.34)};
        // At low speed, port capacity is less restrictive than at high speed.
        let cap=self.head_flow+0.14*(1.-u).max(0.);
        let float=(rpm.abs()/self.head_rpm-1.).max(0.);
        let charge=if self.intake_enabled{
            let runner=if u<0.66{mix(self.intake_charge[0],self.intake_charge[1],(u-0.25)/0.41)}else{mix(self.intake_charge[1],self.intake_charge[2],(u-0.66)/0.34)};
            // Runners alter cylinder filling, not an unconditional power bonus.
            // The head and manifold remain serial flow bottlenecks.
            (cam*runner*self.airpath.header_factor(u)).min(cap).min(self.intake_flow+0.12*(1.-u).max(0.))*(0.65+0.35*self.intake_health)
        }else{cam.min(cap)};
        self.airpath.limit(charge,u)*self.service.timing_efficiency(rpm)*(1.-0.4*float).max(0.55)*(1.-0.14*(1.-self.head_health)-0.10*(1.-self.cam_health))
    }
    pub fn finite(self)->Self{
        let f=|v:f32,default:f32,lo:f32,hi:f32|if v.is_finite(){v.clamp(lo,hi)}else{default};
        Self{boost_control:self.boost_control.finite(),service:self.service.finite(),airpath:self.airpath.finite(),enabled:self.enabled,block_nm:f(self.block_nm,340.,1.,5000.),rods_nm:f(self.rods_nm,300.,1.,5000.),rods_rpm:f(self.rods_rpm,7400.,1200.,20000.),block_health:f(self.block_health,1.,0.,1.),rods_health:f(self.rods_health,1.,0.,1.),crank_enabled:self.crank_enabled&&self.enabled,crank_nm:f(self.crank_nm,420.,1.,5000.),crank_health:f(self.crank_health,1.,0.,1.),stroke_ratio:f(self.stroke_ratio,1.,0.8,1.5),crank_inertia:f(self.crank_inertia,0.10,0.04,0.25),intake_enabled:self.intake_enabled&&self.valve_enabled&&self.enabled,intake_charge:self.intake_charge.map(|x|f(x,1.,0.5,2.)),intake_flow:f(self.intake_flow,1.06,0.5,2.),intake_pressure:f(self.intake_pressure,1.60,1.,4.),intake_health:f(self.intake_health,1.,0.,1.),ignition_enabled:self.ignition_enabled&&self.enabled,ignition_pressure:f(self.ignition_pressure,1.27,0.1,4.),ignition_rpm:f(self.ignition_rpm,7400.,1200.,20000.),ignition_health:f(self.ignition_health,1.,0.,1.),valve_enabled:self.valve_enabled&&self.enabled,head_flow:f(self.head_flow,1.03,0.5,2.),head_rpm:f(self.head_rpm,7400.,1200.,20000.),cam_charge:self.cam_charge.map(|x|f(x,1.,0.5,2.)),cam_rpm:f(self.cam_rpm,7400.,1200.,20000.),head_health:f(self.head_health,1.,0.,1.),cam_health:f(self.cam_health,1.,0.,1.)}
    }
    pub fn displacement(self)->f32{if self.crank_enabled{self.stroke_ratio}else{1.}}
    pub fn inertia_delta(self)->f32{if self.crank_enabled{self.crank_inertia-0.10}else{0.}}
    /// Existing healthy builds have exactly the same torque. Only lost
    /// sealing/structural condition costs output; upgrades never grant HP.
    pub fn sealing(self)->f32{if !self.enabled{1.}else{1.-0.16*(1.-self.rods_health)-0.06*(1.-self.block_health)}}
}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct State{pub damage:[f32;5],pub peak_load:[f32;5],pub overload_seconds:[f32;5],pub ignition_damage:f32,pub ignition_peak:f32,pub intake_damage:f32,pub intake_peak:f32,pub airpath_damage:[f32;3],pub service_damage:[f32;5],pub oil_deficit:f32,pub boost_damage:[f32;4],pub nitrous_used:f32,pub nitrous_fraction:f32}
impl State{
    pub fn step(&mut self,h:Hardware,torque:f32,rpm:f32,oil:f32,dt:f32){
        if !h.enabled{return}
        let strength=|v:f32|0.55+0.45*v.clamp(0.,1.);
        let temp=1.-0.25*((oil-105.)/50.).clamp(0.,1.);
        let gas=torque.abs().max(0.);
        let inertial=(rpm.abs()/h.rods_rpm).powi(2)*h.displacement();
        // Separate block gas load from piston/rod combined gas and inertia.
        let load=[gas/(h.block_nm*strength(h.block_health)*temp), 
            (0.76*(gas/(h.rods_nm*strength(h.rods_health)*temp)).powi(2)+0.24*inertial.powi(2)).sqrt().max(inertial),if h.crank_enabled{gas/(h.crank_nm*strength(h.crank_health)*temp)}else{0.},if h.valve_enabled{(rpm.abs()/h.head_rpm).powi(2)/(strength(h.head_health)*temp)}else{0.},if h.valve_enabled{(rpm.abs()/h.cam_rpm).powi(2)/(strength(h.cam_health)*temp)}else{0.}];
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
    /// Pressure-load degradation of the manifold seals; ordinary service is slow.
    pub fn intake_step(&mut self,h:Hardware,boost:f32,load:f32,dt:f32){
        if load<=0.{return}
        h.airpath.wear(&mut self.airpath_damage,boost,load,dt);
        if !h.intake_enabled{return}
        let pressure=h.intake_load(boost);self.intake_peak=self.intake_peak.max(pressure);
        let excess=(pressure-1.).max(0.);
        self.intake_damage=(self.intake_damage+(0.004*load+0.55*excess+3.*excess*excess)*dt).min(100.);
    }
    pub fn service_step(&mut self,h:Hardware,rpm:f32,boost:f32,load:f32,accel_g:f32,oil:f32,coolant:f32,dt:f32){let supply=h.service.oil_supply(rpm,boost,load,accel_g,oil);self.oil_deficit=self.oil_deficit.max(1.-supply);let excess=h.service.wear(&mut self.service_damage,rpm,load,accel_g,supply,coolant,dt);for i in [1,2]{self.damage[i]=(self.damage[i]+excess).min(100.);}}
    pub fn ignition_step(&mut self,h:Hardware,rpm:f32,boost:f32,load:f32,dt:f32){
        if !h.ignition_enabled||load<=0.{return}
        let demand=h.ignition_load(rpm,boost,load);self.ignition_peak=self.ignition_peak.max(demand);
        let excess=(demand-1.).max(0.);
        self.ignition_damage=(self.ignition_damage+(0.025*load+2.5*excess+8.*excess*excess)*dt).min(100.);
    }
    pub fn combustion_stress(&mut self,h:Hardware,stress:f32,dt:f32){if h.enabled&&stress>0.{let d=(stress*stress*1.8)*dt;for i in 0..2{self.damage[i]=(self.damage[i]+d).min(100.);}}}
    pub fn broken(self,h:Hardware)->bool{h.enabled&&(h.airpath.broken(self.airpath_damage)||h.service.broken(self.service_damage)||h.intake_enabled&&self.intake_damage>=100.*h.intake_health||h.ignition_enabled&&self.ignition_damage>=100.*h.ignition_health||self.damage[0]>=100.*h.block_health||self.damage[1]>=100.*h.rods_health||h.crank_enabled&&self.damage[2]>=100.*h.crank_health||h.valve_enabled&&(self.damage[3]>=100.*h.head_health||self.damage[4]>=100.*h.cam_health))}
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
        assert!(a.damage[0]>25.&&a.damage[1]>25.);assert_eq!(b.damage,[0.;5]);
        let mut c=State::default();c.step(stock,120.,4000.,95.,10.);assert_eq!(c.damage,[0.;5]);
    }
    #[test]fn speed_alone_can_stress_rods_and_heat_worsens_load(){
        let stock=Hardware{enabled:true,..Hardware::LEGACY};let mut a=State::default();a.step(stock,0.,10000.,95.,1.);
        assert_eq!(a.damage[0],0.);assert!(a.damage[1]>0.);
        let mut b=State::default();let mut c=State::default();b.step(stock,350.,5000.,95.,1.);c.step(stock,350.,5000.,145.,1.);assert!(c.damage[0]>b.damage[0]);
    }
}

#[cfg(test)]
mod crank_tests{
    use super::*;
    #[test]fn torque_and_stroke_loading_are_independent(){
        let stock=Hardware{enabled:true,crank_enabled:true,block_nm:1050.,rods_nm:1000.,rods_rpm:9500.,..Hardware::LEGACY};
        let strong=Hardware{crank_nm:1050.,crank_inertia:0.08,..stock};
        let stroker=Hardware{stroke_ratio:1.15,crank_inertia:0.125,..strong};
        let mut a=State::default();let mut b=State::default();let mut c=State::default();
        for _ in 0..1200{a.step(stock,650.,8000.,110.,1./120.);b.step(strong,650.,8000.,110.,1./120.);c.step(stroker,650.,9000.,110.,1./120.);}
        assert!(a.damage[2]>25.);assert_eq!(b.damage,[0.;5]);assert!(c.peak_load[1]>b.peak_load[1]);assert!(strong.inertia_delta()<0.);assert!(stroker.inertia_delta()>0.);
    }
}

#[cfg(test)]
mod valvetrain_tests {
    use super::*;
    #[test]
    fn valvetrain_charge_tradeoff_and_capacity() {
        let stock=Hardware{enabled:true,valve_enabled:true,..Hardware::LEGACY};
        let torque=Hardware{cam_charge:[1.10,1.03,0.91],..stock};
        let high=Hardware{cam_charge:[0.88,1.02,1.22],cam_rpm:9500.,..stock};
        let matched=Hardware{head_flow:1.25,head_rpm:9600.,..high};
        assert_eq!(stock.breathing(2500.),1.);
        assert_eq!(stock.breathing(7400.),1.);
        assert!(torque.breathing(2500.)>stock.breathing(2500.));
        assert!(torque.breathing(7400.)<stock.breathing(7400.));
        assert!(high.breathing(2500.)<stock.breathing(2500.));
        assert!(matched.breathing(7400.)>high.breathing(7400.));
        let head_only=Hardware{head_flow:1.25,head_rpm:9600.,..stock};
        assert_eq!(head_only.breathing(7400.),stock.breathing(7400.));
        assert!(Hardware{cam_health:0.5,..matched}.breathing(7400.)<matched.breathing(7400.));
    }
    #[test]
    fn valvetrain_overspeed_is_material_and_heat_dependent(){
        let stock=Hardware{enabled:true,valve_enabled:true,..Hardware::LEGACY};
        let matched=Hardware{head_flow:1.25,head_rpm:9600.,cam_rpm:9500.,..stock};
        let mut safe=State::default();safe.step(stock,100.,7000.,95.,10.);
        assert_eq!(safe.damage[3..],[0.;2]);
        let mut a=State::default();let mut b=State::default();let mut hot=State::default();
        for _ in 0..1200{a.step(stock,100.,9000.,95.,1./120.);b.step(matched,100.,9000.,95.,1./120.);hot.step(stock,100.,9000.,135.,1./120.);}
        assert!(a.damage[3]>25.&&a.damage[4]>25.);
        assert_eq!(b.damage[3..],[0.;2]);assert!(hot.peak_load[3]>a.peak_load[3]);
    }
}

#[cfg(test)]
mod ignition_tests{
    use super::*;
    #[test] fn ignition_capacity_recovers_power_only_when_required(){
        let stock=Hardware{enabled:true,ignition_enabled:true,..Hardware::LEGACY};
        let sport=Hardware{ignition_pressure:1.65,ignition_rpm:8500.,..stock};
        assert_eq!(stock.ignition_efficiency(5000.,0.,1.),1.);
        assert_eq!(sport.ignition_efficiency(5000.,0.,1.),1.);
        assert!(stock.ignition_efficiency(6900.,7.,1.)<sport.ignition_efficiency(6900.,7.,1.));
        assert!(stock.ignition_efficiency(9000.,0.,1.)<1.);
        assert!(Hardware{ignition_health:0.4,..sport}.ignition_efficiency(6900.,7.,1.)<1.);
        let mut a=State::default();let mut b=State::default();for _ in 0..1200{a.ignition_step(stock,6900.,7.,1.,1./120.);b.ignition_step(sport,6900.,7.,1.,1./120.);}
        assert!(a.ignition_damage>b.ignition_damage+2.);
        assert!(a.ignition_peak>b.ignition_peak);
        let cut=a.ignition_damage;a.ignition_step(stock,9000.,7.,0.,10.);assert_eq!(a.ignition_damage,cut);
    }
}

#[cfg(test)]
mod intake_tests {
    use super::*;
    use crate::f_garage::{RunningPart,RunningPartKind as Kind};
    fn profile(h:Hardware,kind:Kind,health:u8)->Hardware {
        h.with_intake(RunningPart{id:1,kind,health},true,false).finite()
    }
    #[test]
    fn intake_runners_and_serial_flow_limits_are_physical() {
        let legacy=Hardware{enabled:true,valve_enabled:true,..Hardware::LEGACY};
        let stock=profile(legacy,Kind::StockIntakeManifold,100);
        let torque=profile(legacy,Kind::TorqueIntakeManifold,100);
        let drag=profile(legacy,Kind::DragIntakeManifold,100);
        for rpm in [2500.,4000.,6900.] {assert_eq!(legacy.breathing(rpm),stock.breathing(rpm));}
        assert!(torque.breathing(2500.)>stock.breathing(2500.));
        assert!(drag.breathing(2500.)<stock.breathing(2500.));
        assert!(torque.breathing(7400.)<stock.breathing(7400.));
        // High-flow manifold cannot overcome a stock head.
        assert!(drag.breathing(7400.)<=legacy.head_flow+0.0001);
        let cam=Hardware{head_flow:1.25,head_rpm:9600.,cam_charge:[0.88,1.02,1.22],cam_rpm:9500.,..legacy};
        let restricted=profile(cam,Kind::StockIntakeManifold,100);
        let matched=profile(cam,Kind::DragIntakeManifold,100);
        assert!(matched.breathing(7400.)>restricted.breathing(7400.)+0.1);
        assert!(profile(cam,Kind::DragIntakeManifold,25).breathing(7400.)<matched.breathing(7400.));
        let mut weak=State::default();let mut strong=State::default();
        for _ in 0..1200{weak.intake_step(restricted,16.,1.,1./120.);strong.intake_step(matched,16.,1.,1./120.);}
        assert!(weak.intake_damage>strong.intake_damage+1.);
        let prior=weak.intake_damage;weak.intake_step(restricted,16.,0.,5.);assert_eq!(prior,weak.intake_damage);
    }
}

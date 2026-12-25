//! Separate lumped powertrain temperature states. Alpha coefficients are
//! gameplay fixtures in Celsius, not OEM cooling-system measurements.
pub const AMBIENT:f32=22.;
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct State{pub coolant:f32,pub oil:f32,pub intake:f32}
impl State{
    pub const WARM:Self=Self{coolant:88.,oil:89.,intake:27.};
    pub const COLD:Self=Self{coolant:AMBIENT,oil:AMBIENT,intake:AMBIENT};
    pub fn prepared(mut self)->Self{
        // Warm-up before a timed pass is implicit; never erase residual heat.
        self.coolant=self.coolant.max(85.);self.oil=self.oil.max(85.);self.intake=self.intake.max(27.);self
    }
    pub fn finite(self)->Self{let f=|x:f32,f:f32|if x.is_finite(){x.clamp(AMBIENT,180.)}else{f};Self{coolant:f(self.coolant,88.),oil:f(self.oil,89.),intake:f(self.intake,27.)}}
    pub fn derate(self,boost:f32)->f32{
        // The lower independent thermal limit wins, rather than stacking
        // arbitrary bonuses and multiplying duplicate protection penalties.
        let water=1.-0.43*((self.coolant-103.)/27.).clamp(0.,1.);
        let oil=1.-0.42*((self.oil-120.)/30.).clamp(0.,1.);
        let charge=if boost>0.01{((273.15+45.)/(273.15+self.intake)).min(1.)*(1.-0.13*((self.intake-68.)/42.).clamp(0.,1.))}else{1.};
        water.min(oil).min(charge)
    }
    pub fn step(&mut self,h:Hardware,effort:f32,rpm:f32,load:f32,boost:f32,speed:f32,dt:f32){
        self.step_with_inlet(h,effort,rpm,load,boost,speed,dt,0.);
    }
    pub fn step_with_inlet(&mut self,h:Hardware,effort:f32,rpm:f32,load:f32,boost:f32,speed:f32,dt:f32,inlet_delta:f32){
        self.step_with_service(h,effort,rpm,load,boost,speed,dt,inlet_delta,crate::powertrain_service::Hardware::LEGACY);
    }
    pub fn step_with_service(&mut self,h:Hardware,effort:f32,rpm:f32,load:f32,boost:f32,speed:f32,dt:f32,inlet_delta:f32,service:crate::powertrain_service::Hardware){
        let dt=dt.clamp(0.,0.10);let effort=effort.clamp(0.5,3.);
        let airflow=0.48+0.92*(speed/40.).clamp(0.,1.);
        let rpm=rpm.clamp(0.,1.);let load=load.clamp(0.,1.);
        let power=load*(0.35+0.65*rpm)*effort*(1.+1.25*boost.max(0.)/14.7);
        // Thermostat limits active coolant rejection below operating range.
        let coolant_heat=0.10+0.86*power;
        let oil_heat=0.07+0.60*power+0.16*rpm;
        let exchange=0.012*(self.oil-self.coolant);
        self.coolant=(self.coolant+dt*(coolant_heat+exchange-0.068*service.coolant_limit(h.radiator)*airflow*(self.coolant-service.thermostat()).max(0.))).clamp(AMBIENT,165.);
        self.oil=(self.oil+dt/service.oil_heat_capacity()*(oil_heat-exchange-0.032*service.oil_limit(h.oil)*airflow*(self.oil-86.).max(0.))).clamp(AMBIENT,180.);
        let target=AMBIENT+5.+inlet_delta+(5.0*boost.max(0.)/h.charge.max(0.25))+(self.coolant-88.).max(0.)*0.19;
        let tau=if target>self.intake{0.85}else{3.0};
        self.intake=(self.intake+(target-self.intake)*(dt/tau).min(1.)).clamp(AMBIENT,150.);
    }
    /// Passive cooling while parked, not a free repair.
    pub fn cool(&mut self,seconds:f32){let seconds=seconds.max(0.);let relax=|t:f32,tau:f32|AMBIENT+(t-AMBIENT)*(-seconds/tau).exp();
        self.coolant=relax(self.coolant,520.);self.oil=relax(self.oil,840.);self.intake=relax(self.intake,95.);
    }
    pub fn wear(self)->u8 { (((self.coolant-110.).max(0.)/7.)+((self.oil-130.).max(0.)/10.)).round().clamp(0.,12.) as u8 }
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Hardware{pub radiator:f32,pub oil:f32,pub charge:f32}
impl Hardware{
    pub const STOCK:Self=Self{radiator:1.,oil:1.,charge:1.};
    pub fn finite(self)->Self{let f=|x:f32|if x.is_finite(){x.clamp(0.25,4.)}else{1.};Self{radiator:f(self.radiator),oil:f(self.oil),charge:f(self.charge)}}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn stressed_worn_hardware_causes_heat_wear_and_cooling_time_matters(){
        let stress=|h:Hardware,load:f32|{let mut x=State::WARM;for _ in 0..12000{x.step(h,2.5,0.92,load,12.,26.,1./120.);}x};
        let poor=stress(Hardware{radiator:0.5,oil:0.5,charge:0.5},1.);
        let good=stress(Hardware{radiator:1.75,oil:1.85,charge:1.75},1.);
        let gentle=stress(Hardware{radiator:0.5,oil:0.5,charge:0.5},0.25);
        assert!(poor.wear()>good.wear());assert!(poor.derate(12.)<good.derate(12.));
        assert!(gentle.coolant<poor.coolant&&gentle.oil<poor.oil);
        let mut rested=poor;rested.cool(86400.);assert_eq!(rested.prepared().derate(12.),1.);
    }
    #[test]fn cooling_does_not_create_power_and_each_path_is_independent(){
        let cool=State::WARM;assert_eq!(cool.derate(0.),1.);assert_eq!(cool.derate(7.),1.);
        let run=|h:Hardware|{let mut x=State::WARM;for _ in 0..2400{x.step(h,1.7,0.85,1.,7.,30.,1./120.);}x};
        let base=run(Hardware::STOCK);
        let radiator=run(Hardware{radiator:1.8,..Hardware::STOCK});
        let oil=run(Hardware{oil:1.9,..Hardware::STOCK});
        let charge=run(Hardware{charge:1.8,..Hardware::STOCK});
        assert!(radiator.coolant<base.coolant&&oil.oil<base.oil&&charge.intake<base.intake);
        assert!(charge.derate(7.)>=base.derate(7.));assert!(charge.derate(7.)<=1.);
        assert_eq!(charge.derate(0.),base.derate(0.));
        let mut cooled=base;cooled.cool(86400.);assert!((cooled.oil-AMBIENT).abs()<0.01);assert!(cooled.prepared().oil>=85.);
    }
}
